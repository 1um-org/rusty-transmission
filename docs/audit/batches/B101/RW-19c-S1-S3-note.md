# RW-19c S1-S3 note (worker 101-C1; branch B101 on 0f621986)

Commits: S1 f6add9d1, S2 a9f190b9, S3 8b051b25, `# Safety` comment daa6855e. Line numbers are of the post-RS-05 tree (design lines are of 520bd0f3).
Unsafe (scripts/count-unsafe.sh, TOTAL; all deltas are in session.rs, production): base 1970 -> S1 1968 (-2, booked -2) -> S2 1966 (-2, booked -2) -> S3 1965 (-1, booked -1, Q4 as a removal).
Tests after each stage, `cargo test -p libtransmission -- tests::rw19c_regress announcer session_test web_test torrent_queue_test tests::rpc`: lib 141 passed / 2 ignored (rw19c_regress 12/12), integration 10 passed; identical before S1 and after S1, S2, S3. After S3 also bug40_regress, bug54_regress, uns06b_regress: 12 passed. Build clean (no warning). No test line changed.

## S1
- announcer.rs 782, 1516, 2433, 3123, 3584: `torrents()` -> `torrents__2()`, SAFETY texts say shared borrow; 2628: `unsafe { (*session).set_global_address(&..) }` with new SAFETY text (the 2627 text also dropped its stale session.rs line reference).
- session.rs 2635-2640: `pub fn set_global_address(&self, addr)` (safe), tag `[DEV session.559]` (OWNER Q8; replaces the session.101 tag); 3859, 3939: SAFETY texts of the two mediator `get__2` reads reworded (no `&mut tr_session` is formed).
- Unsafe -2 (the `unsafe fn` marker and the block); announcer.rs 0.
- Mutations (golden only, each killed; logs ci-logs/rw19c-S-<id>.log): M3a, M3b, M4a, M4b, M5, M6 FAILED as expected; M4c SIGABRT in the container (expected).

## S2
- session.rs 547-590: `tr_session__QueueMediator<'a> { config_dir_: &'a [u8], torrents_: &'a tr_torrents }`, `new(config_dir, torrents)`, `config_dir` = `to_vec()`, `store_filename` reads `self.torrents_.get(id)` (tor deref unchanged). Fields `torrent_queue_mediator_` and `alt_speed_mediator_`, their placeholders in `tr_session::new` and the re-creation lines removed; three call sites build `tr_session__QueueMediator::new(&(*this).config_dir_, &(*this).torrents_)` inside the existing unsafe contexts (save timer path, close, load torrents).
- New DEV tag `[DEV session.615]` at the per-call mediator (design: "new row"; 559 is Q8's, 560-569 and up to 614 are in use) and the DEV session.457 comment narrowed. Paperwork: add rows session.559 and session.615, narrow 457.
- Unsafe -2 (config_dir read, store_filename read).
- Mutations: M1a, M1b (adapted: `[config_dir_, b"/resume"].concat()`, since the mediator no longer has a session), M1c, M1d, M2 all killed. M10b not applied (it edits pre-existing code, not the new code).

## S3
- web.rs 740 `fetch(&self)`; session.rs `tr_session::fetch`: `if let Some(web) = unsafe { (*this).web_.as_deref() } { web.fetch(options) }`; session.100 tag text says why the raw receiver stays.
- Unsafe -1 (removal). Test bindings: no `unused_mut` warning appeared, nothing listed.
- Mutation: M7b (`web_` filtered out) killed by `fetch_bad_url_completes_inline_on_session_thread`. M7a, M8, M9a-c are on pre-existing lines, not applied.

## `# Safety` of tr_sessionClose
Comment only (daa6855e): now says the caller is not on the session thread (body asserts `!am_in_session_thread()`).
