#!/usr/bin/env python3
"""Generate the deterministic RPC-diff request corpus (requests/*.jsonl, manifest.json,
legacy_keys.json). Re-run after editing; the output is committed.

Usage: gen_corpus.py [--upstream ../../upstream]

Corpus format: one JSON object per line.
  {"id": ..., "body": {...}}            JSON-RPC 2.0 request (the harness converts it to the legacy
                                        style for groups with style=legacy)
  {"id": ..., "raw": "text"}            raw request body, sent as is
  {"id": ..., "http": {...}, ...}       HTTP-level overrides (method, path, headers, sid=auto|bad|none)
  {"op": "settle"} / {"op": "sleep", "s": N}   wait for verifies to finish / fixed sleep
Strings of the form @b64:NAME @hash:NAME @file:NAME refer to the fixture torrent NAME.torrent.
"""
import json
import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
UP = os.path.join(HERE, "..", "..", "upstream")
OUT = os.path.join(HERE, "requests")

# ---------------------------------------------------------------------------------------------
# legacy key map from api-compat.cc
# ---------------------------------------------------------------------------------------------
def legacy_map():
    src = open(os.path.join(UP, "libtransmission", "api-compat.cc")).read()
    quark = open(os.path.join(UP, "libtransmission", "quark.cc")).read()
    qstrings = set(re.findall(r'"([^"]+)"sv', quark))

    def table(name):
        a = src.index("auto constexpr %s" % name)
        b = src.index("} };", a)
        return re.findall(r"\{\s*TR_KEY_(\w+),\s*TR_KEY_(\w+)\s*\}", src[a:b])

    def legacy_name(tok):
        if tok == "is_utp_camel_APICOMPAT":
            return "isUTP"
        m = re.match(r"(\w+?)_(camel|kebab)_APICOMPAT$", tok)
        if m:
            base, kind = m.groups()
            if kind == "camel":
                parts = base.split("_")
                return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])
            return base.replace("_", "-")
        if tok == "is_utp_camel_APICOMPAT":
            return "isUTP"
        if tok.endswith("_kebab"):
            return tok[: -len("_kebab")].replace("_", "-")
        return tok.replace("_", "-")

    out = {}
    for name in ("RpcKeys", "SessionKeys"):
        d = {}
        for cur, leg in table(name):
            ln = legacy_name(leg)
            if ln not in qstrings:
                print("warning: legacy name %r (%s) not in quark.cc" % (ln, leg), file=sys.stderr)
            d[cur] = ln
        out["rpc_keys" if name == "RpcKeys" else "session_keys"] = d
    return out


# ---------------------------------------------------------------------------------------------
# builder
# ---------------------------------------------------------------------------------------------
class G:
    def __init__(self, name):
        self.name, self.lines, self.n, self.rid = name, [], 0, 100

    def _id(self, tag):
        self.n += 1
        return "%s.%04d.%s" % (self.name, self.n, tag)

    def req(self, method, params=None, tag=None, note=None, settle=False, sleep=None, rid=True, **extra):
        self.rid += 1
        b = {"jsonrpc": "2.0", "method": method}
        if params is not None:
            b["params"] = params
        if rid:
            b["id"] = self.rid
        st = {"id": self._id(tag or method), "body": b}
        if note:
            st["note"] = note
        if settle:
            st["settle"] = True
        if sleep:
            st["sleep"] = sleep
        st.update(extra)
        self.lines.append(st)

    def body(self, body, tag, note=None, **extra):
        st = {"id": self._id(tag), "body": body}
        if note:
            st["note"] = note
        st.update(extra)
        self.lines.append(st)

    def raw(self, text, tag, note=None, **extra):
        st = {"id": self._id(tag), "raw": text}
        if note:
            st["note"] = note
        st.update(extra)
        self.lines.append(st)

    def http(self, method, path, tag, headers=None, body=None, sid="auto", note=None):
        st = {"id": self._id(tag), "http": {"method": method, "path": path, "headers": headers or {}, "sid": sid}}
        if body is None:
            st["raw"] = ""
            st["http"]["nobody"] = True
        else:
            st["raw"] = body
        if note:
            st["note"] = note
        self.lines.append(st)

    def settle(self):
        self.lines.append({"op": "settle"})

    def sleep(self, s):
        self.lines.append({"op": "sleep", "s": s})

    def await_gone(self, s=60):
        self.lines.append({"op": "await_gone", "s": s})

    def write(self):
        with open(os.path.join(OUT, self.name + ".jsonl"), "w") as f:
            for l in self.lines:
                f.write(json.dumps(l, ensure_ascii=False, sort_keys=False) + "\n")
        return self.name + ".jsonl"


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

SESSION_KEYS_SPEC = """alt_speed_down alt_speed_enabled alt_speed_time_begin alt_speed_time_day alt_speed_time_enabled
alt_speed_time_end alt_speed_up anti_brute_force_enabled anti_brute_force_threshold blocklist_enabled blocklist_size
blocklist_url cache_size_mib config_dir default_trackers dht_enabled download_dir download_dir_free_space
download_queue_enabled download_queue_size encryption idle_seeding_limit idle_seeding_limit_enabled incomplete_dir
incomplete_dir_enabled lpd_enabled peer_limit_global peer_limit_per_torrent peer_port peer_port_random_on_start pex_enabled
port_forwarding_enabled preferred_transports queue_stalled_enabled queue_stalled_minutes rename_partial_files reqq
rpc_version rpc_version_minimum rpc_version_semver script_torrent_added_enabled script_torrent_added_filename
script_torrent_done_enabled script_torrent_done_filename script_torrent_done_seeding_enabled
script_torrent_done_seeding_filename seed_queue_enabled seed_queue_size seed_ratio_limit seed_ratio_limited
sequential_download session_id speed_limit_down speed_limit_down_enabled speed_limit_up speed_limit_up_enabled
start_added_torrents tcp_enabled trash_original_torrent_files units utp_enabled version""".split()


def session_keys():
    s = open(os.path.join(UP, "libtransmission", "rpcimpl.cc")).read()
    i = s.index("session_accessors()")
    code = re.findall(r"map\.try_emplace\(\s*TR_KEY_(\w+),", s[i : i + 60000])
    keys = list(SESSION_KEYS_SPEC)
    for k in code:
        if k not in keys:
            keys.append(k)
    return keys


# session_set: key -> (valid values applied in order, invalid values)
BIGINT = 99999999999999999999
SET_TABLE = [
    ("alt_speed_down", [100, 0], ["abc", -5, 1.5, None, [], BIGINT]),
    ("alt_speed_enabled", [True, False], ["yes", 1, None]),
    ("alt_speed_time_begin", [60, 0], [1500, -1, "x"]),
    ("alt_speed_time_day", [62, 127], [1000, -1, "x"]),
    ("alt_speed_time_enabled", [True, False], ["x"]),
    ("alt_speed_time_end", [120, 1020], [2000, "x"]),
    ("alt_speed_up", [75, 50], ["x", -1]),
    ("anti_brute_force_enabled", [True, False], ["x"]),
    ("anti_brute_force_threshold", [10, 100], [-1, 0, "x"]),
    ("blocklist_enabled", [True, False], ["x"]),
    ("blocklist_url", ["http://rd-blocklist.invalid/other.gz", ""], [5, None]),
    ("cache_size_mib", [8, 4], [-1, "x", 1e300]),
    ("default_trackers", ["http://rd-a.invalid/announce\n\nhttp://rd-b.invalid/announce", ""], [5, ["x"]]),
    ("dht_enabled", [False], ["x", 5]),
    ("download_dir", ["/dl2", "/dl"], [5, "relative/dir", ""]),
    ("download_queue_enabled", [False, True], ["x"]),
    ("download_queue_size", [3, 5], [-1, 0, "x"]),
    ("encryption", ["required", "allowed", "preferred", "tolerated"], ["bogus", 5, None, 1]),
    ("idle_seeding_limit", [10, 30], [-1, "x"]),
    ("idle_seeding_limit_enabled", [True, False], ["x"]),
    ("incomplete_dir", ["/dl/inc2", "/dl/incomplete"], [5, "relative"]),
    ("incomplete_dir_enabled", [True, False], ["x"]),
    ("lpd_enabled", [False], ["x"]),
    ("peer_limit_global", [100, 200], [-1, 99999999999, "x"]),
    ("peer_limit_per_torrent", [20, 50], [-1, 99999999999, "x"]),
    ("peer_port", [51414, 51413], [0, 65536, -1, "x", 70000000000]),
    ("peer_port_random_on_start", [True, False], ["x"]),
    ("pex_enabled", [False], ["x"]),
    ("port_forwarding_enabled", [False], ["x"]),
    ("preferred_transports", [["tcp", "utp"], ["utp"], ["utp", "tcp"]], [["foo"], "tcp", [1], [], ["tcp", "tcp"]]),
    ("queue_stalled_enabled", [False, True], ["x"]),
    ("queue_stalled_minutes", [10, 30], [-1, 0, "x"]),
    ("rename_partial_files", [False, True], ["x"]),
    ("reqq", [100, 250], [-1, "x"]),
    ("script_torrent_added_enabled", [True, False], ["x"]),
    ("script_torrent_added_filename", ["/bin/true", ""], [5]),
    ("script_torrent_done_enabled", [True, False], ["x"]),
    ("script_torrent_done_filename", ["/bin/true", ""], [5]),
    ("script_torrent_done_seeding_enabled", [True, False], ["x"]),
    ("script_torrent_done_seeding_filename", ["/bin/true", ""], [5]),
    ("seed_queue_enabled", [True, False], ["x"]),
    ("seed_queue_size", [2, 10], [-1, "x"]),
    ("seed_ratio_limit", [2.5, 0.0, 10, 1e10, 2.0], ["x", -1.5, None]),
    ("seed_ratio_limited", [True, False], ["x"]),
    ("sequential_download", [True, False], ["x"]),
    ("speed_limit_down", [200, 100], [-1, "x", 1.5]),
    ("speed_limit_down_enabled", [True, False], ["x"]),
    ("speed_limit_up", [200, 100], [-1, "x"]),
    ("speed_limit_up_enabled", [True, False], ["x"]),
    ("start_added_torrents", [False, True], ["x"]),
    ("tcp_enabled", [False, True], ["x"]),
    ("trash_original_torrent_files", [True, False], ["x"]),
    ("utp_enabled", [True, False], ["x"]),
]
READONLY_SET = [("blocklist_size", 5), ("config_dir", "/tmp"), ("rpc_version", 99), ("rpc_version_minimum", 99),
                ("rpc_version_semver", "9.9.9"), ("session_id", "abc"), ("units", {"speed_bytes": 1}),
                ("version", "x"), ("download_dir_free_space", 5)]
