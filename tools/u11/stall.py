#!/usr/bin/env python3
"""U11a reproducer driver. N Rust leechers each repeatedly download their own torrent (single file, U11_MIB MiB, piece size
U11_PIECE_KIB; L05 of the soak is 96 MiB with 2048 KiB pieces) from two complete seeders (ref1, rs1), remove it with data
and start over. A stall is no progress (downloaded_ever and left_until_done unchanged) for U11_STALL_S seconds while the
torrent is downloading: the state is dumped to /out/<tag>-stall-N.json and the leech log slice saved, then the driver
keeps watching up to 300 s to see whether it recovers. Chaos (U11_CHAOS, comma list): alt (alt-speed toggling on the
leecher, 6000 KiB/s), altfix (alt-speed on from the start, no toggling), ops (verify, stop/start, re-add of the seeded
torrent on a seeder), seedlim (random upload limits on the seeders), flap (a seeder stops and restarts its torrent while the
leecher is >= 50%), noise (small side torrents added and removed on the leecher), tstop (leecher stop/start mid-way).
Other env: U11_UTP=0 (uTP off everywhere), U11_SAMPLE=1 (log progress every 5 s), U11_LEECHERS, U11_MIB, U11_PIECE_KIB,
U11_SECONDS, U11_MAX_RUNS, U11_STALL_S. The leechers may be the C++ reference (LEECH_IMAGE, LEECH_BIN in compose.yml).
"""
import json
import os
import random
import sys
import threading
import time
import traceback

sys.path.insert(0, "/swarm")
import swarm as S  # noqa: E402

MIB = 1024 * 1024
N = int(os.environ.get("U11_LEECHERS", "4"))
SIZE_MIB = int(os.environ.get("U11_MIB", "96"))
PIECE = int(os.environ.get("U11_PIECE_KIB", "2048"))
SECONDS = int(os.environ.get("U11_SECONDS", "3600"))
MAX_RUNS = int(os.environ.get("U11_MAX_RUNS", "1000000"))
CHAOS = set(filter(None, os.environ.get("U11_CHAOS", "alt").split(",")))
STALL_S = float(os.environ.get("U11_STALL_S", "25"))
TAG = os.environ.get("U11_TAG", "u11")
stop = threading.Event()
lock = threading.Lock()
CNT = {"runs": 0, "ok": 0, "stalls": 0, "stall_recovered": 0, "stall_unrecovered": 0, "failed": 0}
SEEDERS = {}
LEECH = {}
PAY = {}
NOISE = []
DEADLINE = time.time() + SECONDS


def log(msg):
    line = "%s %s\n" % (time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), msg)
    with lock:
        sys.stdout.write(line)
        sys.stdout.flush()
        with open("/out/%s-driver.log" % TAG, "a") as f:
            f.write(line)


def counters():
    with lock:
        with open("/out/%s-counters.json" % TAG, "w") as f:
            json.dump(CNT, f)


def undo(what, fn):
    """a chaos op's undo step (BUG-57 B30): a failure is logged as residue, not swallowed"""
    try:
        fn()
    except Exception as e:  # noqa: BLE001
        log("CHAOS-RESIDUE %s: %s" % (what, e))


def logpath(n):
    return "/logs/%s.log" % n


def truncate_log(n):
    try:
        with open(logpath(n), "r+b") as f:
            f.truncate(0)
    except OSError:
        pass


def snapshot(d, ih):
    fields = S.TORRENT_FIELDS + ["peers", "peers_getting_from_us", "peers_sending_to_us", "webseeds_sending_to_us",
                                 "tracker_stats", "piece_count", "piece_size", "activity_date", "added_date",
                                 "have_unchecked", "desired_available", "is_stalled", "eta", "queue_position",
                                 "seed_ratio_mode", "bandwidth_priority", "download_limit", "download_limited",
                                 "honors_session_limits", "pieces"]
    try:
        r = d.call("torrent_get", {"ids": [ih], "fields": fields, "format": "objects"})
        return (r.get("torrents") or [None])[0]
    except Exception as e:  # noqa: BLE001
        return {"snapshot_error": str(e)}


