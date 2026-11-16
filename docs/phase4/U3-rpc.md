# Phase 4 U3: RPC differential (reference C++ daemon vs Rust daemon)

Run 2026-11-15, host macOS, Docker server 29.4.0, both images aarch64. Tool input for the coordinator: this file, `ci-logs/rpc-diff-p4.log` (the full per-request log of the release run), `ci-logs/rpc-diff-p4-debug.log` (debug build), `ci-logs/rpc-diff-p4-self.log` (reference against reference, noise floor) and the matching `*-results.json` (digest of the differing requests).

## 1. Summary

| | requests (each sent to both daemons) | identical after normalisation | differing | class A | class B |
|---|---|---|---|---|---|
| Rust **release** build vs reference (`ci-logs/rpc-diff-p4.log`) | 2944 | 2942 | 2 | **0** | 2 requests, 1 distinct difference |
| Rust **debug** build vs reference (`ci-logs/rpc-diff-p4-debug.log`) | 2918 (26 skipped, see 5.2) | 2901 | 17 | **0** | 17 requests, 2 distinct differences (5 debug-only assert aborts, the same number-format row) |
| reference vs reference, noise floor (`ci-logs/rpc-diff-p4-self.log`) | 2582 | 2582 | 0 | - | - |

- **No Rust bug (class A) was found.** Every remaining difference is explained (class B).
- **Crashes:** the release Rust daemon and the reference never crashed in any group. The Rust debug build aborts (exit 133) on five requests that trip a debug-only `TR_ASSERT` (compiled out in the `-DNDEBUG` reference); that is D-163(c), class B (table 6.2). The reference daemon hangs (event loop stuck, never answers again) on `session_set alt_speed_time_end` < 0; the Rust daemon hangs identically (section 7.1).
- **D-163(a):** neither daemon crashes or overflows for `seed_ratio_limit` = 1e57, 1e100, 1e308 through `torrent_set`, `session_set`, `torrent_stop` or `session_close`; no RPC path stores a double >= 1e57 into a benc file (section 8).
- The corpus exercises **JSON-RPC 2.0 and the legacy style**: group `main` is JSON-RPC, `main-legacy` is the same 1156 requests converted to legacy names (`session-get`, `downloadDir`, `tag`, ...), `remote` is 128 legacy requests captured from the reference `transmission-remote`.

## 2. How to run

```
scripts/rpc-diff.sh                    # all groups (release build), then the report; about 25 minutes
scripts/rpc-diff.sh run main protocol  # only these groups (results merge into target/rpc-diff/results-release)
scripts/rpc-diff.sh report             # rebuild ci-logs/rpc-diff-p4.log from the stored results
scripts/rpc-diff.sh groups             # list the groups
scripts/rpc-diff.sh capture-remote     # regenerate requests/remote.jsonl from the reference transmission-remote
PROFILE=debug scripts/rpc-diff.sh ...  # debug build, log suffix -debug (skips the 5 abort probes in the other groups)
SELF=1 scripts/rpc-diff.sh ...         # noise floor: second daemon is another reference daemon, log suffix -self
BUILD=1 / REFRESH=1                    # build the Rust daemon first / regenerate the fixtures
python3 -I tools/rpcdiff/selftest.py   # 13 unit tests of the differ (does it see a difference when there is one)
```

Each tool call that runs the harness must stay under 10 minutes: run the groups in 3-4 batches (`main main-legacy` alone takes about 2.5 minutes). The script needs the Rust binaries in `target/linux/<profile>` (`scripts/dev.sh cargo build --release -p daemon -p utils`; this unit rebuilt both profiles at the start). `tools/rpcdiff` was added to the `exclude` list of the workspace `Cargo.toml` (it holds no crate, same as `tools/pass-compare`; without it cargo refuses the workspace).