RESET = {"alt_speed_down": 50, "alt_speed_enabled": False, "alt_speed_time_begin": 540, "alt_speed_time_day": 127,
         "alt_speed_time_enabled": False, "alt_speed_time_end": 1020, "alt_speed_up": 50, "download_dir": "/dl",
         "default_trackers": "", "encryption": "preferred", "incomplete_dir": "/dl/incomplete",
         "incomplete_dir_enabled": False, "peer_port": 51413, "seed_ratio_limit": 2.0, "seed_ratio_limited": False,
         "start_added_torrents": True, "trash_original_torrent_files": False, "rename_partial_files": True,
         "speed_limit_down": 100, "speed_limit_up": 100, "speed_limit_down_enabled": False,
         "speed_limit_up_enabled": False, "cache_size_mib": 4, "queue_stalled_enabled": True, "queue_stalled_minutes": 30,
         "download_queue_enabled": True, "download_queue_size": 5, "seed_queue_enabled": False, "seed_queue_size": 10,
         "idle_seeding_limit": 30, "idle_seeding_limit_enabled": False, "peer_limit_global": 200,
         "peer_limit_per_torrent": 50, "script_torrent_added_enabled": False, "script_torrent_added_filename": "",
         "script_torrent_done_enabled": False, "script_torrent_done_filename": "",
         "script_torrent_done_seeding_enabled": False, "script_torrent_done_seeding_filename": "",
         "anti_brute_force_enabled": False, "anti_brute_force_threshold": 100, "blocklist_enabled": False,
         "blocklist_url": "http://rd-blocklist.invalid/blocklist.gz", "peer_port_random_on_start": False,
         "sequential_download": False, "tcp_enabled": True, "utp_enabled": False, "reqq": 2000,
         "preferred_transports": ["utp", "tcp"]}

MAGNET1 = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567&dn=rd-magnet&tr=http%3A%2F%2Frd-tracker.invalid%3A6969%2Fannounce"
MAGNET2 = "magnet:?xt=urn:btih:fedcba9876543210fedcba9876543210fedcba98"


def seed_torrents(g, paused_single=True):
    """add the standard torrent set (ids 1..9); returns nothing, ids are by order"""
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": "/dl"}, "add-multi-filename", settle=True)
    g.req("torrent_add", {"metainfo": "@b64:single", "download_dir": "/dl", "paused": True}, "add-single-metainfo-paused")
    g.req("torrent_add", {"metainfo": "@b64:priv", "download_dir": "/dl", "labels": ["a", "b"], "bandwidth_priority": 1,
                          "peer_limit": 5}, "add-priv-labels-prio", settle=True)
    g.req("torrent_add", {"filename": "@file:web", "download_dir": "/dl2", "paused": False, "sequential_download": True,
                          "sequential_download_from_piece": 1}, "add-web-downloading")
    g.req("torrent_add", {"metainfo": "@b64:uni", "paused": True, "download_dir": "/dl", "priority_high": [0],
                          "files_unwanted": [1]}, "add-uni-file-opts")
    g.req("torrent_add", {"filename": MAGNET1, "download_dir": "/dl2"}, "add-magnet-full")
    g.req("torrent_add", {"filename": "@file:rust-created", "download_dir": "/dl"}, "add-rust-created", settle=True)
    g.req("torrent_add", {"metainfo": "@b64:big", "download_dir": "/dl"}, "add-big", settle=True)
    g.req("torrent_add", {"filename": MAGNET2, "paused": True}, "add-magnet-hash-only")
    g.settle()


