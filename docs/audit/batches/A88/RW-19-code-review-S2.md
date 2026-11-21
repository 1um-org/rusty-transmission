# RW-19 code review, stage S2 (A88, worker 88-R5 opus; no build)

Reviewed: commit 60f95dca (parent 8405d218, S1). `git diff 8405d218 60f95dca`: DEVIATIONS.md, session.rs,
tests/session_test.rs, tests/test_fixtures.rs, docs/audit/batches/A88/RW-19-code-note.md. Against: RW-19-design.md
stage 2 (r3), RW-19-design-review-r3.md (A1, L1, L2), the S2 section of RW-19-code-note.md, all at 60f95dca. Lines
are of 60f95dca, `crates/libtransmission/src/` unless named.

## Verdict: ACCEPT

0 BLOCKER, 0 HIGH, 0 MEDIUM, 1 LOW (documentation only; no code change required for S2).

## Checks

### 1. S2 matches the design (with A1)
- Files: exactly the post-A1 S2 list (session.rs, tests/session_test.rs, tests/test_fixtures.rs) plus records.
  `git diff --stat 8405d218 60f95dca -- crates/libtransmission/src/announcer_udp.rs` is empty: A1 holds, the dead
  `&mut tr_session__AnnouncerUdpMediator` impl (announcer_udp.rs:1754-1758) and its doc text stay for S7.
- Field: `announcer_udp_mediator_` removed from `tr_session` (old :3684), its null initialiser (old :8300) and the two
  statements at old :8326-8327; the announcer is created at session.rs:8313 with
  `create(Box::new(tr_session__AnnouncerUdpMediator::new(this)) as Box<dyn tr_announcer_udp__Mediator>)`, served by the
  Box impl of `tr_announcer_udp__IntoMediator` (announcer_udp.rs:1749), as the design states.
- Getters: `tr_sessionIsIncompleteDirEnabled` (:5904), `tr_sessionGetPaused` (:6535), `tr_sessionIsUTPEnabled`
  (:7153) are `pub fn(session: &tr_session) -> bool`; the non-converted fns named in the design (GetPeerPort,
  IsPexEnabled, daemon-called fns) are untouched.
- L1: `git diff 8405d218 60f95dca -- crates | grep -E '^[-+]\s*//\|'` prints nothing: no `//|` line added, removed or
  moved. The deviation tags sit between existing `//|` lines (IsIncompleteDirEnabled, IsUTPEnabled) or after them
  (GetPaused), order unchanged. L2 does not apply to S2 (no golden added).
- Commit message carries no co-author line.

### 2. Soundness
- The three getters call `useIncompleteDir` (:2185), `shouldPauseAddedTorrents` (:2814) and `allowsUTP` (:7133); each
  is `&self`, takes `self.session_lock()` (an `&self` call) and then reads a settings field. No `&mut`, no call that
  re-enters through a stored pointer. The old raw bodies did `(*session).method()`, which formed the same
  `&tr_session` for the same span, so the new signature asserts nothing that was not already asserted.
- Callers: grep over crates and tools at 60f95dca finds only torrent.rs:4871 (unchanged text: it already passed
  `&*session` into the old `*const` parameter, its block stays for the raw `session` deref and its SAFETY comment is
  still true), the four session_test.rs lines, test_fixtures.rs:855 and three `pub use` lines in transmission.rs
  (:452, :669, :856). No daemon, tools or extern "C" caller. GetPaused has no caller besides the re-export.
- `tr_session::new` (:8296-8318): `this` is the Box pointer, no `&mut tr_session` is formed for the create call; the
  mediator holds only `session_: *mut tr_session` (:326-328). The SAFETY note above the announcer_udp_ block (:8314)
  is still true (it never referred to the mediator field).
- SAFETY comments kept in tests (session_test.rs:255, :266; test_fixtures.rs:854) still describe the remaining
  `&*session` / `&*self.session_` derefs. The removed SAFETY lines were the ones of the removed blocks.

