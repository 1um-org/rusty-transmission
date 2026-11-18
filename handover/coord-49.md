# COORD 49 handover (track C, cell C49): wave closed

State: cell C49 is on `port` at 6a8edc6d (fast-forward under target/port.lock, released). Branch C49 was rebased four times over B48, B50, A47 and B51. Only record files conflicted; both sides were kept. D- block D-5500..D-5599: used D-5500, 5510, 5520, 5590, 5591. inflight-C.txt is cleared. Briefs are in the session scratchpad (gone); gate brief pattern = target/sched/c46-gates.md.

Done:
- BUG-50b rest (D-5500): SHIM-B10 injective bformat!/bwrite!/bprint!/beprint! (autoref adapter; B and escaping types pass through; plane-16 text escaped), SHIM-B9 `FmtArg` (alignment by kind; all 175 `as &dyn Display` casts gone), D-1612 fallible writers (daemon and tr_getopt `--help` exit via output_exit_code; utils CLIs already did). DEV shim.001, shim.002, tr_getopt.006, daemon.254, daemon.255. Tests in shim, crates/daemon/tests/bug50b_writers.rs, crates/utils/tests/bug50b_writers.rs (GR before/after logs gr-C49-BUG50b-*). Closes D-1619.
- BUG-55c rest (D-5510): set_metadata_piece takes &[u8]; tr_torrent ptr+len wrapper kept for peer_msgs.rs (remove with that caller). DEV torrent_magnet.110. Unsafe torrent_magnet 6 -> 5.
- BUG-69 rest: tests/torrent_metainfo_test.rs:154 already held global_state_lock; no change (D-5520).
- Gates (D-5590, D-5591), final head e6c87a45 on port 275a0ac0: G0 ci-C49r5.log 1268/0/12 (base B51 1261/0/12), unsafe 3332 -> 3331; GRPC rpc-diff-C49g.log 2944/2690/254/29 = B51; GL difftest-lib-C49g.log 57 = B51; GPe difftest-peer-C49f.log = C46; GK disk-compat-C49.log 57/41 = C46 (pre-rebase).

Next / deferred:
- UNS-17a lpd `info_hash_str` (session.rs ~4265, tr_lpd.rs, tests/lpd_test.rs): dropped, because A47's UNS04b held the session.rs mediator sites. A47 is now on port, so the unit is free.
- Batch B10 now lacks only BUG-49 rest (BUG-50b rest is done).
- The tr_torrent::set_metadata_piece ptr wrapper goes when peer_msgs.rs takes the slice form (RW-14/15 or the next peer_msgs owner).
- No docker-ci was run (cell gate). C49 counts toward the next checkpoint (D-649); amd64-tests.sh follows it (D-677).

Gotchas:
- `port` moved by other tracks' code three times during the gate. Each time needed a rebase, G0, and the differential gates whose inputs changed. Keep-both resolutions repeatedly left a stale D-5500 or DEV-row duplicate: check `grep -c '^- D-<n> '` and `git diff port HEAD -- DECISIONS.md DEVIATIONS.md | grep '^-[^-]'` after every rebase.
- B50 edited daemon.rs, create.rs and rpcimpl.rs while they were in inflight-C (OWNER: keep theirs). There was no code conflict.
- One GRPC run was invalidated because another track's worker ran `docker rm -f` on our rpc-diff containers (D-676). A gaierror/dead `main` group means: re-run.
- The GL transports 301/302 difference was on port until B51 fixed it (D-676). The C49 head matched its own base both before and after.
- The paperwork worker (haiku) deleted its own scratch copy target/c49root/crates although its brief said not to delete; it was only a scratch copy, and there was no damage.
- Fixer's heavyC1.lock rmdir reported "No such file": the lock was already gone; no stale lock is left.

Cleanup (D-665): free disk was 80 GiB at the start of the wave, 115 GiB before the cleanup and 123 GiB after (other tracks also freed space). Removed: worktree target/wt/C49 (with its build dir); copy roots target/c49root and target/c49base; branch C49 6a8edc6d (= port). `docker compose -p swc down -v` found nothing. There are no C49 containers or images.