# ---------------------------------------------------------------------------------------------
# group: main
# ---------------------------------------------------------------------------------------------
def group_main():
    g = G("main")
    skeys = session_keys()
    # ---- session-get -------------------------------------------------------------------------
    g.req("session_get", None, "session_get-noparams")
    g.req("session_get", {}, "session_get-emptyparams")
    g.req("session_get", {"fields": []}, "session_get-fields-empty")
    g.req("session_get", {"fields": skeys}, "session_get-fields-all")
    g.req("session_get", {"fields": ["version", "rpc_version", "rpc_version_semver", "rpc_version_minimum"]}, "session_get-versions")
    for k in skeys:
        g.req("session_get", {"fields": [k]}, "session_get-field-%s" % k)
    g.req("session_get", {"fields": ["nonexistent_key"]}, "session_get-unknown-field")
    g.req("session_get", {"fields": "version"}, "session_get-fields-string")
    g.req("session_get", {"fields": [1, 2]}, "session_get-fields-ints")
    g.req("session_get", {"fields": {}}, "session_get-fields-object")
    g.req("session_get", {"fields": [None, "version", True]}, "session_get-fields-mixed")
    g.req("session_get", {"fields": ["version", "version"]}, "session_get-fields-dup")
    g.req("session_get", {"unrelated": 1}, "session_get-unknown-param")
    g.req("session_get", [], "session_get-params-array")
    g.req("session_get", "x", "session_get-params-string")
    g.req("session_stats", None, "session_stats")
    g.req("session_stats", {"x": 1}, "session_stats-params")
    # ---- session-set -------------------------------------------------------------------------
    for k, valid, invalid in SET_TABLE:
        for v in valid:
            g.req("session_set", {k: v}, "session_set-%s-valid" % k)
            g.req("session_get", {"fields": [k]}, "session_get-after-set-%s" % k)
        for v in invalid:
            g.req("session_set", {k: v}, "session_set-%s-invalid" % k)
            g.req("session_get", {"fields": [k]}, "session_get-after-badset-%s" % k)
    for k, v in READONLY_SET:
        g.req("session_set", {k: v}, "session_set-%s-readonly" % k)
    g.req("session_set", {"no_such_setting": 1}, "session_set-unknown-key")
    g.req("session_set", {}, "session_set-empty")
    g.req("session_set", None, "session_set-noparams")
    g.req("session_set", {"alt_speed_down": 111, "alt_speed_up": 222, "peer_limit_global": 150, "seed_queue_size": 4},
          "session_set-multi")
    g.req("session_get", {"fields": ["alt_speed_down", "alt_speed_up", "peer_limit_global", "seed_queue_size"]},
          "session_get-after-multi")
    g.req("session_set", dict(RESET), "session_set-reset-all")
    g.req("session_get", None, "session_get-after-reset")
    # ---- torrent-add -------------------------------------------------------------------------
    seed_torrents(g)
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": "/dl"}, "add-multi-duplicate")
    g.req("torrent_add", {"metainfo": "@b64:single", "paused": False}, "add-single-duplicate-unpause")
    g.req("torrent_add", {"filename": "magnet:?xt=urn:btih:@HASH:single"[:0] + MAGNET1}, "add-magnet-duplicate")
    # ---- torrent-get -------------------------------------------------------------------------
    g.req("torrent_get", {"fields": TORRENT_FIELDS}, "torrent_get-all-fields-all-torrents")
    for i in range(1, 10):
        g.req("torrent_get", {"ids": [i], "fields": TORRENT_FIELDS}, "torrent_get-all-fields-id%d" % i)
    for f in TORRENT_FIELDS:
        g.req("torrent_get", {"ids": [1], "fields": [f]}, "torrent_get-field-%s" % f)
    for f in ("metadata_percent_complete", "trackers", "name", "files", "pieces", "magnet_link", "left_until_done",
              "hash_string", "status", "error_string", "file_count", "tracker_stats", "peers"):
        g.req("torrent_get", {"ids": [6], "fields": [f]}, "torrent_get-magnet-field-%s" % f)
    base = ["id", "name", "hash_string", "status", "queue_position"]
    g.req("torrent_get", {"ids": 1, "fields": base}, "ids-int")
    g.req("torrent_get", {"ids": [1, 3], "fields": base}, "ids-list-int")
    g.req("torrent_get", {"ids": ["@hash:multi"], "fields": base}, "ids-hash")
    g.req("torrent_get", {"ids": ["@HASH:multi"], "fields": base}, "ids-hash-upper")
    g.req("torrent_get", {"ids": ["@hash:multi", 2, "@hash:priv"], "fields": base}, "ids-mixed")
    g.req("torrent_get", {"ids": "@hash:multi", "fields": base}, "ids-hash-scalar")
    g.req("torrent_get", {"ids": "recently_active", "fields": base}, "ids-recently-active")
    g.req("torrent_get", {"ids": "recently-active", "fields": base}, "ids-recently-active-kebab")
    g.req("torrent_get", {"ids": [], "fields": base}, "ids-empty-list")
    g.req("torrent_get", {"ids": None, "fields": base}, "ids-null")
    g.req("torrent_get", {"fields": base}, "ids-omitted")
    g.req("torrent_get", {"ids": [999], "fields": base}, "ids-nonexistent-int")
    g.req("torrent_get", {"ids": ["0000000000000000000000000000000000000000"], "fields": base}, "ids-nonexistent-hash")
    g.req("torrent_get", {"ids": "foo", "fields": base}, "ids-bad-string")
    g.req("torrent_get", {"ids": ["foo"], "fields": base}, "ids-list-bad-string")
    g.req("torrent_get", {"ids": 1.5, "fields": base}, "ids-float")
    g.req("torrent_get", {"ids": -1, "fields": base}, "ids-negative")
    g.req("torrent_get", {"ids": 0, "fields": base}, "ids-zero")
    g.req("torrent_get", {"ids": {"a": 1}, "fields": base}, "ids-object")
    g.req("torrent_get", {"ids": True, "fields": base}, "ids-bool")
    g.req("torrent_get", {"ids": [[1]], "fields": base}, "ids-nested-list")
    g.req("torrent_get", {"ids": [99999999999999999999], "fields": base}, "ids-bigint")
    g.req("torrent_get", {"ids": [1, 1, 1], "fields": base}, "ids-duplicates")
    g.req("torrent_get", {"ids": [1, 2], "fields": base, "format": "table"}, "format-table")
    g.req("torrent_get", {"ids": [1, 2], "fields": base, "format": "objects"}, "format-objects")
    g.req("torrent_get", {"ids": [1, 2], "fields": base, "format": "bogus"}, "format-bogus")
    g.req("torrent_get", {"ids": [1, 2], "fields": base, "format": 5}, "format-int")
    g.req("torrent_get", {"fields": TORRENT_FIELDS, "format": "table"}, "format-table-all-fields")
    g.req("torrent_get", {"ids": [999], "fields": base, "format": "table"}, "format-table-no-torrents")
    g.req("torrent_get", {"ids": "recently_active", "fields": base, "format": "table"}, "format-table-recently-active")
    g.req("torrent_get", {"ids": [1]}, "fields-missing")
    g.req("torrent_get", None, "no-params")
    g.req("torrent_get", {"ids": [1], "fields": []}, "fields-empty")
    g.req("torrent_get", {"ids": [1], "fields": "id"}, "fields-string")
    g.req("torrent_get", {"ids": [1], "fields": ["nonexistent"]}, "fields-unknown")
    g.req("torrent_get", {"ids": [1], "fields": ["id", 5, None]}, "fields-mixed-types")
    g.req("torrent_get", {"ids": [1], "fields": {"a": 1}}, "fields-object")
    g.req("torrent_get", {"ids": [1], "fields": ["id", "id", "name"]}, "fields-dup")
    # ---- torrent-set -------------------------------------------------------------------------
    t = {"ids": [1]}

    def tset(key, valid, invalid, ids=(1,), readback=None):
        for v in valid:
            g.req("torrent_set", {"ids": list(ids), key: v}, "torrent_set-%s-valid" % key)
            g.req("torrent_get", {"ids": list(ids), "fields": [readback or key]}, "torrent_get-after-set-%s" % key)
        for v in invalid:
            g.req("torrent_set", {"ids": list(ids), key: v}, "torrent_set-%s-invalid" % key)
            g.req("torrent_get", {"ids": list(ids), "fields": [readback or key]}, "torrent_get-after-badset-%s" % key)

    tset("bandwidth_priority", [1, -1, 0], [2, -2, "x", None, 1.5])
    tset("download_limit", [100, 0], ["x", -1, None])
    tset("download_limited", [True, False], ["x", 1])
    tset("upload_limit", [100, 0], ["x", -1])
    tset("upload_limited", [True, False], ["x"])
    tset("honors_session_limits", [False, True], ["x"])
    tset("files_unwanted", [[0], [0, 1], []], [[99], [-1], ["a"], "x", [1.5], None], readback="wanted")
    tset("files_wanted", [[0, 1, 2], [1], []], [[99], [-1], ["a"], "x"], readback="wanted")
    tset("priority_high", [[0], []], [[99], ["a"], "x"], readback="priorities")
    tset("priority_low", [[1], []], [[99], ["a"], "x"], readback="priorities")
    tset("priority_normal", [[0, 1], []], [[99], ["a"], "x"], readback="priorities")
    tset("group", ["g1", ""], [5, None, ["x"]])
    tset("labels", [["x", "y"], [], ["a b"], ["dup", "dup"], ["ümläut"]], [["a,b"], [5], "x", [""], [["x"]]])
    tset("peer_limit", [10, 50], [-1, "x", 99999999999])
    tset("queue_position", [0, 1, 5], [-1, "x"])
    tset("seed_idle_limit", [5, 30], ["x", -1])
    tset("seed_idle_mode", [0, 1, 2], [3, -1, "x"])
    tset("seed_ratio_limit", [1.5, 0, 10, 1e10, 2], ["x", None, -3.5])
    tset("seed_ratio_mode", [0, 1, 2], [3, -1, "x"])
    tset("sequential_download", [True, False], ["x"])
    tset("sequential_download_from_piece", [2, 0], [-1, 9999, "x"])
    tset("tracker_add", [["http://rd-t1.invalid/announce"]], [5, ["not a url"], [5]], readback="trackers")
    tset("tracker_replace", [[0, "http://rd-t2.invalid/announce"]], [[5, "http://x.invalid/a"], [0], "x"], readback="trackers")
    tset("tracker_remove", [[0]], [[99], ["a"], "x"], readback="trackers")
    tset("tracker_list", ["http://rd-t3.invalid/announce\n\nudp://rd-t4.invalid:80/announce",
                          "http://rd-t3.invalid/announce\nhttp://rd-t5.invalid/announce", ""],
         ["not a url", 5, "http://a.invalid/x\n\n\n\nhttp://b.invalid/y"], readback="tracker_list")
    tset("location", ["/dl/loc"], [5, ""], readback="download_dir")
    g.req("torrent_set", {"ids": [1], "download_limit": 50, "upload_limit": 60, "peer_limit": 7, "labels": ["multi"],
                          "bandwidth_priority": 1}, "torrent_set-multikey")
    g.req("torrent_get", {"ids": [1], "fields": ["download_limit", "upload_limit", "peer_limit", "labels", "bandwidth_priority"]},
          "torrent_get-after-multikey")
    g.req("torrent_set", {"ids": [1, 2, 3], "labels": ["bulk"]}, "torrent_set-ids-list")
    g.req("torrent_set", {"ids": ["@hash:single"], "peer_limit": 9}, "torrent_set-ids-hash")
    g.req("torrent_set", {"ids": "recently_active", "peer_limit": 11}, "torrent_set-ids-recently-active")
    g.req("torrent_set", {"peer_limit": 12}, "torrent_set-ids-omitted-all")
    g.req("torrent_set", {"ids": [999], "peer_limit": 12}, "torrent_set-ids-nonexistent")
    g.req("torrent_set", {"ids": "foo", "peer_limit": 12}, "torrent_set-ids-bad")
    g.req("torrent_set", {"ids": [1]}, "torrent_set-no-keys")
    g.req("torrent_set", None, "torrent_set-noparams")
    g.req("torrent_set", {"ids": [1], "no_such_key": 5}, "torrent_set-unknown-key")
    g.req("torrent_get", {"fields": ["id", "peer_limit", "labels", "bandwidth_priority", "group", "queue_position"]}, "torrent_get-after-bulk-set")
    # ---- actions -----------------------------------------------------------------------------
    stat = {"fields": ["id", "status", "queue_position", "is_finished", "error", "error_string"]}
    for m in ("torrent_stop", "torrent_start", "torrent_start_now", "torrent_stop", "torrent_verify", "torrent_start"):
        g.req(m, {"ids": [1]}, "%s-id1" % m, settle=True)
        g.req("torrent_get", dict(stat), "state-after-%s" % m)
    for m in ("torrent_stop", "torrent_start", "torrent_start_now", "torrent_verify", "torrent_reannounce"):
        g.req(m, {"ids": [2, "@hash:priv"]}, "%s-list" % m, settle=True)
        g.req(m, {"ids": "@hash:uni"}, "%s-hash-scalar" % m, settle=True)
        g.req(m, {"ids": [999]}, "%s-nonexistent" % m)
        g.req(m, {"ids": "foo"}, "%s-bad-ids" % m)
        g.req(m, {"ids": [1.5]}, "%s-float-id" % m)
        g.req(m, {"ids": {}}, "%s-object-ids" % m)
        g.req(m, None, "%s-noparams-all" % m, settle=True)
        g.req("torrent_get", dict(stat), "state-after-%s-all" % m)
    g.req("torrent_stop", {"ids": "recently_active"}, "torrent_stop-recently-active", settle=True)
    g.req("torrent_start", {"ids": "recently_active"}, "torrent_start-recently-active", settle=True)
    g.req("torrent_get", dict(stat), "state-after-recently-active")
    g.req("torrent_reannounce", {"ids": [1]}, "torrent_reannounce-id1", sleep=0.5)
    g.req("torrent_get", {"ids": [1], "fields": ["id", "manual_announce_time", "tracker_stats", "error_string"]}, "after-reannounce")
    g.req("torrent_get", {"ids": [4], "fields": ["id", "tracker_stats", "error", "error_string", "peers_connected", "status"]}, "downloading-web-trackers")
    # ---- queue -------------------------------------------------------------------------------
    qpos = {"fields": ["id", "queue_position"]}
    g.req("torrent_get", dict(qpos), "queue-before")
    for m in ("queue_move_top", "queue_move_up", "queue_move_down", "queue_move_bottom"):
        g.req(m, {"ids": [5]}, "%s-one" % m)
        g.req("torrent_get", dict(qpos), "queue-after-%s" % m)
        g.req(m, {"ids": [3, 6]}, "%s-two" % m)
        g.req("torrent_get", dict(qpos), "queue-after-%s-two" % m)
        g.req(m, {"ids": ["@hash:big"]}, "%s-hash" % m)
        g.req(m, {"ids": [999]}, "%s-nonexistent" % m)
        g.req(m, {"ids": "foo"}, "%s-bad-ids" % m)
        g.req(m, None, "%s-noparams" % m)
        g.req("torrent_get", dict(qpos), "queue-after-%s-all" % m)
    # ---- bandwidth groups --------------------------------------------------------------------
    g.req("group_get", None, "group_get-none-yet")
    g.req("group_set", {"name": "g1", "speed_limit_down": 100, "speed_limit_down_enabled": True, "speed_limit_up": 50,
                        "speed_limit_up_enabled": True, "honors_session_limits": False}, "group_set-g1")
    g.req("group_set", {"name": "g2"}, "group_set-g2-defaults")
    g.req("group_set", {"name": "g1", "speed_limit_down": 7}, "group_set-g1-update")
    g.req("group_get", None, "group_get-all")
    g.req("group_get", {"name": "g1"}, "group_get-name")
    g.req("group_get", {"name": ["g1", "g2"]}, "group_get-name-list")
    g.req("group_get", {"name": ["g1", "nope"]}, "group_get-name-list-one-missing")
    g.req("group_get", {"name": "nope"}, "group_get-nonexistent")
    g.req("group_get", {"name": 5}, "group_get-name-int")
    g.req("group_get", {"name": [5]}, "group_get-name-list-int")
    g.req("group_get", {"name": ""}, "group_get-name-empty")
    g.req("group_set", None, "group_set-noparams")
    g.req("group_set", {}, "group_set-empty")
    g.req("group_set", {"name": 5}, "group_set-name-int")
    g.req("group_set", {"name": ""}, "group_set-name-empty")
    g.req("group_set", {"name": "g3", "speed_limit_down": "x"}, "group_set-limit-string")
    g.req("group_set", {"name": "g3", "speed_limit_up": -5}, "group_set-limit-neg")
    g.req("group_set", {"name": "g3", "speed_limit_down_enabled": "x"}, "group_set-enabled-string")
    g.req("group_set", {"name": "g3", "honors_session_limits": 5}, "group_set-honors-int")
    g.req("group_set", {"name": "g3", "unknown_key": 5}, "group_set-unknown-key")
    g.req("group_get", None, "group_get-all-after")
    g.req("torrent_set", {"ids": [1, 2], "group": "g1"}, "torrent_set-group-g1")
    g.req("torrent_get", {"ids": [1, 2], "fields": ["id", "group", "honors_session_limits"]}, "torrent_get-group")
    g.req("torrent_set", {"ids": [3], "group": "g-new-implicit"}, "torrent_set-group-new")
    g.req("group_get", None, "group_get-after-implicit")
    # ---- free-space --------------------------------------------------------------------------
    for p, tag in (("/dl", "dl"), ("/", "root"), ("/nonexistent/dir", "nonexistent"), ("relative/dir", "relative"),
                   ("", "empty"), ("/dl/multi", "dir-with-torrent"), ("/dl/multi/a.txt", "a-file"), ("/proc", "proc"),
                   ("/dl/../dl", "dotdot"), ("/äö", "unicode-missing")):
        g.req("free_space", {"path": p}, "free_space-%s" % tag)
    g.req("free_space", {"path": 5}, "free_space-int")
    g.req("free_space", {}, "free_space-nopath")
    g.req("free_space", None, "free_space-noparams")
    g.req("free_space", {"path": ["/dl"]}, "free_space-array")
    # ---- set-location / rename-path ----------------------------------------------------------
    g.req("torrent_set_location", {"ids": [8], "location": "/dl/moved", "move": True}, "set_location-move", settle=True)
    g.req("torrent_get", {"ids": [8], "fields": ["id", "download_dir", "status", "percent_done", "error", "error_string"]}, "after-set_location-move")
    g.req("torrent_set_location", {"ids": [8], "location": "/dl", "move": False}, "set_location-nomove-back", settle=True)
    g.req("torrent_get", {"ids": [8], "fields": ["id", "download_dir", "status", "percent_done", "error", "error_string"]}, "after-set_location-nomove")
    g.req("torrent_set_location", {"ids": [8], "location": "/dl"}, "set_location-move-default", settle=True)
    g.req("torrent_set_location", {"ids": [8], "location": "relative"}, "set_location-relative")
    g.req("torrent_set_location", {"ids": [8]}, "set_location-nolocation")
    g.req("torrent_set_location", {"ids": [8], "location": 5}, "set_location-location-int")
    g.req("torrent_set_location", {"ids": [8], "location": "/dl", "move": "x"}, "set_location-move-string")
    g.req("torrent_set_location", {"ids": [999], "location": "/dl"}, "set_location-nonexistent")
    g.req("torrent_set_location", {"location": "/dl2"}, "set_location-ids-omitted-all", settle=True)
    g.req("torrent_set_location", {"ids": [1], "location": "/proc/nope"}, "set_location-unwritable", settle=True)
    g.req("torrent_get", {"fields": ["id", "download_dir", "status", "error", "error_string"]}, "after-set_location-all")
    g.req("torrent_set_location", {"ids": [1, 3, 7], "location": "/dl", "move": False}, "set_location-restore-search", settle=True)
    g.req("torrent_get", {"fields": ["id", "download_dir", "status", "percent_done", "error"]}, "after-set_location-restore")
    g.req("torrent_rename_path", {"ids": [1], "path": "multi/a.txt", "name": "a-renamed.txt"}, "rename_path-file", settle=True)
    g.req("torrent_get", {"ids": [1], "fields": ["id", "name", "files", "file_stats"]}, "after-rename-file")
    g.req("torrent_rename_path", {"ids": [1], "path": "multi", "name": "multi-renamed"}, "rename_path-root", settle=True)
    g.req("torrent_get", {"ids": [1], "fields": ["id", "name", "files", "download_dir", "status"]}, "after-rename-root")
    g.req("torrent_rename_path", {"ids": [1], "path": "multi-renamed/sub", "name": "sub2"}, "rename_path-subdir", settle=True)
    g.req("torrent_rename_path", {"ids": [1], "path": "multi-renamed/sub2/b.bin", "name": "x/y"}, "rename_path-slash")
    g.req("torrent_rename_path", {"ids": [1], "path": "multi-renamed/nonexistent", "name": "z"}, "rename_path-nonexistent")
    g.req("torrent_rename_path", {"ids": [1], "path": "multi-renamed/a-renamed.txt", "name": "multi-renamed/sub2"}, "rename_path-collision")
    g.req("torrent_rename_path", {"ids": [1], "path": "multi-renamed", "name": ""}, "rename_path-empty-name")
    g.req("torrent_rename_path", {"ids": [1], "path": "multi-renamed", "name": ".."}, "rename_path-dotdot")
    g.req("torrent_rename_path", {"ids": [1, 2], "path": "x", "name": "y"}, "rename_path-two-ids")
    g.req("torrent_rename_path", {"ids": [999], "path": "x", "name": "y"}, "rename_path-nonexistent-id")
    g.req("torrent_rename_path", {"path": "x", "name": "y"}, "rename_path-no-ids")
    g.req("torrent_rename_path", {"ids": [1], "name": "y"}, "rename_path-no-path")
    g.req("torrent_rename_path", {"ids": [1], "path": "multi-renamed"}, "rename_path-no-name")
    g.req("torrent_rename_path", {"ids": [1], "path": 5, "name": "y"}, "rename_path-path-int")
    g.req("torrent_rename_path", {"ids": [7], "path": "rust", "name": "rust2"}, "rename_path-rust-created", settle=True)
    g.req("torrent_rename_path", {"ids": [2], "path": "single.bin", "name": "single2.bin"}, "rename_path-single-file", settle=True)
    g.req("torrent_get", {"fields": ["id", "name", "files"]}, "after-renames-all")
    # ---- verify of a partially-corrupt copy via remove + re-add ------------------------------
    g.req("torrent_get", {"ids": "recently_active", "fields": ["id"]}, "recently-active-before-remove")
    g.req("torrent_remove", {"ids": [9]}, "remove-magnet-keep")
    g.req("torrent_get", {"ids": "recently_active", "fields": ["id", "name"]}, "recently-active-after-remove")
    g.req("torrent_remove", {"ids": [999]}, "remove-nonexistent")
    g.req("torrent_remove", {"ids": "foo"}, "remove-bad-ids")
    g.req("torrent_remove", {"ids": [6], "delete_local_data": "x"}, "remove-delete-string")
    g.req("torrent_remove", {"ids": [6], "delete_local_data": False}, "remove-id6-keep")
    g.req("torrent_remove", {"ids": [7], "delete_local_data": True}, "remove-id7-delete-data", settle=True)
    g.req("torrent_get", {"ids": "recently_active", "fields": ["id", "name"]}, "recently-active-after-remove2")
    g.req("torrent_remove", {"ids": ["@hash:big"], "delete_local_data": True}, "remove-big-hash-delete")
    g.req("torrent_remove", {"ids": [1]}, "remove-multi-keep-data", settle=True)
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": "/dl/partial"}, "add-multi-partial-data", settle=True)
    g.req("torrent_get", {"fields": ["id", "name", "status", "percent_done", "have_valid", "have_unchecked", "left_until_done", "pieces", "corrupt_ever", "download_dir"]},
          "partial-data-state")
    g.req("torrent_verify", {"ids": "@hash:multi"}, "verify-partial", settle=True)
    g.req("torrent_get", {"fields": ["id", "status", "percent_done", "have_valid", "pieces", "recheck_progress"]}, "verify-partial-state")
    g.req("torrent_start", {"ids": "@hash:multi"}, "start-partial", settle=True)
    g.req("torrent_get", {"fields": ["id", "status", "percent_done", "left_until_done", "error_string", "tracker_stats", "availability"]}, "partial-started")
    g.req("torrent_get", {"ids": [5], "fields": ["id", "files", "file_stats", "priorities", "wanted"]}, "uni-files")
    g.req("session_stats", None, "session_stats-with-torrents")
    g.req("session_get", {"fields": ["download_dir_free_space", "blocklist_size", "units"]}, "session_get-with-torrents")
    # ---- blocklist / port-test ---------------------------------------------------------------
    g.req("blocklist_update", None, "blocklist_update")
    g.req("blocklist_update", {"x": 1}, "blocklist_update-params")
    g.req("port_test", None, "port_test")
    g.req("port_test", {"ip_protocol": "ipv4"}, "port_test-ipv4")
    g.req("port_test", {"ip_protocol": "ipv6"}, "port_test-ipv6")
    g.req("port_test", {"ip_protocol": "ipv5"}, "port_test-invalid-protocol")
    g.req("port_test", {"ip_protocol": 4}, "port_test-protocol-int")
    g.req("session_get", {"fields": ["blocklist_size", "blocklist_url", "blocklist_enabled"]}, "session_get-after-blocklist-update")
    # ---- remove all, then close --------------------------------------------------------------
    g.req("torrent_remove", {"delete_local_data": False}, "remove-all", settle=True)
    g.req("torrent_get", {"fields": ["id"]}, "torrent_get-after-remove-all")
    g.req("torrent_get", {"ids": "recently_active", "fields": ["id"]}, "recently-active-after-remove-all")
    g.req("session_stats", None, "session_stats-end")
    g.req("session_close", None, "session_close")
    g.await_gone(40)
    g.req("session_get", {"fields": ["version"]}, "session_get-after-close", timeout=4)
    return g


