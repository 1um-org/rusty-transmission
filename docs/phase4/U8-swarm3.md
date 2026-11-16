# Phase 4 U8: swarm scenarios part 3 (move, rename, verify, remove, queueing, speed limits, watch directory, blocklist)

Run 2026-11-16 (host macOS, Docker Compose project `u8`, both images aarch64; Rust daemon = `target/linux/release/transmission-daemon` of 2026-11-15 22:51 (the build after the U5b fixes: no `RefCell already mutably borrowed` abort in any of the 36 DUT runs, rs1 and rs2 `restarts=0` in every non-watch log), reference = `rusty-transmission/reference:4.1.4`). Tool input for the coordinator. Base and conventions: `docs/phase4/U5-swarm.md`.

## 1. Summary

- **9 scenarios, every one PASS, twice each with the final script** (18 of 18 scenario runs; each run = Rust round + reference round + comparison round). **No Rust finding**: in every scenario the Rust daemon (rs1) and the C++ reference (ref1) produced identical observations (file listings, torrent states, queue positions, error strings, tracker/peer behaviour) and rates within a few percent of each other. No new finding; F-U5-1 / F-U5-2 did not show up (no abort, no panic text in any `ci-logs/swarm-p4-u8-*.log`).
- Failed runs along the way were all **test bugs of this unit**, fixed before the final runs (listed in 7); none was a daemon difference.
- Real peer traffic is part of every scenario (peer = reference daemon `ref2`): data moved/renamed is served to the peer and arrives with the right SHA-256, bad pieces are re-downloaded from the peer, removal disconnects the peer, queued seeds do not serve, a blocklisted peer exchanges no bytes, a magnet dropped in the watch dir gets its metadata from the peer.

| scenario (`scripts/swarm.sh`) | what it covers | runs (final script) | Rust vs reference | log |
|---|---|---|---|---|
| `u8-move` | `torrent-set-location` move true/false, seeding and downloading | 2 PASS (187 s) | identical | `swarm-p4-u8-move.log`, `-run2.log` |
| `u8-rename` | `torrent-rename-path` file, directory, top dir; complete, partial, before start; error cases | 2 PASS (128 s) | identical | `swarm-p4-u8-rename.log`, `-run2.log` |
| `u8-verify` | damage on disk, `torrent-verify`, re-download of bad pieces from the peer | 2 PASS (55-63 s) | identical | `swarm-p4-u8-verify.log`, `-run2.log` |
| `u8-remove` | `torrent-remove` with/without delete-local-data, downloading and seeding | 2 PASS (144 s) | identical | `swarm-p4-u8-remove.log`, `-run2.log` |
| `u8-queue` | download queue size 1, `queue-move-*`, `torrent-start-now`, seed queue | 2 PASS (380 s) | identical | `swarm-p4-u8-queue.log`, `-run2.log` |
| `u8-speed-down` | session, per-torrent, alt-speed, bandwidth-group download limits, measured | 2 PASS (167 s) | all within 2 % of each other | `swarm-p4-u8-speed-down.log`, `-run2.log` |
| `u8-speed-up` | the same for upload | 2 PASS (167 s) | all within 2 % of each other | `swarm-p4-u8-speed-up.log`, `-run2.log` |
| `u8-watch` | watch-dir, `.added`, trash, garbage, duplicate, uppercase, `.magnet` (daemon restarts) | 2 PASS (130 s) | identical | `swarm-p4-u8-watch.log`, `-run2.log` |
| `u8-blocklist` | blocklist-update from a URL, blocked peer, disable/enable, `blocklist-size` | 2 PASS (124-133 s) | identical | `swarm-p4-u8-blocklist.log`, `-run2.log` |

