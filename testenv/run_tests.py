import glob, hashlib, json, os, socket, subprocess, sys, time, urllib.request

results = []
def record(name, ok, detail=""):
    results.append((name, ok, detail))
    print(f"{'PASS' if ok else 'FAIL'} {name} {detail}", flush=True)

def find_sock():
    for pat in ["/run/user/*/jadm/jadm.sock", "/run/user/*/jadm.sock", "/tmp/jadm.sock", "/root/.local/share/jadm/jadm.sock"]:
        g = glob.glob(pat)
        if g:
            return g[0]
    return None

def rpc(obj):
    path = find_sock()
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(10)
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

def wait_status(dl_id, want, timeout=60):
    end = time.time() + timeout
    last = None
    while time.time() < end:
        q = rpc({"cmd": "GetQueue"})
        for d in q.get("downloads", []):
            if d.get("id") == dl_id:
                last = d.get("status")
                if last in want:
                    return d
        time.sleep(1)
    return {"status": last}

# fixtures
os.makedirs("/root/fixtures", exist_ok=True)
with open("/root/fixtures/file.bin", "wb") as f:
    f.write(os.urandom(2_000_000))
subprocess.run(["ffmpeg", "-y", "-f", "lavfi", "-i", "testsrc=duration=3:size=320x240:rate=10", "-f", "lavfi", "-i", "sine=frequency=440:duration=3", "-c:v", "libx264", "-c:a", "aac", "/root/fixtures/video.mp4"], capture_output=True)
srv = subprocess.Popen(["python3", "-m", "http.server", "8899", "--directory", "/root/fixtures"], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
time.sleep(1)

# daemon
env = dict(os.environ)
daemon = subprocess.Popen(["jadm-daemon"], stdout=open("/root/daemon.log", "w"), stderr=subprocess.STDOUT, env=env)
for _ in range(30):
    if find_sock():
        break
    time.sleep(0.5)
record("daemon_socket", find_sock() is not None, str(find_sock()))

# aria2 download
r = rpc({"cmd": "AddDownload", "url": "http://127.0.0.1:8899/file.bin", "folder": "/root/Downloads", "engine": "aria2c"})
dl_id = r.get("id")
record("aria2_add", dl_id is not None, json.dumps(r)[:200])
d = wait_status(dl_id, {"Done", "Error", "Failed"}, 60)
ok = d.get("status") == "Done"
h1 = hashlib.sha256(open("/root/fixtures/file.bin", "rb").read()).hexdigest()
found = glob.glob("/root/Downloads/**/file.bin", recursive=True)
h2 = hashlib.sha256(open(found[0], "rb").read()).hexdigest() if found else ""
record("aria2_download_hash", ok and h1 == h2, f"status={d.get('status')} files={found}")

# yt-dlp direct media
r = rpc({"cmd": "AddDownload", "url": "http://127.0.0.1:8899/video.mp4", "folder": "/root/Downloads", "engine": "ytdlp"})
vid = r.get("id")
d = wait_status(vid, {"Done", "Error", "Failed"}, 90)
record("ytdlp_download", d.get("status") == "Done", f"status={d.get('status')} err={d.get('error')}")

# formats
r = rpc({"cmd": "GetFormats", "url": "http://127.0.0.1:8899/video.mp4"})
record("get_formats", "formats" in r, json.dumps(r)[:200])

# HTTP auth
def http(path, data=None, headers=None, method=None):
    req = urllib.request.Request("http://127.0.0.1:6246" + path, data=data, headers=headers or {}, method=method)
    try:
        with urllib.request.urlopen(req, timeout=5) as resp:
            return resp.status, resp.read().decode(), resp.headers
    except urllib.error.HTTPError as e:
        return e.code, e.read().decode(), e.headers

code, _, _ = http("/api/v2/torrents/info")
record("http_noauth_rejected", code in (401, 403), f"code={code}")
code, body, _ = http("/api/v2/auth/login", data=b"username=admin&password=wrong", headers={"Content-Type": "application/x-www-form-urlencoded"}, method="POST")
record("http_wrong_login_rejected", code in (401, 403), f"code={code}")
tok_files = glob.glob("/run/user/*/jadm/jadm_http_token") + glob.glob("/run/user/*/jadm_http_token") + glob.glob("/tmp/jadm_http_token")
token = open(tok_files[0]).read().strip() if tok_files else ""
code, body, hdrs = http("/api/v2/auth/login", data=f"username=admin&password={token}".encode(), headers={"Content-Type": "application/x-www-form-urlencoded"}, method="POST")
record("http_token_login", code == 200 and "SID=" in str(hdrs.get("Set-Cookie", "")), f"code={code} tokfile={tok_files}")
code, body, _ = http("/api/v2/torrents/info", headers={"Authorization": f"Bearer {token}"})
record("http_bearer_info", code == 200, f"code={code} body={body[:120]}")
code, body, _ = http("/api/v2/app/webapiVersion", headers={"Authorization": f"Bearer {token}"})
record("http_webapi_version", code == 200, f"code={code} body={body[:60]}")

# stream range
if vid:
    req = urllib.request.Request(f"http://127.0.0.1:6246/stream/{vid}", headers={"Range": "bytes=0-99"})
    try:
        with urllib.request.urlopen(req, timeout=5) as resp:
            record("stream_range", resp.status == 206 and len(resp.read()) == 100, f"code={resp.status}")
    except urllib.error.HTTPError as e:
        record("stream_range", False, f"code={e.code}")

# siphon
r = rpc({"cmd": "SiphonChunk", "daemon_id": "test123", "chunk_index": 0, "is_last": False, "filename": "siphon.bin", "total_size": 10, "data": [104, 101, 108, 108, 111]})
r2 = rpc({"cmd": "SiphonChunk", "daemon_id": "test123", "chunk_index": 1, "is_last": True, "filename": "siphon.bin", "total_size": 10, "data": [119, 111, 114, 108, 100]})
time.sleep(1)
sf = glob.glob("/root/Downloads/**/siphon.bin", recursive=True) + glob.glob("/root/**/siphon.bin", recursive=True)
content = open(sf[0], "rb").read() if sf else b""
record("siphon_reassembly", content == b"helloworld", f"files={sf} content={content}")

# torrent file intake via HTTP multipart
import uuid as _uuid
boundary = "----jadmtest"
torrent_bytes = b"d8:announce0:4:infod6:lengthi3e4:name4:test12:piece lengthi16384e6:pieces0:ee"
body = (f"--{boundary}\r\nContent-Disposition: form-data; name=\"torrents\"; filename=\"test.torrent\"\r\nContent-Type: application/x-bittorrent\r\n\r\n").encode() + torrent_bytes + f"\r\n--{boundary}--\r\n".encode()
code, body_out, _ = http("/api/v2/torrents/add", data=body, headers={"Authorization": f"Bearer {token}", "Content-Type": f"multipart/form-data; boundary={boundary}"}, method="POST")
time.sleep(5)
q = rpc({"cmd": "GetQueue"})
torrent_states = [d.get("status") for d in q.get("downloads", []) if "torrent" in str(d.get("url", "")) or str(d.get("url", "")).endswith(".torrent")]
record("torrent_file_intake", code == 200 and any(s == "Done" for s in torrent_states), f"code={code} states={torrent_states}")

# speed limit + pause/resume/stop/delete
r = rpc({"cmd": "SetSpeedLimit", "bytes_per_sec": 1048576})
record("set_speed_limit", "error" not in r, json.dumps(r)[:120])
if dl_id:
    rpc({"cmd": "DeleteDownload", "id": dl_id, "delete_file": False})
    q = rpc({"cmd": "GetQueue"})
    record("delete_download", all(d.get("id") != dl_id for d in q.get("downloads", [])), "")

# restart recovery
daemon.terminate()
time.sleep(2)
daemon2 = subprocess.Popen(["jadm-daemon"], stdout=open("/root/daemon2.log", "w"), stderr=subprocess.STDOUT, env=env)
time.sleep(3)
q = rpc({"cmd": "GetQueue"})
record("restart_recovery", len(q.get("downloads", [])) > 0, f"count={len(q.get('downloads', []))}")

print(json.dumps({"results": results}, indent=1))
daemon2.terminate()
srv.terminate()
