# COORD 50 handover (track B, cell B50), wave closed

State: cell B50 is on `port`. I fast-forwarded port from ec6e2863 to 27c7592b, then committed D-5690, the checkpoint docker-ci logs and this handover, all under target/port.lock, which is now released. D- block D-5600..D-5699: used D-5600, D-5610, D-5620 and D-5690. inflight-B.txt: idle.

Done:
- Checkpoint docker-ci on port ec6e2863, cached (D-5690): DOCKER-CI PASS. arm64 build ok, smoke PASS; amd64 build ok, smoke PASS. This is the batch run for B08 and B11 (D-675). Logs: ci-logs/docker-ci-B50-ec6e2863.log and docker-{build,smoke}-B50-ec6e2863-{arm64,amd64}.log.
- UNS-19, partial (D-5600; ed53021e): daemon.rs and utils create.rs now use the safe `tr_getopt` through an `optsv` view, `std::process::id()`, and a safe `strtoul_dec` (a test checks it against libc). Unsafe went from 90 to 79 in daemon.rs (`grep -c`) and from 4 to 2 in create.rs. New tests: crates/daemon/tests/uns19_daemon.rs and crates/utils/tests/uns19_create.rs.
- UNS-01, partial (D-5610; ab1d75c6):
  - rpcimpl `sync_handlers`, `async_handlers` and `MAP_STORAGE` are now `LazyLock<BTreeMap>`, and the accessors are `Fn + Send + Sync`.
  - peer_mgr `Msec` is now `const BANDWIDTH_MSEC`.
  - rpcimpl.rs unsafe went from 159 to 152, with tests in `uns01_tests`.
  - DEV rows rpcimpl.450, .451 and .501 are updated.
  - D-5620: the fixer's untracked `[deviation:]` tag became a plain comment.
- Cell gate on 9c0e35ef (D-5690):
  - G0 ci-B50.log: 1257/0/12 summed (base 1250), unsafe 3504 -> 3484, MISSING 0, devcheck 0.
  - GRPC rpc-diff-B50.log: equal to B48b.
  - GDC arm64 smoke: PASS.
  - GL difftest-lib-B50.log: see Gotchas.

Next / rest:
- UNS-19 rest:
  - utils edit.rs (2), show.rs (12) and remote.rs (65). They are on C49's in-flight list, so they were not edited. The sites are `optarg` pointer reads and the `tr_getopt_ptr` wrappers, which can take the same `Option<&CStr>` form; the list is in docs/audit/batches/B50/UNS19-fixer-note.md.
  - daemon.rs raw `*mut tr_daemon` methods, libevent and FILE* calls, `CtorGuard` and frame-local state.
  - A follow-up `B50 UNS-19b` cell can run once C49 releases those files.
- UNS-01 rest: delete shim/global.rs, its two shim/mod.rs lines and its `Rc` test. shim/mod.rs is held by A47 and C49, so do this after both land.
- UNS-18 now has UNS-01's rpcimpl part. schedule-3 is not updated.

Cleanup (D-665): free disk was 112 GiB at wave start and 110 GiB after. Removed:
- Worktrees B50-DCI, B50-DCI2, B50-UNS19, B50-UNS01 and B50, the gate copy roots, and the build dirs.
- Branches B50 27c7592b (= port), B50-UNS01 3a1a8baa and B50-UNS19 627da1a8 (cherry-picked as ab1d75c6 and ed53021e; the code diff is empty).
- No swb project was used. The B50 docker-ci images reuse the rusty-transmission/transmission:<arch> tags; none were deleted.

Gotchas:
- GL `transports` mode: 301 of 302 differ against difftest-lib-C40 (C++ saves `[]`, Rust saves the list). Base ec6e2863 gives the same result (difftest-lib-B50-base.log), so B50 did not cause it. The cause is not found; it is an owed item for the OWNER.
- The gate worker ran `docker rm -f` on rdref/rdrust containers and removed C49's rpc-diff containers rdref-48894 and rdrust-48894 mid-run. C49's group d163pre may be invalid. Tell gate workers to remove only containers with their own PID suffix.
- Fixers wrote free-text `[deviation: ...]` tags, which devcheck rejects without a DEV row. Tell fixers to use a DEV id or a plain comment.
- The paperwork worker's duplicate check reports D-5600 only because D-675's prose mentions "D-5600..D-5699". It is not a real duplicate.