def group_add():
    """torrent_add variants; several 'invalid' parameters are accepted, so this runs on its own daemon pair"""
    g = G("add")
    g.req("torrent_add", None, "add-noparams")
    g.req("torrent_add", {}, "add-empty")
    g.req("torrent_add", {"filename": "/data/torrents/nonexistent.torrent"}, "add-missing-file")
    g.req("torrent_add", {"filename": "@file:garbage"}, "add-garbage-file")
    g.req("torrent_add", {"filename": "@file:empty"}, "add-empty-file")
    g.req("torrent_add", {"filename": "@file:truncated"}, "add-truncated-file")
    g.req("torrent_add", {"metainfo": "!!!not base64!!!"}, "add-bad-base64")
    g.req("torrent_add", {"metainfo": "aGVsbG8gd29ybGQ="}, "add-metainfo-not-torrent")
    g.req("torrent_add", {"metainfo": ""}, "add-metainfo-empty")
    g.req("torrent_add", {"metainfo": 5}, "add-metainfo-int")
    g.req("torrent_add", {"filename": 5}, "add-filename-int")
    g.req("torrent_add", {"filename": ""}, "add-filename-empty")
    g.req("torrent_add", {"filename": "magnet:?xt=urn:btih:notahash"}, "add-magnet-bad")
    g.req("torrent_add", {"filename": "magnet:"}, "add-magnet-empty")
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": "relative/path"}, "add-relative-download-dir")
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": 5}, "add-download-dir-int")
    g.req("torrent_add", {"filename": "@file:multi", "paused": "yes"}, "add-paused-string")
    g.req("torrent_add", {"filename": "@file:multi", "labels": ["a,b"]}, "add-labels-comma")
    g.req("torrent_add", {"filename": "@file:multi", "labels": [5]}, "add-labels-int")
    g.req("torrent_add", {"filename": "@file:multi", "labels": "x"}, "add-labels-string")
    g.req("torrent_add", {"filename": "@file:multi", "bandwidth_priority": 5}, "add-bandwidth-priority-bad")
    g.req("torrent_add", {"filename": "@file:multi", "peer_limit": -3}, "add-peer-limit-neg")
    g.req("torrent_add", {"filename": "@file:multi", "files_wanted": [99]}, "add-files-wanted-oor")
    g.req("torrent_add", {"filename": "@file:multi", "cookies": "a=b; c=d"}, "add-cookies-noop")
    g.req("torrent_add", {"filename": "@file:multi", "metainfo": "@b64:multi", "download_dir": "/dl"}, "add-both-filename-metainfo")
    g.req("torrent_add", {"filename": "http://rd-fetch.invalid/x.torrent"}, "add-url-unreachable", settle=True)
    g.req("torrent_add", {"filename": "ftp://rd-fetch.invalid/x.torrent"}, "add-url-ftp")
    g.settle()
    g.req("torrent_get", {"fields": TORRENT_FIELDS}, "torrent_get-after-adds-all-fields")
    g.req("session_stats", None, "session_stats-after-adds")
    return g


