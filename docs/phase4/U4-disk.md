# Phase 4 U4: on-disk compatibility (reference C++ daemon vs Rust daemon)

Run 2026-11-15, host macOS, Docker 29.4.0, both images aarch64, Rust daemon = release build of HEAD (`target/linux/release`). Tool input for the coordinator: this file, `ci-logs/disk-compat-p4.log` (full per-file and per-view result), `ci-logs/disk-compat-p4-results.json` (same, machine-readable), and the kept run directories under `target/disk-compat/` (config dirs, `/dl` snapshots, raw RPC views, daemon logs, exit states).

## 1. Result

- **Class A (Rust bug): 0.** Every difference between the two implementations, in both directions, round trips and cold cases, is explained (class B) or is a volatile field.
- Both directions pass: a config dir written by the reference loads in Rust and gives the same RPC view as the reference gives; a config dir written by Rust loads in the reference likewise. Rewriting the same input directory with the reference and with Rust gives **byte-identical** files (24 of 24, for both inputs; `stats.json` identical or differing only in `seconds-active`).
- The two implementations, driven through the same scenario on fresh config dirs, write the same 24 files with the same names; 14 are byte-identical, the other 10 (9 resume files, `stats.json`) differ only in clock fields (`added-date`, `activity-date`, `done-date`, `seeding/downloading-time-seconds`, `seconds-active`); `settings.json` is byte-identical except for the salted `rpc-password` (same format; not shown as different because the salt is random: both sides matched `{<40 hex><8 salt>`).
- Round trips (reference -> Rust -> reference, Rust -> reference -> Rust) reproduce the first RPC view; the only differences are the shared group-limit loss of section 5 (D1).
- Not covered (limits): no peers on the isolated network, so downloaded/uploaded byte counters stay 0 and `files-added` stays 0 in `stats.json` in both daemons; no DHT (`dht.dat` is never written; DHT is off by rule); the `.part` file naming is not exercised (`rename-partial-files` is set to false, non-default); `session_close` as stop path is covered by U3, here the stop is SIGTERM (`docker stop`, exit 0, "Closing transmission session... done." on every run).

## 2. How to run

```
scripts/disk-compat.sh all        # prep A B C cold compare, about 6 minutes: run it with a tool-call timeout of 600000 ms
scripts/disk-compat.sh prep|A|B|C|cold|compare   # single stages (each under 10 minutes)
BUILD=1 scripts/disk-compat.sh ... # build the Rust release daemon first
STOP_TIMEOUT=60 ...                # seconds `docker stop` waits for the clean exit (default 40)
```

Needs `target/linux/release/transmission-daemon` (`scripts/dev.sh cargo build --release -p daemon -p utils`). Fixtures come from `tools/rpcdiff/gen_fixtures.py` (written to `target/disk-compat/data`). Everything runs on one Docker network created with `--internal` (verified with `docker network inspect`); DHT, LPD, PEX, port forwarding and uTP are off; trackers are `*.invalid`; torrents are locally generated.

Files: `scripts/disk-compat.sh` (orchestration: one container per daemon run, config dir and `/dl` copied in with `docker cp`, stop by SIGTERM, config dir and `/dl` copied out), `tools/diskcompat/scenario.py` (the RPC driver; reuses `tools/rpcdiff/rpcdiff.py` for HTTP, the 409 handshake and `settle`), `tools/diskcompat/compare.py` (benc/JSON decoded comparison, byte comparison, view comparison with the U3 `Differ` and normalisation table), `tools/diskcompat/settings-initial.json`. `tools/diskcompat` was added to the `exclude` list of the workspace `Cargo.toml` (no crate there, same as `tools/rpcdiff`).

## 3. Scenario (stage A, identical RPC sequence on both daemons, 85 calls, 0 failures)

Initial `settings.json` (keys no RPC can set, all non-default): `announce-ip`/`-enabled`, `message-level` 3, `peer-congestion-algorithm` lp, `peer-port-random-low/-high`, `peer-socket-tos` lowcost, `preallocation` 2, `proxy-url`, `scrape-paused-torrents-enabled` false, `sleep-per-seconds-during-verify` 50, `torrent-added-verify-mode` full, `torrent-complete-verify-enabled`, `umask` 002, `upload-slots-per-torrent` 7, the `rpc-*` keys (username, plaintext password that the daemon hashes, whitelist, host whitelist), `watch-dir`. A local plaintext blocklist `blocklists/rd-list` (3 rules; the daemon writes `rd-list.bin`).

`session_set` of every settable key to a non-default value (`tools/diskcompat/scenario.py` `SESSION_NONDEFAULT`): speed limits and enable flags, alt speeds (enabled, down/up, schedule begin/end/day; schedule disabled so the state does not depend on the time of day), ratio and idle limits, queue sizes (download queue off, seed queue on), encryption required, peer limits, peer port, preferred transports, incomplete dir (enabled), rename-partial false, scripts (three, enabled, `/bin/true`), blocklist enabled with URL, default trackers, cache size, reqq, sequential download, anti-brute-force; `start_added_torrents` false and `trash_original_torrent_files` true last.