### 3. No behaviour change; field removal (D-19011)
- Before S2 the field was already dead as an owner: `create(&mut (*this).announcer_udp_mediator_)` went through the
  `&mut` impl (announcer_udp.rs:1754-1758), which built a fresh `Box::new(tr_session__AnnouncerUdpMediator::new(
  self.session_))`, so the announcer already owned its own mediator and the field only supplied `this`. After S2 the
  announcer gets `Box::new(...::new(this))` at the same statement: same pointer, same object type, same order
  relative to web_, cache and announcer_. `::new` (:277-281) only stores the pointer.
- No remaining use: grep for `announcer_udp_mediator_` at 60f95dca hits only `//|` lines and the session.581 comment
  (:3683).
- Destruction order: the field was declared after `announcer_udp_` (so dropped after it) and had no Drop
  (`#[repr(C)] struct { session_: *mut tr_session }`, no `impl Drop`; "destructor is implicit"). Dropping a raw
  pointer is a no-op, so removing it changes nothing observable; `announcer_udp_` itself is still reset at
  closeImplPart2 (:6742) and its owned mediator goes with it, as before. No size or offset check of `tr_session`
  exists (grep `size_of::<tr_session>`, none); `tr_session` is not `#[repr(C)]`.

### 4. D-697 changed test lines
Exactly 5 changed lines, all listed in the note's table with reasons; no test removed, no expectation changed:
session_test.rs:256, :267 (block moves into the argument), :1066, :1117 (`s` -> `&*s` inside the existing outer
`unsafe`), test_fixtures.rs:855 (the outer `unsafe` of the call is no longer needed; inner deref block stays). The
"before" and "after" texts in the table match the diff. Justified: each edit is the minimum the signature change
forces.

### 5. Unsafe (D-685), `scripts/count-unsafe.sh` (read first; run on `git archive` extracts of both commits; rc 0 both)
| | 8405d218 | 60f95dca |
|---|---|---|
| session.rs | 274 | 268 |
| tests/test_fixtures.rs | 41 | 40 |
| tests/session_test.rs | 118 | 118 |
| TOTAL | 1828 (p 1237, t 591) | 1821 (p 1231, t 590) |

Only those two files change. Real removal, read on the diff: session.rs loses three `pub unsafe fn` keywords and
three `unsafe { (*session).. }` blocks; no new unsafe appears anywhere (production callers: torrent.rs:4871 keeps its
block for its own deref, unchanged count). Tests: session_test.rs :256/:267 replace `unsafe { call }` by
`call(unsafe { &*session })` (moved, booked 0, count 118 -> 118); test_fixtures.rs:855 drops one now-redundant block
(real removal, -1). Δp -6, Δt -1, as booked in the design and the note.

### 6. DEVIATIONS rows
- session.581 (updated): lines 3683 (field comment) and 8312 (create-site tag) are right at 60f95dca; added upstream
  refs session.h:1477 (`AnnouncerUdpMediator announcer_udp_mediator_{ *this };`) and :1484 (`announcer_udp_ =
  tr_announcer_udp::create(announcer_udp_mediator_);`) are right; text accurate. announcer_udp.502 unchanged (S7, A1).
- session.608 (new): lines 5904, 6535, 7153 are the three fn lines; upstream session.cc:1058, :1402, :1692 are the three
  C fns; text accurate (each wraps an `&self` member that locks inside; the raw form formed the same reference;
  TR_ASSERT dropped because the reference guarantees it).

## Findings

### LOW-1. RW-19-design.md still carries the pre-A1 S2 scope
docs/audit/batches/A88/RW-19-design.md at 60f95dca: :47 ("its dead impl goes with S2"), :182-185 (announcer_udp.rs
1754-1758 and doc :1744-1745 in the S2 bullet), :194 (announcer_udp.502 note in S2), :372 (S2 file list includes
announcer_udp.rs), :386 (records line). The code note applies A1 correctly and the code follows it, so S2 is not
affected; but the S7 executor reads the design. Required change: apply A1's "Note text to change" list to
RW-19-design.md (or add a one-line pointer at the S2 heading to review r3 A1) before S7 starts, on the A88-RW19 branch
by its owner.
