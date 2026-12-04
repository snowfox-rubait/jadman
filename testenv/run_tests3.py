import glob
import hashlib
import json
import os
import shutil
import socket
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.request
from datetime import datetime, timedelta, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from urllib.parse import parse_qsl, urlsplit

HOME = "/root/jadm-bugfix-home"
RUNTIME = "/tmp/jadm-runtime-bugfix"
FIXTURES = "/root/fixtures-bugfix"
RESULTS = []


def record(name, ok, detail=""):
    RESULTS.append((name, bool(ok), str(detail)))
    print(f"{'PASS' if ok else 'FAIL'} {name} {detail}", flush=True)


def find_sock():
    pats = [
        f"{RUNTIME}/**/jadm.sock",
        "/run/user/*/jadm/jadm.sock",
        "/run/user/*/jadm.sock",
        "/tmp/jadm.sock",
    ]
    for pat in pats:
        found = glob.glob(pat, recursive=True)
        if found:
            return found[0]
    return None


def rpc(obj, timeout=15):
    path = find_sock()
    if not path:
        raise RuntimeError("daemon socket not found")
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(timeout)
    s.connect(path)
    s.sendall((json.dumps(obj) + "\n").encode())
    data = b""
    while not data.endswith(b"\n"):
        chunk = s.recv(65536)
        if not chunk:
            break
        data += chunk
    s.close()
    return json.loads(data.decode())


def status_of(download):
    return str(download.get("status", "")).lower()


def wait_status(dl_id, want, timeout=90):
    want = {w.lower() for w in want}
    end = time.time() + timeout
    last = None
    seen = []
    while time.time() < end:
        q = rpc({"cmd": "GetQueue"})
        for d in q.get("downloads", []):
            if d.get("id") == dl_id:
                last = status_of(d)
                if last not in seen:
                    seen.append(last)
                if last in want:
                    d["_seen"] = seen
                    return d
        time.sleep(0.5)
    return {"status": last, "_seen": seen}


def http(path, data=None, headers=None, method=None):
    req = urllib.request.Request(
        "http://127.0.0.1:6246" + path,
        data=data,
        headers=headers or {},
        method=method,
    )
    try:
        with urllib.request.urlopen(req, timeout=10) as resp:
            return resp.status, resp.read().decode(errors="replace"), resp.headers
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode(errors="replace"), e.headers


def find_token():
    pats = [
        f"{RUNTIME}/**/jadm_http_token",
        "/tmp/jadm_http_token",
        "/run/user/**/jadm_http_token",
    ]
    for pat in pats:
        found = glob.glob(pat, recursive=True)
        if found:
            return open(found[0]).read().strip(), found[0]
    return "", ""


def benc(value):
    if isinstance(value, int):
        return b"i" + str(value).encode() + b"e"
    if isinstance(value, bytes):
        return str(len(value)).encode() + b":" + value
    if isinstance(value, str):
        return benc(value.encode())
    if isinstance(value, list):
        return b"l" + b"".join(benc(v) for v in value) + b"e"
    if isinstance(value, dict):
        items = sorted(value.items(), key=lambda kv: kv[0].encode() if isinstance(kv[0], str) else kv[0])
        return b"d" + b"".join(benc(k) + benc(v) for k, v in items) + b"e"
    raise TypeError(type(value))


class TrackerState:
    def __init__(self):
        self.lock = threading.Lock()
        self.peers = {}

    def announce(self, info_hash, port, left):
        with self.lock:
            swarm = self.peers.setdefault(info_hash, {})
            swarm[port] = {"port": port, "left": left, "seen": time.time()}
            peers = []
            for peer_port in swarm:
                if peer_port != port:
                    peers.append(socket.inet_aton("127.0.0.1") + int(peer_port).to_bytes(2, "big"))
            return b"".join(peers)

    def peer_count(self):
        with self.lock:
            return sum(len(v) for v in self.peers.values())


tracker_state = TrackerState()