# ---------------------------------------------------------------------------------------------
# group: protocol (rpc-test.cc seeds, JSON-RPC envelope, legacy envelope)
# ---------------------------------------------------------------------------------------------
def group_protocol():
    g = G("protocol")
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": "/dl"}, "setup-add", settle=True)
    # RpcTest.EmptyRequest / NotArrayOrObject
    g.raw("", "EmptyRequest")
    for v in ("12345", "0.5", '"12345"', "null", "true", "false"):
        g.raw(v, "NotArrayOrObject-%s" % v.strip('"'))
    # JsonRpcWrongVersion
    g.body({"jsonrpc": "1.0", "method": "session_stats", "id": 12345}, "JsonRpcWrongVersion")
    g.body({"jsonrpc": 2, "method": "session_stats", "id": 1}, "jsonrpc-version-int")
    g.body({"jsonrpc": "2.0", "method": "session_stats", "id": 1}, "jsonrpc-ok")
    g.body({"jsonrpc": None, "method": "session_stats", "id": 1}, "jsonrpc-null")
    # idSync / idWrongType
    for i, idv in enumerate((12345, 0.5, "12345", None, -7, 1e30, "", "äö")):
        g.body({"jsonrpc": "2.0", "method": "session_stats", "id": idv}, "idSync-%d" % i)
    for i, idv in enumerate(({}, [], True, False)):
        g.body({"jsonrpc": "2.0", "method": "session_stats", "id": idv}, "idWrongType-%d" % i)
    # tagSyncLegacy
    for i, tag in enumerate((12345, 0.5, "12345", None, -1, {}, [], True)):
        g.body({"method": "session-stats", "tag": tag}, "tagSyncLegacy-%d" % i, keep_style=True)
    g.body({"method": "session-stats"}, "legacy-no-tag", keep_style=True)
    g.body({"method": "session-stats", "arguments": {}}, "legacy-empty-arguments", keep_style=True)
    g.body({"method": "session-stats", "arguments": {"a": 1}, "tag": 1}, "legacy-extra-arguments", keep_style=True)
    g.body({"method": "session-stats", "arguments": [], "tag": 1}, "legacy-arguments-array", keep_style=True)
    g.body({"method": "session-stats", "arguments": "x", "tag": 1}, "legacy-arguments-string", keep_style=True)
    # idAsync / tagAsyncLegacy (torrent-rename-path is asynchronous)
    for i, idv in enumerate((12345, 0.5, "12345", None)):
        g.body({"jsonrpc": "2.0", "method": "torrent_rename_path", "id": idv,
                "params": {"ids": [1], "path": "multi/a.txt", "name": "a%d.txt" % i}}, "idAsync-%d" % i, settle=True)
    g.body({"method": "torrent-rename-path", "tag": 12345, "arguments": {"ids": [1], "path": "multi/a3.txt", "name": "t.txt"}},
           "tagAsyncLegacy", keep_style=True, settle=True)
    g.body({"method": "torrent-rename-path", "arguments": {"ids": [1], "path": "multi/t.txt", "name": "u.txt"}},
           "tagAsyncLegacy-notag", keep_style=True, settle=True)
    # notifications (no id): HTTP 204 / empty
    g.body({"jsonrpc": "2.0", "method": "session_stats"}, "NotificationSync")
    g.body({"jsonrpc": "2.0", "method": "torrent_rename_path",
            "params": {"ids": [1], "path": "multi/u.txt", "name": "n.txt"}}, "NotificationAsync", settle=True)
    g.body({"jsonrpc": "2.0", "method": "session_set", "params": {"alt_speed_down": 60}}, "notification-session_set")
    g.body({"jsonrpc": "2.0", "method": "no_such_method"}, "notification-unknown-method")
    g.body({"jsonrpc": "2.0", "method": "session_get", "params": {"fields": ["alt_speed_down"]}, "id": 5}, "after-notification-get")
    # tagNoHandler(+Legacy)
    g.body({"jsonrpc": "2.0", "method": "sdgdhsgg", "id": 12345}, "tagNoHandler")
    g.body({"method": "sdgdhsgg", "tag": 12345}, "tagNoHandlerLegacy", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "", "id": 1}, "method-empty")
    g.body({"jsonrpc": "2.0", "method": 5, "id": 1}, "method-int")
    g.body({"jsonrpc": "2.0", "method": None, "id": 1}, "method-null")
    g.body({"jsonrpc": "2.0", "method": ["session_stats"], "id": 1}, "method-array")
    g.body({"jsonrpc": "2.0", "id": 1}, "method-missing")
    g.body({"jsonrpc": "2.0", "method": "SESSION_STATS", "id": 1}, "method-uppercase")
    g.body({"jsonrpc": "2.0", "method": "session-stats", "id": 1}, "method-kebab-in-jsonrpc")
    g.body({"jsonrpc": "2.0", "method": "sessionStats", "id": 1}, "method-camel-in-jsonrpc")
    g.body({"jsonrpc": "2.0", "method": "session_stats ", "id": 1}, "method-trailing-space")
    g.body({"method": "session_stats", "tag": 1}, "legacy-with-snake-method", keep_style=True)
    g.body({"method": "session-get", "arguments": {"fields": ["alt-speed-down", "altSpeedDown", "alt_speed_down"]}, "tag": 1},
           "legacy-mixed-key-spellings", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "session_get", "params": {"fields": ["alt-speed-down", "altSpeedDown", "alt_speed_down"]},
            "id": 1}, "jsonrpc-mixed-key-spellings")
    g.body({"jsonrpc": "2.0", "method": "torrent_get", "params": {"ids": [1], "fields": ["hashString", "hash-string", "hash_string"]},
            "id": 1}, "jsonrpc-torrent_get-mixed-spellings")
    g.body({"method": "torrent-get", "arguments": {"ids": [1], "fields": ["hashString", "hash-string", "hash_string", "downloadDir", "download-dir", "download_dir"]},
            "tag": 1}, "legacy-torrent-get-mixed-spellings", keep_style=True)
    g.body({"method": "torrent-get", "arguments": {"ids": [1], "fields": ["totalSize", "total_size"]}, "tag": 1}, "legacy-totalSize", keep_style=True)
    g.body({"method": "free-space", "arguments": {"path": "/dl"}, "tag": 1}, "legacy-free-space", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "free_space", "params": {"path": "/dl"}, "id": 1}, "jsonrpc-free_space")
    g.body({"method": "session-set", "arguments": {"encryption": "tolerated"}, "tag": 1}, "legacy-encryption-tolerated", keep_style=True)
    g.body({"method": "session-get", "arguments": {"fields": ["encryption"]}, "tag": 1}, "legacy-encryption-get", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "session_get", "params": {"fields": ["encryption"]}, "id": 1}, "jsonrpc-encryption-get")
    g.body({"jsonrpc": "2.0", "method": "session_set", "params": {"encryption": "allowed"}, "id": 1}, "jsonrpc-encryption-allowed")
    g.body({"jsonrpc": "2.0", "method": "session_set", "params": {"encryption": "tolerated"}, "id": 1}, "jsonrpc-encryption-tolerated")
    g.body({"method": "session-set", "arguments": {"encryption": "allowed"}, "tag": 1}, "legacy-encryption-allowed", keep_style=True)
    g.body({"method": "session-get", "arguments": {"fields": ["encryption"]}, "tag": 1}, "legacy-encryption-get2", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "port_test", "params": {"ip_protocol": "ipv4"}, "id": 1}, "jsonrpc-error-data-shape")
    g.body({"method": "port-test", "arguments": {}, "tag": 1}, "legacy-error-shape", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "torrent_set", "params": {"ids": [1], "labels": ["a,b"]}, "id": 1}, "jsonrpc-invalid-params-shape")
    g.body({"method": "torrent-set", "arguments": {"ids": [1], "labels": ["a,b"]}, "tag": 1}, "legacy-invalid-params-shape", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "torrent_rename_path", "params": {"ids": [1, 2], "path": "a", "name": "b"}, "id": 1}, "jsonrpc-rename-error")
    g.body({"jsonrpc": "2.0", "method": "torrent_add", "params": {"filename": "@file:garbage"}, "id": 1}, "jsonrpc-add-corrupt")
    g.body({"method": "torrent-add", "arguments": {"filename": "@file:garbage"}, "tag": 1}, "legacy-add-corrupt", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "torrent_add", "params": {"filename": "@file:multi", "download_dir": "/dl"}, "id": 1}, "jsonrpc-add-duplicate")
    g.body({"method": "torrent-add", "arguments": {"filename": "@file:multi", "download-dir": "/dl"}, "tag": 1}, "legacy-add-duplicate", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "torrent_add", "params": {"filename": "@file:multi", "download-dir": "/dl"}, "id": 1}, "jsonrpc-add-duplicate-kebab-param")
    # batch (RpcTest.batch and variants)
    batch = [
        {"jsonrpc": "2.0", "method": "session_stats", "id": 12345},
        {"jsonrpc": "2.0", "method": "session_set"},
        {"jsonrpc": "2.0", "method": "session_stats", "id": "12345"},
        {"foo": "boo"},
        1,
        {"jsonrpc": "2.0", "method": "dnfsojnsdkjf", "id": 12345},
        {"jsonrpc": "2.0", "method": "dnfsojnsdkjf"},
        {"method": "session_stats", "tag": 12345},
    ]
    g.body(batch, "RpcTest-batch", keep_style=True)
    g.body([], "batch-empty", keep_style=True)
    g.body([[]], "batch-nested", keep_style=True)
    g.body([{"jsonrpc": "2.0", "method": "session_stats"}, {"jsonrpc": "2.0", "method": "session_stats"}], "batch-all-notifications", keep_style=True)
    g.body([{"jsonrpc": "2.0", "method": "session_get", "params": {"fields": ["version"]}, "id": 1},
            {"jsonrpc": "2.0", "method": "torrent_get", "params": {"ids": [1], "fields": ["id", "name"]}, "id": 2},
            {"jsonrpc": "2.0", "method": "torrent_rename_path", "params": {"ids": [1], "path": "multi/n.txt", "name": "m.txt"}, "id": 3},
            {"jsonrpc": "2.0", "method": "free_space", "params": {"path": "/dl"}, "id": 4}], "batch-mixed-async", keep_style=True)
    g.body([{"method": "session-get", "arguments": {"fields": ["version"]}, "tag": 1},
            {"method": "torrent-get", "arguments": {"ids": [1], "fields": ["id"]}, "tag": 2}], "batch-legacy", keep_style=True)
    g.body([{"method": "session-get", "arguments": {"fields": ["version"]}, "tag": 1},
            {"jsonrpc": "2.0", "method": "session_get", "params": {"fields": ["version"]}, "id": 2}], "batch-mixed-styles", keep_style=True)
    g.body([{"jsonrpc": "2.0", "method": "session_close", "id": 1}][:0], "batch-empty-again", keep_style=True)
    # sessionGet / torrentGet / relativeFreeSpaceError from rpc-test.cc
    g.body({"jsonrpc": "2.0", "method": "session_get", "params": {"fields": ["version", "rpc_version", "rpc_version_semver"]}, "id": 1}, "RpcTest-sessionGet")
    g.body({"jsonrpc": "2.0", "method": "torrent_get", "params": {"fields": ["id", "name", "total_size"], "ids": [1]}, "id": 1}, "RpcTest-torrentGet")
    g.body({"method": "torrent-get", "arguments": {"fields": ["id", "name", "totalSize"], "ids": [1]}, "tag": 1}, "RpcTest-torrentGetLegacy", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "free_space", "params": {"path": "this/is/not/absolute"}, "id": 1}, "RpcTest-relativeFreeSpaceError")
    g.body({"method": "free-space", "arguments": {"path": "this/is/not/absolute"}, "tag": 1}, "RpcTest-relativeFreeSpaceErrorLegacy", keep_style=True)
    g.body({"jsonrpc": "2.0", "method": "free_space", "params": {"path": "/dl"}, "id": 1}, "RpcTest-wellFormedFreeSpace")
    g.body({"method": "free-space", "arguments": {"path": "/dl"}, "tag": 1}, "RpcTest-wellFormedLegacyFreeSpace", keep_style=True)
    return g


