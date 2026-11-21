# RW-19 code review, stages S6 and S7 (A88, worker 88-R9 opus; no build)

Reviewed: S6 code 76d39ac6 + note f73aa601, S7 code bb005698 + note 71871bb7 (parent d112ba63), branch A88-RW19
(rebased on B83). `git diff d112ba63 71871bb7`: DECISIONS.md, DEVIATIONS.md, ci-logs/A88-S6-mutations.log,
announcer_udp.rs, inout.rs, rpcimpl.rs, session.rs, torrent.rs, tests/{blocklist_test, rw18_regress, rw27_regress,
session_test, tb17_regress, test_fixtures, torrents_test}.rs, RW-19-code-note.md, RW-19-design.md. Against:
RW-19-design.md stage 6 and the S7 text, RW-19-design-review-r3.md (A1, L1, L2, L4), the "Stage 6" and "Stage 7"
sections of RW-19-code-note.md, all read with `git show 71871bb7:<path>`. Lines are of 71871bb7,
`crates/libtransmission/src/` unless named.

## Verdict: ACCEPT

0 BLOCKER, 0 HIGH, 0 MEDIUM, 2 LOW (records and design-note text only; none blocks the gate).

## Checks

### 1. S6 matches the design
- rpcimpl.rs:301-319 `sess_set!` binds `let tgt: *mut tr_session = $tgt;` and calls `$f($tgt, ..)` in its one `@call`
  block; `sess_get!` is gone. `SessionSetter` (:1740) and the `session_rows!` setter closure (:1755-1760) are
  `Fn(*mut tr_session, &tr_variant)`; `sessionSet` (:2137-2151) calls `setter(session, val)`.
- Row count (grep on 71871bb7): 48 setter rows = 12 `sess_set!` rows (the r3 L4 list, text unchanged) + 34 rows with
  one `session_mut(tgt)` per expression + the blocklist row (`session_mut(tgt).set_blocklist_enabled_quiet(val);`
  `session_ref(tgt).blocklists_.emit_changed();`, :1831-1833) + default_trackers (`setDefaultTrackers__raw(tgt, val)`
  in its existing block, cast gone). Matches r3 L4 (12 / about 35) and D-9460 ("35 rows" = 34 + blocklist).
- :1837 blocklist_size getter `tr_blocklistGetRuleCount(src)` (`src` is already `&tr_session`, r3 L4).
- session.rs:7469 `pub fn tr_blocklistGetRuleCount(session: &tr_session)`; session.rs:2277-2290 wrapper
  `set_blocklist_enabled` gone, its three `//|` body lines now inside `set_blocklist_enabled_quiet` in the same order.
