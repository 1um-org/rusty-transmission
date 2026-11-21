# RW-19b design review r2 (A92, reviewer 92-DR2 opus; no code run)

Reviewed: `RW-19b-design.md` r2 (502e8fd7) against the r1 review `RW-19b-design-review.md` (fe383f24, F1-F22) and,
independently, the code at f3c2ce21 (branch A92-RW; `git diff --stat f3c2ce21 502e8fd7` = the two design docs only).
Lines are of f3c2ce21, `crates/libtransmission/src/` unless named; "d:" = line of the r2 design file.
Also read: target/sched/inflight-A.txt, inflight-B.txt (B86 and B89 holds), RULEBOOK-OPS.md, a92-worker-rules.md.

## Verdict: FIX
Three small blocking items, all text in the design (one Miri test call, one cache signature contradiction, one
behaviour-neutrality line). Everything else in wave 1 checks out against the code.

Findings: 12. **Blocking wave 1: 3** (N1-N3). Wave-1 should-fix, not blocking: 8 (N4-N11). Later stages: 1 (N12).

## r1 findings: resolution checked in code
| F | resolved | evidence (code at f3c2ce21) |
|---|---|---|
| F1 | yes | cache.rs:216-221 hit test, :223-226 range: a whole-block read of an uncached block flushes an empty range, so verify reads (inout.rs:463-471, whole blocks) never flush. r1's F1 "every verify read" applied to r1's `torrent_of` form only. The r2 form passes `own` and forms no torrent `&mut` on the caller-own success paths. `close_torrent_file` keeps `tor`, and the IO now goes through it |
| F2 | yes | blocklist.rs:1252-1259, :1333-1378, load_folder :1289-1291 (`<=` mtime: the rewritten source is always regenerated). New fixture without A: M35a and M35b each give [(true,false)] |
| F3 | yes | session_alt_speeds.rs:618-635, :671-685. Traced: M32e leaves the record None, so the final timer flips the user's false back to true (5th record); M32f/M32g give [R1,R2] |
| F4 | yes, with N10 | one closure per G32 test, snapshot taken inside it (now timer: session.rs:4963-4975, same thread) |
| F5 | partly: see N1 | the stub calls `pub set_active`; the test's outer call is not named |
| F6 | yes | traced: base [0xA5 x8, 0x5A x8] with len 0; M26a/M26c give [0 x8, 0x5A x8] with len 1. Cache limit default 4 MiB (rw18 base_settings :34-50 sets no cache size) |
| F7 | yes | inflight-B: B89-U6 "session.rs ... NOT changed" |
| F8 | yes | session.rs:4938, :5253-5256; on_blocklists_changed peer_mgr.rs:3803-3815 reads only `(*self.torrents_)` when the table is empty |
| F9 | partly: see N6 | 17 sites listed; session.rs:4266 and :5154 are missing |
| F10 | yes, with N7 | base `get_pos(&mut self)` over a plain Vec (torrent_queue.rs:233); r2 form `Cell<Vec<usize>>` take/put back |
| F11 | yes | only cache_test.rs:36 and cache_session_thread_test.rs:46 change (the 26f receiver); `CacheApi` (:426-470) and the oracle are untouched |
| F12, F13 | yes | d:160-161; d:36-38, d:319 |
| F14 | yes | peer_mgr.rs:2395, :2399 (the two `(*self.tor).session` reads), :4383-4402; `mark_all_upload_only_flag_dirty` and `get_existing_peer_info` do not read `tor`; `tor.session_lock()` torrent.rs:474-477 uses the same session mutex. Δp -1 is a real removal (D-685) |
| F15-F17, F19-F22 | yes | F17 count re-grepped: session.rs 1 line plus 14 test lines in 10 files; `tr_torrentRemove(` 63 test lines |
| F18 | yes, wrong reason: see N12 | |

## New items 26e, 26f: real, S2 fix sound
- 26e is real. inout.rs:413 `&mut *tor.session` is a Unique retag (a write) over all session bytes, `torrents_`
  (session.rs:3696, inline) included. Every Cache IO runs inside a Cache method whose `reg: &tr_torrents` parameter is
  protected: `read` cache.rs:213 -> `tr_ioRead` :227, `write_span` :102 -> `tr_ioWrite` :111, `write` :196 -> :201. So
  every disk read or write from the cache is UB, flush or no flush. The fix is sound. `get_fd` and `read_or_write_bytes`
  use only `openFiles()` (session.rs:2429 -> `open_files_`), `add_file_created()` (:2671 -> `session_stats_`),
  `preallocationMode()` (:2801) and `isIncompleteFileNamingEnabled()` (:3076); the last two read `settings_`
  (inout.rs:214-259). `IoSession` covers exactly these fields, all disjoint from `torrents_` and from the boxed Cache.
  Reading the two settings once per call has no observable effect: same thread, no write in between.
