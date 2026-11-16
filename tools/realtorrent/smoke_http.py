#!/usr/bin/env python3
"""HTTP/RPC probes for scripts/docker-smoke.sh (Phase 5). Python 3 standard library only; runs in a container on the
test network (the daemon image has no curl/python).

  webui BASE [--ui DIR]          GET BASE/transmission/web/ -> 200 and Transmission's index.html; one JS asset -> 200
                                 (bytes compared with DIR/<file> when DIR is given)
  rpc BASE METHOD [--args JSON] [--user U --pw P] [--expect-status N] [--key K]
                                 legacy JSON RPC call with the X-Transmission-Session-Id handshake and optional Basic
                                 auth; exit 0 when the final HTTP status is N (default 200). Prints `HTTP <code>` and,
                                 for 200, the arguments as JSON (or only the value of --key).
"""
import argparse
import base64
import json
import re
import sys
import urllib.error
import urllib.request


def get(url, timeout=15):
    try:
        with urllib.request.urlopen(url, timeout=timeout) as r:
            return r.status, r.headers.get("Content-Type", ""), r.read()
    except urllib.error.HTTPError as e:
        return e.code, e.headers.get("Content-Type", ""), e.read()


def cmd_webui(a):
    base = a.base.rstrip("/") + "/transmission/web/"
    bad = 0

    def ok(cond, msg):
        nonlocal bad
        print("%s %s" % ("OK  " if cond else "FAIL", msg))
        bad += 0 if cond else 1

    code, ct, body = get(base)
    ok(code == 200, "GET %s -> %d %s (%d bytes)" % (base, code, ct, len(body)))
    ok(b"<title>Transmission Web Interface</title>" in body, "index.html is Transmission's web interface")
    if a.ui:
        try:
            ok(body == open(a.ui + "/index.html", "rb").read(), "index.html equals upstream/web/public_html/index.html")
        except OSError as e:
            ok(False, "cannot read reference index.html: %s" % e)
    m = re.search(rb'src="(\./)?([^"?#:]+\.js)"', body)
    ok(m is not None, "index.html references a JS asset")
    if m:
        name = m.group(2).decode()
        code, ct, js = get(base + name)
        ok(code == 200 and len(js) > 1000, "GET %s%s -> %d %s (%d bytes)" % (base, name, code, ct, len(js)))
        ok("javascript" in ct, "JS content-type is %r" % ct)
        if a.ui:
            try:
                ok(js == open(a.ui + "/" + name, "rb").read(), "%s equals upstream" % name)
            except OSError as e:
                ok(False, "cannot read reference %s: %s" % (name, e))
    return 1 if bad else 0


def cmd_rpc(a):
    url = a.base.rstrip("/") + "/transmission/rpc"
    body = json.dumps({"method": a.method, "arguments": json.loads(a.args)}).encode()
    sid = ""
    for _ in range(3):
        h = {"Content-Type": "application/json", "X-Transmission-Session-Id": sid}
        if a.user is not None:
            h["Authorization"] = "Basic " + base64.b64encode(("%s:%s" % (a.user, a.pw or "")).encode()).decode()
        try:
            with urllib.request.urlopen(urllib.request.Request(url, data=body, headers=h), timeout=30) as r:
                code, data = r.status, r.read()
        except urllib.error.HTTPError as e:
            code, data = e.code, e.read()
            if code == 409:
                sid = e.headers.get("X-Transmission-Session-Id", "")
                continue
        break
    print("HTTP %d" % code)
    if code == 200:
        resp = json.loads(data)
        if resp.get("result") != "success":
            print("result: %s" % resp.get("result"))
            return 1
        args = resp.get("arguments", {})
        print(json.dumps(args.get(a.key) if a.key else args))
    return 0 if code == a.expect_status else 1


def main():
    ap = argparse.ArgumentParser()
    sp = ap.add_subparsers(dest="cmd", required=True)
    p = sp.add_parser("webui"); p.add_argument("base"); p.add_argument("--ui", default=""); p.set_defaults(fn=cmd_webui)
    p = sp.add_parser("rpc"); p.add_argument("base"); p.add_argument("method"); p.add_argument("--args", default="{}")
    p.add_argument("--user"); p.add_argument("--pw"); p.add_argument("--expect-status", type=int, default=200)
    p.add_argument("--key"); p.set_defaults(fn=cmd_rpc)
    a = ap.parse_args()
    sys.exit(a.fn(a))


if __name__ == "__main__":
    main()
