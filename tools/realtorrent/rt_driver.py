#!/usr/bin/env python3
"""Helper of scripts/real-torrent.sh (standing acceptance test, D-167). Python 3 standard library only. Runs in a
container on the test network (the daemons' RPC port is not published to the host) or, for `info`, `settings` and
`compare`, on the host (`python3 -I`).

  info TORRENT                     print JSON: info-hash, name, total size, files (checked before anything is started)
  settings --out F --impl I ...    write the daemon settings (docker/swarm/settings.json plus overrides)
  gen --out DIR ...                (selftest) generate the payload tree, the checksum list and the .torrent files
  seed --host H --torrent T ...    (selftest, docker-smoke) add the torrent to the seeder, wait until it seeds and the tracker lists it
  run  --host H --torrent T ...    download flow against one daemon: add, poll to 100 %, verify, checksums, stop
  compare A.json B.json            per-file SHA-256 equality between implementations
  wait URL [...]                   wait until the URLs answer (HTTP 200)
"""
import argparse
import base64
import hashlib
import json
import os
import random
import subprocess
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
import zlib

VERIFY_TRIES = 3     # torrent_verify calls allowed to make the checking state observable (BUG-62)
VERIFY_WAIT = 2.0    # seconds to wait after a call for the checking state before calling again

STOPPED, CHECK_WAIT, CHECK, DL_WAIT, DOWNLOAD, SEED_WAIT, SEED = range(7)
STATUS = ["stopped", "check-wait", "checking", "dl-wait", "downloading", "seed-wait", "seeding"]


def log(msg):
    sys.stdout.write("%s %s\n" % (time.strftime("%H:%M:%S"), msg))
    sys.stdout.flush()


# ------------------------------------------------------------------------------------------------ bencode
def bdecode(b, i=0, depth=0, spans=None):
    c = b[i:i + 1]
    if c == b"i":
        j = b.index(b"e", i)
        return int(b[i + 1:j]), j + 1
    if c == b"l":
        i += 1
        out = []
        while b[i:i + 1] != b"e":
            v, i = bdecode(b, i, depth + 1, spans)
            out.append(v)
        return out, i + 1
    if c == b"d":
        i += 1
        out = {}
        while b[i:i + 1] != b"e":
            k, i = bdecode(b, i, depth + 1, spans)
            start = i
            v, i = bdecode(b, i, depth + 1, spans)
            if depth == 0 and spans is not None and k == b"info":
                spans["info"] = (start, i)
            out[k] = v
        return out, i + 1
    j = b.index(b":", i)
    n = int(b[i:j])
    return b[j + 1:j + 1 + n], j + 1 + n


def torrent_info(path):
    raw = open(path, "rb").read()
    spans = {}
    top, _ = bdecode(raw, 0, 0, spans)
    s, e = spans["info"]
    info = top[b"info"]
    name = info[b"name"].decode("utf-8", "surrogateescape")
    if b"files" in info:
        files = [("/".join(p.decode("utf-8", "surrogateescape") for p in f[b"path"]), f[b"length"]) for f in info[b"files"]]
        single = False
    else:
        files = [(name, info[b"length"])]
        single = True
    return {"infohash": hashlib.sha1(raw[s:e]).hexdigest(), "name": name, "single": single, "files": files,
            "total": sum(n for _, n in files), "piece_length": info[b"piece length"],
            "announce": top.get(b"announce", b"").decode(), "url_list": [u.decode() for u in (
                top.get(b"url-list") if isinstance(top.get(b"url-list"), list) else [top[b"url-list"]] if b"url-list" in top else [])]}


def cmd_info(a):
    t = torrent_info(a.torrent)
    print(json.dumps(t))


