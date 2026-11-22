# BUG-106 / BUG-103 Part B (A106-J1): run plan for the run worker (after review RJ1)

Written by 110-J1F. Written only; nothing here has been run. Rules: `target/sched/a106-worker-rules.md` and
`RULEBOOK-OPS.md` (foreground runs, no shell loops on the host, one explicit path per delete, heavy slot named by the
COORD, `df -h` >= 20 GiB free, project swa only, delete `target/wt/A106-J1/target` before reporting). Run in the container
(`scripts/dev.sh ...`); no crash is simulated.

## 0. Setup

1. Worktree `target/wt/A106-J1`, branch A106-J1, with the HK-46 patch cherry-picked on it before the run (written on
   branch A106-H46; file `docs/audit/batches/A106/HK-46-locked-lines.patch`).
2. Patches applied, uncommitted, for EVERY build (apply with `git apply <patch>`; if one does not apply, or none is needed
   to compile, say so in the log header):
   - `docs/audit/batches/A106/BUG-95-locked-lines.patch`
   - `docs/audit/batches/A106/S4-locked-lines.patch`
   - `docs/audit/batches/A106/RW-19d-locked-lines.patch`
   - `docs/audit/batches/A106/HK-46-locked-lines.patch` (needed to compile on the cherry-picked head; apply it if it is a
     patch file that is not already committed)
3. Every log's first lines: `# patches: <list of the applied patches>`, `# commit: <git rev-parse HEAD>`, `# base|head`,
   `# load: <uptime>`. Logs go to `docs/audit/batches/A106/J1-r2-<name>.log` and are committed on A106-J1 with the plan
   result.
4. `upstream/` is needed only if the cell's rule says so (rsync form of RULEBOOK-OPS, never `.git`).

## 1. S2: base re-run with the CURRENT test text (T5, T1, T4; expected FAIL on the base)

The review found that `J1-base-fail-native.log` came from an older text of the test file. Re-run the base with the test file
exactly as committed at A106-J1 head (including the S1 changes of this commit).

Base production = the four production files as of the tests commit b6872a8e (before ed9ca18d and f351551d; fdbc0fde code
plus the cfg(test) hooks of b6872a8e). From the worktree root, one command per file, with the head test files left alone:

    git show b6872a8e:crates/libtransmission/src/torrent.rs > crates/libtransmission/src/torrent.rs
    git show b6872a8e:crates/libtransmission/src/session.rs > crates/libtransmission/src/session.rs
    git show b6872a8e:crates/libtransmission/src/shim/conc.rs > crates/libtransmission/src/shim/conc.rs
    git show b6872a8e:crates/libtransmission/src/tr_utp.rs > crates/libtransmission/src/tr_utp.rs

(`session_thread.rs` and `tests/bug106_regress.rs` are the same at b6872a8e as the hooks need; `session_thread.rs` is not
touched by f351551d/ed9ca18d, so it stays at head. If the base does not compile because of the patches, or a head-only
symbol in a test file is missing, report it rather than editing.) Do the base run on a separate copy of the worktree or
restore the four files afterwards with `git checkout -- <each file>` (one path per command).

Then, native and under ASan, in the container:

    scripts/dev.sh cargo test -p libtransmission --lib -- tests::bug106_regress::bug106_dropped_unrun_returns_null tests::bug106_regress::bug106_refused_post_returns_null_at_once
    (T1 is the test named for the add and the duplicate check on the session thread in bug106_regress.rs: list the
    names with `-- --list` first and run T5, T1, T4 by their exact names)
    scripts/asan.sh test tests::bug106_regress

Expected on the base: T5, T1 and T4 FAIL natively (T5 now at the S1 asserts: `queued_now`/`dropped` or the null
assertion; the log must show the panic line numbers of the CURRENT file). T2a-c fail under ASan with the UAF (as the old
`J1-base-fail-asan-*.log`). T6 passes. Record panic lines and compare with the file with `sed -n '<line>p'`.

Expected on the head (restore the four files with `git checkout -- <path>` each; keep the patches): all 7 tests of
bug106_regress pass natively and under ASan, T5 included, with no hang (T5 now bounds its wait to LONG = 60 s).

## 2. Module tests on the head (native; the touched modules)

`tests::torrent`, `tests::session` (names as in the earlier `J1-t-*.log`), `tests::rpc`, the utp/net/bug103/rw19d set,
`tests::watchdir`, and the daemon tests rw25_sighup_reloads_settings and rw31e_signal_mask_per_thread. Same commands as
`docs/audit/batches/A106/J1-t-{torrent,session,rpc,utp-net-bug103-rw19d,watchdir,daemon}.log` (read their first lines).

## 3. S4: the nine test modules that call tr_torrentNew off the session thread (the COORD's gate item)

Review S4: these have no worker evidence; the cell gate's full `scripts/asan.sh test` must pass them, watched by name for
a hang. Each is a test thread (not the session thread) calling `tr_torrentNew`, directly or through a fixture.
Direct callers (call site):

1. `crates/libtransmission/src/tests/bug54_regress.rs:83`
2. `crates/libtransmission/src/tests/c30_tor_regress.rs:207`
3. `crates/libtransmission/src/tests/resume_test.rs:312`
4. `crates/libtransmission/src/tests/rw15c_regress.rs:38`

Through the fixture (`test_fixtures.rs:742`, `createTorrentAndWaitForVerifyDone`, holding `verified_mutex_` across the
call: review S3; reached by `zeroTorrentInit`, `test_fixtures.rs:902`; the modules listed in the review):

5. `crates/libtransmission/src/tests/phase6_regress.rs` (calls zeroTorrentInit/createTorrent through the fixture)
6. `crates/libtransmission/src/tests/rw22_regress.rs:364`, `:405`, `:431`
7. `crates/libtransmission/src/tests/uns18_regress.rs`
8. `crates/libtransmission/src/tests/rs07b_sitename_golden.rs:92` and `rs07b_trackerstats_golden.rs:102` (counted as one
   item, "rs07b_*_golden")
9. `crates/libtransmission/src/tests/bug85_regress.rs`

Items 5, 7 and 9 have no literal `tr_torrentNew`, `zeroTorrentInit` or `createTorrent` line (checked by grep, 110-RJ1run): they use
the `SessionTest` fixture and call `tr_rpc_request_exec` / `tr_rpc_request_exec__2` from the test thread, so the add (if the
request reaches `torrent_add`) happens through the RPC handler, not through a fixture add. Call lines: item 5
`crates/libtransmission/src/tests/phase6_regress.rs:55` (`tr_rpc_request_exec`), item 7 `uns18_regress.rs:18`
(`tr_rpc_request_exec__2`, its torrent_add requests use nonexistent files or bad metainfo), item 9 `bug85_regress.rs:20`
(`tr_rpc_request_exec__2`, group-set requests; no torrent add). Other callers of
`tr_torrentNew` found by grep in tests (also off the session thread): bug103_regress, bug86_regress (2), rename_test,
rw10_webseed_golden, rw15a_regress (2), rw15b_regress, rw18_regress (9), rw19c_regress, rw19c_wave2_regress,
rw20c_regress, rw27_regress, uns07r_regress, and `createTorrentAndWaitForVerifyDone` users in announcer_test, cache_test,
move_test, rpc_test and others; the gate's full ASan run covers them all.

Gate command (COORD): the full `scripts/asan.sh test`, rc 0; grep the run for these modules by name.
