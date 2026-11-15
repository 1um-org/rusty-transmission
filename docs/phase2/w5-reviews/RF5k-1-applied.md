# RF5k-1 applied (review-fix, role B, sub-wave 5k)

Binding: DECISIONS.md D-137 (a), (b), (c), (d); findings from R5k-1.md, R5k-3.md, R5k-4.md. Comment, import and locator changes only; no assertion or `//|`/`//@` line changed.

## Items

- (a) R5k-1 F1 (blocklist_test.rs:54, 73): applied. The `"\0"`-terminated `concat!(...).as_bytes()` constants become one `c"..."` literal (`&std::ffi::CStr`, rulebook form for a `char const*` from a string literal, strings-containers.md:15). The helper call sites use `.as_ptr() as *const c_void` unchanged; the bytes passed to `createFileWithContents__3` (strlen) are identical. The rule form fits, so no `[deviation: test]` tag and no DEV row (blocklist_test.200-249 not used).
  - crates/libtransmission/src/tests/blocklist_test.rs:47-53 (Contents1), :59-65 (Contents2).
- (b) R5k-3 F1: applied. UB-move_test-200 locators 361, 369 → 362, 370; UB-move_test-201 196, 200, 204, 248 → 197, 201, 205, 249; UB-move_test-202 159, 271, 279 → 160, 272, 280 (UPSTREAM_BUGS.md:738, 747, 756; anchors verified at move_test.rs lines 160, 197, 201, 205, 249, 272, 280, 362, 370).
- (b) R5k-3 F3: applied. Each `[deviation: test]` tag now carries its reason inline (tr_torrentFindFile returns Vec<u8>; byte-slice comparison of the same bytes as upstream std::string).
  - crates/libtransmission/src/tests/move_test.rs:138, 143, 293, 394.
- (b) R5k-4 F2: applied. Fixture note `this.base.session_` → `this.session_` (SessionTest; `base` is SandboxedTest).
  - docs/phase2/w5-notes/TT5k-4.md:27.
- (c) R5k-1 F5 (torrent_magnet_test.rs:22-24 BF5k use lines): applied. `use crate::torrent::*; use crate::session::*; use crate::crypto_utils::*;` moved out of the torrent-metainfo group to directly after the `use super::test_fixtures::*;` line (test-fixtures.h brings torrent.h, session.h and crypto-utils.h into scope).
  - crates/libtransmission/src/tests/torrent_magnet_test.rs:26-29.
- (c) R5k-3 F2 (move_test.rs:33 `use crate::session::*;`): not applied (no change). The import already sits in the torrent.h group (directly after `use crate::torrent::*;` at :32), where torrent.h brings session.h into scope; "else no change" applies.
- (d) R5k-1 F2 (platform_test.rs:227 `tr_getWebClientDir` operand shape): not changed, recorded. RF check: `tr_getWebClientDir` returns `Vec<u8>` (platform.rs:403), so the byte comparison `expected.sv()` vs `.as_slice()` is the rule form for the return type; kept.
- (d) R5k-1 F3 (torrent_magnet_test.rs:66 `!data.is_some()`): not changed, mirrors upstream `!data`.
- (d) R5k-1 F4 (torrent_magnet_test.rs:92 `EXPECT_FALSE!(error.operator_bool(); error)`): not changed, project `<<` streaming form.
- (d) R5k-3 F4 (torrent_test.rs cast): not changed, upstream `std::array{ 0, 1, 3, 2 }` is int.
- (d) R5k-2 cosmetic `== true`: not changed.
- (e) R5k-4 COORD 1 (torrent_metainfo utf8Test GTEST_SKIP): not changed (D-137 (e); not in this RF's scope).
- (f) R5k-2 COORD-1 (`*fd` after `assert(fd)`): no UB row (D-137 (f)); not in this RF's scope.
- (g) Trailer: plain `Co-Authored-By: Claude <noreply@anthropic.com>` per D-096.

## Evidence

- line-check (`target/host/debug/line-check --upstream upstream`): OK on blocklist_test.rs (124 lines), move_test.rs (196), torrent_magnet_test.rs (92), platform_test.rs (128).
- devcheck on blocklist_test, move_test, platform_test, torrent_magnet_test: checked 4, bad 0.
- CI: `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` printed `CI PASSED`; log ci-logs/ci-run-p2w5-RF5k-1.log; workspace 735 passed / 0 failed / 14 ignored.