# ---------------------------------------------------------------------------------------------
# group: malformed
# ---------------------------------------------------------------------------------------------
def group_malformed():
    g = G("malformed")
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": "/dl"}, "setup-add", settle=True)
    raws = [
        ("empty", ""), ("space", " "), ("open-brace", "{"), ("close-brace", "}"), ("open-bracket", "["), ("garbage", "not json"),
        ("trailing-comma", '{"method":"session_stats",}'), ("single-quotes", "{'method':'session_stats'}"),
        ("unquoted-key", '{method:"session_stats"}'), ("trailing-garbage", '{"method":"session_stats","jsonrpc":"2.0","id":1} xx'),
        ("two-objects", '{"method":"session-stats"}{"method":"session-stats"}'), ("nul-byte", '{"method":"session-stats"}\u0000'),
        ("bom", "﻿" + '{"method":"session-stats"}'), ("comment", '{"method":"session-stats"} // c'),
        ("invalid-utf8-escape", '{"method":"session-stats","tag":"\\ud800"}'), ("bad-escape", '{"method":"session-stats","tag":"\\q"}'),
        ("control-char", '{"method":"session-stats","tag":"a\tb"}'),
        ("nan", '{"jsonrpc":"2.0","method":"session_stats","id":NaN}'), ("infinity", '{"jsonrpc":"2.0","method":"session_stats","id":Infinity}'),
        ("hex-number", '{"jsonrpc":"2.0","method":"session_stats","id":0x10}'), ("leading-zero", '{"jsonrpc":"2.0","method":"session_stats","id":012}'),
        ("plus-number", '{"jsonrpc":"2.0","method":"session_stats","id":+1}'),
        ("number-1e999", '{"jsonrpc":"2.0","method":"session_stats","id":1e999}'),
        ("number-neg-1e999", '{"jsonrpc":"2.0","method":"session_stats","id":-1e999}'),
        ("number-int64-max", '{"jsonrpc":"2.0","method":"session_stats","id":9223372036854775807}'),
        ("number-int64-overflow", '{"jsonrpc":"2.0","method":"session_stats","id":9223372036854775808}'),
        ("number-uint64-max", '{"jsonrpc":"2.0","method":"session_stats","id":18446744073709551615}'),
        ("number-huge-int", '{"jsonrpc":"2.0","method":"session_stats","id":123456789012345678901234567890}'),
        ("number-int64-min", '{"jsonrpc":"2.0","method":"session_stats","id":-9223372036854775808}'),
        ("number-tiny", '{"jsonrpc":"2.0","method":"session_stats","id":1e-400}'),
        ("number-neg-zero", '{"jsonrpc":"2.0","method":"session_stats","id":-0}'),
        ("number-neg-zero-float", '{"jsonrpc":"2.0","method":"session_stats","id":-0.0}'),
        ("number-exp", '{"jsonrpc":"2.0","method":"session_stats","id":1E5}'),
        ("number-frac-exp", '{"jsonrpc":"2.0","method":"session_stats","id":1.5e3}'),
        ("number-17-digits", '{"jsonrpc":"2.0","method":"session_stats","id":0.12345678901234567}'),
        ("number-big-float", '{"jsonrpc":"2.0","method":"session_stats","id":1.7976931348623157e308}'),
        ("number-small-float", '{"jsonrpc":"2.0","method":"session_stats","id":5e-324}'),
        ("number-0.1", '{"jsonrpc":"2.0","method":"session_stats","id":0.1}'),
        ("number-1e22", '{"jsonrpc":"2.0","method":"session_stats","id":1e22}'),
        ("number-1e21-float", '{"jsonrpc":"2.0","method":"session_stats","id":1e21}'),
        ("number-123456789.123456789", '{"jsonrpc":"2.0","method":"session_stats","id":123456789.123456789}'),
        ("number-2^53+1", '{"jsonrpc":"2.0","method":"session_stats","id":9007199254740993}'),
        ("number-2^53+1.0", '{"jsonrpc":"2.0","method":"session_stats","id":9007199254740993.0}'),
        ("string-id-unicode-escape", '{"jsonrpc":"2.0","method":"session_stats","id":"\\u00e4\\ud83d\\ude00"}'),
        ("string-id-long", '{"jsonrpc":"2.0","method":"session_stats","id":"{{repeat:x:100000}}"}'),
        ("method-long", '{"jsonrpc":"2.0","method":"{{repeat:m:100000}}","id":1}'),
        ("deep-array-5000", '{"jsonrpc":"2.0","method":"session_stats","id":1,"params":{{deep_array:5000}}}'),
        ("deep-object-5000", '{"jsonrpc":"2.0","method":"session_stats","id":1,"params":{{deep_object:5000}}}'),
        ("many-keys", '{ {{many_keys:5000}},"method":"session-stats"}'),
        ("duplicate-keys", '{"method":"session-get","method":"session-stats"}'),
        ("duplicate-keys-params", '{"jsonrpc":"2.0","method":"session_get","params":{"fields":["version"],"fields":["rpc_version"]},"id":1}'),
        ("params-null", '{"jsonrpc":"2.0","method":"session_stats","params":null,"id":1}'),
        ("arguments-null", '{"method":"session-stats","arguments":null,"tag":1}'),
        ("both-styles", '{"jsonrpc":"2.0","method":"session_stats","tag":1,"id":2}'),
        ("jsonrpc-with-arguments", '{"jsonrpc":"2.0","method":"session_get","arguments":{"fields":["version"]},"id":2}'),
        ("legacy-with-params", '{"method":"session-get","params":{"fields":["version"]},"tag":2}'),
        ("response-as-request", '{"jsonrpc":"2.0","result":{},"id":1}'),
        ("error-as-request", '{"jsonrpc":"2.0","error":{"code":1,"message":"x"},"id":1}'),
        ("legacy-response-as-request", '{"result":"success","arguments":{},"tag":1}'),
        ("emoji-key", '{"jsonrpc":"2.0","method":"session_get","params":{"fields":["😀"]},"id":1}'),
        ("torrent-get-ids-huge-array", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[{{ids_range:3000}}],"fields":["id"]},"id":1}'),
        ("torrent-get-ids-bigint", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[99999999999999999999999],"fields":["id"]},"id":1}'),
        ("torrent-get-ids-1e999", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[1e999],"fields":["id"]},"id":1}'),
        ("torrent-get-ids-float-int", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[1.0],"fields":["id"]},"id":1}'),
        ("torrent-get-ids-exp", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[1e0],"fields":["id"]},"id":1}'),
        ("session-set-bigint", '{"jsonrpc":"2.0","method":"session_set","params":{"peer_limit_global":99999999999999999999999},"id":1}'),
        ("session-set-int64-min", '{"jsonrpc":"2.0","method":"session_set","params":{"peer_limit_global":-9223372036854775808},"id":1}'),
        ("session-set-1e999", '{"jsonrpc":"2.0","method":"session_set","params":{"alt_speed_down":1e999},"id":1}'),
        ("session-set-float-for-int", '{"jsonrpc":"2.0","method":"session_set","params":{"peer_limit_global":150.0},"id":1}'),
        ("session-set-exp-for-int", '{"jsonrpc":"2.0","method":"session_set","params":{"peer_limit_global":1.5e2},"id":1}'),
        ("session-get-after", '{"jsonrpc":"2.0","method":"session_get","params":{"fields":["peer_limit_global","alt_speed_down"]},"id":1}'),
        ("session-set-ratio-float-int", '{"jsonrpc":"2.0","method":"session_set","params":{"seed_ratio_limit":3},"id":1}'),
        ("session-set-ratio-1e30", '{"jsonrpc":"2.0","method":"session_set","params":{"seed_ratio_limit":1e30},"id":1}'),
        ("session-get-ratio", '{"jsonrpc":"2.0","method":"session_get","params":{"fields":["seed_ratio_limit"]},"id":1}'),
        ("torrent-set-ratio-1e30", '{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[1],"seed_ratio_limit":1e30},"id":1}'),
        ("torrent-get-ratio", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[1],"fields":["seed_ratio_limit","upload_ratio"]},"id":1}'),
        ("torrent-set-ratio-neg-big", '{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[1],"seed_ratio_limit":-1e30},"id":1}'),
        ("torrent-set-ratio-1e999", '{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[1],"seed_ratio_limit":1e999},"id":1}'),
        ("torrent-get-ratio-after", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[1],"fields":["seed_ratio_limit"]},"id":1}'),
        ("torrent-set-ratio-tiny", '{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[1],"seed_ratio_limit":1e-30},"id":1}'),
        ("torrent-get-ratio-tiny", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[1],"fields":["seed_ratio_limit"]},"id":1}'),
        ("torrent-set-ratio-0.1", '{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[1],"seed_ratio_limit":0.1},"id":1}'),
        ("torrent-get-ratio-0.1", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[1],"fields":["seed_ratio_limit"]},"id":1}'),
        ("torrent-set-ratio-17digits", '{"jsonrpc":"2.0","method":"torrent_set","params":{"ids":[1],"seed_ratio_limit":0.30000000000000004},"id":1}'),
        ("torrent-get-ratio-17digits", '{"jsonrpc":"2.0","method":"torrent_get","params":{"ids":[1],"fields":["seed_ratio_limit"]},"id":1}'),
    ]
    for tag, text in raws:
        g.raw(text, tag)
    g.raw('{"jsonrpc":"2.0","method":"torrent_add","params":{"metainfo":"{{b64:single}}","download_dir":"/dl"},"id":1}', "add-single-raw-b64")
    g.raw('{"jsonrpc":"2.0","method":"torrent_add","params":{"metainfo":"{{b64:single}}\\n","download_dir":"/dl"},"id":1}', "add-single-b64-newline")
    g.raw('{"jsonrpc":"2.0","method":"torrent_add","params":{"metainfo":"{{b64:rust-created}}","download_dir":"/dl"},"id":1}', "add-rust-created-b64")
    g.raw('{"jsonrpc":"2.0","method":"torrent_get","params":{"fields":["id","name"]},"id":1}', "get-after-adds")
    return g