- torrent.rs:6081 `pub unsafe fn tr_torrentVerify(tor: *mut tr_torrent)` with the block-local `tr_isTorrent` shadow
  over `tr_isTorrent_ptr` (as S4's SetLocation, r2 L2), one block for session/id, then `verify_by_id`.
  :6101 `verify_by_id(session, tor_id)` holds the old body with its two blocks (moved); the closure captures only the
  session pointer and the id and resolves `torrents().get(tor_id)` under the lock; null or `is_deleting_` -> return.
  Equivalent to upstream's `tor != torrents().get(tor_id) || tor->is_deleting_`: ids are never reused, so "a
  different pointer under the same id" cannot occur, and a removed torrent yields null in both forms.
- `set_location(&mut self)` gone (:5388 comment only); completeness move :6689 and rpcimpl torrentSetLocation :1234
  call `set_location_by_id`.
- Beyond the design: `verify_mut(&mut self)` (:6094) for the four `&mut self` callers instead of `verify_by_id`
  directly (on_metainfo_completed :4803, set_location_in_session_thread :5330, recheck_completeness_head_ :6640,
  set_download_dir :7463 - names checked against the enclosing fns). Recorded in the note and D-9460. See check 4.
- Files: exactly the S6 list plus inout.rs (comment, COORD-allowed). rpc_server.rs, api_compat.rs, announcer.rs,
  transmission.rs, crates/daemon untouched. No out-of-crate caller of tr_torrentVerify or tr_blocklistGetRuleCount
  (`git grep` over crates and tools).

### 2. B83 list walkers kept exactly (BUG-86b/86c, RS-06)
- torrentVerify rpcimpl.rs:488-498 and torrentSetLocation :1221-1238: `for id in getTorrentIds(..)`, `let Some(tor)
  = find_live_torrent(session, id) else { continue }`, the rpcNotify on the live `tor` after the call: unchanged; only
  the call line changes.
- Verify: the old call ran `tr_isTorrent(tor)` before the closure; `find_live_torrent` (:385, `tr_torrentFindFromId`)
  returns only torrents in the session map, whose `session` is non-null, so the test was always true there; dropping
  it changes nothing. The by-id closure re-resolves the same id the loop just resolved (same lock, same thread), so
  the BUG-86c duplicate-id case (the callback removes the torrent, the next iteration skips) behaves as on d112ba63.
- SetLocation: the old call was `set_location(&mut self)` = `set_location_by_id(self.session, self.id(), ..)`; the
  torrent's `session` is the RPC session, so `set_location_by_id(session, id, ..)` is the same call.

### 3. Soundness (re-entry)
- Session setters: no `&mut tr_session` is formed by `sessionSet` or held by any setter closure; the 12 re-entrant
  raw setters get the raw pointer directly; each safe row's `&mut` lives for one expression and ends before the next
  statement. The blocklist row ends the `&mut` before the emit, and the emit runs with only `&Blocklists` (the same
  form as the S3 raw callers session.rs:5533, :7497). The default_trackers row keeps its raw path (BUG-16b).
- rpcNotify: never called inside a setter; sessionSet calls it after the loop with no reference live.
- tr_torrentVerify (public): no `&mut tr_torrent` parameter; the only reference is the block-scoped `(*tor).session /
  id()` read before `verify_by_id`. The RPC walkers pass only the session pointer and id.
- `&mut self` callers: item 24 rest, unchanged in class (see LOW-2 for the record wording).
- No `//|` line added, removed or reordered: the ordered `//|` sequences of session.rs, torrent.rs, inout.rs,
  announcer_udp.rs (and rpcimpl.rs, none) are byte-identical between d112ba63 and 71871bb7 (sha1 of the stripped
  `//|` lines, per file). r3 L1 holds.
- r3 L2: no assert, unwrap or panic added on the session thread (the closure body is the old one, the only new line
  is the null test).

### 4. `verify_mut(&mut self)` keeping `tr_isTorrent`
- Sound: `let tor: &tr_torrent = self;` is a reborrow that ends after the test; then `self.session`/`self.id()` are
  copied before `verify_by_id`; 0 unsafe.
- Behaviour-preserving: d112ba63 `tr_torrentVerify(self)` ran `tr_return_if_fail!(tr_isTorrent(tor))` (log text
  `tr_isTorrent(tor)`) and then read `tor.session`/`tor.id()`; verify_mut does the same in the same order with the
  same stringified text. Calling `verify_by_id` directly would dereference a null session for a torrent without one
  (`run_in_session_thread(session, ..)`), so the choice is correct and is the S4 `stop_mut` pattern (:4604).

### 5. Unsafe removal is real (D-685)
- `sess_get!`'s `@call` block is gone with no replacement: its only user's `src` is already `&tr_session`.
- tr_blocklistGetRuleCount: `unsafe fn` and its block gone; the production caller needs none; the test callers keep
  their existing blocks (moved into the argument, counted the same).
- Safe rows use the existing `session_mut`/`session_ref` helpers (:325-334, unsafe counted already, no new block).
- torrent.rs +2: new `unsafe fn` keyword and the session/id block; the two old closure blocks moved into
  `verify_by_id` (0).

count-unsafe.sh (read first: python3 -I over `crates/*/src/**/*.rs`, file reads only), run on `git archive <c> crates`
copies, production = files outside `/tests/`:
| commit | total | production | tests | rc |
|---|---|---|---|---|
| d112ba63 | 1833 | 1230 | 603 | 0 |
| f73aa601 | 1836 | 1229 | 607 | 0 |
| 71871bb7 | 1836 | 1229 | 607 | 0 |
Per-file diff d112ba63 -> f73aa601: rpcimpl.rs 28->27, session.rs 268->266, torrent.rs 194->196, rw27_regress.rs
6->8, test_fixtures.rs 40->41, torrents_test.rs 17->18; f73aa601 -> 71871bb7: identical. Matches the note tables.

### 6. RPC bytes (GRPC)
Every row's key, getter and setter call and the order of the map are unchanged; error texts unchanged; the
blocklist row still writes, runs every setEnabled, then emits once; the blocklist_size value is the same
`num_rules()`. sessionSet's break-on-error and the SESSION_CHANGED notify after the loop are unchanged. Nothing can
change a response byte or order. tools/rpcdiff `session_accessors()` text parsing: row syntax unchanged.

### 7. Site mutation M1g
ci-logs/A88-S6-mutations.log: M1g removes rpcimpl.rs:1833 `emit_changed()`; `cargo test --lib rw19_` 11 passed,
1 failed (`rw19_rpc_session_set_blocklist_observer`, `[]` vs `[(true, true)]`), rc 101; reverted, tree clean.
Killed only by its golden G1c.

### 8. Review LOW edits from earlier stages
- session.rs:2280-2283 (review S3 LOW-1): the wrapper comment is gone with the wrapper; the session.609 comment says
  every caller (setSettings__2, tr_blocklistSetEnabled, the RPC row) runs quiet + emit. Done.
- inout.rs:545 (review S4 LOW-1): `// [deviation: torrent.557] RW-19 S4: ..`; DEV torrent.557 text names
  "inout.rs tr_ioWrite calls `stop_mut` (tagged)". Done.
- Design-note A1 text: done for C6 (:47), the S2 bullet (:182), the records lines (:195, :388), sec. 6 paste lines
  (:373-374), Union line, S7 file addition (:387). Not done for four places: LOW-1.

### 9. S7
- announcer_udp.rs: the `impl tr_announcer_udp__IntoMediator for &mut tr_session__AnnouncerUdpMediator` (5 lines, no
  unsafe) is removed; `git grep IntoMediator` at 71871bb7 finds the trait (:1747), the Box impl (:1750) and `create`
  (:1757) only; the one production caller (session.rs:8345) passes the Box. Dead code, so no behaviour change. Doc
  text reworded (no `//|` line touched). session.rs:8343-8344: comment only.
- DEV announcer_udp.502: lines 1746, 1756 are the two tags; text says S7 removed the second impl and the session passes
  `Box::new(tr_session__AnnouncerUdpMediator::new(this))`. Accurate.
- D-697: no test line changed in S7 (announcer_udp_test builds with a Box). Unsafe 0/0 (above).

### 10. Changed existing-test lines (D-697)
Every changed test line in the diff is in the S6 table with its reason: session_test.rs:382, blocklist_test.rs (8
lines), rw27_regress.rs:490, :570, tb17_regress.rs:148, test_fixtures.rs:1006, torrents_test.rs:249,
rw18_regress.rs:693, :1046. No test removed, no expectation changed, no `//|` line changed. Matches the design's list
(design says torrents_test.rs:248; the line is :249 on d112ba63, the note has it right).

### 11. Records
- DEV rpcimpl.450 lines 1739, 2136: both tags there; text (raw setter type, 12 sess_set! rows raw, others per
  expression, sess_get! gone, same responses) accurate.
- DEV session.608 adds 7468 / session.cc:1840 and the S6 sentence: accurate. DEV session.609 lines 2280, 5533, 7497
  and the S6 sentence (RPC row tagged at rpcimpl.rs:1831): accurate.
- DEV torrent.557 lines 4569 .. 7784 all carry the tag (5420, 6079, 6092, 6099 new); S6 text accurate except LOW-2.
- D-9460, D-9461: commits, counts (473/473, 7 ignored, 480 names), unsafe figures and the verify_mut choice match the
  note and my count.

## Findings

### LOW-1. Design note: four A1 text edits missing (RW-19-design.md)
Review r3 A1 ("Note text to change") also named: sec. 2 item 11 stage "2" -> "2, 7" (RW-19-design.md:67 still `| 2 |`);
the budget table S7 row 0 / 0 (:315-324 ends at stage 6); the sec. 6b row for S2 (:411 "announcer_udp.rs is not a B83
file") with an S7 row; and the r2-response "other" row (:478 still "announcer_udp.rs dead impl moved from S6 to S2").
Required change: apply those four text edits (S7 row: Δp 0, Δt 0, production after unchanged; :411 S2 "none
(announcer_udp.rs left to S7, review r3 A1)" plus an S7 row "none (after track B released announcer_udp*.rs)"; :478
append "; review r3 A1: moved on to S7"). Text only.

### LOW-2. torrent.557 / item 24: the by-id closure now reaches the torrent through the map pointer under the caller's `&mut self`
On d112ba63 the inline verify closure used `SessionPtr::new(tor)` derived from the caller's `&mut` (a reborrow).
After S6, for the four verify_mut callers (and, since S4, the stop_mut and completeness-move callers), the inline
closure (torrent.rs:6118-6158) writes the torrent through `torrents().get(tor_id)` (`stop_now`, `start_when_stable_`,
`verify_remove`/`verify_add`) while the caller's `&mut self` is live and protected: a foreign access, not a reborrow.
No runtime change and the same class as the item 24 rest (home RW-19b), but the records only say these callers "go by
id". Required change: one sentence in DEV torrent.557 (S6 part) and in the code note S6 "Choice beyond the design":
"for the `&mut self` callers the session-thread step reaches the torrent through the session's pointer while their
`&mut self` is live (item 24 rest, RW-19b)". No code change in RW-19.

## Note (no finding)
torrents_test.rs:249 still calls `tr_torrentVerify` with the null-session `orphan` under the `//| tr_torrentVerify(nullptr);`
line; now that the fn takes a raw pointer the upstream `nullptr` call is expressible. Not required here (the test's
logged-line count is unchanged either way); a candidate for the test 1:1 pass.
