# worker-98-11 handover (RW-19b S8; context limit after S8a)

## State
- Worktree `target/wt/A98-S8`, branch A98-S8, head 1ca78b14. Commits: d57a28fa (S8a goldens, base form), 4aa1a743
  (BUG-93 test, fails on base), 1ca78b14 (S8a code + G26r + note). S8a is complete; evidence and paperwork texts in
  `RW-19b-S8-note.md` sec. S8a.
- Build dirs kept for reviewers: `target/linux` (stable), `target/linux-asan` (nightly ASan). `upstream/` copied in
  (rsync, no .git; needed by the sys crates' build scripts). Heavy slot `target/heavyA3.lock` belongs to the COORD.
- Unsafe after S8a: production -1 measured (S8a row +2 booked), tests +17.

## Next: S8b (row +4) then S8c (row +5), each its own commit, goldens first
Design sec. 3.4 / 3.5 / 5 and review F1, F8 apply. Order per sub-stage: write the golden in base form, commit, show
it failing under its mutation in the container, then code, then the named filters, fmt, count-unsafe split.
- S8b: by-id `pub(crate) fn on_block_received_queued(session, id, block)`, `on_piece_completed(session, id, piece)`,
  `on_file_completed(session, id, file)` (torrent.rs ~7385-7537; lookup `(*session).torrents_.get(id)`, return on null,
  F8); `close_torrent_file(this, tor_id, file)` and `cache_flush_file(this, tor_id, file)` (session.rs; `flush_file_in`
  by id in cache.rs ~169); caller peer_mgr.rs:3159; test-only wrapper `on_block_received` by-id (+1). Call lines:
  move_test.rs:209, c37_regress.rs:178, cache_test.rs:34-36 (`close_file` helper), cache_session_thread_test.rs:44-46,
  rw18 mode-1 line (`cache_flush_file(s, id, 0)`). Golden G27f `cacheS8FileCompletedErrorStopsBeforeMtime` (design
  sec. 5; reuse `s8_case`/`s8_on`/`s8_setup` in cache_session_thread_test.rs; block 0 is in file 0 of the zero torrent;
  resume read for `progress.mtimes[0]`), mutation M27f (mtime store above close_torrent_file).
- S8c: `set_sequential_download_queued` -> `pub(crate) unsafe fn(this: *mut, ..)` (+2), wrapper (+1), rpcimpl.rs:1155
  raw call (+1, granted), `do_idle_work` raw (+1; c37:181), `drain_pending_signals_` / `emit_pending_signals_own` (D2,
  torrent.rs ~2865-2905) used by `init_files_wanted` and the three init wrappers, `wishlist_notify` builds `med` inside
  `if let Some(w)` (D1, peer_mgr.rs ~4789-4795), `flush_torrent_files(this, tor_id)` + drop `flush_torrent_own`. Review
  F1: doc line "bootstrapping only" on the four wrappers, runtime test callers (rw15a :263-264, c37 :199-201) to the raw
  queued fn + `emit_pending_signals` (rw15a is track A? check `target/sched/inflight-*.txt`; if not, name it forced),
  wrappers `pub(crate)` if no caller outside the crate. Golden G27s, mutation M27s.

## Gotchas
- Docker: `docker run --rm --name swa-98-11-<step> --label com.docker.compose.project=swa --user uid:gid -v
  <wt>:/w -v rusty-transmission-cargo-registry:/cargo -w /w -e HOME=/tmp -e CARGO_HOME=/cargo -e
  RUSTUP_HOME=/usr/local/rustup -e CARGO_TARGET_DIR=/w/target/linux ... rusty-transmission/dev:latest bash -c "..."`.
  The harness moves a run over 180 s to the background: block with `docker wait <name>`.
- Several mutations can share one run when each golden is reached by one of them only; an inline-stop mutation on the
  read path aborts the process (UAF): run it without the BUG-93 test.
- `bformat!` with a method call argument can be ambiguous (E0034): bind to a typed local first.
- cache_test's `refs()` hands out a `&mut tr_torrent`: re-derive it after any call that may stop the torrent.
- `cargo fmt --all --check` runs on the host (rustfmt only); only some test files are formatted.
