#!/usr/bin/env python3
"""Phase 4 U4: drive one daemon over RPC (runs in a container on the internal network). Stdlib only.

  scenario.py populate --host H --out views.json [--data /data]   build the rich state, then take the views
  scenario.py views    --host H --out views.json [--cold-wait N]  only take the views (after a start)

The views file holds the raw response bodies (number text preserved) of session_get (all fields), torrent_get
(all 80 fields, objects), session_stats, group_get, plus the scenario log (every call with its result).
"""
import argparse
import base64
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "rpcdiff"))
import rpcdiff  # noqa: E402  (Daemon: HTTP + 409 handshake; settle)

TORRENT_FIELDS = """activity_date added_date availability bandwidth_priority bytes_completed comment corrupt_ever creator
date_created desired_available done_date download_dir download_limit download_limited downloaded_ever edit_date error
error_string eta eta_idle file_count file_stats files group hash_string have_unchecked have_valid honors_session_limits id
is_finished is_private is_stalled labels left_until_done magnet_link manual_announce_time max_connected_peers
metadata_percent_complete name peer_limit peers peers_connected peers_from peers_getting_from_us peers_sending_to_us
percent_complete percent_done piece_count piece_size pieces primary_mime_type priorities queue_position rate_download
rate_upload recheck_progress seconds_downloading seconds_seeding seed_idle_limit seed_idle_mode seed_ratio_limit
seed_ratio_mode sequential_download sequential_download_from_piece size_when_done source start_date status torrent_file
total_size tracker_list tracker_stats trackers upload_limit upload_limited upload_ratio uploaded_ever wanted webseeds
webseeds_sending_to_us""".split()

MAGNET1 = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=rd-magnet&tr=http%3A%2F%2Frd-tracker.invalid%3A6969%2Fannounce"
MAGNET2 = "magnet:?xt=urn:btih:fedcba9876543210fedcba9876543210fedcba98"

# every settable session key, a reasonable non-default value (default in the comment where it matters)
SESSION_NONDEFAULT = {
    "alt_speed_down": 1234, "alt_speed_up": 567, "alt_speed_enabled": True,
    "alt_speed_time_begin": 480, "alt_speed_time_end": 1080, "alt_speed_time_day": 62, "alt_speed_time_enabled": False,
    "anti_brute_force_enabled": True, "anti_brute_force_threshold": 7,
    "blocklist_enabled": True, "blocklist_url": "http://rd-blocklist.invalid/level1.gz",
    "cache_size_mib": 16,
    "default_trackers": "http://rd-a.invalid/announce\n\nhttp://rd-b.invalid/announce",
    "dht_enabled": False,
    "download_dir": "/dl",
    "download_queue_enabled": False, "download_queue_size": 3,
    "encryption": "required",
    "idle_seeding_limit": 45, "idle_seeding_limit_enabled": True,
    "incomplete_dir": "/dl/incomplete", "incomplete_dir_enabled": True,
    "lpd_enabled": False,
    "peer_limit_global": 111, "peer_limit_per_torrent": 22,
    "peer_port": 51999, "peer_port_random_on_start": False,
    "pex_enabled": False, "port_forwarding_enabled": False,
    "preferred_transports": ["tcp", "utp"],
    "queue_stalled_enabled": False, "queue_stalled_minutes": 7,
    "rename_partial_files": False,
    "reqq": 500,
    "script_torrent_added_enabled": True, "script_torrent_added_filename": "/bin/true",
    "script_torrent_done_enabled": True, "script_torrent_done_filename": "/bin/true",
    "script_torrent_done_seeding_enabled": True, "script_torrent_done_seeding_filename": "/bin/true",
    "seed_queue_enabled": True, "seed_queue_size": 4,
    "seed_ratio_limit": 3.5, "seed_ratio_limited": True,
    "sequential_download": True,
    "speed_limit_down": 300, "speed_limit_down_enabled": True,
    "speed_limit_up": 150, "speed_limit_up_enabled": True,
    "tcp_enabled": True, "utp_enabled": False,
}
# set last: they would change how the adds above behave (paused adds, the source .torrent files are deleted)
SESSION_LAST = {"start_added_torrents": False, "trash_original_torrent_files": True}