Files: `tools/rpcdiff/rpcdiff.py` (harness: handshake, templating, legacy conversion, normalisation, diff), `report.py` (merges the group results into the log), `gen_corpus.py` (writes the deterministic corpus `requests/*.jsonl`, `manifest.json`, `legacy_keys.json` from `upstream/libtransmission/api-compat.cc`), `gen_fixtures.py` (payload files and `.torrent` files), `capture_remote.py` (logging proxy + `transmission-remote`), `settings.json` (the daemons' settings), `selftest.py`.

## 3. Setup

- **Daemons.** Reference: `rusty-transmission/reference:4.1.4`, `transmission-daemon -f -g /cfg`. Rust: `target/linux/<profile>/transmission-daemon -f -g /cfg` mounted at `/rt` into a `rusty-transmission/dev:latest` container (`RUST_BACKTRACE=1`). Both get the same `settings.json` (copied with `docker cp`), the same paths (`/cfg`, `/dl` holding the payload files, `/data/torrents`, `/web` = `upstream/web/public_html` via `TRANSMISSION_WEB_HOME`), the same peer port 51413 (own network namespaces), RPC on 9091 with authentication, IP whitelist and host whitelist off (the harness addresses the containers by name). A fresh daemon pair is started for every group (a group may end in `session_close`, a hang or an abort).
- **Isolation.** One Docker network per run, created with `--internal` and verified with `docker network inspect -f '{{.Internal}}'`; the harness container joins it. DHT, LPD, PEX, port forwarding and uTP are off. `blocklist_update` and `port_test` fail immediately with `No Response (0)` on both, which is the expected result. Trackers in the fixtures use `*.invalid` names. The capture of `transmission-remote` runs with `--network none`.
- **Fixtures** (`gen_fixtures.py`): deterministic payload files (seeded PRNG), `.torrent` files made by the reference `transmission-create` (`multi` 3 files in tiers http+udp, `single` udp, `priv` private http, `web` with two webseeds, `uni` with non-ASCII file names, `big` 19 pieces) and by the Rust `transmission-create` (`rust-created`), plus `garbage`, `empty` and `truncated` files. The payload is also placed in `/dl`, so torrents added with `download_dir=/dl` verify to seeding; `/dl2` is empty (downloading); `/dl/partial/multi` holds a partly corrupt copy (partial verify).
- **Handshake.** One HTTP exchange per request; the harness sends the cached `X-Transmission-Session-Id`, and on 409 takes the new id from the response header and resends (the 409 itself is only recorded in the `http` group, where it is the subject). Per step options: `timeout`, `settle` (poll `torrent_get` of both daemons until no torrent is in status 1 or 2), `sleep`, `await_gone` (seconds until the RPC port refuses connections), explicit session-id modes (`none`, `bad`).
- **Legacy style.** `rpcdiff.py` converts a JSON-RPC request to the legacy style with the `RpcKeys` table of `api-compat.cc` (`torrent_get` -> `torrent-get`, `download_dir` -> `downloadDir` in torrent-get/-set and `download-dir` elsewhere, `cache_size_mib` -> `cache-size-mb`, `jsonrpc`/`id`/`params` -> `tag`/`arguments`). Both daemons accept either spelling in either style; the `protocol` group sends mixed spellings on purpose.

### 3.1 Comparison and normalisation

The responses are parsed with number text and key order preserved and compared structurally: HTTP status, headers (`Date`, `Content-Length`, `Connection`, `Keep-Alive`, `Transfer-Encoding` ignored; `X-Transmission-Session-Id` compared for presence only; gzip/deflate bodies are decoded first), then the JSON: missing key, extra key, type, value, array length, key order, number text with equal value (`numfmt`), `format: table` rows (turned into objects first). Non-JSON bodies are compared as text with the session id replaced. A request to which exactly one daemon does not answer is a `transport` difference.

Normalised fields (value ignored, **JSON type still compared**; every field is listed with its count and one example pair in `ci-logs/rpc-diff-p4.log`, section "normalised fields"):

| field(s) | reason |
|---|---|
| `session_id` | random CSRF token |
| `activity_date added_date start_date done_date edit_date manual_announce_time last_announce_time last_announce_start_time next_announce_time last_scrape_time last_scrape_start_time next_scrape_time` | wall-clock timestamps |
| `rate_download rate_upload rate_to_client rate_to_peer download_speed upload_speed piece_download_speed_kbps piece_upload_speed_kbps eta eta_idle seconds_downloading seconds_seeding seconds_active` | rates and elapsed time |
| `peer_id` | random (no peers connect, never seen) |
| `download_dir_free_space`, and `size_bytes`/`total_size` of the top-level `free_space` response | free space of the container file system |
| inside `tracker_stats`: `announce_state scrape_state has_announced has_scraped last_announce_result last_scrape_result last_announce_succeeded last_announce_timed_out last_scrape_succeeded last_scrape_timed_out last_announce_peer_count seeder_count leecher_count download_count downloader_count is_backup` | nondeterministic, see 6.3 |

## 4. Corpus and request counts

Group sizes (release run; every request goes to both daemons):

| group | requests | content |
|---|---|---|
| `add` | 29 | `torrent_add` by filename, metainfo, magnet; paused/unpaused, labels, priorities, `download_dir`, cookies, errors (garbage, truncated, empty, bad base64, relative dir, duplicate keys, URL) |
| `main` | 1156 | `session_get` (no params, `fields`, every key alone, wrong types), `session_set` of every key (valid and invalid values, read-only keys, unknown keys), `session_stats`, `torrent_add` x9 (ids 1-9) and duplicates, `torrent_get` (all 80 fields, every field alone, ids forms: int, hash, upper-case hash, list, mixed, `recently_active`, empty, null, omitted, nonexistent, bad types, 1e30 ids; `format` table/objects/bogus), `torrent_set` of every key (valid and invalid) and ids forms, `torrent_start/-start-now/-stop/-verify/-reannounce`, `queue_move_*`, `group_set/group_get`, `free_space`, `torrent_set_location`, `torrent_rename_path`, `torrent_remove` (keep and delete data), re-add over a partial copy, `blocklist_update`, `port_test`, `session_close` |
| `main-legacy` | 1156 | the `main` requests in the legacy style |
| `protocol` | 99 | `tests/libtransmission/rpc-test.cc` cases (EmptyRequest, NotArrayOrObject, JsonRpcWrongVersion, idSync, idWrongType, tagSyncLegacy, idAsync, tagAsyncLegacy, NotificationSync/Async, tagNoHandler(+Legacy), batch, sessionGet, torrentGet(+Legacy), free-space errors) plus envelope variants: id types, method spellings, notifications, batches, mixed styles and mixed key spellings, encryption `tolerated`, error shapes |
| `malformed` | 90 | bad JSON, trailing commas, comments, BOM, NUL, lone surrogate, duplicate keys, 100 kB strings, 5000-deep nesting, NaN/Infinity/hex/leading zero, 1e999, int64/uint64 limits and overflow, many number formats, huge id lists, big ints as ids and settings, torrent ratio limits 1e30/-1e30/1e999/1e-30 |
| `http` / `auth` / `hostwl` / `ipwl` | 47 / 21 / 19 / 3 | 409 handshake, methods and paths, web UI, gzip, content types, Host header; Basic auth with anti-brute-force (threshold 3); host whitelist; IP whitelist |
| `remote` | 128 | requests captured from the reference `transmission-remote` for 126 invocations (`-si -st -l -lg -a -t N -i/-if/-ip/-it/-ic/-pi/-f -d -D -u -U -pr -bwg -nwg -B* -sr -srd -SR -isl -isld -ISL -hl -HL -L -td -tr -seq -SEQ -g -G -ph -pn -pl -s -S -v --reannounce --move --find --rename -as -AS -asd -asu -asc -ASC --alt-speed-* -c -C -e -er -ep -et -gsr -GSR -gisl -GISL -p -x -X -Y -M -O --torrent-done*-script --preferred-transports --utp -w --blocklist-update -pt -r -rad --exit`) |
| `d163pre` | 32 | `seed_ratio_limit` 1e20..1e56 through torrent_set/session_set, stop/start, close |
| `d163-{torrent,session}-{1e57,1e100,1e308}-{stop,close}` | 9-10 / 7-8 each | the D-163(a) cases (section 8) |
| `hang-alt_speed_time_end-1`, `-60` | 4 each | `session_set alt_speed_time_end` = -1 / -60 (section 7.1) |
| `tracker-timing` | 14 | announce/scrape state over time against unresolvable trackers |
| `close-{none,udp,http,http-udp,udp-paused,udp-stopped,magnet}` | 1-3 each | shutdown timing after `session_close` |
| `assert-*` (5 groups) | 3-4 each | requests that trip a debug-only assert of the Rust debug build |
| `deep` | 9 | 20000/100000/1000000-deep arrays and objects |

Requests per method (release run, both styles, all groups; documented methods first):

| method | requests | method | requests |
|---|---|---|---|
| `session_get` | 666 | `torrent_get` | 725 |
| `session_set` | 523 | `torrent_set` | 352 |
| `session_stats` | 118 | `torrent_add` | 97 |
| `session_close` | 17 | `torrent_remove` | 21 |
| `torrent_start` | 36 | `torrent_start_now` | 16 |
| `torrent_stop` | 35 | `torrent_verify` | 19 |
| `torrent_reannounce` | 18 | `torrent_set_location` | 24 |
| `torrent_rename_path` | 42 | `free_space` | 34 |
| `queue_move_top/up/down/bottom` | 12 each | `group_set` / `group_get` | 24 / 24 |
| `blocklist_update` | 5 | `port_test` | 13 |
| batches | 8 | unknown or odd method names | 7 |
| HTTP-level requests (`http`, `auth`, `hostwl`, `ipwl`) | 26+ | not valid JSON / not an object | 42 |
| non-string `method` | 4 | | |

## 5. Results

### 5.1 Release build (`ci-logs/rpc-diff-p4.log`)

2944 requests, 2942 identical, 2 differing (both the same difference, 6.1). All 39 groups ran to the end of their sequence on both daemons (the groups that end in `session_close`, a hang or an abort are expected to lose the daemon there). The two daemons also behaved the same where the response is an error: of the 1156 `main` requests 69 get an error object on both daemons (68 non-success results in the legacy run), with identical `code`, `message` and `error_string` (JSON-RPC style) or `result` text (legacy style), including the legacy `no method name` and the `torrent-duplicate` object.

### 5.2 Debug build (`ci-logs/rpc-diff-p4-debug.log`)

The reference is built `-DNDEBUG`, so `TR_ASSERT` is compiled out there but active in the Rust debug build (D-163(c)). Four requests of the main sequence and the duplicate-key requests of `malformed` abort the Rust debug daemon; they are skipped (`DEBUG_SKIP` in the script, 26 skipped requests across `main`, `main-legacy` and `malformed`) so that the rest of the sequence can run, and are sent in the five `assert-*` groups instead. Result: 2918 requests, 2901 identical, 17 differing = 15 `transport` differences in the `assert-*` groups (Rust aborts, reference answers) + the 2 number-format requests.

### 5.3 Noise floor (`ci-logs/rpc-diff-p4-self.log`)

`SELF=1` runs the same groups (`add main main-legacy tracker-timing remote protocol`, 2582 requests) against two reference daemons: 0 differences with the normalisation of 3.1. Without the `tracker_stats` normalisation (`RPCDIFF_NO_SCOPED=1`) five repetitions of `tracker-timing` (reference against reference, 14 requests each) gave differences in 4 of 5 runs: `announce_state` after `torrent_reannounce` (3 runs), `announce_state`/`has_announced`/`last_announce_result` at the first poll and `announce_state` at the fifth (1 run); one run was clean. The same fields differed between reference and Rust in some runs (e.g. `has_scraped` true against false, `is_backup`, `scrape_state`), and not in others.

## 6. Difference table

| # | class | count | example request | reference / Rust | cause | DEV / decision |
|---|---|---|---|---|---|---|
| 6.1 | B | 2 requests (`malformed.0029`, `malformed.0042`), release and debug | `{"jsonrpc":"2.0","method":"session_stats","id":123456789012345678901234567890}` and `..."id":123456789.123456789}` (the id is echoed as a double) | `"id":1.2345678901234568e29` / `1.2345678901234566e29`; `123456789.12345679` / `123456789.1234568` | 1 ULP on the parse of a number with 18 or more significant digits: the aarch64 reference build uses FP contraction in the JSON number parse; built with `-ffp-contract=off` the C++ agrees with Rust | D-163(b); no DEV row |
| 6.2 | B | 15 `transport` differences (5 abort probes, debug build only; none in release) | `session_set {"anti_brute_force_threshold": -1}` | reference `{"id":101,"jsonrpc":"2.0","result":{}}` / Rust daemon aborts, exit 133, connection closed | upstream `TR_ASSERT`s, compiled out in `-DNDEBUG`; the Rust debug build keeps them. In release both daemons store the value (`session_get` returns -1) | D-163(c) |
| 6.3 | B (nondeterminism) | normalised, 121 `tracker_stats` entries x 16 fields in the release log | `torrent_get` all fields right after `torrent_add`: `has_scraped` true / false, `last_scrape_result` `Could not connect to tracker` / `""`, `scrape_state` 1 / 3, `is_backup` false / true, `announce_state` 1 / 3 | the announcer retries with random jitter and a multi-tracker tier rotates to the next tracker at the first announce failure (`announcer.cc`); two reference daemons differ the same way (5.3) | none |

The five abort probes (`assert-*` groups, Rust debug build, exit 133, last stderr line in the log):

| request | assertion | upstream line |
|---|---|---|
| `session_set anti_brute_force_threshold` -1 or 0 | `max_bad_requests > 0` (`session.rs:7721`) | `libtransmission/session.cc:2126` |
| `session_set queue_stalled_minutes` -1 or 0 | `minutes > 0` (`session.rs:7667`) | `session.cc:2095` |
| `torrent_set seed_idle_mode` 3 or -1 | `is_valid` (`torrent.rs:1703`) | `torrent.h:850` |
| `torrent_set seed_ratio_mode` 3 or -1 | `is_valid` (`torrent.rs:1789`) | `torrent.h:897` |
| JSON object with a duplicate key, e.g. `{"method":"session-get","method":"session-stats"}` | `top.get_if<Map>().size() == len` (`variant_json.rs:351`) | `variant-json.cc:168` |

### 6.4 Behaviour shared by both daemons (upstream quirks; identical output, so not differences)

These may interest Phase 6; the Rust daemon mirrors upstream in each case.

- `session_set alt_speed_time_end` = -1 (any negative value): the daemon's event loop never returns; no later request is answered (`rpcimpl.cc:2127` casts to `size_t`, `session-alt-speeds.cc:40` loops `i < end` with `end = minute_end + 1440`). Both hang; `docker stop` needs SIGKILL. Groups `hang-alt_speed_time_end-1`, `-60`.
- An empty batch `[]` is never answered (the HTTP request stays open until the client times out; the daemon keeps working): `rpcimpl.cc:2927` `tr_rpc_request_exec_batch` calls the callback only per request. Group `protocol`, `batch-empty`.
- `torrent_get` of `seed_ratio_limit` after `torrent_set seed_ratio_limit` 1e100 returns invalid JSON, `"seed_ratio_limit":,` (the `float` limit is inf, the JSON writer prints nothing for it). Same bytes on both.
- 1M-deep JSON nesting is rejected with `-32700 Max stack depth reached; unable to continue parsing` on both (no stack overflow).
- After `session_close` the process exits after about 15 s when a torrent with a UDP tracker is running (it waits for the UDP announcer to go idle, deadline 15 s) and within 1 s otherwise; the RPC port refuses connections after 0.3 to 3 s. Reference and Rust agree (group table below).

| group | RPC port closed (reference / Rust) | process exited (reference / Rust) |
|---|---|---|
| `close-none` | 0.77 s / 1.03 s | 0.8 s / 0.9 s |
| `close-udp` | 1.04 s / 0.27 s | 15.9 s / 16.0 s |
| `close-http` | 3.29 s / 3.04 s | 1.0 s / 1.1 s |
| `close-http-udp` | 1.04 s / 0.26 s | 15.9 s / 15.0 s |
| `close-udp-paused` | 1.04 s / 1.04 s | 0.9 s / 1.0 s |
| `close-udp-stopped` | 0.26 s / 0.26 s | 15.1 s / 15.2 s |
| `close-magnet` | 1.04 s / 0.26 s | 1.0 s / 1.0 s |

## 7. Crashes and hangs

1. **Reference hang**, **Rust hang**: `session_set alt_speed_time_end` < 0 (6.4). Same in both.
2. **Rust debug aborts**: five requests (6.2). Not in release.
3. No segmentation fault, panic or stack overflow occurred in either release daemon in any group (including 1M-deep JSON and the D-163(a) cases). `ci-logs/rpc-diff-p4.log`, section "daemon exits and crashes", lists the exit state of every group.

## 8. D-163(a): huge `seed_ratio_limit` through RPC

Groups `d163-{torrent,session}-{1e57,1e100,1e308}-{stop,close}`: `torrent_set` (with `seed_ratio_mode` 1) or `session_set` (with `seed_ratio_limited` true) of the value, then a save trigger: `torrent_stop` (then `torrent_start`) or `session_close`; plus `d163pre` for 1e20, 1e30, 1e40, 1e50, 1e56. The saved `settings.json` and resume file are read back after the run (`ci-logs/rpc-diff-p4.log`, section "D-163(a)").

| path | reference | Rust |
|---|---|---|
| `torrent_set seed_ratio_limit` 1e57 / 1e100 / 1e308, then `torrent_stop`, `torrent_start` | no crash; the per-torrent limit is a `float`, so the value becomes inf (`torrent_get` shows `"seed_ratio_limit":,`); resume file `ratio-limit` = `inf`, `ratio-mode` 1 | identical, including the resume file bytes for the ratio entry |
| same, then `session_close` | no crash, same resume entry | identical |
| `session_set seed_ratio_limit` 1e57 / 1e100 / 1e308 (double), then `torrent_stop` or `session_close` | no crash; `session_get` returns the value; `settings.json` written by the JSON writer with `ratio-limit` 1e+57 / 1e+100 / 1e+308; resume file `ratio-limit` 2.000000 (the torrent keeps the global mode) | identical |
| `torrent_set` 1e20 .. 1e56, `session_set` 1e20 .. 1e56 | no crash, identical responses | identical |

The reference does not crash from its stack overflow on any of these paths and the Rust daemon does not panic: the torrent limit is narrowed to `float` (max 3.4e38) before it reaches `write_real`, and the session limit is saved as JSON, not benc. A double >= 1e57 is therefore not reachable in a benc resume file through `torrent_set`/`session_set` in either daemon, and D-163(a) (class B, Rust panic where upstream overflows) cannot be triggered from RPC. Not covered: other writers of doubles into benc (statistics counters are integers).

## 9. Limits of this run

- Isolated network: no peers, so no transfer, no peer lists (`peers` is always empty), no rates; `blocklist_update` success and `port_test` success paths (both fail the same way on the network error), URL fetches in `torrent_add` and the tracker success paths are not compared.
- The bandwidth-group, queue and verify results are compared at the instants of the requests; `settle` waits for verification, other asynchronous work is covered by the sleeps in the corpus.
- The Rust `transmission-remote` was not run against the proxy (the requests captured from the reference `transmission-remote` are replayed to both daemons; the Rust CLI is a U4 matter).
- `torrent_get` with 1000+ torrents, very large `fields`/`ids` beyond 3000 ids, and `Accept-Encoding: br` were not tried.
