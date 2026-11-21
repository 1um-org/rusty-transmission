# RW-19b S5 code review (A95, reviewer 95-RS5, read-only, no builds)

Commit da22f887 (item 30, golden G30, note `RW-19b-S5-note.md`) against `../A92/RW-19b-design.md` r3 sec. 1 (C7, C10),
sec. 2 row 30, sec. 3.4, sec. 4 G30, sec. 7 R1. Line numbers are at da22f887.

**Verdict: FIX (records only, F1).** The code is accepted as is: sound for item 30, same order of effects, SAFETY
text accurate, counts right, G30 asserts what the design names and does not leak.

## 1. Soundness (Stacked / Tree Borrows)
- Table pointer provenance (C7): tr_torrentNew torrent.rs:5240 passes the `Box::into_raw` root to `init`
  (:5108); `init` hands the same pointer, unretagged, to `tr_session::addTorrent((*this).session, this)` (:5114).
  addTorrent (session.rs:8484-8495) stores `tor` in `torrents_`, the queue (by id) and `tr_peerMgrAddTorrent`
  (`swarm.tor`), and writes `init_id` through it: all root-tagged. Every later `(*this).step()` is a child reborrow
  of the root; under SB its use pops only items above the root, under TB a child write is not foreign to the root, so
  the stored pointer stays valid. The base form (`self as *mut Self` under `init_dirs_(&mut self)` under
  `(*tor).init(ctor)`) was popped by the next root write: fixed.
- No `&mut tr_torrent` protected across addTorrent: `init_dirs_` (:4833) returns before the call; the returned
  `RecursiveRawGuard` has no lifetime and holds only the session mutex `Arc` (torrent.rs:475-477).
- BUG-86 free path: `init` and `init_start_decision_` (:5060) are raw receivers; each `(*this)` reborrow is
  statement-scoped; tr_torrentNew holds no `&mut` (the former `(*tor).init` `&mut` is gone). After a removing
  callback `init_start_decision_` returns at :5070-5071 before any read; `init` returns that value directly and drops
  only `_lock` (session-side). The remaining protector over the free is `on_metainfo_completed(&mut self)` (:5070)
  and `start(&mut self)` (:5080): item 24, S7, as the note states. Not an S5 defect.
- Stored self-pointers in the other `&mut self` steps: `tr_torrent__ResumeHelper` (torrent.rs:185) borrows with a
  lifetime and dies in the step; the announcer keys its state by id (announcer.rs:2072-2077) and resolves the
  torrent through the table (now root-tagged). The resume `add_pex` path no longer reads through `swarm.tor` (S4 item
  25, peer_mgr.rs:4388-4392 lock from the argument, `ensure_info_exists(tor.session, ..)`), so `init_load_resume_`'s
  protected `&mut` sees no foreign access from the newly root-tagged `swarm.tor`. Nothing else stores a pointer
  derived from a step's child tag.

## 2. Order of effects
Base `init_dirs_`: session, lock, now, metainfo-updated, dirs, bandwidth, error, labels, **addTorrent**, two asserts,
`mark_changed`, `date_added_`, `set_sequential_download`; then resume, announcer, start decision. Commit: `init_dirs_`
(through labels) -> addTorrent -> `init_dirs_tail_` (asserts .. sequential download) -> resume -> announcer -> start
decision. Same calls, same order, all inline. The session pointer is `(*this).session`, the value `init_dirs_` stored
(base used the local copy of the same field). The lock is taken before addTorrent and dropped at the end of `init`,
as in base. The start-decision body is unchanged except `self.` -> `(*this).` and
`set_local_error_if_files_disappeared(&mut *this, ..)`. `tr_torrent::init` has one caller (torrent.rs:5240).

## 3. SAFETY text and unsafe count (D-685)
- `init` `# Safety` (:5104-5106) and block comment (:5109-5111), `init_start_decision_` fn (:5058) and block
  (:5061-5062), tr_torrentNew (:5239): accurate. ("not yet in the session" holds: tr_torrentNew calls `init` right
  after `Box::into_raw`.)
