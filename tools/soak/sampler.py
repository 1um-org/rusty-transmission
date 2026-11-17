#!/usr/bin/env python3
"""Phase 4 U6 soak sampler (python3 stdlib). One sidecar per daemon, sharing the daemon container's pid namespace
(`pid: service:<daemon>`), so the daemon's /proc/<pid> is readable. Every 60 s appends one line to /soak/samples.csv:
RSS, peak RSS, open fds, threads, cpu seconds (utime+stime) from /proc, and from the RPC (session_stats, torrent_get):
latency, torrent counts, peers, speeds, uploaded/downloaded totals. A daemon that is gone gives a row with pid 0 / rpc_ok 0.
Usage: sampler.py NAME KIND     (KIND ref|rs). Ends when /soak/DONE exists (after one last sample) or at the timeout.
"""
import fcntl
import os
import sys
import time

sys.path.insert(0, "/soak-bin/lib")
import swarm  # noqa: E402  (frozen copy of tools/swarm/swarm.py: Rpc)

NAME, KIND = sys.argv[1], sys.argv[2]
OUT = "/soak/samples.csv"
PERIOD = int(os.environ.get("SOAK_SAMPLE_PERIOD", "60"))
HEADER = "utc,epoch,daemon,kind,pid,rss_kb,hwm_kb,fds,threads,cpu_s,rpc_ok,rpc_ms,torrents,active,peers,dl_bps,ul_bps,up_bytes,down_bytes"
TICKS = os.sysconf("SC_CLK_TCK")


def find_pid():
    for p in os.listdir("/proc"):
        if p.isdigit():
            try:
                with open("/proc/%s/comm" % p) as f:
                    if f.read().strip().startswith("transmission-da"):
                        return int(p)
            except OSError:
                pass
    return 0


def proc_stats(pid):
    rss = hwm = thr = fds = -1
    cpu = -1.0
    try:
        with open("/proc/%d/status" % pid) as f:
            for line in f:
                if line.startswith("VmRSS:"):
                    rss = int(line.split()[1])
                elif line.startswith("VmHWM:"):
                    hwm = int(line.split()[1])
                elif line.startswith("Threads:"):
                    thr = int(line.split()[1])
        with open("/proc/%d/stat" % pid) as f:
            rest = f.read().rsplit(")", 1)[1].split()
        cpu = (int(rest[11]) + int(rest[12])) / TICKS          # utime, stime are fields 14, 15 (rest[0] is field 3)
    except (OSError, ValueError, IndexError):
        pass
    try:
        fds = len(os.listdir("/proc/%d/fd" % pid))
    except OSError:
        pass
    return rss, hwm, fds, thr, cpu


def rpc_stats(rpc):
    t0 = time.monotonic()
    try:
        st = rpc.call("session_stats", timeout=20)
        tg = rpc.call("torrent_get", {"fields": ["id", "peers_connected"]}, timeout=20)
    except Exception:  # noqa: BLE001
        return [0, "", "", "", "", "", "", "", ""]
    ms = int((time.monotonic() - t0) * 1000)
    cum = st.get("cumulative_stats") or st.get("cumulativeStats") or {}
    cur = st.get("current_stats") or st.get("currentStats") or {}
    peers = sum(t.get("peers_connected", 0) for t in tg.get("torrents", []))
    g = lambda d, *keys: next((d[k] for k in keys if k in d), "")  # noqa: E731
    return [1, ms, g(st, "torrent_count", "torrentCount"), g(st, "active_torrent_count", "activeTorrentCount"), peers,
            g(st, "download_speed", "downloadSpeed"), g(st, "upload_speed", "uploadSpeed"),
            g(cur, "uploaded_bytes", "uploadedBytes") if cur else g(cum, "uploaded_bytes", "uploadedBytes"),
            g(cur, "downloaded_bytes", "downloadedBytes") if cur else g(cum, "downloaded_bytes", "downloadedBytes")]


def append(line):
    fd = os.open(OUT, os.O_WRONLY | os.O_APPEND | os.O_CREAT, 0o644)
    try:
        try:
            fcntl.flock(fd, fcntl.LOCK_EX)
        except OSError:
            pass
        if os.fstat(fd).st_size == 0:
            os.write(fd, (HEADER + "\n").encode())
        os.write(fd, (line + "\n").encode())
    finally:
        os.close(fd)


def sample(rpc):
    pid = find_pid()
    rss, hwm, fds, thr, cpu = proc_stats(pid) if pid else (-1, -1, -1, -1, -1.0)
    r = rpc_stats(rpc)
    now = time.time()
    row = [time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime(now)), "%.0f" % now, NAME, KIND, pid, rss, hwm, fds, thr,
           "%.2f" % cpu] + r
    append(",".join(str(x) for x in row))


def main():
    rpc = swarm.Rpc(NAME)
    for _ in range(90):                      # wait for the daemon's RPC before the first sample
        try:
            rpc.call("session_get", {"fields": ["version"]}, timeout=5)
            break
        except Exception:  # noqa: BLE001
            time.sleep(1)
    t0 = time.time()
    n = 0
    while True:
        done = os.path.exists("/soak/DONE")
        seen = os.path.getmtime("/soak/SAMPLE-NOW") if os.path.exists("/soak/SAMPLE-NOW") else 0   # BUG-57 B12: before sampling
        sample(rpc)
        if done:
            return
        n += 1
        until = t0 + n * PERIOD
        while time.time() < until:                # slices, so that /soak/SAMPLE-NOW (written by the driver) gives an extra sample
            time.sleep(min(2.0, max(0.1, until - time.time())))
            if os.path.exists("/soak/DONE") or (os.path.exists("/soak/SAMPLE-NOW") and os.path.getmtime("/soak/SAMPLE-NOW") != seen):
                break


if __name__ == "__main__":
    main()
