# RW-19b S3a: item 35 (A92, coder 92-C3)

Design: `RW-19b-design.md` r3, sec. 3.2 item 35, sec. 5 row 3a, sec. 6 S3a ranges (session.rs 4930-4945, 5224-5262 of
f3c2ce21; located by content). Base 4a8d66d3 (S0, S1, S2, S1 review). Files: `session.rs` only, plus the record row in
`DEVIATIONS.md`. blocklist.rs untouched (S3b). No edit outside the list was forced.

## Form
- `initImpl_head(&mut self, ..)` now ends after `tr_logSetQueueEnabled`. Its `//|` lines for
  `blocklists_.load(blocklist_dir_, blocklist_enabled())` and the version `tr_logAddInfo` stay in place, each with a
  `[deviation: session.610]` comment; the code lines left the head.
- tr_sessionInit's session-thread closure, in its existing `unsafe` block, on the Box::into_raw root:
  `let lock = (*session).initImpl_head(&data);` then `let blocklist_enabled_now = (*session).blocklist_enabled();`
  (`session.253`), `(*session).blocklists_.load(&(*session).blocklist_dir_, blocklist_enabled_now);`, the version log
  (`session.255`, same text), then `setSettings(session, .., true)`, `tr_utp_init(session)`, `drop(lock)` as before.
- Same statements, same order, same guard span. The head's `&mut tr_session` ends with its statement; `load` holds
  only `&mut Blocklists` (field place) and `&blocklist_dir_` across its emit. At init the torrent table is empty, so the
  peer manager's observer reads `torrents_` only (another field) and no `blocklists_` byte (design sec. 3.2).
- The closure's `// SAFETY:` note and the head's `session.610` comment name the load and the version log.
- The head's [deviation: session.610] comment (f3c2ce21 :5221-5223, 3 lines above the S3a range) was updated to name the moved steps; comment only.

## Tests
`scripts/dev.sh cargo test -p libtransmission --lib -- rw15 rw18 rw19 rw22 rw27 peer_mgr session torrent blocklist cache
inout move c37 tb17 rw19b rpc` (one libtest binary, Linux dev container):
- before (4a8d66d3): `test result: ok. 357 passed; 0 failed; 2 ignored; 0 measured; 1340 filtered out`
  (`ci-logs/A92-S3a-before.log`)
- after: `test result: ok. 357 passed; 0 failed; 2 ignored; 0 measured; 1340 filtered out` (`ci-logs/A92-S3a-after.log`)
- Same set of test names in both. Goldens ok in both, unchanged: G1a `rw19_blocklist_set_enabled_observer`, G1b
  `rw19_session_set_blocklist_observer`, G1c `rw19_rpc_session_set_blocklist_observer`, G35a
  `rw19b_reload_blocklists_observer`, G35b `rw19b_set_content_observer`.
- Site mutations: the design names none for S3a (sec. 4 and sec. 5 row 3a: G1a-c, G35a-b unchanged; M35a-e belong
  to S0/S3b). None run.
- `scripts/dev.sh cargo check --workspace --tests` rc 0, no warnings; `cargo fmt --all --check` rc 0;
  `python3 -I tools/devcheck/devcheck.py <worktree>` rc 0 (`checked 1853 DEV rows ... findings 0`);
  `scripts/count-unsafe.sh` rc 0.

## Unsafe (scripts/count-unsafe.sh, 4a8d66d3 -> this commit)
No per-file change (the two outputs are identical): session.rs 269 -> 269 unsafe, 277 -> 277 SAFETY. TOTAL unsafe
1839 -> 1839, SAFETY 1897 -> 1897. Production Δp 0 (booked 0), Δt 0 (booked 0). The new lines sit in the closure's
existing block.

## Records
- `CORRECTION session.610`: initImpl_head ends after `tr_logSetQueueEnabled`; the blocklist load and version log run in
  the caller on the root (2-field form, as `CORRECTION session_alt_speeds.007`). No new DEV id needed.

## Changed lines of existing tests (D-697)
None. No test file changed; no test removed.