- +4 booked / +3 measured: `init` fn +1, its block +1, `init_start_decision_` fn +1, its block +1; the former
  `init_dirs_` addTorrent block (base :4889) is removed and its call moved into `init`'s block, -1 under D-685's
  moved-unsafe rule. torrent.rs 172 -> 175, production 1164 -> 1167 (`ci-logs/A95-S5-checks.log` :121/:254, :278-).
  Matches design sec. 3.4 F15 and R1 (D-19045). Test +1: G30's one `rw19_on_session` closure block
  (rw18_regress.rs 69 -> 70), the same +1 the S0 goldens carried; the design's "Δt 0" for S5 counts the stage, not its
  golden. TOTAL 1812 -> 1816 consistent.

## 4. Golden G30 and M30a
- Asserts (rw18_regress.rs:2002-2014, test thread, on the snapshot): table pointer == returned pointer, swarm
  non-null, queue position 0, both resume `peers2` peers in the swarm's connectable pool. That is the design's G30
  row. The closure has no assert or unwrap (C9).
- M30a kill (`ci-logs/A95-S5-mutations.log` :31, :59): `assertion failed: !self.swarm_ptr().is_null()`
  (torrent.rs:491, `add_pex`) -> SIGABRT, on base and at S5. Right reason: it is the same null-swarm condition as
  the design's `expect("the torrent has a swarm")` (peer_mgr.rs:4384), checked one call earlier by the debug
  `TR_ASSERT` (the `expect` is the release guard). Run in the Linux container, as required.
- Leaks (ASan): the ctor is freed in the closure (:1977) on every path, including the null-torrent return; `error`,
  `benc`, `pex`, `map` are owned values dropped there; the torrent is never removed by the test but `rw19_stop` ->
  `stop` -> `tr_sessionClose` frees every table torrent (`closeImplPart1` session.rs:6725
  `tr_torrentFreeInSessionThread`), the same shape as G4 (`rw19_torrent` + `rw19_stop`). The resume file lies under
  `fx.dir`, removed by `stop`. No leaked Box. ASan itself was not run by the worker (batch-level gating): the COORD's
  after-batch ASan run is the evidence the design names (sec. 3.4).

## 5. Records
- **F1 (FIX, records).** DEVIATIONS.md:2141 `DEV torrent.590` describes only the queued-signal deviation; the new
  item-30 text (torrent.rs:4831, :4889, :5057, :5102) reuses that tag for a non-translation change: `init` split at
  `session->addTorrent(this)` (`init_dirs_` / `init_dirs_tail_`), `pub unsafe fn init(this: *mut tr_torrent, ..)`
  and `unsafe fn init_start_decision_(this: *mut tr_torrent, ..)` raw receivers, addTorrent storing the Box root.
  `docs/rulebook/bugs-deviations.md:33` requires any non-direct-translation change to be recorded; S1/S2 recorded
  their receiver changes as `CORRECTION` lines (DEVIATIONS.md:2284, :2286-2288). Append one line, e.g.
  `CORRECTION torrent.590 | RW-19b S5 (item 30): tr_torrent::init is `pub unsafe fn init(this: *mut tr_torrent, ctor)`
  on the Box root; init_dirs_ is split at session->addTorrent(this), which init runs on the root between init_dirs_ and
  init_dirs_tail_ so the session table, queue and swarm hold the root pointer; init_start_decision_ is an unsafe fn on
  the raw pointer (no reference protected across the BUG-86 removing completeness callback); same calls, same order.`
  (The older RW-27 split and BUG-86 init text under the same tag have no row text either; the line may cover them.)
  The note's "No DEVIATIONS row" (S5 note :77) should then name this line. DEVIATIONS.md is a shared append-only
  file, so the COORD may append it at landing instead of a re-stack; no code change.
- No DECISIONS line expected from the worker (COORD).

## Non-blocking observations
- O1. The `init_start_decision_` doc line "SAFETY: the caller (`init`) passes ..." (:5058) is a `// SAFETY:` on an
  `unsafe fn` declaration, where a `/// # Safety` section (as on `init`) is the usual form; content is right.
- O2. G30 pins position 0 only because it is the session's first torrent; it does not distinguish a missing queue
  add from position 0. The design asks only "queue position set", and M30a is the named kill, so it stands.