# ---------------------------------------------------------------------------------------------
# group: http (transport layer) and auth/whitelist groups
# ---------------------------------------------------------------------------------------------
def group_http():
    g = G("http")
    ses = '{"jsonrpc":"2.0","method":"session_stats","id":1}'
    g.http("POST", "/transmission/rpc", "post-no-session-id", body=ses, sid="none")
    g.http("POST", "/transmission/rpc", "post-bad-session-id", body=ses, sid="bad")
    g.http("POST", "/transmission/rpc", "post-good-session-id", body=ses)
    g.http("GET", "/transmission/rpc", "get-rpc-no-sid", sid="none")
    g.http("GET", "/transmission/rpc", "get-rpc-with-sid")
    g.http("HEAD", "/transmission/rpc", "head-rpc")
    g.http("OPTIONS", "/transmission/rpc", "options-rpc")
    g.http("PUT", "/transmission/rpc", "put-rpc", body=ses)
    g.http("DELETE", "/transmission/rpc", "delete-rpc")
    g.http("POST", "/transmission/rpc/", "post-rpc-trailing-slash", body=ses)
    g.http("POST", "/transmission/rpc?x=1", "post-rpc-query", body=ses)
    g.http("POST", "/transmission/RPC", "post-rpc-uppercase", body=ses)
    g.http("POST", "/transmission/", "post-transmission-root", body=ses)
    g.http("POST", "/rpc", "post-rpc-wrong-prefix", body=ses)
    g.http("GET", "/", "get-root")
    g.http("GET", "/transmission", "get-transmission")
    g.http("GET", "/transmission/", "get-transmission-slash")
    g.http("GET", "/transmission/web", "get-web")
    g.http("GET", "/transmission/web/", "get-web-slash")
    g.http("GET", "/transmission/web/index.html", "get-web-index")
    g.http("GET", "/transmission/web/../rpc", "get-web-dotdot")
    g.http("GET", "/transmission/web/%2e%2e/%2e%2e/etc/passwd", "get-web-traversal-encoded")
    g.http("GET", "/transmission/web/nonexistent.js", "get-web-nonexistent")
    g.http("GET", "/transmission/foo", "get-transmission-foo")
    g.http("GET", "/nonexistent", "get-nonexistent")
    g.http("GET", "/favicon.ico", "get-favicon")
    g.http("GET", "/transmission/upload", "get-upload")
    g.http("POST", "/transmission/upload", "post-upload", body="x")
    g.http("POST", "/transmission/rpc", "post-gzip-accepted", headers={"Accept-Encoding": "gzip"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-deflate-accepted", headers={"Accept-Encoding": "deflate"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-identity", headers={"Accept-Encoding": "identity"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-gzip-torrent-get", headers={"Accept-Encoding": "gzip, deflate, br"},
           body='{"jsonrpc":"2.0","method":"session_get","id":1}')
    g.http("POST", "/transmission/rpc", "post-content-type-text", headers={"Content-Type": "text/plain"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-content-type-form", headers={"Content-Type": "application/x-www-form-urlencoded"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-empty-body", body="")
    g.http("POST", "/transmission/rpc", "post-origin-header", headers={"Origin": "http://evil.example"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-x-requested-with", headers={"X-Requested-With": "XMLHttpRequest"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-host-ip", headers={"Host": "10.1.2.3:9091"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-host-evil", headers={"Host": "evil.example"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-host-localhost", headers={"Host": "localhost"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-host-ipv6", headers={"Host": "[::1]:9091"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-session-id-lowercase-header", headers={"x-transmission-session-id": "zzz"}, body=ses, sid="none")
    g.http("POST", "/transmission/rpc", "post-expect-100", headers={"Expect": "100-continue"}, body=ses)
    g.http("POST", "/transmission/rpc", "post-http-trace-method-like", headers={"X-HTTP-Method-Override": "GET"}, body=ses)
    g.http("GET", "/transmission/rpc?foo=bar", "get-rpc-query")
    g.http("GET", "/transmission/rpc/", "get-rpc-slash")
    g.http("GET", "/transmission/web/?x=1", "get-web-query")
    return g


def group_auth():
    g = G("auth")
    ses = '{"jsonrpc":"2.0","method":"session_get","params":{"fields":["version"]},"id":1}'
    import base64
    b = lambda s: {"Authorization": "Basic " + base64.b64encode(s.encode()).decode()}
    g.http("POST", "/transmission/rpc", "no-auth", body=ses, sid="none")
    g.http("POST", "/transmission/rpc", "no-auth-with-sid", body=ses)
    g.http("POST", "/transmission/rpc", "good-auth-no-sid", headers=b("alice:secret"), body=ses, sid="none")
    g.http("POST", "/transmission/rpc", "good-auth", headers=b("alice:secret"), body=ses)
    g.http("POST", "/transmission/rpc", "wrong-password", headers=b("alice:nope"), body=ses)
    g.http("POST", "/transmission/rpc", "wrong-user", headers=b("bob:secret"), body=ses)
    g.http("POST", "/transmission/rpc", "empty-credentials", headers=b(":"), body=ses)
    g.http("POST", "/transmission/rpc", "no-colon", headers=b("alice"), body=ses)
    g.http("POST", "/transmission/rpc", "password-with-colon", headers=b("alice:sec:ret"), body=ses)
    g.http("POST", "/transmission/rpc", "bad-base64", headers={"Authorization": "Basic !!!"}, body=ses)
    g.http("POST", "/transmission/rpc", "bearer", headers={"Authorization": "Bearer abc"}, body=ses)
    g.http("POST", "/transmission/rpc", "lowercase-basic", headers={"Authorization": "basic " + base64.b64encode(b"alice:secret").decode()}, body=ses)
    g.http("GET", "/transmission/web/", "web-no-auth")
    g.http("GET", "/transmission/web/", "web-auth", headers=b("alice:secret"))
    for i in range(6):
        g.http("POST", "/transmission/rpc", "brute-force-%d" % i, headers=b("alice:wrong%d" % i), body=ses)
    g.http("POST", "/transmission/rpc", "good-auth-after-brute-force", headers=b("alice:secret"), body=ses)
    return g


def group_hostwl():
    g = G("hostwl")
    ses = '{"jsonrpc":"2.0","method":"session_get","params":{"fields":["version"]},"id":1}'
    for host in ("localhost", "localhost.", "localhost:9091", "127.0.0.1", "10.2.3.4:9091", "[::1]", "[::1]:9091",
                 "rd-allowed.example", "RD-ALLOWED.example", "sub.rd-allowed.example", ".rd-allowed.example", "evil.example",
                 "evil.example:9091", "", "rd-allowed.example.", "rd-allowed.example:80"):
        g.http("POST", "/transmission/rpc", "host-%s" % (host or "empty"), headers={"Host": host}, body=ses)
    g.http("POST", "/transmission/rpc", "no-host-header", headers={}, body=ses)
    g.http("GET", "/transmission/web/", "web-host-evil", headers={"Host": "evil.example"})
    g.req("session_set", {}, "session_set-noop")
    return g


def group_ipwl():
    g = G("ipwl")
    ses = '{"jsonrpc":"2.0","method":"session_get","params":{"fields":["version"]},"id":1}'
    g.http("POST", "/transmission/rpc", "ip-not-whitelisted", body=ses, sid="none")
    g.http("POST", "/transmission/rpc", "ip-not-whitelisted-with-sid", body=ses)
    g.http("GET", "/transmission/web/", "web-not-whitelisted")
    return g


# ---------------------------------------------------------------------------------------------
# D-163(a) groups: huge doubles through RPC into benc resume / json settings files
# ---------------------------------------------------------------------------------------------
def group_d163(name, big, via, trigger):
    g = G(name)
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": "/dl"}, "setup-add", settle=True)
    g.req("torrent_get", {"ids": [1], "fields": ["id", "seed_ratio_limit", "seed_ratio_mode", "status"]}, "before")
    if via == "torrent_set":
        g.body({"jsonrpc": "2.0", "method": "torrent_set", "params": {"ids": [1], "seed_ratio_limit": big, "seed_ratio_mode": 1}, "id": 7},
               "torrent_set-seed_ratio_limit", note="D-163(a)")
        g.req("torrent_get", {"ids": [1], "fields": ["id", "seed_ratio_limit", "seed_ratio_mode"]}, "get-after-set")
    else:
        g.body({"jsonrpc": "2.0", "method": "session_set", "params": {"seed_ratio_limit": big, "seed_ratio_limited": True}, "id": 7},
               "session_set-seed_ratio_limit", note="D-163(a)")
        g.req("session_get", {"fields": ["seed_ratio_limit", "seed_ratio_limited"]}, "get-after-set")
        g.req("torrent_get", {"ids": [1], "fields": ["id", "seed_ratio_limit", "seed_ratio_mode"]}, "torrent-after-session-set")
    g.sleep(1.0)
    g.req("session_stats", None, "alive-before-trigger")
    if trigger == "stop":
        g.req("torrent_stop", {"ids": [1]}, "trigger-torrent_stop", settle=True)
        g.sleep(1.0)
        g.req("torrent_get", {"ids": [1], "fields": ["id", "seed_ratio_limit", "status"]}, "alive-after-stop")
        g.req("torrent_start", {"ids": [1]}, "trigger-torrent_start", settle=True)
    else:
        g.req("session_close", None, "trigger-session_close")
        g.await_gone(40)
    g.sleep(1.0)
    g.req("session_get", {"fields": ["version"]}, "alive-at-end")
    return g


def group_d163_pre():
    g = G("d163pre")
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": "/dl"}, "setup-add", settle=True)
    for v in (1e20, 1e30, 1e40, 1e50, 1e56):
        g.req("torrent_set", {"ids": [1], "seed_ratio_limit": v, "seed_ratio_mode": 1}, "torrent_set-%g" % v)
        g.req("torrent_get", {"ids": [1], "fields": ["seed_ratio_limit"]}, "torrent_get-%g" % v)
        g.req("session_set", {"seed_ratio_limit": v}, "session_set-%g" % v)
        g.req("session_get", {"fields": ["seed_ratio_limit"]}, "session_get-%g" % v)
        g.req("torrent_stop", {"ids": [1]}, "torrent_stop-%g" % v, settle=True)
        g.req("torrent_start", {"ids": [1]}, "torrent_start-%g" % v, settle=True)
    g.req("session_close", None, "session_close")
    return g


def group_hang(name, value):
    g = G(name)
    g.req("session_get", {"fields": ["alt_speed_time_begin", "alt_speed_time_end"]}, "before")
    g.req("session_set", {"alt_speed_time_end": value}, "session_set-alt_speed_time_end", timeout=8, note="upstream hang probe")
    g.req("session_get", {"fields": ["alt_speed_time_end"]}, "session_get-after", timeout=4)
    g.req("session_stats", None, "session_stats-after", timeout=4)
    return g


def group_tracker_timing():
    """announce/scrape bookkeeping over time against unresolvable trackers (timing-sensitive fields)"""
    g = G("tracker-timing")
    f = ["id", "status", "error", "error_string", "tracker_stats", "trackers", "peers_connected", "manual_announce_time"]
    g.req("torrent_add", {"filename": "@file:multi", "download_dir": "/dl"}, "add-multi", settle=True)
    g.req("torrent_add", {"filename": "@file:web", "download_dir": "/dl2"}, "add-web-downloading")
    g.req("torrent_add", {"filename": "@file:single", "download_dir": "/dl", "paused": True}, "add-single-paused")
    for i, s in enumerate((0.5, 1.5, 3, 5, 10)):
        g.sleep(s)
        g.req("torrent_get", {"fields": f}, "tracker-state-%d" % i)
    g.req("torrent_reannounce", {"ids": [1, 2]}, "reannounce")
    for i, s in enumerate((0.5, 2, 5)):
        g.sleep(s)
        g.req("torrent_get", {"fields": f}, "tracker-state-after-reannounce-%d" % i)
    g.req("torrent_stop", {"ids": [1]}, "stop-1")
    g.sleep(3)
    g.req("torrent_get", {"fields": f}, "tracker-state-after-stop")
    return g


def group_close(name, adds, pre=None):
    """session_close with the given torrents: how long until each daemon has gone away"""
    g = G(name)
    for tag, params in adds:
        g.req("torrent_add", params, tag, settle=True)
    for m, p in (pre or []):
        g.req(m, p, "pre-" + m, settle=True)
    g.sleep(1.0)
    g.req("session_close", None, "session_close")
    g.await_gone(60)
    return g


def group_assert(name, setup_torrent, steps):
    """requests that trip a debug-only TR_ASSERT of the Rust debug build (the reference is -DNDEBUG); one daemon pair each"""
    g = G(name)
    if setup_torrent:
        g.req("torrent_add", {"filename": "@file:multi", "download_dir": "/dl"}, "setup-add", settle=True)
    for kind, tag, x in steps:
        if kind == "raw":
            g.raw(x, tag, timeout=6)
        else:
            g.req(kind, x, tag, timeout=6)
        g.sleep(0.3)
    g.req("session_stats", None, "alive-check", timeout=4)
    return g


def group_deep():
    g = G("deep")
    for n in (20000, 100000, 1000000):
        g.raw("{{deep_array:%d}}" % n, "deep-array-%d" % n)
        g.raw("{{deep_object:%d}}" % n, "deep-object-%d" % n)
        g.raw('{"jsonrpc":"2.0","method":"session_stats","id":1}', "alive-after-%d" % n)
    return g


# ---------------------------------------------------------------------------------------------
def main():
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, "legacy_keys.json"), "w") as f:
        json.dump(legacy_map(), f, indent=0, sort_keys=True)
    manifest = []

    def add(g, style, desc, settings=None, crash_expected=False):
        bodies = [l["body"] for l in g.lines if "body" in l]
        closes = any(isinstance(b, dict) and b.get("method") == "session_close" for b in bodies)
        manifest.append({"group": g.name, "file": g.write(), "style": style, "description": desc,
                         "settings": settings or {}, "crash_probe": crash_expected, "closes": closes})

    add(group_add(), "jsonrpc", "torrent_add variants (valid and invalid parameters)")
    m = group_main()
    add(m, "jsonrpc", "every method, JSON-RPC 2.0 style")
    manifest.append({"group": "main-legacy", "file": "main.jsonl", "style": "legacy",
                     "description": "the same sequence converted to the legacy (kebab/camel) style", "settings": {},
                     "crash_probe": False, "closes": True})
    add(group_protocol(), "jsonrpc", "rpc-test.cc seeds, envelope handling, batches, notifications, key spellings")
    add(group_malformed(), "jsonrpc", "malformed JSON, wrong types, huge numbers, number formatting")
    add(group_http(), "jsonrpc", "HTTP transport layer: handshake, methods, paths, headers, host header")
    add(group_auth(), "jsonrpc", "Basic authentication + anti-brute-force",
        {"rpc-authentication-required": True, "rpc-username": "alice", "rpc-password": "secret",
         "anti-brute-force-enabled": True, "anti-brute-force-threshold": 3})
    add(group_hostwl(), "jsonrpc", "RPC host whitelist (DNS rebinding protection)",
        {"rpc-host-whitelist-enabled": True, "rpc-host-whitelist": "rd-allowed.example,*.rd-allowed.example"})
    add(group_ipwl(), "jsonrpc", "RPC IP whitelist", {"rpc-whitelist-enabled": True, "rpc-whitelist": "127.0.0.1"})
    add(group_d163_pre(), "jsonrpc", "D-163(a) below the overflow threshold (1e20..1e56)")
    for big, tag in ((1e57, "1e57"), (1e100, "1e100"), (1e308, "1e308")):
        for via in ("torrent_set", "session_set"):
            for trig in ("stop", "close"):
                name = "d163-%s-%s-%s" % (via.split("_")[0], tag, trig)
                add(group_d163(name, big, via, trig), "jsonrpc", "D-163(a): %s seed_ratio_limit=%s, trigger %s" % (via, tag, trig),
                    crash_expected=True)
    for v in (-1, -60):
        add(group_hang("hang-alt_speed_time_end%d" % v, v), "jsonrpc", "session_set alt_speed_time_end=%d (upstream hang probe)" % v,
            crash_expected=True)
    add(group_tracker_timing(), "jsonrpc", "tracker announce/scrape state over time (timing-sensitive)")
    cl = [("close-none", [], None),
          ("close-udp", [("add-single-udp", {"filename": "@file:single", "download_dir": "/dl"})], None),
          ("close-http", [("add-priv-http", {"filename": "@file:priv", "download_dir": "/dl"})], None),
          ("close-http-udp", [("add-multi-http-udp", {"filename": "@file:multi", "download_dir": "/dl"})], None),
          ("close-udp-paused", [("add-single-paused", {"filename": "@file:single", "download_dir": "/dl", "paused": True})], None),
          ("close-udp-stopped", [("add-single", {"filename": "@file:single", "download_dir": "/dl"})], [("torrent_stop", {"ids": [1]})]),
          ("close-magnet", [("add-magnet", {"filename": MAGNET1})], None)]
    for name, adds, pre in cl:
        add(group_close(name, adds, pre), "jsonrpc", "session_close shutdown timing: " + name)
    probes = [
        ("assert-abf-threshold", False, [("session_set", "probe-abf-neg1", {"anti_brute_force_threshold": -1}),
                                          ("session_set", "probe-abf-zero", {"anti_brute_force_threshold": 0})]),
        ("assert-stalled-minutes", False, [("session_set", "probe-stalled-neg1", {"queue_stalled_minutes": -1}),
                                            ("session_set", "probe-stalled-zero", {"queue_stalled_minutes": 0})]),
        ("assert-seed-idle-mode", True, [("torrent_set", "probe-idle-mode-3", {"ids": [1], "seed_idle_mode": 3}),
                                          ("torrent_set", "probe-idle-mode-neg1", {"ids": [1], "seed_idle_mode": -1})]),
        ("assert-seed-ratio-mode", True, [("torrent_set", "probe-ratio-mode-3", {"ids": [1], "seed_ratio_mode": 3}),
                                           ("torrent_set", "probe-ratio-mode-neg1", {"ids": [1], "seed_ratio_mode": -1})]),
        ("assert-dup-keys", False, [("raw", "probe-dup-keys", '{"method":"session-get","method":"session-stats"}'),
                                     ("raw", "probe-dup-keys-nested", '{"jsonrpc":"2.0","method":"session_get","params":{"fields":["version"],"fields":["rpc_version"]},"id":1}')]),
    ]
    for name, st, steps in probes:
        add(group_assert(name, st, steps), "jsonrpc", "debug-assert probe: " + name, crash_expected=True)
    add(group_deep(), "jsonrpc", "deeply nested JSON (stack depth)", crash_expected=True)
    # transmission-remote capture, if present
    if os.path.exists(os.path.join(OUT, "remote.jsonl")):
        manifest.append({"group": "remote", "file": "remote.jsonl", "style": "legacy",
                         "description": "requests captured from transmission-remote (reference build)", "settings": {},
                         "crash_probe": False, "closes": True, "keep_style": True})
    with open(os.path.join(OUT, "manifest.json"), "w") as f:
        json.dump(manifest, f, indent=1)
    tot = 0
    for e in manifest:
        n = sum(1 for l in open(os.path.join(OUT, e["file"])) if '"op"' not in l)
        tot += n
        print("%-28s %5d requests" % (e["group"], n))
    print("total", tot)


if __name__ == "__main__":
    main()