Nine torrents: `multi` (3 files, data under `/dl/partial/multi` with a corrupted `b.bin`, so verify gives a partial bitfield: 55312 of 170000 bytes valid; labels, priority 1, per-torrent limits, ratio and idle modes, file priorities and an unwanted file, tracker list replaced, a file renamed `multi/a.txt` -> `a2.txt`, group), `single` (paused, moved with `torrent_set_location` to `/dl/moved`), `priv` (private, ratio/idle mode unlimited, labels with non-ASCII and a space, group), `web` (webseeds, sequential from piece 1, partial data in the incomplete dir: 1 valid piece), `uni` (non-ASCII names, paused, high priority and unwanted flags, group), a magnet without metadata (started, label), a hash-only magnet (paused), a torrent made by the Rust `transmission-create` (torrent renamed to `rust-renamed`), `big`; a duplicate add. Three bandwidth groups (limits, honors flag, one with a non-ASCII name), queue moves (top, bottom, up), start/stop, 6 s of uptime for `stats.json`.

Stage B: each of the two stage-A directories is started by each implementation (4 runs): views, SIGTERM, snapshot. Stage C (round trip): the reference starts on the directory Rust rewrote in B, and Rust starts on the directory the reference rewrote. Cold cases: `cold1` only `settings.json` (written by either side, loaded by either side), `cold2` a variant (schedule enabled, random port on start), `cold3` a config dir with only `torrents/` (`.torrent` x3, a `.magnet`, a garbage `.torrent`; upstream loads this directory by scanning it, `libtransmission/session.cc:1565` `session_load_torrents`, after the order given by `queue.json`), `cold4` a damaged dir (orphan resume, truncated resume, garbage `stats.json` and `bandwidth-groups.json`, no `queue.json`, garbage `.resume`, stray `.torrent`).

Views compared: `session_get` (all fields), `torrent_get` (all 80 fields, sorted by hash), `group_get`, `session_stats`. Normalisation: U3's table (dates, rates, eta, seconds, peer_id, free space, `tracker_stats` bookkeeping); in "strict" comparisons `added_date`, `done_date` are compared exactly; `edit_date` is volatile (it is not saved, it is the load time); `id` is ignored when comparing a view before a restart with one after (ids are assigned in queue order at load) and compared exactly when two implementations load the same directory.

## 4. Per-file results

Files of a stage-A directory (24): `settings.json`, `stats.json`, `bandwidth-groups.json`, `queue.json`, `lock`, `resume/*.resume` (9), `torrents/*.torrent` (7), `torrents/*.magnet` (2), `blocklists/rd-list`, `blocklists/rd-list.bin`. (`dht.dat` is not written.) Data directory (`/dl`, 15 files): byte-identical between the implementations and unchanged by loading.

| file | A: ref vs rust, independent runs | B/C: same input, ref-rewritten vs rust-rewritten | notes |
|---|---|---|---|
| `settings.json` | identical (only `rpc-password` salt differs in bytes, same format) | byte-identical | key set, order, number formats (`"ratio-limit": 3.5`, `"encryption": 2`, legacy keys `preferred_transports`, `proxy_url`, `start_paused`, `sequential_download`, `torrent_complete_verify_enabled` written by both) identical. cold1: a file written by either side comes back byte-identical after load and rewrite by either side |
| `stats.json` | equal after normalising `seconds-active` | equal (byte-identical or differing only in `seconds-active`) | `session-count` +1 per start in both |
| `bandwidth-groups.json` | byte-identical | byte-identical | see D1 |
| `queue.json` | byte-identical | byte-identical | |
| `resume/*.resume` (9) | byte-identical except clock fields (all 9 equal after normalisation) | byte-identical | |
| `torrents/*.torrent` (7), `*.magnet` (2) | byte-identical | byte-identical | tracker list edit rewrote `multi`'s `.torrent` identically |
| `blocklists/rd-list.bin` | byte-identical (149 bytes, v3 format, 3 ranges incl. IPv6) | byte-identical | |
| `lock` | empty on both | | not compared |

Rewrite vs original (same implementation or the other one, stage B/C against stage A): the same 9 files change in the same way in all four B runs (D1, D2, D3 below); `settings.json`, `queue.json`, `.torrent`, `.magnet` and the blocklist are unchanged.

## 5. Per-direction RPC comparison results