Logs: `ci-logs/swarm-p4-u8-<scenario>.log` and `...-run2.log` (driver output with every `obs`/`info` line, tracker log, every daemon's log, container exit states with restart count). Machine-readable results of the last run of each: `target/swarm/out/u8-*.json` (not committed).

## 2. Method and files

- `tools/swarm/scen_u8.py` (imported by one line at the end of `tools/swarm/scenarios.py`). Every scenario runs its body twice, `rs1` as daemon under test (DUT) and then `ref1`, always against the reference daemon `ref2` as the peer, from a clean state (all torrents and data removed, baseline settings re-applied through RPC). A body records checks (absolute: data intact, limit respected, ...) and **observations** (`obs`, must be equal for both DUTs) and `info` (reported only). A third round `<scenario>[compare]` has one check per observation key (`obs <key>: rs1 == ref1`); the speed scenarios also compare the measured/limit ratio of every phase (difference at most 0.10). A scenario passes only if all three rounds pass. Failures print `OBS DIFFERS key: rs1=... ref1=...`.
- `scripts/swarm.sh`: new env `PROJ` (compose project name, default `swarmp4` unchanged; this unit used `PROJ=u8`); for scenarios named `u8-*` it also loads `docker/swarm/compose.u8.yml`; the container-state lines of the log now show `restarts=N` (a Rust crash must not be hidden by a restart policy, so only `u8-watch*` gets `restart: always`, via `U8_RESTART`).
- `docker/swarm/compose.u8.yml` (override, `compose.yml` untouched): every daemon starts through `docker/swarm/daemon-entry.u8.sh` (the base entry script plus settings injection: keys of `/cfg/u8-overrides.json` are merged over `settings.json` at each container start), restart policy `${U8_RESTART}`, and the driver sees every daemon's `/cfg` at `/cfg/<daemon>` (torrents/, resume/, the watch dir).
- Daemon restart (needed because `watch-dir` is read only at daemon start, `daemon.cc:959`): the driver writes the overrides, calls RPC `session_close`, the daemon exits, compose restarts the container (`restarts=2` per DUT in `u8-watch`, on purpose), the driver waits for the RPC to go down and come back. Blocklist needs no restart: the driver serves a text file over HTTP (`BlocklistServer`, port 8099 in the driver) and calls `blocklist_update` after `session_set blocklist_url=...`.
- Payloads (`PAYLOADS` in `scen_u8.py`): `u8mv` 4 files / 15.8 MB (nested dirs, non-ASCII name, 256 KiB pieces) for move/rename/remove; `u8vf` 2 files / 11 MB for verify; `u8q1..3` three 6 MiB files for queueing; `u8speed` 160 MiB single file; small ones for watch; `u8bl` 12 MiB. The peer's upload is limited to 1000-1500 kB/s where a transfer must stay in flight while the test acts (mid-download move/rename/remove).
- All networks `internal: true` (checked by `swarm.sh` on every run); no public tracker or swarm.

## 3. Per scenario: steps and outcomes

Every observation below was identical for rs1 and ref1 (the compare round has one check per line).

### u8-move
1. **A seeding, move=true**: data installed, torrent seeding; `torrent_set_location /dl/moved-a move=true`. Result: all files at the new place with correct SHA-256, nothing left outside it, `download_dir` updated, status seed, error 0; the peer then downloads the whole torrent from the moved data (DUT `uploaded_ever` > 0).
2. **B seeding, move=false, data placed by hand** at the new place: no recheck needed, still seeding (`have_valid` = total), old files untouched, new files untouched; peer leeches from the new place intact.
3. **B2 seeding, move=false to an empty directory**: both stay in status seed with `have_valid` = total and error 0 (no recheck happens, `set_location_in_session_thread` only calls `set_download_dir`), old data untouched, new directory empty. (Observation, not a bug: matches upstream code.)
4. **C downloading, move=true** (peer limited to 1000 kB/s, move when 3-11 MB are in): `have_valid` kept, download continues, completes; all files only at the new place, SHA-256 equal, nothing left outside.
5. **D downloading, move=false**: `have_valid` kept (no recheck), the download completes (percent_done 1, status seed, error 0), but the files are split: pieces received before the move stay in the old directory as `.part` files (`a/one.bin.part`, `three.bin.part`, `e/ünï.bin`), the rest lands in the new one (`a/b/two.bin`). Identical in both; recorded as `D.new_location_files_complete_and_equal = false` (compared, not asserted) because move=false is documented as "the files are already there".

### u8-rename
RPC paths include the torrent name (`u8mv/a/one.bin`).
1. **A complete, seeding**: rename file `a/one.bin` -> `one-renamed.bin`, directory `a/b` -> `bee`, top dir `u8mv` -> `u8mv-new`: replies echo `{path, name}`; files on disk renamed after each step; `torrent_get` `name` and `files[].name` follow (`u8mv-new/a/bee/two.bin`, ...); status stays seed. Six error cases (nonexistent path, name with `/`, name `..`, name colliding with an existing sibling, empty name, nonexistent sub path) all return `code 5 "system error"` with `error_string "Invalid argument"` in both. `torrent_verify` afterwards finds 100 %; the peer then downloads the torrent (under the original names) intact.
2. **B downloading**: rename a partly downloaded file (`one-renamed.bin.part` on disk) and then the top dir at 6+ MiB (above the 4 MiB write cache so that files exist); download continues and finishes under the new names, SHA-256 equal, no `.part`, `torrent_verify` finds 100 %.
3. **C added paused, rename before any data, then start**: downloads to the new names, SHA-256 equal.

### u8-verify
Both DUT and peer seed `u8vf` (2 files, 256 KiB pieces); then damage on the DUT.
- **A: one byte flipped in each file**: `torrent_verify` -> `left_until_done` = 524288 (exactly two pieces) in both, status downloading, error 0; after `torrent_reannounce` the DUT fetches exactly 524288 bytes from the peer, completes, `corrupt_ever` 0, files SHA-256 equal.
- **B: `v/b.bin` deleted**: `left_until_done` = 3145739 (all of b.bin) in both; re-downloaded (3145739 bytes), SHA-256 equal.

### u8-remove
Four cases with the peer connected: **R1** DUT downloading, remove without delete: torrent gone, partial data kept on disk (identical listing), peer drops the DUT within 20 s; **R2** downloading, with delete: dl directory empty; **R3** DUT seeding to the downloading peer, without delete: data kept intact (SHA-256 equal), peer drops the DUT, peer receives nothing more; **R4** seeding, with delete: dl empty, peer receives nothing more. After every removal `/cfg/<dut>/torrents` and `resume` hold no file of the torrent (before: `torrent` file, plus `resume` once seeding).

### u8-queue
Peer seeds three 6 MiB torrents (limited to 1500 kB/s); DUT `download-queue-enabled`, `download-queue-size` 1.
- **A**: add Q1,Q2,Q3: positions [0,1,2], statuses [download, download_wait, download_wait]; completion order Q1,Q2,Q3; never more than one torrent in status download (polled every 0.2 s).
- **B** (added paused): six queue moves (`down`, `bottom`, `up`, `top`, `up`, `down`) give the same positions in both after each step ([1,0,2], [0,2,1], [0,1,2], [1,2,0], [1,2,0], [0,2,1]); after `torrent_start` of all, completion order follows the queue positions (Q1,Q3,Q2), max one downloading.
- **C**: `queue_move_top` of Q3 while Q1 downloads: Q1 keeps its slot, then Q3, then Q2.
- **D**: `torrent_start_now` of a waiting torrent: both download at the same time (max 2).
- **E seed queue** (`seed-queue-size` 1, three torrents with data present): statuses [seed, seed_wait, seed_wait]; the peer downloads the running one completely and gets 0 bytes from the queued one over 8 s; stop the first -> [stopped, seed, seed_wait]; `queue_move_top` the third and stop the second -> [stopped, stopped, seed]; final positions [1,2,0].

### u8-speed-down / u8-speed-up
One large file (160 MiB); the DUT leeches (down) or seeds (up) while the other side is unlimited. One connection stays up through all phases; for each phase the limits are reset, the phase's limit set, 4 s settle, then the rate of `downloaded_ever` / `uploaded_ever` over 6 s. Each phase is checked against 80-112 % of the limit (and the leecher must not have finished), and Rust and reference ratios must differ by at most 0.10. Measured kB/s (Rust / reference), limit in brackets, last run (`-run2` logs):

| phase (limit kB/s) | down rs / ref | up rs / ref |
|---|---|---|
| session 1000 | 979 / 985 | 985 / 976 |
| per torrent 800 | 784 / 785 | 787 / 791 |
| alt-speed 600 | 595 / 589 | 588 / 588 |
| group 700 (honors session limits, session limit off) | 750 / 745 | 744 / 744 |
| session 900 + torrent 500 (the lower one wins) | 492 / 490 | 489 / 482 |
| session 400 + group 700 honoring session (400 wins) | 392 / 394 | 392 / 394 |
| session 400 + group 700, group not honoring session (700 wins) | 685 / 685 | 743 / 743 |

Both implementations overshoot a bandwidth-group limit by about 6 % (1.06-1.07); same in both, not a Rust difference. The Rust and the reference daemon each held every limit in both directions.

### u8-watch
Per DUT, two daemon restarts (A: `watch-dir=/cfg/watch`, enabled, `trash-original-torrent-files=false`; B: same with trash true). `session_get` reads `trash_original_torrent_files` back correctly after each restart.
- **A**: `p1.torrent` (data already in `/dl`) is added, status seeding, file renamed `p1.torrent.added`; the peer downloads it from the DUT intact. `notes.txt` ignored (stays), `garbage.torrent` stays untouched after 12 s of retries and nothing is added, `UPPER.TORRENT` (case-insensitive suffix) added and renamed `UPPER.TORRENT.added`, `dup.torrent` (duplicate of p1) is not added again and stays unrenamed (`Couldn't add torrent file 'dup.torrent'` logged by the reference). `m3.magnet` (a magnet link with the tracker URL): added, metadata and data from the peer, completes with SHA-256 equal, file renamed `m3.magnet.added`.
- **B (trash)**: `p4.torrent` is added and the file is removed (no `.added`); a duplicate `p4dup.torrent` is left in place; the earlier `dup.torrent` of A is processed at start-up and removed in both (watch dir scanned at start). Final torrent names identical.

### u8-blocklist
Blocklist text `unrelated range:192.0.2.1-192.0.2.9` plus `u8 peer:<ref2 ip>-<ref2 ip>` served over HTTP; tracker interval 5 s.
- `blocklist-size`: 0 initially; `blocklist_update` returns 2 and `session_get blocklist_size` is 2 (both); a second update with one rule returns 1.
- **A enabled, peer in the list, torrent added**: for 25 s `peers_connected` stays 0, `downloaded_ever` 0, peer `uploaded_ever` 0.
- **B `blocklist_enabled=false` at run time + reannounce**: connects, downloads (size still reported as 2 while disabled).
- **C enabled again mid-download**: the peer is dropped (`peers_connected` 0 after 1 s and after 9 s) and the progress stops (both).
- **D disabled again**: the download completes, SHA-256 equal.

## 4. Findings

None. Everything observed is identical between the Rust daemon and the reference. No new finding, no occurrence of F-U5-1 or F-U5-2 (client names were not examined by this unit).

Not covered (needs outside resources or is outside the brief): blocklist loading from a `/cfg/blocklists/` file at daemon start and the `.bin` conversion (the update path was used, which saves and loads the same list), `blocklist-update` from the real internet, `idle`/`ratio` seeding limits, scheduled alt-speed (`alt-speed-time-*`).

## 5. How to run

```
PROJ=u8 scripts/swarm.sh u8-move u8-rename          # about 5 min; keep calls under 10 min
PROJ=u8 scripts/swarm.sh u8-verify u8-remove        # about 4 min
PROJ=u8 scripts/swarm.sh u8-queue                   # about 6.5 min
PROJ=u8 scripts/swarm.sh u8-speed-down u8-speed-up  # about 6 min
PROJ=u8 scripts/swarm.sh u8-watch u8-blocklist      # about 4.5 min
LOG_SUFFIX=-run2 PROJ=u8 scripts/swarm.sh <scenario>   # second log of the same scenario
```
`PROJ` is optional (default `swarmp4`). Scenarios are listed by `scripts/swarm.sh list`.

## 6. Limits of these tests

- The peer is always the reference daemon; Rust-to-Rust behaviour under these operations was not run (the DUT pairs are rs1-vs-ref2 and ref1-vs-ref2).
- Observations are compared as listings and states sampled after the operation settles; a Rust difference that only shows in log text (not in RPC, disk or peer behaviour) is not detected.
- Timings are not asserted except for the speed limits; the 10.4 s start-up latency of every new connection (see the U5 doc) is part of every scenario's duration.
- Rates are measured through the daemon's own byte counters (`downloaded_ever`, `uploaded_ever`) sampled every 0.25 s, not on the wire.

## 7. Test bugs fixed on the way (not daemon issues)

`u8-move`: the first run's D check required complete data after a move=false (wrong expectation; made an observation) and the outside-new listing used a wrong slice. `u8-rename`: first used paths without the torrent name (both daemons answered `Invalid argument`); the partial-rename phase raced the 4 MiB write cache (reference had not yet written any file at 2 MiB, so the listing differed; raised to 6 MiB). `u8-speed-*`: the first runs failed my own bounds (105 % too tight for alt-speed/group; and the "up" case took the seeder's percent_done as the leecher's). `u8-watch`: one run installed a payload after the daemon had already added its torrent (race in the test).
