# RW-19b S2 code review (reviewer 92-R2, opus), commit 5191ec48

Against `RW-19b-design.md` r3 (sec. 3.3, 5, 6, 10 N2/N3/N4/N9) and `RW-19b-S2-note.md`. Lines are of 5191ec48,
`crates/libtransmission/src/` unless named.

## Verdict: FIX (records and one golden; no code change required)

The code is correct and matches the design. Two required changes: the unsafe booking (F1) and a golden for the
own-path write-error order (F2). I ran that golden on base and on S2, and the output is identical (evidence below). F3
is a nit. F4 is a pre-existing finding that needs a home outside S2.

## What was checked (all OK unless a finding says otherwise)
- **No torrent/session/Cache/tr_torrents `&mut` over a live protected reference on the success paths.**
  - `write_span` (cache.rs:107-137): the registry test is `reg.get(tor_id).is_null()`, a raw pointer that is never
    dereferenced (N3).
  - Own branch: `loc` comes from `own`, and the write is `tr_ioWrite_io(&tr_torrent)`. `torrent_of` (`&mut`) runs only
    under `if error.operator_bool()` (:120-124), with `if let`, not an unwrap (L2 kept).
  - `own.filter(|t| t.id() == tor_id)` always matches in practice, because `flush_range` builds spans for `tor_id` only.
  - IO (inout.rs:419-425): `IoSession` borrows the places `open_files_` and `session_stats_` and copies two `settings_`
    values. These are disjoint from `torrents_` and from the boxed Cache. No `&mut *tor.session` is left (grep).
  - The getters it replaces return exactly these places: `openFiles` session.rs:2429, `stats` :2633,
    `preallocationMode` :2801 and `isIncompleteFileNamingEnabled` :3076 (via `settings`).
  - 26f fns (session.rs:8072, :8083, :8102): place borrows only. R0 (torrent.rs:4338): `tr_torrents::get` is `&self`
    (torrents.rs:64), so this is a shared retag. 26b' (peer_msgs.rs:4761-4772): place borrows only.
- **Error paths.** The own-path error step (torrent `&mut` via `torrent_of`, then `tr_ioWrite_failed` and `stop_mut`)
  runs under the caller's protected `&tr_torrent`. That is the r3 N4 residual, listed for S8 and not widened here.
  - New protector frames: torrent.rs:4478 (`stop_now`) and :4511 (`tr_torrentRemoveInSessionThread`), as the design
    states. Base is UB at the same event (item 28).
  - `tr_ioWrite` IO step vs error step: same statements, same order (inout.rs:543-581). The error test is repeated in
    `tr_ioWrite_failed`, so calling it on success is a no-op.
  - Flush failures, read-path flush errors (`map_err(|_| EIO)`, cache.rs:255) and `close_torrent_file` (result still
    dropped, as base): all unchanged.
  - The nested `stop_now` -> `close_torrent_files` re-entry while the outer `&mut Cache` is live is still the S8
    residual. It is not new: base formed a whole-session `&mut` there.
- **`flush_torrent_own` vs by-id `flush_torrent_in`.**
  - Every production flush of a caller-held torrent is own: `read` and `flush_file_in` pass `Some(tor)`;
    `flush_torrent_files` and `close_torrent_files` call `flush_torrent_own`; `close_torrent_file` calls `flush_file`.
  - By id (`None`): `flush_biggest`/`trim`, the write-through `write`, and `flush_torrent` (now test-only:
    cache_test.rs:95, :446, :534, :538, :540).
  - All 7 torrent.rs callers and 2 test callers were updated (grep).
- **cache.007 check kept on the own path.** It runs before the branch, for both paths, with the same log text.
  `Ok(())` as base.
- **Behaviour identical to base.**
  - Order: registry test (and its log), collect, `block_loc`, write, then on error set_local_error, stop, err, stats.
  - The flush ranges are unchanged. The differential oracle `cacheRewriteMatchesOldImplementation` covers `read` and
    `flush_file` (own path) for disk content, result codes and stats.
  - The error order was checked by experiment (F2): identical.
