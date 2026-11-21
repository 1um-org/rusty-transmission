# RW-19b S7 design addendum r2: re-review (A95, reviewer 95-RD7b opus; no code run)

Reviewed: `RW-19b-S7-design.md` r2 (74ed87f6) against the first review `RW-19b-S7-design-review.md` (88e42945, F1-F10),
the code at e0d5c7b0 (worktree A95-D), the S5 moves (`git diff e0d5c7b0 da22f887 -- torrent.rs`: +2 at 4882, -1 at
4900, +17 at 5053, so +18 from ~5105; nothing S7 holds below 4829 moves), OWNER ruling D-19050 (port 085a5251) and
`target/sched/inflight-{A,B,C}.txt`. Lines are of e0d5c7b0, `crates/libtransmission/src/` unless named; "a:" = line of
the addendum r2. Every claim below was re-traced in the code.

## Verdict: FIX
The forms of S7a-S7d are sound and their counts stand (B: +2, +6, +4, +6 = +18 booked, +16 m). Not ready for code:
(1) the S7e count is wrong at the low end (min +7, not +6) and every sound form that keeps upstream's structure is
above +6, so S7e goes back to the OWNER with the figures of N1 (D-19050 expected +2..+3); (2) the text still offers
F5 and still has BUG-92 outside S7 (D-19050 rules B, and BUG-92 fixed in S7d); (3) one golden (G24f) cannot kill its
mutation as written, one changed order (on_metainfo_completed) has no killer, and G24e's fixture cannot be built.

Findings: 10. Must fix: 7 (N1-N7). Should fix: 3 (N8-N10).

## Checks
| # | item | result |
|---|---|---|
| 1 | F1 | closed. Guard at :4376-4381 (`registration` / `registered_torrent_gone` after `recheck_completeness_queued` :4378) is the evidence; G24k traced: stopped Complete fixture with `completeness_ = TR_LEECH`, `start` :4230 sets `is_running_`, `run_for_torrent` :4320 runs inline, the head sees SEED != LEECH with `was_running` true, callback removes, gone-return. M24k (gone-return removed) reaches `emit_pending_signals(this)` and `set_is_queued` on freed memory: killed under ASan |
| 1 | F2 | closed as a record (K10, Q6), but superseded: D-19050 Q6 puts the BUG-92 fix into S7d (N4) |
| 1 | F3 | closed. tb17_regress.rs:149 calls it inside an `unsafe` session-thread closure in the crate: `pub(crate)` holds, count unchanged |
| 1 | F7 | partly. G24a (before/after `date_started_`), G24k, G24h (verify-on-complete: `return None` :6621 -> `break 'head None`; mutant runs the callback, hits 1) are concrete and killable. G24f is not (N5); the on_metainfo_completed copy of the same order has no killer (N6); G24e's fixture is not buildable (N7) |
| 1 | F8 | closed. Holders match inflight-B (B86 whole file, B89 51/1290-1294/1343-1347/1439-1467) and A92 (:1239-1271); inflight-C "NOT rpcimpl.rs"; inout.rs dropped. List drift in N9 |
| 2 | D-19050 | not yet matched: F5 still costed as live option with its own body (a: 24, 60, 114-119, 176, 190, 241); Q1-Q6 still questions; BUG-92 "after S7d, not inside S7" (a: 254). Q5 rec (ii) bool +1 matches; K9 is not in S7 scope (a: 42 "not changed by S7"): matches. N3, N4 |
| 3 | S7e count | min +7 (m +6), not +6; exact options in N1 |
| 4 | goldens | G24a/k/h, G24c, G36, G36b, G24e mutation, MF18, MB86 killable as stated; G24f not (N5); gap N6; fixture N7; ASan hygiene N8. No golden as designed leaks (every torrent is either freed by its own remove or by the session teardown; nothing is boxed or forgotten) provided N8 holds |
| 5 | files | S7 session.rs edits stay in 5160-5176 (5161-5174 incl. BUG-92): clear of B95 (2955-2975, 3715-3725, 4864-4990, 7695-7715, 8290-8360 per inflight-B) and B94 (~4525-4590). rpcNotify (2959-2976, B95) is not touched by the BUG-92 fix. Drift in N9 |