class Rpc:
    def __init__(self, dm, log):
        self.dm = dm
        self.n = 0
        self.log = log

    def call(self, method, params=None, expect_ok=True, note=""):
        if isinstance(params, dict) and None in (params.get("ids") or []):
            # an id whose torrent_add failed: skip the call and record it (a failure for main's exit code)
            self.log.append({"method": method, "note": note, "params": "", "ok": False, "resp": "skipped: missing torrent id"})
            return None, ""
        self.n += 1
        body = {"jsonrpc": "2.0", "method": method, "id": self.n}
        if params is not None:
            body["params"] = params
        r = self.dm.rpc(json.dumps(body).encode())
        text = r.get("body", "")
        ok = "err" not in r and r.get("status") == 200
        res = None
        if ok:
            try:
                res = json.loads(text)
            except ValueError:
                ok = False
        if ok and "error" in res:
            ok = False
        short = (text if len(text) < 300 else text[:300] + "...") if "err" not in r else r["err"]
        self.log.append({"method": method, "note": note, "params": json.dumps(params)[:300], "ok": ok, "resp": short})
        if expect_ok and not ok:
            print("SCENARIO STEP FAILED: %s %s -> %s" % (method, note, short), file=sys.stderr)
        return res if ok else None, text


def read_b64(data, name):
    return base64.b64encode(open(os.path.join(data, "torrents", name + ".torrent"), "rb").read()).decode()


def get_views(rpc):
    views = {}
    for k, (m, p) in {
        "session_get": ("session_get", None),
        "torrent_get": ("torrent_get", {"fields": TORRENT_FIELDS}),
        "session_stats": ("session_stats", None),
        "group_get": ("group_get", None),
    }.items():
        _, text = rpc.call(m, p, note="view")
        views[k] = text
    return views


