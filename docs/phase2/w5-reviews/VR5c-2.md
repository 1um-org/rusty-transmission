# VR5c-2: full verification of RF5c-1 (517f3f1), RF5c-2 (d4dec27), RF5c-3 (1d11139) against D-111, with evidence (completes VR5c)

Role R (verification). Read the code, not the reports. Checked: every D-111 item against crates/libtransmission/src/torrent.rs (every listed (a) site, not a sample); tests/torrent_queue_test.rs (`git diff 246ff9e HEAD`); stubs/session.rs (`git diff 792e2f0 HEAD`); DEV locators (devcheck); evidence run in the container under the D-104 lock. No file edited except this report and ci-logs/*-p2w5-5c-final.log. No sub-agent, no background process.

## Verdicts

| File | Verdict | Wrong-behaviour | Rule-violation | Cosmetic / COORD |
|---|---|---|---|---|
| crates/libtransmission/src/torrent.rs | SIGN-OFF for D-111 (a)-(i) as ruled; 2 rule-form items open (W1, W2) | 0 | 2 (W1, W2) | 2 cosmetic (W3, W4), 2 COORD (C1, C2) |
| crates/libtransmission/src/tests/torrent_queue_test.rs | SIGN-OFF | 0 | 0 | 0 |
| crates/libtransmission/src/stubs/session.rs | SIGN-OFF | 0 | 0 | 1 cosmetic (W5) |
| crates/libtransmission/parts/torrents_test.cc.01.rs.part | SIGN-OFF (VR5c read 12/12 SAFETY; not re-read) | 0 | 0 | 0 |
| DEVIATIONS.md (torrent, resume, session, peer_mgr rows) | SIGN-OFF | 0 | 0 | 0 |

## Findings (torrent.rs unless stated)

- W1 — torrent.rs:3256, 3781, 3798, 4276, 5979, 5993 — D-097(d) (R4f-4 R6): `unsafe { &*tor }` / `unsafe { &*this }` / `unsafe { &*self.tor_ }` sits inside the argument list of `tr_logAdd*Tor!`; the rule hoists it to a `let` line with its own SAFETY — rule-violation (6 sites; the SAFETY comment above the statement is present, so no count-unsafe gap).
- W2 — torrent.rs:1542, 1576, 2461, 4899, 6376, 6612, 6787, 6969, 7027 (emit sites inside `&mut self` methods) — D-111(a), D-070..D-072 — the tag text says "no `&mut tr_torrent` is used for the call", and the SAFETY note names only the aliasing of the signal field. In these nine methods the `&mut self` receiver (a `&mut tr_torrent`, with its function-argument protector) is itself live across `emit`, so an observer that reaches the torrent by another pointer (e.g. `session->torrents().get(id)`) aliases it. Raw-pointer form can only remove this where the method takes `this: *mut` (done at 4232, 4287 start/stop, which are correct). For these nine the SAFETY note must name the receiver as a second re-entry path and the sites are on the Phase 4 Miri list (D-111(a) last clause). The behaviour is unchanged. Rule-violation (note imprecise, not code). Callers of the same methods from C-API wrappers: see C1.
- W3 — torrent.rs:4026 — D-111(a)/D-106(a) — `doomed_.emit((tor,))` carries `// SAFETY: tor is a live torrent, as upstream` with no torrent.552 tag and no Miri-list wording (the other 12 emit sites have both). Cosmetic.
- W4 — torrent.rs:4118 — R5c-5 6 / D-111(i) — `_ => {}` in the `start` switch has no comment (the one at 6831 has). Cosmetic.
- W5 — stubs/session.rs (`tr_peerIdInit`, about line 925) — cosmetic: a SAFETY comment is duplicated (line above the `tr_rand_buffer(` call and again above the `unsafe` block inside it) and the unsafe block is inside a call argument (D-097(d)). Cosmetic.
- C1 (COORD) — torrent.rs:3344, 3376, 3403, 3441, 3468, 3523, 3550, 6412, 6518, 6541 — `let tor = unsafe { &mut *tor };` in C-API wrappers. Read member by member: set_speed_limit, use_speed_limit, honor_parent_limits, set_seed_ratio_mode, set_seed_ratio, set_idle_limit_mode, set_idle_limit_minutes, set_priority, set_peer_limit have no path back to the torrent (no signal emit). Exception: 6412 `tr_torrentSetFileDLs` -> `set_files_wanted` -> `set_files_wanted__2` emits `files_wanted_changed_` with the torrent pointer, so the wrapper's `&mut` is live across the observers (same class as W2). Not a D-111(a) listed site; add 6412 to the Phase 4 Miri list.
- C2 (COORD) — torrent.rs:6123-6135 (`on_verify_done` torrent.558) — behaviour matches upstream (callback invoked once with `tor`, new callback installed by the callback is kept, otherwise restored; DEV row and tag present). Residual: if the callback frees the torrent, the `is_none()` check after the call touches freed memory, where upstream touches nothing after the call. No in-tree callback does this (5f/5g callers to be checked). Not a finding.
- Rows reconfirmed (no finding): the `tr_session::torrents()` change to `&mut` (session.009) matches the recorded 5c note (torrent.350 `stats(&mut self)`, D-111(j)).

## D-111 item status (code read)

- (a) emit sites: sequential_download (1542), sequential_download_from_piece (1576), files_wanted (2461), started (4232), stopped (4287), got_metainfo (4899), done (6376), priority_changed (6612), swarm_is_all_upload_only (6787), piece_completed (6969), got_bad_piece (7027): each `this`/`this_ptr` raw, each with torrent.552 tag and the Miri-list SAFETY; W2/W3 above. `set_queue_position` (1968), `stop_if_seed_limit_reached` (3765), `start_in_session_thread` (4166), `stop_now` (4242): `this: *mut`, every access a raw place expression or a call-scoped reborrow, callers pass raw pointers (3844-3972, 4154, 4403, 4463, 5844, peer_mgr.rs:5611); DEV torrent.557. `rename_path_in_session_thread` (7462): `this: *mut`, derived once by the caller (7584), no stale `this`. `on_verify_done` (6039): see C2, torrent.558 present. `VerifyMediator::on_piece_checked` (6006): one raw `tor`, every access a raw place expression, SAFETY names the unlocked verify-worker access. Announcer callback (4843): pointer derived once, torrent.556. No `&mut tr_torrent` or field `&mut` live across a re-entrant call was found beyond W2/C1 (receiver `&mut self`, accepted only with the corrected notes).
- (b) `error_c_` (5342), `file_subpath_c_` (5565, 5573), `name_c_` (5652), `comment_c_` (5658), `creator_c_` (5661), `source_c_` (5664) NUL-terminated copies with torrent.352; rename `szold`/`sznew` are `tr_pathbuf` (NUL kept, torrent.501 withdrawn). The remaining `[gap:` tags (375, 376, 401, value-init of Default) are outside D-111(b). Done.
- (c) `seed_ratio_: f32` (2825). Done.
- (d) `tr_torrentPeersFree` returns early on null (5729). Done.
- (e) `write_volatile` at 4989, 5050, 5111, each with torrent.554. Done.
- (f) torrent.357 on 29 value sites plus torrent.502 on the bool site (7642): every `tr_return_val_if_fail!` has a tag (30 macro uses, 30 tags); `unique_lock` tagged torrent.553 (466); `TR_IF_WIN32!` (3717); torrent.552 at 1539/1573; placeholder_fpm owned by the torrent (352-431, 2814, torrent.011). Done.
- (g) torrents_test part SAFETY: per VR5c (12/12), not re-read. (h) not a finding. (i) cosmetic fixes applied except W4.

## torrent_queue_test.rs

Diff vs TT5c (246ff9e): 4 `use crate::...` imports above the upstream marker; three SAFETY notes on the fixture/torrent pointer derefs (accurate); one comment on the `tr_file_read` result; the duplicated `impl ... { ... } }` header around `store_filename` merged into one impl. No upstream line moved or dropped (line-check OK). Sign-off.

## stubs/session.rs (items added in 5c)

DEV session.009 (683, 820, 923) covers: `torrents()` now `&mut` (683) and the D-022/D-098(4) group (820, 36 `unimplemented!` members) plus `tr_peerIdInit` (real body, row says so). Each of the 32 members and `tr_peerIdInit` is called from torrent.rs (grep: addTorrent 4, ..., verify_remove 9 uses); `allows_pex` and `speed_limit` are also defined on `tr_torrent` in torrent.rs but the stub items are the tr_session ones torrent.rs calls (1359, 4742, 4747), no duplicate. No item is defined by torrent.rs. Form is the D-022 form (`unimplemented!("forward stub: ...")`). The count (197) rises by 31 from VR5b's 166: the 32 new members minus the old `torrents` entry changed in place, as expected. Resolves VR5c V-C3.

## DEV locators

`devcheck.py . torrent resume session peer_mgr webseed inout torrent_magnet announcer session_id`: checked 305, bad 13: 11 NOFILE on old one-pipe WITHDRAWN rows (peer_mgr.001, torrents.001, peer_mgr.154/.300/.350/.351/.401/.402/.403/.655, announcer.502) and 2 MISMATCH on rows that carry a later two-field WITHDRAWN row.
- session_id.005 (session_id.rs 288): active row DEVIATIONS.md:605, WITHDRAWN row 613 (RF4a-1, D-075(b)); session_id.rs last touched in P2W4 (git log shows no 5c commit): not caused by 5c.
- webseed.003 (webseed.rs 1131): active row 636, WITHDRAWN row 649 (R4b-2 finding 12, tag removed before 5c); webseed.rs was edited in 5c only by 06fd5dc (file_subpath callers): not caused by 5c.
- webseed.005 (1221): row 638 active, WITHDRAWN at 1030 by BF5c; devcheck no longer reports it. All torrent, resume, session, peer_mgr (active), inout, torrent_magnet, announcer rows: 0 mismatches. RF5c-3 re-pointing is correct. Cosmetic suggestion for a later sweep: delete the superseded active rows or make devcheck honour the later WITHDRAWN row.

## Evidence

- ci-logs/ci-run-p2w5-5c-final.log: per-step run (the single CI run was split into separate foreground steps): [a] `cargo fmt --all --check` rc=0; [b] `cargo build --workspace --all-targets` rc=0; [c] `cargo clippy --workspace --all-targets -- -D warnings` rc=0; [d] cargo test, see next line; [e] line-check on all 135 translated files: all OK (0 non-OK lines), torrent.rs `OK (2 sections, 4171 lines)`; [f] count-unsafe: TOTAL unsafe=3034 SAFETY=3025, no MISSING line (torrent.rs 318/318, stubs/session.rs 4/5). The log does not contain the literal `CI PASSED` (the ci-inner.sh wrapper was not run as one command); every step it contains passed. The line-check self-test samples (good.rs, altered.rs) were not run.
- ci-logs/cargo-test-p2w5-5c-final.log: `cargo test --workspace -- --test-threads=1`: 571 passed / 0 failed / 9 ignored (same as BF5c).
- ci-logs/pass-compare-p2w5-5c-final.log: 40 test .cc files (the BF5c list, incl. torrent-queue-test.cc 3/3 and torrents-test.cc 4/5, torrent-files-test.cc 8/8): 395 expected / 394 passed / 0 failed / 1 missing (`TorrentsPieceSpanTest.exposesFilePieceSpan`, D-110, expected) / 7 extra; the file is identical to pass-compare-p2w5-BF5c.log. The script exits 1 because of the one expected missing.
- scripts/count-unsafe.sh: MISSING 0, TOTAL unsafe=3034 SAFETY=3025 (the 9 difference is multi-unsafe lines, as VR5c).
- scripts/count-stubs.sh: 2 files (stubs/rpcimpl.rs 1, stubs/session.rs 197), 198 items; same as BF5c.

## Summary

torrent.rs: 0 wrong-behaviour, 2 rule-violation (W1, W2), 2 cosmetic (W3, W4), 2 COORD (C1, C2). stubs/session.rs: 0/0/1 cosmetic. Other files 0. D-111 is applied as ruled; open items are rule-form (macro-argument unsafe, receiver notes) and Miri-list notes.

Committed as a pathspec commit (this report and the three ci-logs/*-p2w5-5c-final.log files).