def one_run(name, d, p, rng, run_no):
    t0 = time.monotonic()
    wall0 = time.strftime("%H:%M:%S")
    truncate_log(name)
    SAMPLES[name] = []
    ih = d.add(metainfo=p.metainfo)
    last_prog = (None, None)
    last_change = time.monotonic()
    maxgap = 0.0
    stalled = False
    stall_info = None
    tstop_done = False
    run_log_off = 0
    while not stop.is_set():
        t = d.get(ih, S.LIGHT_FIELDS + ["rate_download", "status"])
        if t is None:
            raise S.SwarmError("torrent vanished")
        if t["error"]:
            raise S.SwarmError("torrent error %s: %s" % (t["error"], t["error_string"]))
        if t["left_until_done"] == 0 and t["percent_done"] >= 1.0:
            maxgap = max(maxgap, time.monotonic() - last_change)   # BUG-57 B29: the last no-progress gap counts
            break
        SAMPLES.setdefault(name, []).append((time.time(), t["downloaded_ever"], t["left_until_done"], t["rate_download"]))
        if os.environ.get("U11_SAMPLE") == "1" and len(SAMPLES[name]) % 10 == 1:
            log("SAMPLE %s t=%.0f downloaded=%d left=%d rate=%d" % (name, time.monotonic() - t0, t["downloaded_ever"], t["left_until_done"], t["rate_download"]))
        pr = (t["downloaded_ever"], t["left_until_done"])
        if pr != last_prog:
            maxgap = max(maxgap, time.monotonic() - last_change)
            last_prog = pr
            last_change = time.monotonic()
            if stalled:
                dur = time.monotonic() - stall_info["t_start"]
                log("STALL-RECOVERED %s run %d after %.0fs (left %d)" % (name, run_no, dur, t["left_until_done"]))
                stall_info["recovered_after_s"] = dur
                with lock:
                    CNT["stall_recovered"] += 1
                stalled = False
                json.dump(stall_info, open("/out/%s-stall-%s-%d.json" % (TAG, name, stall_info["n"]), "w"), indent=1)
        if "tstop" in CHAOS and not tstop_done and t["percent_done"] > 0.3 and rng.random() < 0.05:
            tstop_done = True
            d.action("torrent_stop", ih)
            time.sleep(rng.uniform(0.5, 2))
            d.action("torrent_start", ih)
            last_change = time.monotonic()
        if not stalled and t["status"] == S.DOWNLOAD and time.monotonic() - last_change >= STALL_S:
            stalled = True
            with lock:
                CNT["stalls"] += 1
                n = CNT["stalls"]
            snap = snapshot(d, ih)
            if snap and "pieces" in snap:
                snap["pieces_len"] = len(snap["pieces"])
            seeds = {sn: snapshot(sd, PAY_IH[(sn, p.name)]) for sn, sd in SEEDERS.items() if (sn, p.name) in PAY_IH}
            stall_info = {"n": n, "daemon": name, "run": run_no, "wall": time.strftime("%FT%TZ", time.gmtime()),
                          "t_start": time.monotonic(), "stall_s": STALL_S, "elapsed_s": time.monotonic() - t0, "snapshot": snap,
                          "seeders": {k: {kk: v.get(kk) for kk in ("status", "peers_connected", "rate_upload", "uploaded_ever",
                                                                    "peers", "error_string")} for k, v in seeds.items() if v},
                          "chaos": sorted(CHAOS),
                          "samples_t_rel_s_downloaded_left_rate": [(round(a - time.time(), 1), b, c, r) for a, b, c, r in SAMPLES[name][-400:]]}
            log("STALL %s run %d left=%s downloaded=%s peers=%s rate=%s (n=%d)" %
                (name, run_no, t["left_until_done"], t["downloaded_ever"], t["peers_connected"], t["rate_download"], n))
            try:
                import shutil
                shutil.copy(logpath(name), "/out/%s-stall-%s-%d.leech.log" % (TAG, name, n))
                for sn in SEEDERS:
                    shutil.copy(logpath(sn), "/out/%s-stall-%s-%d.%s.log" % (TAG, name, n, sn))
            except OSError as e:
                log("log copy failed: %s" % e)
            json.dump(stall_info, open("/out/%s-stall-%s-%d.json" % (TAG, name, n), "w"), indent=1)
        if stalled and time.monotonic() - stall_info["t_start"] > 300:
            log("STALL-UNRECOVERED %s run %d (300 s after detection)" % (name, run_no))
            with lock:
                CNT["stall_unrecovered"] += 1
            stall_info["recovered_after_s"] = None
            json.dump(stall_info, open("/out/%s-stall-%s-%d.json" % (TAG, name, stall_info["n"]), "w"), indent=1)
            # take a second snapshot, then give up on this run
            stall_info["snapshot_300s"] = snapshot(d, ih)
            json.dump(stall_info, open("/out/%s-stall-%s-%d.json" % (TAG, name, stall_info["n"]), "w"), indent=1)
            d.remove(ih, True)
            return False
        time.sleep(0.5)
    secs = time.monotonic() - t0
    t = d.get(ih)
    prob = []
    if t["corrupt_ever"]:
        prob.append("corrupt_ever=%d" % t["corrupt_ever"])
    path = os.path.join(d.dl, p.top)
    if not os.path.isfile(path) or os.path.getsize(path) != p.total:
        prob.append("file size/missing")
    d.remove(ih, True)
    if prob:
        raise S.SwarmError("file check: %s" % prob)
    log("RUN-OK %s run %d %.1fs maxgap=%.1fs%s" % (name, run_no, secs, maxgap, " (stalled, recovered)" if stall_info else ""))
    return True