# ------------------------------------------------------------------------------------------------ RPC
class Rpc:
    def __init__(self, host, port=9091):
        self.url = "http://%s:%d/transmission/rpc" % (host, port)
        self.sid = ""
        self.n = 0

    def call(self, method, params=None, timeout=60):
        self.n += 1
        body = {"jsonrpc": "2.0", "method": method, "id": self.n}
        if params is not None:
            body["params"] = params
        data = json.dumps(body).encode()
        for _ in range(3):
            req = urllib.request.Request(self.url, data=data, headers={"Content-Type": "application/json",
                                                                       "X-Transmission-Session-Id": self.sid})
            try:
                with urllib.request.urlopen(req, timeout=timeout) as r:
                    resp = json.loads(r.read())
                break
            except urllib.error.HTTPError as e:
                if e.code == 409:
                    self.sid = e.headers.get("X-Transmission-Session-Id", "")
                    continue
                raise
        else:
            raise RuntimeError("session id handshake failed")
        if "error" in resp:
            raise RuntimeError("%s: %s" % (method, resp["error"]))
        return resp.get("result", {})

    def wait_ready(self, deadline=90):
        end = time.monotonic() + deadline
        while True:
            try:
                return self.call("session_get", {"fields": ["version"]}).get("version")
            except Exception as e:  # noqa: BLE001
                if time.monotonic() > end:
                    raise RuntimeError("daemon not ready after %ds: %s" % (deadline, e))
                time.sleep(0.5)


def http_get(url, timeout=10):
    with urllib.request.urlopen(url, timeout=timeout) as r:
        return r.read()


def cmd_wait(a):
    end = time.monotonic() + a.deadline
    for u in a.urls:
        while True:
            try:
                http_get(u, 3)
                break
            except Exception as e:  # noqa: BLE001
                if time.monotonic() > end:
                    print("not ready: %s (%s)" % (u, e))
                    return 1
                time.sleep(0.3)
    return 0


# ------------------------------------------------------------------------------------------------ settings
def cmd_settings(a):
    s = json.load(open(a.base))
    on = lambda v: v == "1"  # noqa: E731
    s.update({"dht-enabled": on(a.dht), "pex-enabled": on(a.pex), "lpd-enabled": on(a.lpd), "utp-enabled": on(a.utp),
              "download-dir": "/dl", "download-queue-enabled": False, "seed-queue-enabled": False,
              "speed-limit-down-enabled": False, "speed-limit-up-enabled": False, "queue-stalled-enabled": False,
              "port-forwarding-enabled": False, "peer-limit-per-torrent": a.peer_limit, "peer-limit-global": 200,
              "message-level": 2})
    json.dump(s, open(a.out, "w"), indent=1)


# ------------------------------------------------------------------------------------------------ selftest payload
SELFTEST_FILES = [("a.bin", 9437189), ("sub/b.bin", 7654321), ("sub/deep/c.dat", 5000017), ("d.txt", 1234567),
                  ("e.bin", 4999999), ("sub/odd name ü.bin", 3333333), ("one.bin", 1)]


