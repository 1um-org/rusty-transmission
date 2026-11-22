# RW-19c S1-S3 code review (worker 101-R4, opus; review only, no cargo, no Docker)

Reviewed: `git diff 0f621986 c9127bbe -- crates/` (S1 f6add9d1, S2 a9f190b9, S3 8b051b25, `# Safety` daa6855e), against
RW-19c-design.md r2 (sec. 2 S1-S3, 4.3, 4.5), RW-19c-S1-S3-note.md, OWNER rulings Q1, Q4, Q8. Lines below are of
c9127bbe unless marked "@520bd0f3" (the grant's base).

## Verdict: ACCEPT WITH CHANGES (one MF: three comment lines outside the grant; code is sound)

## MF
- **MF-1 Comment lines outside the grant.** session.rs:8003-8005 (the "mediator-holding members ... [deviation:
  session.457] ..." comment in `tr_session::new`) are session.rs 8419-8421 @520bd0f3; the grant (inflight-B "OWNER
  rulings") starts at 8422. Line mapping: `git diff -U0 0f621986 c9127bbe` hunk old 8008-8011 maps through
  `git diff 520bd0f3 0f621986` to 8419-8422. Fix: restore the three lines to their 0f621986 text (it stays true: the
  remaining mediator-holding members are still built with a placeholder), or get the OWNER to add 8419-8421
  (comment only) to the grant. No overlap with track C (C100 holds 8494 @A98 = @520bd0f3; c8a872f2 and 520bd0f3 have
  no crates/ difference).

## SF
- **SF-1 Records the note leaves out.** The note's paperwork list names only session.559, session.615 and the 457
  narrowing. The code also (a) drops the `[deviation: session.101]` tag (DEVIATIONS.md:1131 now has no tag in code:
  needs WITHDRAWN/CORRECTION pointing at session.559), (b) rewords the session.100 tag text (row 1130 still says the
  raw receiver exists to avoid `&mut tr_session`; the new reason is the BUG-40 done re-entry), and (c) changes
  web.rs:740 `tr_web::fetch(&mut self)` -> `&self` against upstream's non-const `void fetch(FetchOptions&&)`
  (web.h:96) with no tag. Design sec. S6 lists all three; make sure S6 carries them, and the web row needs a tag line
  above web.rs:740 (outside the S3 grant "among 209-221, 701-703, 733, 740": ask for 739 insert with S6, as Q8 did
  for session.559).
- **SF-2 `# Safety` of tr_sessionClose still omits that the call frees the session.** session.rs:6469: the thread
  clause now matches the body (`TR_ASSERT!(!am_in_session_thread())`, post closeImplPart1 via
  `run_in_session_thread`, `closed_future.wait()`; upstream session.cc:1518-1534). The body then runs
  `drop(Box::from_raw(session))` (6498): the pointer must come from the session constructor's `Box::into_raw`
  and is dangling after return. Suggest adding on the same granted line: "...; the session must come from
  tr_sessionInit and is freed by the call (not used afterwards)". Optional, pre-existing gap.

## Checks
1. **Soundness, S1 (announcer).** announcer.rs 782, 1516, 2433, 3123, 3584 now call `torrents__2(&self)`
   (session.rs:1635, upstream `torrents() const`): a shared retag of the session instead of a whole-session `&mut`.
   `get`/`get__2`/`iter` are `&self` (torrents.rs:64, 381, 258) and return raw `*mut tr_torrent` copied out of the
   heap Vecs, so no borrow outlives the lookup except at 3584, where the `slice::Iter` over `by_hash_` lives across
   the loop: the body reads `(*tor).id()` and the announcer's own map (`announcer_` is `Box<dyn tr_announcer>`,
   session.rs:3317, separate allocation) and writes no session memory, so the shared tag stays valid. Torrents are
   separate allocations; `callback(&mut *tor, ..)` at 785 runs with no session borrow live. Remaining, not a
   regression: the shared retag is still a read of all session bytes, so a protected `&mut` of a session field up the
   stack would conflict; the old `&mut` retag conflicted with strictly more (any protected `&` too, e.g. the
   BUG-40 inline done under `WebMediator::run(&self)`). The SAFETY texts claim only "shared borrow": true.
2. **`set_global_address(&self)`** (session.rs:2637, DEV session.559, Q8). `ip_cache_` is
   `Option<Rc<tr_ip_cache>>` (heap); `set_global_addr(&self)` (ip_cache.rs:634) writes `global_addr_` under
   `state_: Mutex` (181-183): interior mutability inside UnsafeCell, so a write through `&tr_session` is legal. Only
   caller announcer.rs:2628 (onAnnounceDone, on S; `tier` is a `&mut` into the boxed announcer, disjoint). `Rc` keeps
   tr_session `!Sync`, so no other thread can hold the `&tr_session`. No callback (only `tr_logAddInfo`, global
   queue). SAFETY text at 2627 true. `.expect("ip_cache_")` and the caller's `unwrap()` (guarded by `is_some()`) are
   pre-existing.
