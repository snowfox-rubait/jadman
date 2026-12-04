import glob, json, os, socket, subprocess, time, urllib.request

def find_sock():
    for pat in ["/run/user/*/jadm/jadm.sock", "/tmp/jadm.sock"]:
        g = glob.glob(pat)
        if g:
            return g[0]

def rpc(obj):
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.settimeout(15)
    s.connect(find_sock())
    s.sendall((json.dumps(obj) + "\n").encode())
    data = b""
    while not data.endswith(b"\n"):
        c = s.recv(65536)
        if not c:
            break
        data += c
    s.close()
    return json.loads(data.decode())

def wait_status(dl_id, want, timeout=90):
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

env = dict(os.environ)
daemon = subprocess.Popen(["jadm-daemon"], stdout=open("/root/daemon3.log", "w"), stderr=subprocess.STDOUT, env=env)
for _ in range(30):
    if find_sock():
        break
    time.sleep(0.5)

r = rpc({"cmd": "AddDownload", "url": "http://127.0.0.1:8899/video.mp4", "folder": "/root/Downloads", "engine": "ytdlp"})
vid = r.get("id")
d = wait_status(vid, {"done", "failed"}, 90)
print("YTDLP", d.get("status"), d.get("error"), flush=True)
r = rpc({"cmd": "GetFormats", "url": "http://127.0.0.1:8899/video.mp4"})
print("FORMATS", json.dumps(r)[:200], flush=True)

if vid and d.get("status") == "done":
    req = urllib.request.Request(f"http://127.0.0.1:6246/stream/{vid}", headers={"Range": "bytes=0-99"})
    try:
        with urllib.request.urlopen(req, timeout=5) as resp:
            print("STREAM", resp.status, len(resp.read()), flush=True)
    except urllib.error.HTTPError as e:
        print("STREAM", e.code, flush=True)

r = rpc({"cmd": "AddDownload", "url": "http://127.0.0.1:8899/file.bin", "folder": "/root/Downloads", "engine": "siphon"})
sid = r.get("id")
print("SIPHON_ADD", r, flush=True)
if sid:
    print("CHUNK0", rpc({"cmd": "SiphonChunk", "daemon_id": sid, "chunk_index": 0, "is_last": False, "filename": "siphon.bin", "total_size": 10, "data": [104, 101, 108, 108, 111]}), flush=True)
    print("CHUNK1", rpc({"cmd": "SiphonChunk", "daemon_id": sid, "chunk_index": 1, "is_last": True, "filename": "siphon.bin", "total_size": 10, "data": [119, 111, 114, 108, 100]}), flush=True)
    time.sleep(1)
    sf = glob.glob("/root/Downloads/**/siphon.bin", recursive=True)
    print("SIPHON_FILE", sf, open(sf[0], "rb").read() if sf else b"", flush=True)

# SOCKS via token
tok = glob.glob("/tmp/jadm_socks_token") + glob.glob("/run/user/*/jadm/jadm_socks_token")
print("SOCKS_TOKEN_FILE", tok, flush=True)
if tok:
    token = open(tok[0]).read().strip()
    out = subprocess.run(["curl", "-s", "-o", "/dev/null", "-w", "%{http_code}", "--socks5", f"jadm:{token}@127.0.0.1:6247", "http://127.0.0.1:8899/file.bin"], capture_output=True, text=True, timeout=15)
    print("SOCKS_FETCH", out.stdout, out.stderr[:120], flush=True)

daemon.terminate()