def cmd_gen(a):
    """Payload tree under PAYLOAD/<name>, checksum list, and two torrents (with and without a web seed)."""
    name = "ua-selftest"
    top = os.path.join(a.payload, name)
    rng = random.Random(a.seed)
    sums = []
    for rel, size in SELFTEST_FILES:
        p = os.path.join(top, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        h = hashlib.sha256()
        with open(p, "wb") as f:
            left = size
            while left:
                chunk = rng.randbytes(min(left, 1 << 20))
                f.write(chunk)
                h.update(chunk)
                left -= len(chunk)
        sums.append("sha256 %s %s" % (h.hexdigest(), rel))
    os.makedirs(a.out, exist_ok=True)
    with open(os.path.join(a.out, "expect-checksums.txt"), "w") as f:
        f.write("# <algo> <hash> <path>   (paths relative to the torrent's top directory)\n" + "\n".join(sums) + "\n")
    base = ["transmission-create", "-s", "256", "--anonymize", "-t", a.tracker, "-c", "ua selftest payload (random)"]
    subprocess.run(base + ["-o", os.path.join(a.out, "noweb.torrent"), top], check=True, stdout=subprocess.DEVNULL)
    subprocess.run(base + ["-w", a.webseed, "-o", os.path.join(a.out, "web.torrent"), top], check=True,
                   stdout=subprocess.DEVNULL)
    for fn in ("noweb.torrent", "web.torrent", "expect-checksums.txt"):
        os.chmod(os.path.join(a.out, fn), 0o644)
    ia, ib = torrent_info(os.path.join(a.out, "noweb.torrent")), torrent_info(os.path.join(a.out, "web.torrent"))
    assert ia["infohash"] == ib["infohash"], "info-hash differs between the two torrents"
    print(json.dumps({"infohash": ia["infohash"], "total": ia["total"], "files": len(ia["files"]),
                      "piece_length": ia["piece_length"], "url_list": ib["url_list"]}))


def scrape_complete(tracker, ih):
    raw = bytes.fromhex(ih)
    body = http_get("http://%s/scrape?info_hash=%s" % (tracker, urllib.parse.quote_from_bytes(raw)))
    d, _ = bdecode(body)
    return d.get(b"files", {}).get(raw, {}).get(b"complete", 0)


def cmd_seed(a):
    t = torrent_info(a.torrent)
    rpc = Rpc(a.host)
    log("seeder %s version %s" % (a.host, rpc.wait_ready()))
    res = rpc.call("torrent_add", {"metainfo": base64.b64encode(open(a.torrent, "rb").read()).decode(),
                                   "download_dir": a.download_dir, "paused": False})
    tid = (res.get("torrent_added") or res.get("torrent_duplicate"))["hash_string"]
    assert tid == t["infohash"], (tid, t["infohash"])
    end = time.monotonic() + 120
    while True:
        x = rpc.call("torrent_get", {"ids": [tid], "fields": ["status", "percent_done", "have_valid", "error",
                                                              "error_string"], "format": "objects"})["torrents"][0]
        if x["status"] == SEED and x["percent_done"] == 1 and x["have_valid"] == t["total"]:
            break
        if time.monotonic() > end:
            log("SEED FAIL %s" % x)
            return 1
        time.sleep(0.3)
    while scrape_complete(a.tracker, tid) < 1:
        if time.monotonic() > end:
            log("SEED FAIL tracker does not list the seeder")
            return 1
        time.sleep(0.5)
    log("seeder ready: seeding %d bytes, listed by the tracker" % t["total"])
    return 0


# ------------------------------------------------------------------------------------------------ download flow
def hash_file(path, algos):
    hs = {"sha256": hashlib.sha256()}
    crc = 0 if "crc32" in algos else None
    for al in algos:
        if al != "crc32" and al not in hs:
            hs[al] = hashlib.new(al)
    n = 0
    with open(path, "rb") as f:
        while True:
            b = f.read(1 << 20)
            if not b:
                break
            n += len(b)
            for h in hs.values():
                h.update(b)
            if crc is not None:
                crc = zlib.crc32(b, crc)
    out = {k: v.hexdigest() for k, v in hs.items()}
    if crc is not None:
        out["crc32"] = "%08x" % (crc & 0xFFFFFFFF)
    return n, out


def load_expect(path, name):
    """{relpath: [(algo, hash)]} from lines `<algo> <hash> <path>`."""
    exp = {}
    if not path:
        return exp
    for line in open(path, encoding="utf-8", errors="surrogateescape"):
        line = line.rstrip("\n")
        if not line.strip() or line.lstrip().startswith("#"):
            continue
        parts = line.split(None, 2)
        if len(parts) != 3:
            raise SystemExit("bad EXPECT_CHECKSUMS line: %r" % line)
        algo, h, p = parts[0].lower(), parts[1].lower(), parts[2]
        if p.startswith("./"):
            p = p[2:]
        if p.startswith(name + "/"):
            p = p[len(name) + 1:]
        exp.setdefault(p, []).append((algo, h))
    return exp


def cmd_run(a):
    t = torrent_info(a.torrent)
    checks = []
    res = {"impl": a.label, "host": a.host, "infohash": t["infohash"], "name": t["name"], "total": t["total"],
           "checks": checks, "ok": False}

    def check(name, ok, detail=""):
        checks.append([name, bool(ok), str(detail)])
        log("%s %s%s" % ("CHECK ok  " if ok else "CHECK FAIL", name, (": " + str(detail)) if detail else ""))
        return ok

    def finish():
        res["ok"] = all(c[1] for c in checks)
        with open(a.out, "w") as f:
            json.dump(res, f, indent=1)
        log("RESULT impl=%s ok=%s" % (a.label, res["ok"]))
        return 0 if res["ok"] else 1

    if a.expect_infohash and not check("infohash", t["infohash"] == a.expect_infohash.lower(),
                                       "%s expected %s" % (t["infohash"], a.expect_infohash.lower())):
        return finish()
    check("torrent", True, "name=%r files=%d total=%d bytes piece=%d tracker=%s web seeds=%d" % (
        t["name"], len(t["files"]), t["total"], t["piece_length"], t["announce"] or "-", len(t["url_list"])))
    expect = load_expect(a.expect_checksums, t["name"])
    algos = {"sha256"} | {al for lst in expect.values() for al, _ in lst}
    for al in algos:
        if al != "crc32" and al not in hashlib.algorithms_available:
            check("checksum-algo", False, "unsupported algorithm %s" % al)
            return finish()
    rpc = Rpc(a.host)
    try:
        res["version"] = rpc.wait_ready()
    except Exception as e:  # noqa: BLE001
        check("rpc-ready", False, e)
        return finish()
    log("daemon %s: %s" % (a.host, res["version"]))
    if a.webstats:
        try:
            http_get(a.webstats + "/_admin/reset")
        except Exception as e:  # noqa: BLE001
            log("webstats reset failed: %s" % e)
    fields = ["status", "percent_done", "left_until_done", "have_valid", "total_size", "size_when_done", "error",
              "error_string", "downloaded_ever", "corrupt_ever", "peers_connected", "peers_sending_to_us",
              "webseeds_sending_to_us", "rate_download", "peers", "is_finished"]
    t0 = time.monotonic()
    add_args = {"metainfo": base64.b64encode(open(a.torrent, "rb").read()).decode(), "paused": False}
    if a.download_dir:   # empty: leave the daemon's own download-dir (P5-U6: exercises an image's defaults)
        add_args["download_dir"] = a.download_dir
    add = rpc.call("torrent_add", add_args)
    added = add.get("torrent_added") or add.get("torrent_duplicate")
    if not check("torrent_add", added and added["hash_string"] == t["infohash"], add):
        return finish()
    tid = t["infohash"]

    def get(fs=fields):
        return rpc.call("torrent_get", {"ids": [tid], "fields": fs, "format": "objects"})["torrents"][0]

    # ---- download
    peers_seen = {}
    last_log = 0.0
    done = None
    max_web = 0
    max_peers = 0
    x = {}
    while True:
        x = get()
        for p in x.get("peers", []):
            peers_seen[p["address"]] = max(peers_seen.get(p["address"], 0), p.get("bytes_to_client", 0))
        max_web = max(max_web, x["webseeds_sending_to_us"])
        max_peers = max(max_peers, x["peers_connected"])
        el = time.monotonic() - t0
        if el - last_log >= a.log_every:
            last_log = el
            log("progress %5.1f%% %-11s t=%6.1fs peers=%d (sending %d) webseeds_sending=%d down=%.0f kB/s have=%d err=%d" % (
                x["percent_done"] * 100, STATUS[x["status"]], el, x["peers_connected"], x["peers_sending_to_us"],
                x["webseeds_sending_to_us"], x["rate_download"] / 1000, x["have_valid"], x["error"]))
        if x["percent_done"] == 1 and x["left_until_done"] == 0:
            done = el
            break
        if x["error"]:
            log("daemon reports error %d: %s" % (x["error"], x["error_string"]))
        if el > a.deadline:
            break
        time.sleep(a.poll)
    res["secs_to_100"] = done
    res["peers_seen_bytes"] = peers_seen
    res["bytes_from_peers_sampled"] = sum(peers_seen.values())
    res["downloaded_ever"] = x.get("downloaded_ever")
    res["max_peers_connected"] = max_peers
    res["max_webseeds_sending"] = max_web
    if not check("reached-100-percent", done is not None, "in %.1fs (deadline %ds)" % (done if done else time.monotonic() - t0, a.deadline)
                 if done is not None else "no: %.1f%% after %ds, status %s, error %s %s" % (
                     x["percent_done"] * 100, a.deadline, STATUS[x["status"]], x["error"], x["error_string"])):
        return finish()
    log("downloaded_ever=%d bytes, bytes_to_client over sampled peers=%d, peers seen=%d, max webseeds sending=%d" % (
        x["downloaded_ever"], res["bytes_from_peers_sampled"], len(peers_seen), max_web))
    if a.webstats:
        try:
            ws = json.loads(http_get(a.webstats + "/_stats"))
            res["webseed_server"] = {"total_bytes": ws["total_bytes"], "clients": ws["clients"], "not_found": ws["misc"]["not_found"]}
            log("web seed server: %d bytes sent to %s" % (ws["total_bytes"], ", ".join(
                "%s=%d" % (k, v["bytes"]) for k, v in ws["clients"].items()) or "nobody"))
        except Exception as e:  # noqa: BLE001
            log("webstats read failed: %s" % e)

    # ---- verify
    # BUG-62: a verify of the selftest payload (31 MB, data in the page cache) takes only ~0.08 s (measured, amd64 image under
    # emulation), shorter than the old 0.1 s poll, and the daemon starts it asynchronously: a poll that preceded the state
    # change and the next one after the end saw nothing and the check failed although verify had run. Poll every 5 ms
    # (RPC round trip ~2 ms) and, when a whole verify went by unseen, call torrent_verify again (up to VERIFY_TRIES calls);
    # the check still demands that the status was seen passing through checking after one of the calls.
    r0 = time.monotonic()
    seen_checking = False
    tries = 0
    while tries < VERIFY_TRIES and not seen_checking and time.monotonic() - r0 <= a.deadline:
        tries += 1
        rpc.call("torrent_verify", {"ids": [tid]})
        t1 = time.monotonic()
        while True:
            s = get(["status", "recheck_progress"])
            if s["status"] in (CHECK_WAIT, CHECK):
                seen_checking = True
            elif seen_checking or time.monotonic() - t1 > VERIFY_WAIT:
                break
            if time.monotonic() - r0 > a.deadline:
                break
            time.sleep(0.005)
    res["verify_secs"] = round(time.monotonic() - r0, 2)
    res["verify_calls"] = tries
    check("verify-ran", seen_checking, "status passed through checking (verify call %d of at most %d)" % (tries, VERIFY_TRIES) if seen_checking else
          "status never passed through checking in %d verify calls (status polled every 5 ms, %.0f s after each call)" % (tries, VERIFY_WAIT))
    x = get(fields + ["files", "file_count"])
    check("verify-finished", x["status"] not in (CHECK_WAIT, CHECK), STATUS[x["status"]])
    check("percentDone=1", x["percent_done"] == 1, x["percent_done"])
    check("haveValid=total", x["have_valid"] == t["total"], "%d of %d" % (x["have_valid"], t["total"]))
    check("error=0", x["error"] == 0, "%d %s" % (x["error"], x["error_string"]))
    check("corruptEver=0", x["corrupt_ever"] == 0, x["corrupt_ever"])
    check("rpc-file-count", x["file_count"] == len(t["files"]), "%d vs %d" % (x["file_count"], len(t["files"])))
    bad = [f["name"] for f in x["files"] if f["bytes_completed"] != f["length"]]
    check("rpc-files-complete", not bad, bad[:5])

    # ---- files on disk
    base = a.check_dir
    files = {}
    missing, wrongsize = [], []
    for rel, size in t["files"]:
        p = os.path.join(base, t["name"], rel) if not t["single"] else os.path.join(base, rel)
        if not os.path.isfile(p):
            missing.append(rel)
            continue
        n, hs = hash_file(p, algos)
        if n != size:
            wrongsize.append("%s: %d != %d" % (rel, n, size))
        files[rel] = {"size": n, "sha256": hs["sha256"], "hashes": hs}
    check("files-present", not missing, "%d of %d%s" % (len(t["files"]) - len(missing), len(t["files"]),
                                                       (" missing " + repr(missing[:5])) if missing else ""))
    check("file-sizes", not wrongsize, wrongsize[:5] or "all %d match" % len(t["files"]))
    extra = []
    root = os.path.join(base, t["name"]) if not t["single"] else base
    known = {r for r, _ in t["files"]}
    for dp, _, fns in os.walk(root):
        for fn in fns:
            rel = os.path.relpath(os.path.join(dp, fn), root) if not t["single"] else fn
            if rel not in known:
                extra.append(rel)
    check("no-leftover-files", not [e for e in extra if e.endswith(".part")], "extra files: %s" % (extra[:8] or "none"))
    res["files"] = files
    for rel, f in sorted(files.items()):
        log("SHA256 %s %s (%d bytes)" % (f["sha256"], rel, f["size"]))
    # ---- expected checksums
    if expect:
        matched, mism = 0, []
        for rel, lst in expect.items():
            if rel not in files:
                log("note: EXPECT_CHECKSUMS lists %r which is not in the torrent" % rel)
                continue
            for al, h in lst:
                if files[rel]["hashes"].get(al) == h:
                    matched += 1
                else:
                    mism.append("%s %s: %s != %s" % (al, rel, files[rel]["hashes"].get(al), h))
        unlisted = [r for r in files if r not in expect]
        check("expected-checksums", matched > 0 and not mism, "%d matched, %d mismatched%s; %d torrent files not in the list" % (
            matched, len(mism), (": " + "; ".join(mism[:3])) if mism else "", len(unlisted)))
    # ---- stop
    rpc.call("torrent_stop", {"ids": [tid]})
    end = time.monotonic() + 10
    x = get(["status"])
    while x["status"] != STOPPED and time.monotonic() < end:   # the pause is applied on the session thread a moment later
        time.sleep(0.2)
        x = get(["status"])
    check("torrent_stop", x["status"] == STOPPED, STATUS[x["status"]])
    return finish()


# ------------------------------------------------------------------------------------------------ compare
def cmd_compare(a):
    rs = [json.load(open(p)) for p in a.results]
    bad = []
    if len(rs) < 2:
        print("single implementation: nothing to compare (checksums were checked against the torrent and EXPECT_CHECKSUMS)")
        return 0
    x, y = rs[0], rs[1]
    if sorted(x.get("files", {})) != sorted(y.get("files", {})):
        bad.append("file lists differ between %s and %s" % (x["impl"], y["impl"]))
    for rel in sorted(set(x.get("files", {})) & set(y.get("files", {}))):
        if x["files"][rel]["sha256"] != y["files"][rel]["sha256"]:
            bad.append("sha256 differs for %s" % rel)
    n = len(set(x.get("files", {})) & set(y.get("files", {})))
    print("compared %d files: %s" % (n, "; ".join(bad) if bad else "SHA-256 identical between %s and %s" % (x["impl"], y["impl"])))
    return 1 if bad or n == 0 else 0


def main():
    ap = argparse.ArgumentParser()
    sp = ap.add_subparsers(dest="cmd", required=True)
    p = sp.add_parser("info"); p.add_argument("torrent"); p.set_defaults(fn=cmd_info)
    p = sp.add_parser("wait"); p.add_argument("urls", nargs="+"); p.add_argument("--deadline", type=int, default=60); p.set_defaults(fn=cmd_wait)
    p = sp.add_parser("settings"); p.add_argument("--base", required=True); p.add_argument("--out", required=True)
    p.add_argument("--dht", default="0"); p.add_argument("--pex", default="0"); p.add_argument("--lpd", default="0")
    p.add_argument("--utp", default="0"); p.add_argument("--peer-limit", type=int, default=50); p.set_defaults(fn=cmd_settings)
    p = sp.add_parser("gen"); p.add_argument("--payload", required=True); p.add_argument("--out", required=True)
    p.add_argument("--tracker", required=True); p.add_argument("--webseed", required=True); p.add_argument("--seed", type=int, default=20261115)
    p.set_defaults(fn=cmd_gen)
    p = sp.add_parser("seed"); p.add_argument("--host", required=True); p.add_argument("--torrent", required=True)
    p.add_argument("--tracker", required=True); p.add_argument("--download-dir", default="/dl"); p.set_defaults(fn=cmd_seed)
    p = sp.add_parser("run"); p.add_argument("--host", required=True); p.add_argument("--torrent", required=True)
    p.add_argument("--label", required=True); p.add_argument("--out", required=True)
    p.add_argument("--expect-infohash", default=""); p.add_argument("--expect-checksums", default="")
    p.add_argument("--deadline", type=int, default=1800); p.add_argument("--poll", type=float, default=0.5)
    p.add_argument("--log-every", type=float, default=5.0); p.add_argument("--webstats", default="")
    p.add_argument("--download-dir", default="/dl", help="download_dir passed to the daemon ('' = the daemon's own default)")
    p.add_argument("--check-dir", default="/dl", help="where this process finds the downloaded files")
    p.set_defaults(fn=cmd_run)
    p = sp.add_parser("compare"); p.add_argument("results", nargs="+"); p.set_defaults(fn=cmd_compare)
    a = ap.parse_args()
    sys.exit(a.fn(a) or 0)


if __name__ == "__main__":
    main()