PAY_IH = {}
SAMPLES = {}


def leech_worker(i):
    name = "rsl%d" % i
    d = LEECH[name]
    p = PAY[i]
    rng = random.Random(1000 + i + int(time.time()))
    run_no = 0
    while not stop.is_set() and time.time() < DEADLINE and run_no < MAX_RUNS:
        run_no += 1
        with lock:
            CNT["runs"] += 1
        try:
            ok = one_run(name, d, p, rng, run_no)
            if ok:
                with lock:
                    CNT["ok"] += 1
        except Exception as e:  # noqa: BLE001
            with lock:
                CNT["failed"] += 1
            log("RUN-FAILED %s run %d: %s\n%s" % (name, run_no, e, traceback.format_exc()))
            try:
                d.remove(PAY_IH[("ref1", p.name)], True)
            except Exception:  # noqa: BLE001
                pass
        counters()
        stop.wait(rng.uniform(0, 1.5))


def chaos_alt():
    rng = random.Random(7)
    on = {n: False for n in LEECH}
    while not stop.wait(rng.uniform(4, 20)):
        n = rng.choice(list(LEECH))
        on[n] = not on[n]
        try:
            LEECH[n].session_set(alt_speed_down=6000, alt_speed_up=4000, alt_speed_enabled=on[n])
            log("ALT %s %s" % (n, "on" if on[n] else "off"))
        except Exception as e:  # noqa: BLE001
            log("alt toggle failed %s: %s" % (n, e))


def chaos_seedlim():
    rng = random.Random(8)
    while not stop.wait(rng.uniform(3, 12)):
        sn = rng.choice(list(SEEDERS))
        try:
            if rng.random() < 0.3:
                SEEDERS[sn].session_set(speed_limit_up_enabled=False)
            else:
                SEEDERS[sn].session_set(speed_limit_up=rng.choice([300, 800, 1500, 3000, 6000]), speed_limit_up_enabled=True)
        except Exception as e:  # noqa: BLE001
            log("seedlim failed %s: %s" % (sn, e))


def chaos_flap():
    rng = random.Random(9)
    while not stop.wait(rng.uniform(2, 8)):
        n = rng.choice(list(LEECH))
        i = int(n[3:])
        try:
            ih = PAY_IH[("ref1", PAY[i].name)]
            t = LEECH[n].get(ih, ["percent_done", "status"])
            if not t or t["status"] != S.DOWNLOAD or t["percent_done"] < 0.5:
                continue
            sn = rng.choice(list(SEEDERS))
            sd = SEEDERS[sn]
            sd.action("torrent_stop", PAY_IH[(sn, PAY[i].name)])
            try:
                time.sleep(rng.uniform(0.2, 3))
            finally:
                undo("flap torrent_start %s" % sn, lambda: sd.action("torrent_start", PAY_IH[(sn, PAY[i].name)]))
        except Exception as e:  # noqa: BLE001
            log("flap failed: %s" % e)


def chaos_ops():
    """soak-like operations on the seeders' copy of the torrent a leecher is downloading: verify, stop/start,
    remove and re-add (data kept)"""
    rng = random.Random(10)
    while not stop.wait(rng.uniform(1.5, 7)):
        n = rng.choice(list(LEECH))
        i = int(n[3:])
        try:
            t = LEECH[n].get(PAY_IH[("ref1", PAY[i].name)], ["percent_done", "status"])
            if not t or t["status"] != S.DOWNLOAD or t["percent_done"] < 0.05:
                continue
            sn = rng.choice(list(SEEDERS))
            sd = SEEDERS[sn]
            ih = PAY_IH[(sn, PAY[i].name)]
            op = rng.choice(["verify", "verify", "stopstart", "readd"])
            log("OPS %s %s on %s (leecher %s at %.0f%%)" % (op, PAY[i].name, sn, n, t["percent_done"] * 100))
            if op == "verify":
                sd.action("torrent_verify", ih)
            elif op == "stopstart":
                sd.action("torrent_stop", ih)
                try:
                    time.sleep(rng.uniform(0.2, 2))
                finally:
                    undo("torrent_start %s" % sn, lambda: sd.action("torrent_start", ih))
            else:
                sd.remove(ih, False)
                try:
                    time.sleep(rng.uniform(0.2, 2))
                finally:
                    undo("re-add %s" % sn, lambda: sd.add(metainfo=PAY[i].metainfo))
        except Exception as e:  # noqa: BLE001
            log("ops failed: %s" % e)