| comparison | torrents | differences (after normalisation) |
|---|---|---|
| A: reference vs Rust, before stop (independent runs of the scenario) | 9 / 9 | 0 |
| B: A-ref before stop vs reference after load (self) | 9 / 9 | 3 (D1) |
| B: A-ref before stop vs **Rust after load** (C++ -> Rust) | 9 / 9 | 3 (D1) |
| B: A-rust before stop vs **reference after load** (Rust -> C++) | 9 / 9 | 3 (D1) |
| B: A-rust before stop vs Rust after load (self) | 9 / 9 | 3 (D1) |
| B: same input (A-ref, then A-rust), reference vs Rust after load, ids exact, added/done dates exact | 9 / 9 | 0 and 0 |
| C: round trip ref -> rust -> ref vs A-ref before stop | 9 / 9 | 3 (D1) |
| C: round trip rust -> ref -> rust vs A-rust before stop | 9 / 9 | 3 (D1) |
| C: result vs the middle step (same dir, other implementation), ids exact | 9 / 9 | 0 and 0 |
| cold1 (settings.json only, either origin): reference vs Rust, session_get | 0 / 0 | 0 and 0 |
| cold1: each side vs the full-state view before stop, session_get | | 2 each (D5: `blocklist_size` 3 vs 0 since no `blocklists/`; the JSON-RPC `id`) |
| cold2 (schedule on, random port on start): reference vs Rust | 0 / 0 | 1 (D6: `peer_port` random, both in 50000..60000; `alt_speed_enabled` false, `alt_speed_time_enabled` true on both) |
| cold3 (only `torrents/`): reference vs Rust, ids exact | 4 / 4 | 0 (garbage `.torrent` skipped by both, `.magnet` loaded by both; same 17 files written, 12 byte-identical, 5 equal after clock normalisation) |
| cold4 (damaged dir): reference vs Rust | 9 / 9 | 0 (26 files, 25 byte-identical) |

Cumulative stats (`session_stats.cumulative_stats`) persist in all directions: `session_count` +1 per start (+2 after two restarts), `seconds_active` non-decreasing, byte counters and `files_added` equal (all 0, see limits). Torrent state after load matches before stop for every field, including status, `have_valid`, `percent_done` (partial torrents 0.325 and 0.328), `queue_position`, file wanted/priority flags, labels, group, per-torrent limits and modes, renamed names, moved `download_dir`, magnet without metadata.

## 6. Difference table

| # | class | where | what | cause | decision |
|---|---|---|---|---|---|
| D1 | B (upstream bug, reproduced) | every restart, both implementations, all directions | after a restart every bandwidth group keeps its name, flags and honors-session-limits, but `speed_limit_down/up` (kB/s) are 0; the next save writes 0 into `bandwidth-groups.json` | upstream writes the limits as doubles (`download_limit: 77.0`, `session.cc:143-148`, `Value::count` returns `double`, `values.h:136`) and reads them with `value_if<int64_t>` (`session.cc:96-134`), which does not accept a real | logged as `UB-session-552` in `UPSTREAM_BUGS.md` (Rust `session.rs` `bandwidthGroupRead`/`bandwidthGroupWrite`); Phase 6 candidate; no Rust change |
| D2 | B (shared behaviour) | resume files after the first restart, identical in ref->ref, ref->rust, rust->ref, rust->rust | `progress.pieces` `all` -> `none`, `progress.mtimes` `0` -> real file mtimes, and `incomplete-dir` appears in the resume of the torrent that uses it | the first shutdown writes mtimes 0 (and checked pieces `all`); a loaded torrent whose stored mtimes do not match is treated as unchecked; the other resume fields (`progress.blocks`, hence the have bitfield) are preserved, so `have_valid`/`percent_done` do not change. Cause not traced further: the reference does exactly the same when it restarts its own directory | none; not a port difference |
| D3 | B (expected) | `stats.json` | `session-count` +1 per start; `seconds-active` grows | start counter and uptime | normalised (`seconds-active`) |
| D4 | B (nondeterminism) | `settings.json` `rpc-password` | `{<sha1 hex><8 random chars>}` differs per save | random salt (`rpc-server.cc` password hashing, ref and Rust both); format checked equal | normalised |
| D5 | B (expected) | cold1 view | `blocklist_size` 0 when only `settings.json` is given | the rule list lives in `blocklists/`, not in settings | none |
| D6 | B (nondeterminism) | cold2 `peer_port` | random port from `peer-port-random-low..high` on start | `peer-port-random-on-start` | range checked, both in range |
| D7 | B (expected) | views before vs after a restart | torrent `id` order, `edit_date` | ids follow `queue.json` order at load (same in both); `edit_date` is the load time and not saved | ids ignored for before/after, exact for same-input comparisons (0 differences); `edit_date` normalised |
| D8 | B (nondeterminism, U3) | `tracker_stats` bookkeeping, dates, rates | | U3 table | normalised |

No `replaced-library` float-formatting row appeared: the `3.5`, `1.750000`, `77.0` number formats are identical on both sides (benc `1.750000` ratio strings and JSON doubles byte-equal).

## 7. Class A

None. (If a later run finds one, the row format is: file or RPC field, likely Rust file and function, upstream line.)
