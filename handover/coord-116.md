# COORD 116 handover (track B, cell B116 = DC-04 + track B evidence), 2026-11-24

## State
Branch B116 (from `port` f3feca06b) lives in the reused worktree target/wt/A98-S9 (OWNER ruling: no new upstream/ copy; its upstream/ equals the main checkout's, `diff -rq --exclude=.git --exclude=Sparkle.framework` rc 0). Its untracked ci-logs files are left over from cell A98; do not add them. target/ there is about 4.2 GiB (kept for the cell gate). Nothing running; no lock held. Records D-12200..D-12203 on B116; OWNER line D-19068 on `port` (cd2152246).

## Done
- Evidence onto `port` (logs only): 2e5d46d4b (135 ci-logs files from B103-rep, B103-repP, B103-v6), f3feca06b (8 B111g/B103-g2 gate logs). Removed: worktrees B101-gate3, B103-g2, the first empty B116 worktree; branches B103-rep, B103-repP, B103-v6, B101g3, B103-g2; 0-byte files target/wt/B103-a.diff, B103-b.diff. Kept: worktree A98-S8 (68 tracked log changes; not track B's).
- DC-04 (rulings A1, B1, C1, S1; D-12200): tr-libevent-sys and the 7 oracle -sys dev-deps with their tests kept; unsafe_op_in_unsafe_fn dropped from the 11 tr-*-sys lib.rs (c29c3afda); 4 link smoke tests retargeted, none removed, allowlist entries libdeflate_crc32, psl_is_public_suffix, evbuffer_remove dropped, strupnperror kept (a8aecd497); tools/u10d/Cargo.lock regenerated offline, 55 packages, `cargo metadata --offline --locked` rc 0, versions equal to the workspace lock (d558c52a0); D-9305 stdout lines accepted as the consequence of the UB-session-551 fix: DEVIATIONS session.617, one anchor comment line in session.rs near 4534 (db2ec9a6f), sigparity note docs/audit/batches/C87/gate-record.md row 19. Review 116-R1: README fix applied (b3a2cb673), no other finding. Record docs/audit/batches/B116/DC-04-W2.md.
- Pre-checks on bd44d2c1e (ci-logs/B116-pre-*.log/.rc): fmt 0, clippy 0, devcheck 0, line-check 0, count-unsafe TOTAL 2167 (= port), gen_mods.py --check rc 1 (lib.rs and tests/mod.rs out of date; both files equal to `port`, so pre-existing; HK-39 of A106 holds the tool).

## Next
After tracks A (A106) and C (C115) land: rebase B116 onto `port` with `git rebase --onto port f3feca06b B116` (the session.rs anchor comment may need re-placement next to `apply_early_log_level`; re-run devcheck), then the cell gate with the final verification (DC-05): G0 and GDC per the DC-04 entry, plus one passing run of `scripts/dev.sh cargo test --manifest-path crates/tr-libevent-sys/Cargo.toml` in the gate record (D-10601 Q-A).

## Gotchas
- Worktrees without upstream/ cannot build the sys crates; reuse one that holds it.
- `git status` in the main checkout needs --ignore-submodules=all.