- 26f is real. session.rs:8040, :8050 and :8064 hold `&mut self` (protected) across the flush. After the 26e change the
  IO's `&mut (*s).open_files_`/`session_stats_` is a foreign write under that protector, and the base whole-session
  retag is one too. The C10 form (raw `this`, place borrows of `cache`, `torrents_`, `open_files_`) is sound. It follows
  the existing `stop_by_id` pattern (torrent.rs:4593), and `pub(crate)` is not exported, so clippy's
  `not_unsafe_ptr_arg_deref` does not fire. Callers re-grepped: torrent.rs:1553, :4479, :4512, :5260, :6652, :7254,
  :7289; cache_test.rs:36; cache_session_thread_test.rs:46. None are in crates/daemon or tools. Bookings: 3 new blocks
  hold the unsafe of 5 caller blocks, so production is booked 0 and measures -2, and tests measure -2, as D-685 requires
  for moved unsafe.
- S2 cache form, success paths: `own` IO forms no torrent `&mut` (`read_or_write_piece` takes `&tr_torrent`, and
  nothing on the success path writes the torrent). It forms no whole-session `&mut` either: 26e for the IO; peer_msgs.rs:4762
  through 26b'; webseed.rs:557-561 and peer_msgs.rs:4207-4214 keep a local, unprotected `&mut tr_session`, which the IO's
  field write only pops on bytes they do not use again. Error paths: see N4.
- Behaviour: the stop and error order match base. Base runs IO -> log (inout.rs:381) -> set_local_error -> stop_mut ->
  `Err`. The new form runs `tr_ioWrite_io` (IO, log) -> `tr_ioWrite_failed` (same `if`, same two steps) -> `Err`. No
  notification moves. One deviation from base: N3.

