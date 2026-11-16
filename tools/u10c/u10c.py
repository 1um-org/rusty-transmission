#!/usr/bin/env python3
"""U10c CPU investigation: driver-side helper (runs in the swarm `driver` container, python3 stdlib + tools/swarm/swarm.py).
Sub-commands (all talk to the four daemons ref1 ref2 rs1 rs2 of the u10c compose project):
  baseline [--pex 0|1]                 settings on every daemon (uTP+TCP, PEX as given, DHT/LPD off, no speed limits)
  clear                                remove all torrents and data on all daemons
  seed N SEEDERS                       N small payloads (2 MiB, 8 pieces), copied into the seeders' /dl, added, wait until seeding
  leech N LEECHERS DOWN_KBPS           add the same N torrents to the leechers with a global download limit (near idle connections)
  big MIB SEEDERS LEECHERS [UP_KBPS [nowait]]   one MIB-sized single-file torrent: seed it, add to leechers, wait for completion, print secs
  poll SECS INTERVAL [full]            RPC polling of all four daemons (session_get/session_stats/torrent_get all)
  enc MODE                             encryption mode on all daemons (tolerated|preferred|required)
  stats                                one line per daemon: torrents, peers, rates
"""
import os
import sys
import time

sys.path.insert(0, "/swarm")
import swarm as S  # noqa: E402

sw = S.Swarm()
D = ["ref1", "ref2", "rs1", "rs2"]
GET_FIELDS = ["id", "name", "status", "percent_done", "rate_download", "rate_upload", "peers_connected", "peers_sending_to_us",
              "peers_getting_from_us", "total_size", "uploaded_ever", "downloaded_ever", "eta", "error", "added_date",
              "left_until_done", "recheck_progress", "seeders", "leechers"]


def names(s):
    return [x for x in s.split(",") if x]


def payload(i, mib=2, piece_kib=256):
    n = "u10c-%02d" % i
    return S.Payload(n, [(n + ".bin", mib * S.MIB)], piece_kib=piece_kib)


def wait_all():
    sw.wait_ready()


def cmd_baseline(a):
    wait_all()
    pex = a[0] == "1" if a else True
    sw.baseline(utp=True, pex_enabled=pex, queue_stalled_enabled=False, download_queue_enabled=False,
                seed_queue_enabled=False, speed_limit_down_enabled=False, speed_limit_up_enabled=False)
    print("baseline ok pex=%s" % pex)


def cmd_clear(a):
    wait_all()
    sw.clear()
    print("cleared")


def cmd_seed(a):
    n, seeders = int(a[0]), names(a[1])
    wait_all()
    for i in range(n):
        p = payload(i).build()
        for d in seeders:
            p.install(sw[d])
            sw[d].add(metainfo=p.metainfo)
    for d in seeders:
        sw[d].wait_until(lambda d=d: all(t["status"] == S.SEED and t["percent_done"] == 1 for t in sw[d].get_all(["status", "percent_done"])),
                         300, "seeding")
    print("seeded %d torrents on %s" % (n, seeders))


def cmd_leech(a):
    n, leechers, kbps = int(a[0]), names(a[1]), int(a[2])
    wait_all()
    for d in leechers:
        sw[d].session_set(speed_limit_down=kbps, speed_limit_down_enabled=True)
    for i in range(n):
        p = payload(i).build()
        for d in leechers:
            sw[d].add(metainfo=p.metainfo)
    print("leeching %d torrents on %s at %d kB/s" % (n, leechers, kbps))


def cmd_big(a):
    mib, seeders, leechers = int(a[0]), names(a[1]), names(a[2])
    up = int(a[3]) if len(a) > 3 else 0
    wait_all()
    spec = S.Payload("u10c-big", [("u10c-big.bin", mib * S.MIB)])
    p = sw.payload(spec)
    for d in seeders:
        sw[d].session_set(speed_limit_up=up or 100, speed_limit_up_enabled=bool(up))
        for e in os.listdir(sw[d].dl):
            if e == "u10c-big.bin":
                os.remove(os.path.join(sw[d].dl, e))
        p.install(sw[d])
        ih = sw[d].add(metainfo=p.metainfo)
        sw[d].wait_until(lambda d=d: sw[d].get(ih)["status"] == S.SEED, 300, "seed")
    time.sleep(2)
    t0 = time.monotonic()
    ihs = {}
    for d in leechers:
        sw[d].session_set(speed_limit_down_enabled=False)
        ihs[d] = sw[d].add(metainfo=p.metainfo)
    print("START", time.time(), flush=True)
    if len(a) > 4 and a[4] == "nowait":
        return
    for d in leechers:
        sw[d].wait_until(lambda d=d: sw[d].get(ihs[d])["percent_done"] == 1, 540, "complete", poll=0.5)
    print("DONE secs=%.1f bytes=%d" % (time.monotonic() - t0, mib * S.MIB), time.time(), flush=True)


def cmd_bigclean(a):
    for d in D:
        for t in sw[d].get_all(["id", "hash_string", "name"]):
            if t["name"] == "u10c-big.bin":
                sw[d].remove(t["hash_string"], True)
    print("big removed")


def cmd_poll(a):
    secs, interval = float(a[0]), float(a[1])
    full = len(a) > 2
    wait_all()
    end = time.monotonic() + secs
    n = 0
    while time.monotonic() < end:
        t0 = time.monotonic()
        for d in D:
            sw[d].stats()
            if full:
                sw[d].get_all(GET_FIELDS)
        n += 1
        time.sleep(max(0, interval - (time.monotonic() - t0)))
    print("polled %d rounds" % n)


def cmd_enc(a):
    """enc MODE: encryption mode (tolerated = plain text preferred, preferred, required) on all daemons"""
    wait_all()
    for d in D:
        sw[d].session_set(encryption=a[0])
    print("encryption", a[0], [sw[d].session_get(["encryption"]).get("encryption") for d in D])


def cmd_stats(a):
    wait_all()
    for d in D:
        s = sw[d].stats()
        ts = sw[d].get_all(["peers_connected", "status"])
        print(d, "torrents", len(ts), "peers", sum(t["peers_connected"] for t in ts), "active", s.get("active_torrent_count"),
              "dl", s.get("download_speed"), "ul", s.get("upload_speed"))


if __name__ == "__main__":
    cmd = sys.argv[1]
    globals()["cmd_" + cmd](sys.argv[2:])