def populate(rpc, data):
    # ---- session settings ----------------------------------------------------------------------
    for k, v in SESSION_NONDEFAULT.items():
        rpc.call("session_set", {k: v}, note=k)
    # ---- torrents ------------------------------------------------------------------------------
    ids = {}

    def add(label, **p):
        res, _ = rpc.call("torrent_add", p, note=label)
        if res:
            t = res["result"].get("torrent_added") or res["result"].get("torrent_duplicate") or {}
            ids[label] = t.get("id")
        return ids.get(label)

    # multi: 3 files, partial data under /dl/partial/multi (verify gives a partial `have`), started
    add("multi", metainfo=read_b64(data, "multi"), download_dir="/dl/partial", paused=False,
        labels=["alpha", "beta"], bandwidth_priority=1, peer_limit=12)
    # single: paused, complete data
    add("single", metainfo=read_b64(data, "single"), download_dir="/dl", paused=True, labels=["solo"])
    # priv: private, started, complete
    add("priv", metainfo=read_b64(data, "priv"), download_dir="/dl", paused=False, bandwidth_priority=-1)
    # web: two webseeds, no data (downloading into the incomplete dir), sequential
    add("web", metainfo=read_b64(data, "web"), download_dir="/dl2", paused=False, sequential_download=True,
        sequential_download_from_piece=1)
    # uni: non-ASCII file names, paused, file priority/wanted flags
    add("uni", metainfo=read_b64(data, "uni"), download_dir="/dl", paused=True, priority_high=[0], files_unwanted=[1])
    # magnets without metadata: one started, one paused
    add("magnet1", filename=MAGNET1, download_dir="/dl2", paused=False, labels=["mag"])
    add("magnet2", filename=MAGNET2, paused=True)
    # rust-created torrent, complete data, started
    add("rust", metainfo=read_b64(data, "rust-created"), download_dir="/dl", paused=False)
    # big: complete data, paused
    add("big", metainfo=read_b64(data, "big"), download_dir="/dl", paused=True)
    # the same torrent as multi, filename form (duplicate: result recorded, not an error of the scenario)
    rpc.call("torrent_add", {"filename": os.path.join(data, "torrents", "multi.torrent"), "download_dir": "/dl"},
             expect_ok=False, note="duplicate-multi")
    rpcdiff.settle(rpc.dm, None)
    # ---- per-torrent settings -----------------------------------------------------------------
    m, s, p, w, u, g1, g2, r_, b = (ids.get(k) for k in ("multi", "single", "priv", "web", "uni", "magnet1", "magnet2", "rust", "big"))
    rpc.call("torrent_set", {"ids": [m], "download_limit": 55, "download_limited": True, "upload_limit": 66,
                             "upload_limited": True, "honors_session_limits": False, "seed_ratio_limit": 1.75,
                             "seed_ratio_mode": 1, "seed_idle_limit": 15, "seed_idle_mode": 1,
                             "priority_high": [0], "priority_low": [1], "files_unwanted": [2]}, note="multi-limits-files")
    rpc.call("torrent_set", {"ids": [m], "tracker_list": "http://rd-t1.invalid/announce\n\nudp://rd-t2.invalid:80/announce"},
             note="multi-tracker_list")
    rpc.call("torrent_set", {"ids": [p], "seed_ratio_mode": 2, "seed_idle_mode": 2, "peer_limit": 3,
                             "labels": ["private", "ümläut", "a b"]}, note="priv-unlimited-modes")
    rpc.call("torrent_set", {"ids": [w], "download_limit": 20, "download_limited": True, "bandwidth_priority": 1},
             note="web-limits")
    rpc.call("torrent_set", {"ids": [r_], "upload_limit": 9, "upload_limited": True, "sequential_download": True,
                             "labels": ["rust"]}, note="rust-limits")
    # renamed file and torrent name, moved location
    rpc.call("torrent_rename_path", {"ids": [m], "path": "multi/a.txt", "name": "a2.txt"}, note="rename-file")
    rpc.call("torrent_rename_path", {"ids": [r_], "path": "rust", "name": "rust-renamed"}, note="rename-torrent")
    rpc.call("torrent_set_location", {"ids": [s], "location": "/dl/moved", "move": True}, note="move")
    # groups
    rpc.call("group_set", {"name": "grp1", "speed_limit_down": 77, "speed_limit_down_enabled": True, "speed_limit_up": 88,
                           "speed_limit_up_enabled": True, "honors_session_limits": False}, note="grp1")
    rpc.call("group_set", {"name": "grp2"}, note="grp2")
    rpc.call("group_set", {"name": "grp ä日", "speed_limit_down": 5}, note="grp-unicode")
    rpc.call("torrent_set", {"ids": [m, p], "group": "grp1"}, note="group-grp1")
    rpc.call("torrent_set", {"ids": [u], "group": "grp2"}, note="group-grp2")
    # queue positions
    rpc.call("queue_move_top", {"ids": [w]}, note="queue top web")
    rpc.call("queue_move_bottom", {"ids": [m]}, note="queue bottom multi")
    rpc.call("queue_move_up", {"ids": [u]}, note="queue up uni")
    rpc.call("torrent_start", {"ids": [u]}, note="start uni (verify, then stays)")
    rpc.call("torrent_stop", {"ids": [u]}, note="stop uni again")
    rpcdiff.settle(rpc.dm, None)
    # last session settings
    for k, v in SESSION_LAST.items():
        rpc.call("session_set", {k: v}, note=k)
    time.sleep(6)  # stats.json: seconds_active > 0, daemon idle
    rpcdiff.settle(rpc.dm, None)
    return ids


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("cmd", choices=["populate", "views"])
    ap.add_argument("--host", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--data", default="/data")
    ap.add_argument("--cold-wait", type=float, default=0.0)
    a = ap.parse_args()
    log = []
    dm = rpcdiff.Daemon("d", a.host, timeout=60)
    if not rpcdiff.wait_ready(dm):
        print("daemon not ready", file=sys.stderr)
        return 1
    rpc = Rpc(dm, log)
    dm.rpc(b"{}")
    ids = {}
    if a.cmd == "populate":
        ids = populate(rpc, a.data)
    else:
        time.sleep(a.cold_wait)
        rpcdiff.settle(dm, None)
    views = get_views(rpc)
    json.dump({"ids": ids, "views": views, "log": log}, open(a.out, "w"), indent=1)
    failed = [l for l in log if not l["ok"] and l["note"] != "duplicate-multi"]
    print("%s: %d calls, %d failed" % (a.cmd, len(log), len(failed)))
    for l in failed:
        print("  FAILED", l["method"], l["note"], l["resp"][:200])
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