## Wave-1 checks that passed
- File avoidance: S0, S1, S2, S3a, S3b and S4 list no web.rs, webseed.rs, rpcimpl.rs, tests/session_test.rs,
  tests/test_fixtures.rs or crates/daemon/*. No signature change forces an edit there. `write_block_in`, `set_limit`,
  `read_block_slice` and `flush_file` keep their signatures. The trait change touches only session.rs:261/:6204 and the
  tests at session_alt_speeds_test.rs:43/:54/:127, phase6_regress.rs:20 and rw18_regress.rs:1149. `Blocklists::load` and
  `update_primary_blocklist` are called only from session.rs:5254/:7462/:7531, and `ensure_info_exists` only from
  peer_mgr.rs:4402. B86 holds blocklist.rs and peer_mgr.rs, and S3b and S4 wait for it. A92-U7 holds torrent.rs only at
  the rename path.
- Goldens (traced against the code): G32a (M32a: days 0 at decide time -> no change; M32b) and G32b (M32c queued after
  the snapshot; M32d by_user false) kill their mutations. So do G32c (F3 trace above), G32d (load order session.rs:5324:
  base [(t,f,t),(t,f,t)], M32h/M32i [(f,f,f),(t,f,t)]), G35a/b (M35a-e) and G26b (M26a/M26c). Each passes on base.
  Isolation: every test has its own `rw19_start` session and dir, serialised by `global_state_lock`.
- Miri: tests 1, 2 and 4 are session-less and reachable (`load` is `pub(crate) unsafe` since A88 S3, `set_active` and
  `Blocklists::load` are `pub`, `set_weekdays_decide`/`set_active__2` are `pub(crate)` from S1, `load_quiet` from S3b).
  Their base errors are real: a foreign read through the raw root under a protected `&mut` (set_weekdays/set_active/
  load). The A88 stub's `time()` returns 0 without reading the owner, so the S1 decide `&mut` is not violated. Test 3:
  N1.
- S1 (32/32c), S3a (35) and S3b (35b) forms, and their order and bookings (Δp 0), match the code. S3a moves the load and
  version log with the guard still held.
- Budgets: wave 1 is booked -1 (item 25, a real removal). Moved unsafe (S2 26f, S4 Q) is booked 0 and measured negative,
  as D-685 requires. S0 adds tests only.

## Findings blocking wave 1

N1 (S0/S1, Miri `rw19b_miri_alt_mediator_reenters`; d:367-370). Session_alt_speeds.rs:455-459, :671-685.
What is wrong: the test's outer call is not named. The only `pub` entry is `(*p).set_active(a, User)` (`&mut self`,
:455), and S1 keeps it as the upstream API (d:125-126). With that outer call, the stub's inner `(*owner).set_active(!a,
User)` forms `&mut *owner` while the outer `set_active`'s `&mut self` is protected. The test therefore keeps its Miri
error after S1 ("S1 changes only the stub's signature line; rc 0" cannot hold). `set_active__2` cannot be the outer call
at S0 (private until S1; r1 F5).
Required change: the outer call is `tr_session_alt_speeds::load(p, settings)` (raw, `pub(crate)` at base since A88 S3).
Its forced `set_active__2(.., LoadSettings, true)` calls the mediator with no reference to the object. This call line is
unchanged in S1. State the base error: the inner `(*this).mediator_.is_active_changed` (:681) forms a second `&mut` to
the stub while the outer one is protected. After S1 both are `&self`: rc 0.

N2 (S2, cache flush-by-torrent signatures; d:193-197). cache.rs:136-138, :248-250.
What is wrong: d:194 gives `flush_torrent_in(reg, tor: &tr_torrent)`, but d:196-197 keeps `flush_torrent(reg, tor_id)`
"for its test callers" (cache_test.rs:96, :535, :539, :541, :447). `flush_torrent` is implemented as
`flush_torrent_in(torrents, tor_id)`, so both statements cannot hold.
Required change: one form. `flush_torrent_in(&mut self, reg, tor_id)` stays as is (`own` = None, used by
`flush_torrent`). A new `pub(crate) fn flush_torrent_own(&mut self, reg, tor: &tr_torrent) -> i32` =
`errno_of(self.flush_range(reg, tor.id(), 0..=tr_block_index_t::MAX, Some(tor)))` is used only by the three 26f fns.
Add both to the S2 inflight range (cache.rs 100-260 already covers them).

N3 (S2 behaviour, `own` path of `write_span`; d:190-192). cache.rs:102-108 (`[deviation: cache.007]`).
What is wrong: "when `own` is the span's torrent, `loc` and the IO go through `own`" skips today's registry test. Base
drops (does not write) the span of a torrent that left the registry, logs "Dropping cached blocks of removed torrent" and
returns Ok. The `own` path would write it instead. This is a behaviour change (unlikely to be reached: no path found
that flushes a caller's own torrent after `torrents().remove`, torrent.rs:4204).
Required change: the `own` path first runs `if reg.get(tor_id).is_null() { <today's cache.007 log>; return Ok(()) }`.
`get` returns a raw pointer and nothing is dereferenced, so this costs no unsafe and forms no `&mut`. Then it runs the
IO through `own`. State it in sec. 3.3.

## Wave-1 should-fix (not blocking)

N4 (S2 error paths, text; d:191-192, d:199-200, d:223-224, d:373-375).
The task asks whether the S2 form forms a `&mut` over a live protected reference "on any path, error paths included".
It does, on the error path: `torrent_of(reg, id)` (`&mut`, cache.rs:58-61) + `tr_ioWrite_failed` (set_local_error,
`stop_mut`) run under the caller's protected `&tr_torrent`. That caller is `read`'s `tor` (cache.rs:213), `flush_file_in`'s
`tor` (:140), `recalculate_hash`'s `tor` (inout.rs:441), `close_torrent_file`'s `tor`, or the new `tor` parameter of
`flush_torrent_files`/`close_torrent_files`. At torrent.rs:4479 (`stop_now`, raw) and :4512 (raw) the latter is a
protector that base does not have. Base is UB at the same event (`tr_ioWrite(tor: &mut)` protected across `stop_mut` ->
`stop_by_id` -> `stop_now` through the table, item 28), so the class and the reach are unchanged. Required:
sec. 3.3 "Residual" states this, names the :4479/:4512 frames, and lists them in S8. Sec. 4's last bullet narrows
"no torrent `&mut` ... on success paths" to the caller-own flush paths. `trim`/`flush_biggest`/the write-through branch
(cache.rs:196-203) still form one through `torrent_of` on success. They are sound only because no caller above them holds
a torrent reference (peer_msgs.rs:4177 raw, webseed.rs:553 by id, session.rs:7265 none). Say so.

N5 (S2 DEV rows; d:214). Session.rs:8039 `[deviation: session.453]` ("`const noexcept` becomes `&mut self`") describes
`flush_torrent_files`'s receiver, which 26f changes. Required: reword session.453 as well as session.459.

N6 (S4 sec. 3.9 list; d:321-327). Session.rs:4266 (`LpdMediator::torrents`, `(*self.session_).torrents()`, a
whole-session `&mut`) and :5154 (`get_next_queued_torrents((*this).torrents(), ..)`) are missing. The `torrents__2()`
sites (session.rs:4132, :4163, :4185, :5078; torrent.rs:2002, :2877, :3352, :3366, :3378) are shared whole-session
retags. Required: add :4266 and :5154 to S4 as `torrents_` place accesses (booked 0, inflight lines), or give a
per-site reason. Add one line saying the `torrents__2()` reads stay and why (a read retag is UB only under a protected
`&mut` of a session field, and none was found on those paths).

N7 (S4 item Q; d:68). Torrent.rs:1985, torrent_queue.rs:205-206, :255-262.
(a) `self.session_ref().torrent_queue_.get_pos(id)` read-retags the whole session to reach one field. The place form
`(*self.session).torrent_queue_.get_pos(id)` in the existing block is narrower (booked 0 either way; measured 0 instead
of -1). Prefer it, or state why `session_ref` is wanted. (b) State that `remove` (:205-206) and the `&mut self` users of
`pos_cache_` use `Cell::get_mut` (no take/put on `&mut` paths).

N8 (26e citation; d:204). "the getters at :2037, :2633, :2801, :3076" should read: `openFiles` :2429, `add_file_created`
:2671 (-> `stats` :2633), `preallocationMode` :2801 and `isIncompleteFileNamingEnabled` :3076 (both through `settings`
:2037).

N9 (S2 test filters; d:386). 26e changes the IO under every verify. The S2 row's filters reach it only through the
common `torrent`/`rw19`/`inout` filters. Required: add `verify` and `open_files` to S2's extra filters (cheap; they cover
`tr_ioTestPiece` and the fd pool the `IoSession` borrows).

N10 (sec. 4 rule vs G35a; d:330-333, d:346). The rule "all steps run in one closure" contradicts G35a: two closures, and
the level1 rewrite runs on the test thread between them. The rule only matters for the timer-driven G32 tests. Required:
either do the rewrite inside the single closure (`std::fs::write` on the session thread), or limit the rule to G32 and
say G35/G26b do not depend on the now timer.

N11 (wave-1 measured total). Sec. 0 says "about -4 measured" (d:23), sec. 5 says "about 1189 measured" (d:396, = -5) and
sec. 8 says "-4..-5". The rows give S2 m -2 + S4 m -2 = -4 (1190). Required: one figure, or name the extra -1.

## Later stages

N12 (F18 reason and R2; d:85, d:259, d:461-462; also R1 (b) d:439-440). Under Stacked Borrows a `Box` argument gets a
**weak** protector, and a weak protector permits deallocation. So "`drop(Box::from_raw(tor))` deallocates under the
Box's own protector" is not the UB. The UB is r1's reason: during the `doomed_` emit (torrent.rs:4186), and in
`remove_swarm`/`removeTorrent`, observers re-reach the torrent through the table pointer. That is a foreign access, which
pops the protected Box tag; in LLVM terms it is a read through another pointer under a `noalias` Box argument. Required:
row F18 and R2 cite the foreign access, not the dealloc. In R1 (b), "a free under a live `&mut`/Box parameter" becomes
"a free under a live `&mut` parameter, or any access through another pointer under a Box parameter". The S7 form (raw
`unsafe fn freeTorrent`) and its booking stand.
"No zero-raise form" evidence for S5-S9 (d:441-458) is plausible as written. In S5, `init` must hand the root to
`addTorrent`. In S6/S7, any frame above a possible free must hold only a raw pointer, and public `&mut` entries keep
their protector until return. S8 needs the session pointer outside the Cache methods, and S9 a lookup through the
handle. The options and per-stage recommendations follow from that. R2, R3 and R5 are justified as stated.
