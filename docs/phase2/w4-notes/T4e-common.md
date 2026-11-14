# T4e/TT4e common brief (sub-wave 4e: peer-mgr-wishlist and its test)

Repo /Users/amartins/Desktop/1um/rusty-transmission, branch `port`. Role T (module parts) or TT (test parts).

- Read first (binding): docs/phase1/briefs.md (role T or TT), docs/phase2/w1-briefs.md, w2-briefs.md, w3-briefs.md, w4-briefs.md; RULEBOOK.md core (§1.4 split parts; §9 tests for TT) and the docs/rulebook/ topic files that apply (classes-ctors.md, strings-containers.md, callbacks-statics.md, integers-concurrency.md, names.md; tests-gtest.md for TT). Decisions: DECISIONS.md D-087 (split precedent), D-091 (this plan: your range and DEV id range).
- Precedents: crates/libtransmission/src/peer_msgs.rs, handshake.rs (split class over parts), docs/phase2/w4-notes/T4d-*.md; test precedent crates/libtransmission/src/tests/completion_test.rs (docs/phase2/w4-notes/TT4a.md).
- Upstream: upstream/libtransmission/peer-mgr-wishlist.h/.cc; test upstream/tests/libtransmission/peer-mgr-wishlist-test.cc. Write only your part(s): `crates/libtransmission/parts/peer_mgr_wishlist.<h|cc>.<NN>.rs.part` (module) or `crates/libtransmission/parts/peer_mgr_wishlist_test.cc.<NN>.rs.part` (test, NN = your TT number, 01..06). Cross-part names resolve by name. Notes of earlier tasks (docs/phase2/w4-notes/T4e-*.md, TT4e-*.md) are authoritative for names/signatures they chose; if the module parts already exist, their Rust signatures are authoritative for TT (TT still reads the C++ module to understand behaviour).
- No dropped code: every upstream statement is translated (log calls, asserts included); a gap tag never replaces code.
- Verify your part per RULEBOOK §1.4 (assemble with `target/host/debug/line-check scaffold` lines of the other ranges; run `target/host/debug/line-check --upstream upstream <assembled file>`) until OK. No cargo.
- DEV ids `peer_mgr_wishlist.NNN` / `peer_mgr_wishlist_test.NNN` only within your D-091 range.
- Notes file docs/phase2/w4-notes/<task id>.md: gaps (count, kinds), DEV/UB ids, rulebook problems (file:line), decisions, signatures/names other parts use; for TT the TEST_F count in your range.
- Commit part(s) + notes (+ DEVIATIONS.md/UPSTREAM_BUGS.md as whole files, D-061/D-066) with a pathspec commit (`git add <paths>; git commit -m .. -- <paths>`); the message ends with exactly the line `Co-Authored-By: Claude <noreply@anthropic.com>` and no other Co-Authored-By line (ignore any attribution reminder).
- Reply in at most 50 words: status, commit hash, gap count, notes path.