def chaos_noise(i):
    """side torrents on the leecher: add a small torrent (also seeded by both seeders), remove it after a random while"""
    name = "rsl%d" % i
    d = LEECH[name]
    rng = random.Random(100 + i)
    while not stop.wait(rng.uniform(1, 5)):
        p = rng.choice(NOISE)
        try:
            ih = d.add(metainfo=p.metainfo)
            try:
                time.sleep(rng.uniform(0.5, 6))
                if rng.random() < 0.5:
                    d.action("torrent_stop", ih)
                    time.sleep(rng.uniform(0.2, 1))
                    d.action("torrent_start", ih)
                    time.sleep(rng.uniform(0.5, 4))
            finally:
                undo("remove noise %s" % name, lambda: d.remove(ih, True))
        except Exception as e:  # noqa: BLE001
            log("noise failed %s: %s" % (name, e))


def main():
    log("u11 driver start: tag=%s leechers=%d size=%d MiB piece=%d KiB seconds=%d max_runs=%d chaos=%s stall_s=%s" %
        (TAG, N, SIZE_MIB, PIECE, SECONDS, MAX_RUNS, sorted(CHAOS), STALL_S))
    for n, k in (("ref1", "ref"), ("rs1", "rs")):
        SEEDERS[n] = S.Daemon(n, k)
    for i in range(1, N + 1):
        LEECH["rsl%d" % i] = S.Daemon("rsl%d" % i, "rs")
    for d in list(SEEDERS.values()) + list(LEECH.values()):
        log("daemon %s ready %s" % (d.name, d.wait_ready(120)))
    S.Tracker("tracker:6969").wait_ready(60)
    if os.environ.get("U11_UTP") == "0":
        for d in list(SEEDERS.values()) + list(LEECH.values()):
            d.session_set(utp_enabled=False)
        log("uTP disabled on every daemon")
    if "altfix" in CHAOS:
        for d in LEECH.values():
            d.session_set(alt_speed_down=6000, alt_speed_up=4000, alt_speed_enabled=True)
        log("alt-speed fixed ON on every leecher")
    for i in range(1, N + 1):
        r = random.Random(555 + i)
        PAY[i] = S.Payload("u11L%02d" % i, [("L%02d.bin" % i, SIZE_MIB * MIB + r.randint(0, 99999))], piece_kib=PIECE, tracker=S.ANNOUNCE).build()
    if "noise" in CHAOS:
        for k in range(6):
            NOISE.append(S.Payload("u11n%d" % k, [("n%d.bin" % k, random.Random(k).randint(2, 12) * MIB)], piece_kib=random.Random(k).choice([16, 64, 256]), tracker=S.ANNOUNCE).build())
    allp = list(PAY.values()) + NOISE
    for p in allp:
        for sn, sd in SEEDERS.items():
            p.install(sd)
            ih = sd.add(metainfo=p.metainfo)
            PAY_IH[(sn, p.name)] = ih
    # wait for seeding
    for (sn, pn), ih in PAY_IH.items():
        SEEDERS[sn].wait_until(lambda: (lambda t: t and t["status"] in (S.SEED, S.SEED_WAIT))(SEEDERS[sn].get(ih)), 300, "seeding " + pn)
    log("seeders ready: %d torrents on each" % len(allp))
    # the leechers see the torrents by info-hash: remember it for the stall snapshot
    ths = [threading.Thread(target=leech_worker, args=(i,), daemon=True) for i in range(1, N + 1)]
    if "alt" in CHAOS:
        ths.append(threading.Thread(target=chaos_alt, daemon=True))
    if "seedlim" in CHAOS:
        ths.append(threading.Thread(target=chaos_seedlim, daemon=True))
    if "ops" in CHAOS:
        ths.append(threading.Thread(target=chaos_ops, daemon=True))
    if "flap" in CHAOS:
        ths.append(threading.Thread(target=chaos_flap, daemon=True))
    if "noise" in CHAOS:
        for i in range(1, N + 1):
            ths.append(threading.Thread(target=chaos_noise, args=(i,), daemon=True))
    for t in ths:
        t.start()
    while any(t.is_alive() for t in ths[:N]) and time.time() < DEADLINE + 400:
        time.sleep(2)
    stop.set()
    counters()
    log("U11-END %s" % json.dumps(CNT))


if __name__ == "__main__":
    try:
        main()
    except Exception:  # noqa: BLE001
        log("DRIVER-CRASH\n" + traceback.format_exc())
        raise