## Findings
N1 (must fix, OWNER; a: 26, 137-149, 180). **S7e count.** Traced at e0d5c7b0: `set_files_wanted` :920 (pub) has no
caller anywhere (rpcimpl.rs:1551/1554 and torrent_ctor.rs:778/957 are `tr_ctor::set_files_wanted`); `set_files_wanted__2`
:2910 is called by `init_files_wanted` :912 (bootstrapping true) and :922; `set_files_wanted_queued` :2918 by
tr_torrentSetFileDLs :6733 and rpcimpl `set_file_dls` :953; `gated` closures at rpcimpl :1112, :1118 (file DLs), :1128
(priorities), :1145 (sequential piece). Variant (ii) as written misses one block: `init_files_wanted(&mut self)` must
call the now-`unsafe fn` queued fn in an `unsafe` block (+1); the a: 148 range "+6" sums the row values without it.
Exact figures (booked, measured), per option; Δt +5 in every option (+6 where c37:181 changes):
| option | rows | Δp | m | keeps structure |
|---|---|---|---|---|
| E1 (rec) | SetFileDLs raw +2; `set_files_wanted__2_queued` raw (one body block) +1; `set_files_wanted` raw with `__2` folded in +2; `init_files_wanted` block +1; rpcimpl `set_file_dls(tor: *mut)` block +1, `gated` passes `*mut` and the :1128/:1145 closures reborrow `torrent_mut(t)` statement-scoped 0; `set_files_wanted_queued` removed 0; `do_idle_work` recorded rest 0 | **+7** | +6 | yes |
| E1 + raw `do_idle_work` | E1, `unsafe fn do_idle_work(this)` +1, c37:181 changes | +8 | +7 | yes |
| E2 | variant (i): `set_files_wanted__2` kept as raw wrapper +2 (instead of fold), `init_files_wanted` block +1 still | +9 | +8 | yes |
| E2 max | E2 + second gated path +1 + raw `do_idle_work` +1 | +11 | +10 | yes |
| E3 | E1 with the uncalled `set_files_wanted` :920 removed (and `__2`): SetFileDLs +2, queued +1, init block +1, rpcimpl +1 | +5 | +4 | no: an upstream member goes (deviation row) |
| E4 | split: the `if !is_bootstrapping { set_dirty; recheck }` tail moves into the non-bootstrapping callers, queued fn stays `&mut self` (its :2497 block goes): SetFileDLs +2, rpcimpl +1 (calls SetFileDLs), `set_files_wanted` +2, init 0 | +5 | +4 | no: upstream body split (as F5, refused by D-19050) |
| E5 | E3 + E4 | +3 | +2 | no: two deviations |
| r1 by-id queued fn (the +2..+3 that D-19050 cites) | - | +2..+3 | - | unsound (N2) |
The cheapest sound form that keeps upstream's structure and order is E1, **+7 booked (+6 m)**: above +6, back to the
OWNER before code. The cheapest sound form at all is E5, +3 (+2 m), with two 1:1 deviations. The rpcimpl row has no 0
form: any `*mut` path into a raw fn needs one block somewhere (a safe crate-internal by-id wrapper moves the +1 into
torrent.rs; same total).

N2 (must fix; a: 143). The reason given for the raw (not by-id) queued fn is wrong: its bootstrapping callers are
registered. Both run in `init`'s load-resume step after `addTorrent` (da22f887:5114): `ctor.init_torrent_wanted(self)`
(da22f887 ~4934, torrent_ctor.rs:697 `tor: &mut`) and `load_dnd(.., tor: &mut)` (resume.rs:225/236, via `h.tor_mut()`
:572). The real reason: each holds a protected `&mut tr_torrent` across the call, and a by-id body writes the torrent
through the table pointer (foreign write under a protector, C10). Conclusion (raw) unchanged; fix the text, since the
OWNER's +2..+3 came from the r1 by-id form.

