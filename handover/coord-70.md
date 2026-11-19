# COORD 70 handover (docs cell, 2026-11-19; D-7600..D-7604)

## State
Docs-only cell beside the tracks. Briefs changed twice mid-wave: D-696 (PORT-02 as evidence) then D-697 (withdrawn D-696; PORT-02 is a retrofit; RW-31d test-first; C61 test-change list). Final work follows D-695 + D-697.

## Done
- PORT-02 scout: `docs/audit/batches/P02/scout.md` (D-7601). 7 libraries in scope (wildmat, libnatpmp, libevent/evutil helpers, libpsl, crc32c, rapidjson, utfcpp). C sources: `upstream/third-party/...` (submodule; populated only in the main checkout, empty in fresh worktrees). No `//|` C lines in any library body today.
- PORT-02 unit (a..g) in `docs/audit/PLAN-units-rustify-dc.md`; old PORT-02 relabelled PORT-32 (D-7600).
- HK-19 in `docs/audit/PLAN-units-hk.md` (D-7602); RW-31d test-first bullet in `docs/audit/PLAN-units-rewrites.md`.
- `docs/audit/batches/P02/c61-test-changes.md` (D-7603): C61 removes 0 tests; 5 call-form, 2 assertion (ignore-reason text) changes; 1 moved test with rewritten body (245e86d5).
- `handover/schedule-3.md` true at port ccb86919 (D-7604): 203 units, 151 done / 9 partial / 14 gated not on port / 29 open.

## Next / for the OWNER
- Ruling: fast_float, wide-integer (and shim fmt/small/random) are own designs, not 1:1 ports (scout section "Own design").
- Owed: the 2 baseline tests removed with shim/global.rs (D-6240) have no deviation row; peer_mgr_wishlist_test.rs has a large changed-line count since the tag (heuristic 3642 call-form / 182 assertion) and needs a manual review; V66 has no final report yet (target/verify.lock).
- C61 COORD should check the moved `sigfd_is_closed_once` body against D-697 before integrating.

## Gotchas
- `upstream/` submodule is empty in new worktrees; read C sources in the main checkout.
- No cargo/docker run in this cell; no code touched.
- Disk: 79 GiB free at start; worktree target/wt/D70 (docs only, no build dir) removed at wave end, branch D70 deleted after landing.
