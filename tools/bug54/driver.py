#!/usr/bin/env python3
"""BUG-54 case (d) driver, runs in the reference image (python3, transmission-create) on the internal network.
  prepare  make a 8 MiB payload in /dl, a torrent for tracker:6969, add it to daemon:9091, wait until it seeds and the
           tracker has seen its `started` announce
  close    send session_close (returns at once; the daemon then runs tr_sessionClose)"""
import base64, os, subprocess, sys, time, urllib.request, json
from swarm import Rpc

rpc = Rpc("daemon")

def wait(pred, secs, what):
    end = time.time() + secs
    while time.time() < end:
        try:
            v = pred()
            if v:
                return v
        except Exception:
            pass
        time.sleep(0.5)
    sys.exit("driver: timeout waiting for " + what)

def tracker_stats():
    return json.loads(urllib.request.urlopen("http://tracker:6969/stats", timeout=5).read())

if sys.argv[1] == "prepare":
    os.makedirs("/dl/payload", exist_ok=True)
    with open("/dl/payload/a.bin", "wb") as f:
        f.write(os.urandom(8 * 1024 * 1024))
    subprocess.run(["transmission-create", "--anonymize", "-o", "/tmp/p.torrent", "-t", "http://tracker:6969/announce",
                    "/dl/payload"], check=True, capture_output=True)
    wait(lambda: rpc.call("session_get"), 60, "daemon rpc")
    p = {"download_dir": "/dl", "paused": False, "metainfo": base64.b64encode(open("/tmp/p.torrent", "rb").read()).decode()}
    t = rpc.call("torrent_add", p)
    ih = (t.get("torrent_added") or t.get("torrent_duplicate"))["hash_string"]
    wait(lambda: rpc.call("torrent_get", {"ids": [ih], "fields": ["status", "percent_done"], "format": "objects"})["torrents"][0]["status"] == 6,
         60, "seeding (status 6)")
    wait(lambda: any(v.get("announces", 0) > 0 for v in tracker_stats()["swarms"].values()), 60, "started announce at tracker")
    print("prepared: seeding, tracker saw announce, hash", ih)
elif sys.argv[1] == "close":
    rpc.call("session_close")
    print("session_close sent")
