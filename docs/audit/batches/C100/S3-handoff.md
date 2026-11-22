# RW-31f S3 hand-off (worker 100-S3b)

State: branch C100-S3, code commit 598e9533 on daf0d8d5; after the COORD 104 rebase, code commit 1f31964c on 72608df6 (same patch; logs ran pre-rebase, G0 covers the new base). Workspace build rc 0, full test 2334/0/12 (S2 2337: -3 =
tr-libevent-sys link.rs, now outside the workspace), fmt/clippy/line-check/devcheck rc 0. Record: S3-record.md.

Done: tr-libevent-sys is a non-member crate (own [workspace], Cargo.lock; build.rs, src, tests byte-identical); deps
removed from libtransmission, daemon, difftest; workspace `cmake` removed; root lock regenerated; u10d lock minus
cmake/tr-libevent-sys only; vendor-recipe comment (+ cargo 1.100 artefact note); README command; miri/asan-leaks.

Q-A evidence: release daemon has 0 unmangled libevent symbols; `cargo tree -i tr-libevent-sys` not found; `-vv` build
compiles neither tr-libevent-sys nor cmake; documented command 3/3; migrated link tests pass in libtransmission.
Q-E: new and current recipe give the same 32-path vendor diff (cmp equal, paths and kinds); vendor/ restored.

Open points:
1. Condition 2 in its G0-log form (`grep -cE "Compiling (tr-libevent-sys|cmake) "` on the S3-head G0) is the
   COORD's checkpoint; GDC NO_CACHE proves the image builds.
2. tools/u10d/Cargo.lock stays stale (20 packages missing); full regeneration is a final project step (D-10611).
3. vendor/ not refreshed; the next Cargo.lock change runs the new recipe and meets the cargo 1.100 artefact.
4. S5 writes the DC-04 pointer for the crate's final fate.

What S4 must know: nothing in the workspace links libevent any more; the C tests run only via
`scripts/dev.sh cargo test --manifest-path crates/tr-libevent-sys/Cargo.toml` (about 20 s warm).