- **Edits within the inflight S2 ranges:** cache.rs 102-260; inout.rs 206-262, 298-307, 329, 419-425, 482 and 530-556 (the
  helpers are inserted at base :556); session.rs base 8065-8099 (= inflight 8033-8067 + 32 from S1); torrent.rs
  1552, 4338, 4478, 4511, 5258, 6649, 7250, 7284 (each inside its listed range); peer_msgs.rs 4761-4772; the two test
  ranges. No `//|` line moved or changed (all are context in the diff).
- **SAFETY lines.** Each new or rewritten block has its `// SAFETY:` directly above it: session.rs :8073, :8085,
  :8103; inout.rs :423; peer_msgs.rs :4764. No new assert or unwrap on the session thread (the two `.unwrap()` on
  `cache` existed before).
- **The 4 changed test lines** (cache_test.rs:35-36, cache_session_thread_test.rs:45-46) are justified. They are
  forced by the C10 receiver: same call, same arguments, no assert touched, no test removed.
- **M26c was killed for the right reason.** `Cache::read` `first..=last` -> `last..=last` leaves block 0 cached
  (len 1) and a hole on disk (`[0 x 8, 0x5A x 8]`). The G26b assert at rw18_regress.rs:1527 fails on exactly that
  snapshot (`ci-logs/A92-S2-mutations.log`, rc 101, 10 other rw19b ok, file restored with `cmp`).
  - Limit: no behavioural mutation can tell the own branch from the `None` branch, because both write the same bytes.
    Only Miri could, and the design rules Miri out for S2 (C7). Accepted.
- **Logs.** `A92-S2-before.log` / `-after.log`: 355/0/0 each, the same test-name set (diffed). Unsafe re-measured with
  `scripts/count-unsafe.sh` at 5191ec48: TOTAL 1839/1897; session.rs 269, torrent.rs 172, the two test files 8 and 6.
  This matches the note.

## Findings

