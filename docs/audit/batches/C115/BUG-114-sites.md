# BUG-114: single-shot file read/write sites (worker 115-W2)

Base 474a8ef5e. Short transfer = a read(2)/write(2)/pread/pwrite that moves fewer bytes than asked (Miri makes fd operations short by seed; real files and signals can too).

## Fixed

| Site | Verdict |
|---|---|
| crates/libtransmission/src/utils.rs `tr_file_read` (was one `tr_sys_file_read`, ~729) | FIXED: loops (`tr_file_read_full`) until size or EOF; DEV utils.130. Covers every `tr_file_read` caller listed below. |
| crates/libtransmission/src/file_posix.rs `tr_sys_file_copy` fallback loop (~931) | FIXED: a short write is continued; before, `bytes_written != bytes_read` was EIO. DEV file_posix.130. |
| crates/daemon/src/daemon.rs `write_pidfile` (~1088) | FIXED: a short write of the pid is continued; before, a short write was an error. DEV daemon.280. |

## Already correct (loops or checks the count)

| Site | Verdict |
|---|---|
| crates/libtransmission/src/inout.rs:136 `read_entire_buf` (read_at_slice), :172 `write_entire_buf` (write_at) | OK: loop until the buffer is done (upstream form). |
| crates/libtransmission/src/utils.rs `tr_file_save` write (~854) | OK: loops on `n_written`. |
| crates/libtransmission/src/makemeta.rs:885 `tr_sys_file_read` in the hash loop | OK: loops on `left_in_piece`, advances by `n_read`. |
| crates/libtransmission/src/open_files.rs:268 `tr_sys_file_write_at(&[0], length-1)` | OK: one byte cannot be short. |
| crates/libtransmission/src/open_files.rs:341 preallocation fallback `tr_sys_file_write` | OK: `length -= bytes_written`, loops. |
| crates/libtransmission/src/blocklist.rs 380-408 (`write_all`), 981/1035 (`read_exact`); torrent_magnet.rs:385 (`read_exact`); shim/random.rs:15 | OK: std exact helpers retry short transfers. |
| crates/utils/src/remote.rs:640, crates/daemon/src/daemon.rs:411, torrent_metainfo.rs:1103, resume.rs:517, torrent_ctor.rs:633, rpc_server.rs:1418 (`tr_file_read` callers) | OK after the `tr_file_read` fix. |
| crates/libtransmission/src/rpc_conn.rs:159/223, remote.rs:2907-2938 | not file I/O: sockets, outside this unit. |

## Reserved files (listed, not edited)

| Site | Verdict |
|---|---|
| crates/libtransmission/src/verify.rs:437 `tr_sys_file_read_at_slice` | OK, not edited: the pass loop advances by `num_read` and hashes only the bytes read, so a short read continues on the next pass; only a 0-byte read or error is skipped over (upstream design, the piece then fails its hash). |
| crates/libtransmission/src/session.rs:7099, variant.rs:2321, platform.rs:217 (`tr_file_read` callers) | OK after the `tr_file_read` fix; no change needed. |
| crates/libtransmission/src/peer_io.rs:2561, peer_socket.rs | sockets, test code; not file transfers. |

## Status line for PLAN-units-bugs.md (entry exists on `port` only, not on this base; add at integration)
- Status (C115): done. `tr_file_read_full` loops until size/EOF (DEV utils.130), copy fallback and write_pidfile continue short writes (DEV file_posix.130, daemon.280). Miri seeds 1001/1003/1005: base loadsState tests time out at 400 s, head passes (ci-logs/C115-W2b-*). Pipe test bug114_file_read_full_continues_short_reads_on_a_pipe.

## Evidence
- Base timeouts (ci-logs/C115-W2b-base-*, results in C115-W2b-base-results.tsv; MIRI_TIMEOUT=400, load 17-23): seed 1001 ExpiredId timeout and stopsBootstrapping "pinged_ 3 vs 0"; seeds 1003 and 1005 loadsState and ExpiredId timeouts. Re-check at load 3-5 (ci-logs/C115-R5-base-1003.log, C115-R5-base-1005.log): ExpiredId timeout at 1003 reproduced, 1005 clean.
- Head clean on all seeds 1001/1003/1005 (ci-logs/C115-W2b-head-*).
- stopsBootstrappingWhenSwarmHealthIsGoodEnough at base 1e424ed54, seed 1001, WITH -Zmiri-no-short-fd-operations: PASS (ci-logs/C115-W2c-base-1001-noshort.log). Tied to short fd operations, recorded under BUG-114 (base fail 1001 without flag, pass with flag, head pass).
- Pipe test made deterministic (writer holds the rest of the data until the reader's first single read; no sleeps): 20/20 passes in the container, ci-logs/C115-W2c-pipe-x20.log.
