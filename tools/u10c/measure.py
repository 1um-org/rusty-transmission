#!/usr/bin/env python3
"""U10c host-side CPU meter. Reads /proc/1 (the daemon is pid 1 of its container) of the four u10c daemons with `docker exec`
every INTERVAL seconds, for SECS seconds (or until the optional workload command ends), and prints CPU seconds
(utime+stime, 100 Hz ticks) per daemon and per thread name over the window, plus CPU per minute.
Usage: measure.py LABEL SECS [--cmd 'docker exec ... python3 /u10c/u10c.py poll 120 2'] [--interval 5]
Output: a table on stdout, JSON lines appended to target/u10c/data/LABEL.json
"""
import json
import os
import signal
import subprocess
import sys
import time

PROJ = "u10c"
D = ["ref1", "ref2", "rs1", "rs2"]
HZ = 100


def read(d):
    out = subprocess.run(["docker", "exec", "%s-%s-1" % (PROJ, d), "sh", "-c",
                          "cat /proc/1/stat; echo @@; for t in /proc/1/task/*; do cat $t/stat; done; echo @@; grep -E 'VmRSS|Threads' /proc/1/status; echo @@; ls /proc/1/fd | wc -l"],
                         capture_output=True, text=True).stdout
    main, tasks, status, fds = out.split("@@\n")[:4]

    def fields(line):
        # comm may contain spaces: split after the last ')'
        pre, post = line.rsplit(")", 1)
        comm = pre.split("(", 1)[1]
        f = post.split()
        return comm, int(f[11]), int(f[12])   # comm, utime, stime
    comm, ut, st = fields(main.strip())
    th = {}
    for ln in tasks.strip().splitlines():
        c, u, s = fields(ln)
        th[c] = th.get(c, 0) + u + s
    rss = [int(x.split()[1]) for x in status.splitlines() if x.startswith("VmRSS")][0]
    thr = [int(x.split()[1]) for x in status.splitlines() if x.startswith("Threads")][0]
    return dict(t=time.time(), ut=ut, st=st, th=th, rss=rss, nthreads=thr, fds=int(fds.strip()))


def main():
    label, secs = sys.argv[1], float(sys.argv[2])
    cmd = None
    interval = 5.0
    a = sys.argv[3:]
    while a:
        if a[0] == "--cmd":
            cmd = a[1]
            a = a[2:]
        elif a[0] == "--interval":
            interval = float(a[1])
            a = a[2:]
        else:
            raise SystemExit("bad arg " + a[0])
    first = {d: read(d) for d in D}
    proc = subprocess.Popen(cmd, shell=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                            start_new_session=True) if cmd else None   # own process group: the workload is killed as a whole
    t0 = time.time()
    last = first
    while True:
        time.sleep(interval)
        last = {d: read(d) for d in D}
        if proc is not None and secs == 0 and proc.poll() is not None:
            break
        if secs and time.time() - t0 >= secs:
            break
    wall = last["ref1"]["t"] - first["ref1"]["t"]
    wout = ""
    if proc is not None:
        if proc.poll() is None:                   # window ended with the workload still running: cut it (BUG-57 B28)
            os.killpg(proc.pid, signal.SIGTERM)
            try:
                wout = proc.communicate(timeout=10)[0].strip()
            except subprocess.TimeoutExpired:
                os.killpg(proc.pid, signal.SIGKILL)
                wout = proc.communicate()[0].strip()
            wout += " [workload cut]"
        else:
            wout = proc.communicate()[0].strip()
    res = {"label": label, "wall_s": wall, "daemons": {}}
    print("== %s: window %.1f s%s" % (label, wall, ("; workload: " + wout.replace("\n", " | ")) if wout else ""))
    print("%-5s %8s %8s %8s %9s %6s %5s %5s" % ("d", "user_s", "sys_s", "cpu_s", "cpu_s/min", "rssMiB", "thr", "fds"))
    for d in D:
        f, l = first[d], last[d]
        u, s = (l["ut"] - f["ut"]) / HZ, (l["st"] - f["st"]) / HZ
        th = {k: (l["th"].get(k, 0) - f["th"].get(k, 0)) / HZ for k in l["th"]}
        res["daemons"][d] = dict(user=u, sys=s, cpu=u + s, per_min=(u + s) * 60 / wall, rss_mib=l["rss"] / 1024, threads=l["nthreads"],
                                 fds=l["fds"], by_thread={k: v for k, v in th.items() if v > 0})
        print("%-5s %8.2f %8.2f %8.2f %9.3f %6.1f %5d %5d   threads: %s" % (
            d, u, s, u + s, (u + s) * 60 / wall, l["rss"] / 1024, l["nthreads"], l["fds"],
            " ".join("%s=%.2f" % (k, v) for k, v in sorted(th.items(), key=lambda kv: -kv[1]) if v > 0)))
    open("target/u10c/data/%s.json" % label, "w").write(json.dumps(res, indent=1))


if __name__ == "__main__":
    main()
