# P2W4 build-fix sub-wave 4e (BF4e): handover (blocked)

Status: compiles; tests not yet verified. Blocked by a hung test run that holds the cargo lock.

## Done
- `tools/gen-mods` run: `lib.rs` and `tests/mod.rs` register `peer_mgr_wishlist` and `peer_mgr_wishlist_test` (commit b94ee1c).
- Compile fixes (DEV ids in DEVIATIONS.md): brace imbalance in `candidate_list_upkeep` (peer_mgr_wishlist.100), missing imports (.101 module, .702 test), mediator lifetime transmute in `Wishlist__Impl::new` (.102), usize casts for `set_span`/`set` (test .700, 19 sites), piece-index casts for `client_wants_piece_` (test .701, 4 sites).
- `cargo test -p libtransmission --no-run` passed before the .103 fix (the lib and tests compile).
- Runtime fix (not yet compiled/tested): `candidate_list_upkeep` incremented `piece` only in the `existing_candidate` branch, so the first branch looped forever (DEV peer_mgr_wishlist.103). The test `doesNotRequestBlockAfterBlockCompleted` hung on that loop.

## Blocker
- A `cargo test` run (`scratchpad/t4e-1.txt`, started before the .103 fix) is stuck in the dev container (docker run pid 68963, `doesNotRequestBlockAfterBlockCompleted`). It holds the cargo lock dir `scratchpad/cargo.lock`. Stopping it was denied by the permission system. Needed: stop that container, then remove the lock dir if it remains.

## Remaining (next steps)
1. Stop the hung container; release `scratchpad/cargo.lock`.
2. Run `scripts/ci.sh` (under the lock) and fix any clippy/fmt findings in the two files (e.g. `let mut this` + `return` lints) with tagged DEV rows.
3. Run `cargo test --workspace -- --test-threads=1`; expect 470 + 41 PeerMgrWishlistTest cases; classify any failures (code / test / replaced-library) and fix at source.
4. `tools/pass-compare` against `reference/pass-list.txt` (expect 334/334/0/0).
5. `line-check --upstream upstream` on both files (`target/host/debug/line-check`).
6. Logs `ci-logs/{ci-run,cargo-test,pass-compare}-p2w4-BF4e.log`; `scripts/count-unsafe.sh`, `scripts/count-stubs.sh`; write `docs/phase2/w4-build/BF4e.md`.