3. **S2 per-call queue mediator.** Borrows `&(*this).config_dir_` (deref-coerced to the Vec's heap buffer) and
   `&(*this).torrents_` (session bytes), both disjoint from the two-phase `&mut (*this).torrent_queue_` receiver;
   formed by place expressions under raw receivers (4862 on_save_timer, 6344 closeImplPart1, 6633
   session_load_torrents). The mediator is a temporary that ends with the `to_file`/`from_file` statement (6633: before
   `load_func`/`tr_torrentNew` mutate `torrents_`). No re-entry: torrent_queue.rs:347-371/379-403 call only
   `store_filename` and `config_dir`; `tr_torrent::store_filename` (torrent.rs:1235, 1215, 1225) passes `&[]` and
   never reaches the session; file I/O and logging have no callbacks. So nothing can invalidate the borrowed
   `config_dir_`/`torrents_`. This also removes a real aliasing hazard of the old code: `configDir()` formed a shared
   whole-session retag (read of `torrent_queue_` bytes) while `to_file(&mut self)` held a protected `&mut` on them
   (UB under both Stacked and Tree Borrows). Dead fields `torrent_queue_mediator_` / `alt_speed_mediator_` hold
   only raw pointers (no Drop), so drop order is unaffected; no remaining reference (`git grep` on c9127bbe).
4. **S3 `fetch`.** `(*this).web_.as_deref()` forms a temporary `&Option<Box<tr_web>>` on the field, then `&tr_web`
   into the Box's heap; `tr_web::fetch(&self)` (web.rs:740) already used only `&*self.shared`. Across the BUG-40 inline
   done (web.rs:757-761) only a protected shared `&tr_web` on heap memory is live, which session-memory writes do not
   touch; a nested `tr_sessionFetch` forms a second shared `&tr_web` (G7). The old `as_mut().unwrap()` (two `&mut
   tr_web`, plus an unwrap on S) is gone. Raw receiver kept: correct (a protected `&tr_session` would conflict with the
   done function's session writes). SAFETY and session.100 texts true.
5. **Order of effects / upstream structure.** announcer.cc call sites and session.h:1118-1121, 1177-1183,
   session.cc:250-254, 751, 1448, 1592: same reads, same calls, same order; no function split or merged. `//|` lines
   unmoved.
6. **Unsafe 1970 -> 1965.** `scripts/count-unsafe.sh` at c9127bbe: TOTAL unsafe=1965, rc 0 (every unsafe has a
   SAFETY line); announcer.rs 65, session.rs 246, web.rs 9. Diff token count: 14 removed, 9 added, all 6 announcer
   sites 1:1 (0), session.rs -5: S1 `unsafe fn` marker + body block, S2 config_dir and store_filename blocks, S3 the
   second `this` deref. Genuine removals: the replacements are safe code (`torrents_.get`, `to_vec`, `web.fetch`), no
   new helper or macro (D-685). Q4 booking as -1 matches.
7. **SAFETY texts at the Lpd/AltSpeed reads** (session.rs:3856, 3936): now say a shared place access to `torrents_`
   only (`get__2(&self)`), no `&mut tr_session`: true; the old text named `torrents(&mut self)`, which the code did
   not call (it was already a field place).
8. **Grant.** Every changed line maps into the inflight-B "OWNER rulings" ranges @520bd0f3 (announcer 781-782,
   1515-1516, 2432-2433, 2627-2628, 3122-3123, 3583-3584; session 554-585, 3011-3016, 3120-3129, 3701, 3710,
   4205-4209, 4233, 4313, 5248, 6740, 6865 comment, 7046, 8422-8424, 8468, 8476, 8500, 8502; web 740) except MF-1.
   Nothing in track C's ranges (closest: 6865 vs C's 6867-6871, 8500/8502 vs C's 8494) or track A's ~4404.
9. **M1b adapted** (`[config_dir_, b"/resume"].concat()`): moves queue.json into `<dir>/resume/` as the design's
   `resumeDir()` edit did; G1 reads `<dir>/queue.json` directly (rw19c_regress.rs:100), so it pins the same
   config-dir read. Log ci-logs/rw19c-S-M1b.log: G1 FAILED at :157 (`left: []`), rc=101. Killed, same intent.
10. **Tests.** No test file in the diff. Commits carry no Co-Authored-By or Anthropic line.

Nit (no change asked): the new tags use the `[DEV session.NNN]` form (precedent session.556-558) where RULEBOOK.md:340
names `[deviation: <id>]`.