class TrackerHandler(BaseHTTPRequestHandler):
    def do_GET(self):
        parsed = urlsplit(self.path)
        if parsed.path != "/announce":
            self.send_response(404)
            self.end_headers()
            return
        params = dict(parse_qsl(parsed.query, keep_blank_values=True, encoding="latin-1"))
        info_hash = params.get("info_hash", "").encode("latin-1")
        port = int(params.get("port", "0") or 0)
        left = int(params.get("left", "0") or 0)
        peers = tracker_state.announce(info_hash, port, left)
        body = benc({b"interval": 5, b"peers": peers})
        self.send_response(200)
        self.send_header("Content-Type", "text/plain")
        self.send_header("Content-Length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def log_message(self, fmt, *args):
        return


def make_torrent(payload_path, torrent_path):
    data = open(payload_path, "rb").read()
    piece_len = 16384
    pieces = b"".join(hashlib.sha1(data[i:i + piece_len]).digest() for i in range(0, len(data), piece_len))
    info = {
        b"length": len(data),
        b"name": os.path.basename(payload_path).encode(),
        b"piece length": piece_len,
        b"pieces": pieces,
    }
    torrent = {b"announce": b"http://127.0.0.1:6969/announce", b"info": info}
    open(torrent_path, "wb").write(benc(torrent))
    return torrent_path


def main():
    shutil.rmtree(HOME, ignore_errors=True)
    shutil.rmtree(RUNTIME, ignore_errors=True)
    shutil.rmtree(FIXTURES, ignore_errors=True)
    os.makedirs(HOME + "/Downloads", exist_ok=True)
    os.makedirs(RUNTIME, exist_ok=True)
    os.chmod(RUNTIME, 0o700)
    os.makedirs(FIXTURES + "/seed", exist_ok=True)

    file_bin = os.path.join(FIXTURES, "file.bin")
    with open(file_bin, "wb") as f:
        f.write(os.urandom(1_000_000))
    payload = os.path.join(FIXTURES, "seed", "payload.bin")
    with open(payload, "wb") as f:
        f.write(os.urandom(300_000))
    payload_hash = hashlib.sha256(open(payload, "rb").read()).hexdigest()
    torrent_path = make_torrent(payload, os.path.join(FIXTURES, "payload.torrent"))
    torrent_bytes = open(torrent_path, "rb").read()

    video = os.path.join(FIXTURES, "video.mp4")
    subprocess.run(
        [
            "ffmpeg", "-y", "-f", "lavfi", "-i", "testsrc=duration=3:size=320x240:rate=10",
            "-f", "lavfi", "-i", "sine=frequency=440:duration=3",
            "-c:v", "libx264", "-c:a", "aac", video,
        ],
        capture_output=True,
        check=False,
    )

    fixture_srv = subprocess.Popen(
        ["python3", "-m", "http.server", "8899", "--directory", FIXTURES],
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )
    tracker_srv = ThreadingHTTPServer(("127.0.0.1", 6969), TrackerHandler)
    tracker_thread = threading.Thread(target=tracker_srv.serve_forever, daemon=True)
    tracker_thread.start()

    seeder = subprocess.Popen(
        [
            "aria2c",
            f"--dir={FIXTURES}/seed",
            "--seed-ratio=0.0",
            "--check-integrity=true",
            "--enable-dht=false",
            "--enable-dht6=false",
            "--bt-enable-lpd=false",
            "--listen-port=6889",
            "--bt-tracker-connect-timeout=5",
            "--bt-tracker-timeout=5",
            "--console-log-level=warn",
            torrent_path,
        ],
        stdout=open("/root/seeder.log", "w"),
        stderr=subprocess.STDOUT,
    )
    for _ in range(80):
        if tracker_state.peer_count() >= 1 or seeder.poll() is not None:
            break
        time.sleep(0.25)
    record(
        "torrent_seeder_announced",
        tracker_state.peer_count() >= 1,
        f"peers={tracker_state.peer_count()} seeder_poll={seeder.poll()}",
    )

    env = dict(os.environ)
    env.pop("DISPLAY", None)
    env.pop("WAYLAND_DISPLAY", None)
    env["HOME"] = HOME
    env["XDG_CONFIG_HOME"] = HOME + "/.config"
    env["XDG_DATA_HOME"] = HOME + "/.local/share"
    env["XDG_RUNTIME_DIR"] = RUNTIME

    daemon_log = open("/root/daemon-bugfix.log", "w")
    daemon = subprocess.Popen(["jadm-daemon"], stdout=daemon_log, stderr=subprocess.STDOUT, env=env)
    sock = None
    for _ in range(60):
        sock = find_sock()
        if sock:
            break
        time.sleep(0.5)
    time.sleep(6)
    record(
        "daemon_headless_stays_up",
        sock is not None and daemon.poll() is None,
        f"sock={sock} poll={daemon.poll()}",
    )
    if daemon.poll() is not None:
        print(json.dumps({"results": RESULTS}, indent=1))
        return 1

    r = rpc({"cmd": "SetSpeedLimit", "bytes_per_sec": 1048576})
    record("set_speed_limit", "error" not in r and "Speed limit" in str(r.get("status", "")), json.dumps(r)[:160])
    rpc({"cmd": "SetSpeedLimit", "bytes_per_sec": 0})

    schedule_at = (datetime.now(timezone.utc) + timedelta(seconds=4)).isoformat().replace("+00:00", "Z")
    r = rpc({
        "cmd": "AddDownload",
        "url": "http://127.0.0.1:8899/file.bin",
        "folder": HOME + "/Downloads",
        "engine": "aria2c",
        "schedule_at": schedule_at,
    })
    sched_id = r.get("id")
    initial = wait_status(sched_id, {"scheduled", "queued", "downloading", "done", "failed"}, 5) if sched_id else {"status": None}
    final = wait_status(sched_id, {"done", "failed"}, 45) if sched_id else {"status": None}
    record(
        "scheduler_fires",
        initial.get("status") == "scheduled" and final.get("status") == "done",
        f"initial={initial.get('status')} final={final.get('status')} seen={final.get('_seen')}",
    )

    try:
        import curl_cffi  # noqa: F401
        curl_cffi_present = True
    except Exception:
        curl_cffi_present = False
    r = rpc({
        "cmd": "AddDownload",
        "url": "http://127.0.0.1:8899/video.mp4",
        "folder": HOME + "/Downloads",
        "engine": "ytdlp",
    })
    vid = r.get("id")
    d = wait_status(vid, {"done", "failed"}, 90) if vid else {"status": None}
    record(
        "ytdlp_fallback_without_curl_cffi",
        (not curl_cffi_present) and d.get("status") == "done",
        f"curl_cffi_present={curl_cffi_present} status={d.get('status')} err={d.get('error')}",
    )

    r = rpc({"cmd": "GetFormats", "url": "http://127.0.0.1:8899/video.mp4"})
    formats = r.get("formats", []) if isinstance(r, dict) else []
    resolutions = [str(f.get("resolution", "")) for f in formats]
    record(
        "get_formats_resolution_label",
        bool(formats) and all(res.lower() != "audio only" for res in resolutions),
        f"resolutions={resolutions} raw={json.dumps(r)[:160]}",
    )

    thumbs = []
    for _ in range(60):
        thumbs = glob.glob(HOME + "/**/*.jpg", recursive=True)
        if thumbs:
            break
        time.sleep(0.5)
    record("thumbnail_sidecar", bool(thumbs), f"thumbs={thumbs}")

    token, token_path = find_token()
    boundary = "----jadmbugfix"
    body = (
        f"--{boundary}\r\n"
        "Content-Disposition: form-data; name=\"torrents\"; filename=\"payload.torrent\"\r\n"
        "Content-Type: application/x-bittorrent\r\n\r\n"
    ).encode() + torrent_bytes + f"\r\n--{boundary}--\r\n".encode()
    code, body_out, _ = http(
        "/api/v2/torrents/add",
        data=body,
        headers={
            "Authorization": f"Bearer {token}",
            "Content-Type": f"multipart/form-data; boundary={boundary}",
        },
        method="POST",
    )
    torrent_dl = None
    end = time.time() + 90
    while time.time() < end:
        q = rpc({"cmd": "GetQueue"})
        candidates = [
            d for d in q.get("downloads", [])
            if str(d.get("url", "")).endswith(".torrent") or d.get("filename") == "payload.bin"
        ]
        if candidates:
            torrent_dl = candidates[-1]
            if status_of(torrent_dl) in {"done", "failed"}:
                break
        time.sleep(0.5)
    payloads = [
        p for p in glob.glob(HOME + "/**/payload.bin", recursive=True)
        if os.path.abspath(p) != os.path.abspath(payload)
    ]
    got_hash = hashlib.sha256(open(payloads[0], "rb").read()).hexdigest() if payloads else ""
    record(
        "torrent_http_intake_downloads",
        code == 200 and torrent_dl is not None and status_of(torrent_dl) == "done" and got_hash == payload_hash,
        f"code={code} token={token_path} status={status_of(torrent_dl) if torrent_dl else None} files={payloads} hash_match={got_hash == payload_hash} body={body_out[:120]}",
    )

    print(json.dumps({"results": RESULTS}, indent=1))
    daemon.terminate()
    try:
        daemon.wait(timeout=5)
    except subprocess.TimeoutExpired:
        daemon.kill()
    seeder.terminate()
    fixture_srv.terminate()
    tracker_srv.shutdown()
    return 0 if all(ok for _, ok, _ in RESULTS) else 1


if __name__ == "__main__":
    sys.exit(main())