1. **D-685 booking: the production -2 and test -2 are moves, not removals** (note sec. "Unsafe", table row "torrent.rs
   -5 (... blocks removed)"; DEVIATIONS rows carry no count).
   - The 5 caller blocks (torrent.rs:1552, :5258, :6649, :7250, :7284) did not stop dereferencing the session pointer.
     The deref moved into the 3 C10 helper blocks (session.rs:8074, :8086, :8104).
   - The 2 test blocks moved the same way, into those helpers.
   - The design books it so ("3 blocks hold the moved unsafe of 5 callers", Δp booked 0). Nothing was hidden, but the
     note's wording "removed" invites a count of -2 real removals.
   - Required:
     - Replace the torrent.rs row reason with "-5 (blocks moved into the 3 C10 fns; D-685: removed 0, moved 5 -> 3)".
     - Add one line under the table: "D-685: production removed 0, moved 5 into 3 helper blocks, net -2; tests removed
       0, moved 2 (now inside the C10 fns), net -2."
     - Carry the same split into the cell record and LEDGER row of RW-19b, so the final report counts these 4 as moved.
2. **Missing golden: the own-path write-error order** (cache.rs:118-125, inout.rs:543-581, session.rs:8083-8097).
   - S2 changed the shape of exactly this path: IO/error split, `torrent_of` re-lookup only on error, and the nested
     `stop_now` -> `close_torrent_files` now on the own path. S8 will rewrite it again (executor).
   - No test drives a write error through `read`, `flush_file` or `close_torrent_files`. The two existing error tests
     (`cacheTrimErrorGoesToOwningTorrent`, `cacheTrimErrorOnSessionThreadIsDeterministic`) take the `None` trim path.
   - I wrote and ran the golden as a scratch test, uncommitted and since removed (`ci-logs/A92-S2-review-errpath-test.diff`).
     It produced byte-identical output on base b322833d (the 7 S2 source files checked out from the base) and on
     5191ec48 (`ci-logs/A92-S2-review-errpath-base.log`, `-s2.log`; `diff` rc 0; 3 passed each).
   - Required: append it to tests/rw18_regress.rs as `rw19b_own_flush_error_{read,flush_file,stop}`. This is an
     additions-only file range: the COORD extends the inflight line. Run it on b322833d and on the S2 head; log both.
   - Form: one session-thread closure per case (C9), snapshot returned, asserts on the test thread.
     - Torrent from `rw19_torrent`; wait for the add-verify as G26b does. Then `tr_logSetLevel(TR_LOG_INFO)`,
       `tr_logSetQueueEnabled(true)`, drain with `tr_logGetQueue_vec()`.
     - In the closure: `(*s).open_files_.close_torrent(id)`. Make every write fail, then `write_block_in(.., 0, [0xA5 x
       bs])` (rc 0, cached), then the case:
       - read: `read_block_slice` of `[bs-8, bs+8)`;
       - flush_file: `flush_file(.., &*tor, 0)`;
       - stop: `tr_torrentStop(tor)`.
     - Snapshot: (w0, rc, `cache.len()`, `error_type().0`, errmsg, `is_running_`, queued (level, message) list).
     - Disable the queue after the closure.
   - Root-safe failure: my run used `chmod 0555` on the download dir, which root ignores, and docker-ci may run as root.
     Use a two-file torrent (`files` list, name `D`). Before the write, put a regular file at `<download_dir>/D`, as
     `cacheTrimErrorGoesToOwningTorrent` does. Then `get_fd` takes the not-found, create branch and fails with ENOTDIR
     even as root.
   - Expected (observed with EACCES; with ENOTDIR the code is 20):
     - read: rc 5 (EIO);
     - flush_file: rc = the errno;
     - stop: rc 0.
     - In all three: cache len 0, error_type 3 (LOCAL), errmsg "Couldn't get '<file>': <strerror> (<errno>)", and not
       running.
     - Log order, read and flush_file: [Couldn't open, Pausing torrent, Couldn't open, Failed to flush torrent N,
       Discarding unflushed cached blocks of torrent N].
     - Log order, stop: [Pausing torrent, Couldn't open, Pausing torrent, Couldn't open, (Failed to flush, Discarding)
       x2].
   - This pins the order (local error before stop, the nested close-flush, the outer EIO or discard), which S2 could
     have changed and S8 will change.
3. **Nit, DEV inout.013 upstream range** (DEVIATIONS.md:2279). `libtransmission/inout.cc:256-271` reaches into
   `tr_ioTestPiece` (:271), while upstream `tr_ioWrite` is :256-269. Required: `inout.cc:256-269`. Everything else in
   the 6 rows is correct in form (DEV 6 fields, p6-refactor; CORRECTION `id | text`) and in content. The tag lines 546,
   555, 564 and 573 match. The new bare `// [deviation: session.459]` above `close_torrent_file` (session.rs:8101) is
   covered by CORRECTION session.459. devcheck rc 0.
4. **Pre-existing, not S2, needs a home: a write to an existing path that cannot be opened is dropped silently.**
   - `get_fd` (inout.rs:227-233) returns `open_files.get__2(..)` from the `found` branch without setting `error`, as
     upstream does (inout.cc:96-99). `read_or_write_bytes` then returns with no error (:352-354).
   - So `tr_ioWrite` returns 0, the Cache drops the span as written, and the data is lost, with only the open_files
     "Couldn't open" log.
   - Seen in my first scratch run: a directory in place of the file gave w0 0, flush_file rc 0, cache len 0, no local
     error. Same on base.
   - Required: an UPSTREAM_BUGS entry and a BUG unit (OWNER to place). Not an S2 blocker.

## Observation (no change asked)
C10 makes `flush_torrent_files`/`close_torrent_files`/`close_torrent_file` safe `pub(crate)` fns that dereference a
caller-supplied `*mut tr_session`. This is the ruled crate form (`stop_by_id`, `run_for_torrent`), but such a fn is
unsound as an API: a null or stale pointer from safe code is UB. The test callers now pass a raw pointer to a safe fn.
This is acceptable under C10 and is recorded here only so that the D-685 count (F1) is read with it in mind.

## Evidence (reviewer runs; heavyA3; Linux dev container via scripts/dev.sh)
- 5191ec48 + scratch golden: `cargo test -p libtransmission --lib -- rv92 --test-threads=1` gave 3 passed
  (`ci-logs/A92-S2-review-errpath-s2.log`).
- Same with the 7 S2 source files at b322833d: 3 passed, output identical (`diff` rc 0;
  `ci-logs/A92-S2-review-errpath-base.log`).
- Sources restored with `git checkout 5191ec48 -- <the 8 files>`; `git status` shows no tracked change. The review
  logs and the test diff are left untracked for the COORD.
- `scripts/count-unsafe.sh` at 5191ec48: TOTAL unsafe 1839, SAFETY 1897.