N3 (must fix; a: 0, 2, 4, 7). Bring the text to D-19050: B only (drop the F5 column, the F5 body a: 114-119, the F5
lines of sec. 4 and the G24f F5 mutation site, or mark them "not taken, D-19050 Q2"); D-19045 as refined ("lowest count
among sound forms that keep upstream's function structure and order of effects"); sec. 7 as rulings: Q1 S7e in this
wave (count per N1, back to OWNER), Q3 S7a-S7e each own commit and review, gated together (F9 condition reads S7a-S7e),
Q4 K9 = BUG-91 wave 3 (out of S7), Q5 bool +1, Q6 BUG-92 in S7d (N4).

N4 (must fix; a: 247-254, sec. 4 S7d, sec. 6). BUG-92 in S7d is not specified. Concrete form (all lines e0d5c7b0):
- rpcimpl `start_torrents` :431-433: after the start, `let Some(tor) = find_live_torrent(session, id) else { continue; };`
  then `rpcNotify` :433 (find_live_torrent :385 is safe): 0 unsafe.
- session.rs `on_queue_timer` 5161-5174: the :5161 block widens to collect ids (`.map(|&t| (*t).id())`, 0); per id one
  block `{ let t = (*this).torrents_.get(id); if t.is_null() { continue } tr_torrentStartNow(t); (*this).torrents_.get(id) }`
  (the S7d :5163 block, +1 already booked), then `if tor.is_null() { continue }` before `cb` :5174 (safe fn pointer).
  BUG-92 adds **0** this way (S7d stays +6); separate re-find blocks cost +1 or +2 (S7d +7/+8, OWNER).
- Regression tests (container ASan, fail on base): (a) rpc: rpc callback set, a stopped Complete torrent with
  `completeness_ = TR_LEECH` and a removing completeness callback, `torrent-start` by rpc; the rpc callback **reads**
  the pointer it gets (`tr_torrentId(torr(tor))`), since rpcNotify (session.rs:2969) passes it on unread, and counts
  STARTED; expect 0 STARTED, torrent gone. (b) queue: download queue on, the same torrent queued (its forced LEECH puts
  it in TR_DOWN), queue-start callback reads the pointer and counts; `tr_session::on_queue_timer` in a session-thread
  closure; expect 0 hits, gone. Base: heap-use-after-free in both.
- Record: behaviour change row (no STARTED notify / queue-start callback for a torrent its own completeness callback
  removed); UPSTREAM_BUGS row (upstream rpcimpl torrentStart and on_queue_timer pass the same freed pointer).
- Place the tests in bug86_regress.rs (BUG-86 family, track A) rather than a new `bug92_regress.rs` + `tests/mod.rs`
  line: tests/mod.rs is held by B86, B89 and B94 until they land (inflight-B).

N5 (must fix; a: 208). G24f cannot pass on base nor kill M24f. With `date_added_ = 1`, `is_new_torrent_a_seed` returns
false (torrent.rs:4741 `last_modified_at >= date_added_`; also :4713 when the files are not in the new dir), so
set_download_dir takes the verify branch :7435-7439 and never reaches the recheck or `date_done_`. Fix: use the
bug86_regress.rs:196-240 setup (data moved to a new dir, mtimes now-7200), set `date_added_ = now - 3600` (newer than
the files, and distinct from `tr_time()` so `date_done_ == date_added_` separates the orders), counting callback; snapshot
(true, 1); M24f -> (false, 1).

N6 (must fix; a: 197-214). The same "Must be after recheck_completeness()" store in `on_metainfo_completed` (:4803-4808,
inlined at S7b) has no killer (review r1 F7 (a) named both sites; G24f covers only set_download_dir). Add G24g:
magnet fixture (`zeroTorrentMagnetInit`), the data files present in the download dir with mtime now-7200,
`date_added_ = now - 3600`, counting completeness callback, `tr_torrentSetMetainfoFromFile` in the closure (call line
only; S6 owns 3380-3392); snapshot (`date_done_ == date_added_`, hits): (true, 1). M24g: the store moved above the
inlined recheck in `on_metainfo_completed` -> (false, 1). If the magnet path cannot reach the seed branch, say so and
record the gap with its reason.

N7 (must fix; a: 211). G24e needs two torrents; `zeroTorrentInit` (test_fixtures.rs:765) always adds the same
metainfo, so a second call is a duplicate. Name B's source: a second metainfo with a different info hash and no local
data (TR_LEECH), e.g. built from another test asset through `tr_ctor` + `tr_torrentNew`, added stopped.

N8 (should fix; sec. 5). Golden hygiene, so no golden races or reads freed memory under ASan: each golden uses its own
static counters (tests in one binary run in parallel; bug86's statics are file-local), resets the session callbacks it
set inside the same closure (as bug86_regress.rs:185), and never hands a removed torrent to fixture teardown or a later
`torr()` (G24k, G36, G36b, BUG-92 tests: assert via `torrents_.get(id).is_null()` / `tr_torrentFindFromId` only).

N9 (should fix; a: 221-236). File list drift: (a) sec. 6 S7d must add session.rs(5160-5176) and rpcimpl.rs(427-434)
for BUG-92 (a: 254 gives 5157-5175; the hunk is 5161-5174); (b) inflight-A's S7e line (2475-2502, 2910-2920,
6724-6735; rpcimpl 1090-1120; no c37:181) is narrower than sec. 6 (905-924, 2895-2920, rpcimpl 1085-1150 for the
:1128/:1145 closures): the COORD republishes; (c) the NOT line names only 2955-2975 and 4525-4590 of session.rs: name
"session.rs except 5160-5176" (B95's ranges, incl. 8290-8360 per inflight-B, are wider than a: 234 lists).

N10 (should fix; a: 147). `do_idle_work(&mut self)` :2901 kept as a rest needs a home and a DEV/rest row (it is a
`pub` safe fn that frees under its protector when a ratio/idle callback removes); S8 or a named rest.

## Counts re-checked (S7a-S7d, form B)
Unchanged from review r1 and correct: S7a +2 (m +1), S7b +6 (m +5), S7c +4, S7d +6 (BUG-92 +0 in the N4 form);
S7 +18 (m +16); Δt +84 (+76 call lines, +8 golden closures) plus +1 per added golden closure (G24g, two BUG-92 tests:
+3 -> +87).
