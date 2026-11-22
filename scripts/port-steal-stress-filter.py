#!/usr/bin/env python3
"""B103 T1 variant of port-steal-stress.py: FILTER (prefix, no --exact) instead of one exact test.
B103 (H1): run one libtransmission ASan test N times; optionally while many 127.0.0.1:0 listeners come and go.

The listeners accept and close at once, so a port that free_port() (rw31d_common.rs) released can be re-bound by a
foreign listener that closes without a reply. Run INSIDE the dev container after `scripts/asan.sh build`.
Usage: python3 scripts/port-steal-stress.py N OUTDIR LABEL stress|control EXACT_TEST_NAME
Results: OUTDIR/LABEL/summary.txt, fail-NNN.txt (full output of each failing run), first-run.txt.
"""
import os, selectors, socket, subprocess, sys, threading, time

n, outdir, label, mode, test = int(sys.argv[1]), sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]
d = os.path.join(outdir, label)
os.makedirs(d, exist_ok=True)
T = "/w/target/linux-asan"
env = dict(os.environ)
env.update(ASAN_SYMBOLIZER_PATH="/usr/local/bin/llvm-symbolizer", TR_TEST_DEADLINE_SCALE="5",
           ASAN_OPTIONS="detect_leaks=1:detect_stack_use_after_return=1:strict_string_checks=1:symbolize=1",
           LSAN_OPTIONS="report_objects=1:max_leaks=50")
cdir = "/w/crates/libtransmission"
exe = None
for line in open(os.path.join(T, "asan-out/test-bins.tsv")):
    f = line.rstrip("\n").split("\t")
    if len(f) >= 2 and f[0] == "libtransmission":
        env["CARGO_MANIFEST_DIR"] = cdir
        r = subprocess.run([f[1], "--list"], cwd=cdir, env=env, capture_output=True, text=True)
        if any(l.startswith(test) for l in r.stdout.split("\n")):
            exe = f[1]
            break
if not exe:
    sys.exit("no test executable lists " + test)

stop = threading.Event()
stats = {"opened": 0, "accepted": 0}

def stress_worker():
    sel = selectors.DefaultSelector()
    live = []
    while not stop.is_set():
        for _ in range(20):
            try:
                s = socket.socket()
                s.bind(("127.0.0.1", 0))
                s.listen(8)
                s.setblocking(False)
                sel.register(s, selectors.EVENT_READ)
                live.append(s)
                stats["opened"] += 1
            except OSError:
                break
        while len(live) > 100:
            o = live.pop(0)
            sel.unregister(o)
            o.close()
        for key, _ in sel.select(timeout=0.01):
            try:
                c, _a = key.fileobj.accept()
                c.close()
                stats["accepted"] += 1
            except OSError:
                pass
    for s in live:
        s.close()

threads = []
if mode == "stress":
    for _ in range(4):
        t = threading.Thread(target=stress_worker, daemon=True)
        t.start()
        threads.append(t)
fails = 0
t0 = time.time()
for i in range(1, n + 1):
    p = subprocess.run([exe, test], cwd=cdir, env=env, capture_output=True, text=True, timeout=1500)
    out = p.stdout + p.stderr
    res = [l for l in out.split("\n") if l.startswith("test result:")]
    open(os.path.join(d, "run-%03d.txt" % i), "w").write("rc=%s\n%s\n" % (p.returncode, "\n".join(res)))
    if p.returncode != 0 or not res or " 0 failed" not in res[-1]:
        fails += 1
        open(os.path.join(d, "fail-%03d.txt" % i), "w").write("rc=%s\n%s" % (p.returncode, out))
stop.set()
line = "%s label=%s mode=%s filter=%s runs=%d failures=%d listeners_opened=%d total_s=%.0f" % (
    time.strftime("%FT%TZ", time.gmtime()), label, mode, test, n, fails, stats["opened"], time.time() - t0)
open(os.path.join(d, "summary.txt"), "a").write(line + "\n")
print(line)
