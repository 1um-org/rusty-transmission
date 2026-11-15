# RF5e-1 applied (D-118): settings_test.rs, announcer_udp_test.rs

Files: crates/libtransmission/src/tests/settings_test.rs (unchanged), crates/libtransmission/src/tests/announcer_udp_test.rs.
No `//|` or `//@` line changed; no assertion changed, weakened, removed or reordered.

## Findings

| Finding | Site (after fix) | Action | Evidence |
|---|---|---|---|
| R5e-1 1: `.operator_int()` operands of diffserv EXPECTs | settings_test.rs:645, 654, 665, 681 | Not tagged. Rule cited: RULEBOOK R4.21 conversion `operator_<type>` (inherent method `operator_int`, net.rs:1255). `tr_diffserv_t` has no PartialEq; the upstream `operator int` is the implicit conversion, spelled as the rule's inherent method. | net.rs:1235-1255 |
| R5e-1 2: `auto const& actual` vs `let actual = &mut l[i]` | settings_test.rs:879 | Not applied. `&` breaks the build (`value_if` needs `&mut` through the variant API; E0596 at :883 in the first CI attempt). Kept `&mut`, the BF5e form. | CI attempt 1 log (overwritten), compile error E0596 |
| R5e-2 :96 `StackBuffer<4096, u8>` for `std::byte` | announcer_udp_test.rs:96 (now same line) | Not tagged. Rule cited: RULEBOOK.md:124 `std::byte`→`u8`. | RULEBOOK.md:124 |
| R5e-2 :655 untagged int conversion | announcer_udp_test.rs:654 | Applied: `EXPECT_EQ!(expected.key, actual.key as i32 as u32);` mirrors upstream `static_cast<int>(actual.key)` converted to the uint32 common type (R4.18). | upstream line 640 mirror |
| R5e-2 duplicated comment lines | announcer_udp_test.rs, 68 plain lines removed (each one an exact repeat of the preceding `//|` text) | Applied. Only plain `//` duplicates were deleted; `//|` and tag lines untouched. | git diff: 68 deletions, no insertions for this change |
| R5e-3 1-4: untagged `Rc<RefCell>` response captures | announcer_udp_test.rs:1703, 1906, 2111, 2295 | Applied: `// [deviation: test] callback capture is Rc<RefCell<>> ('static boxed FnMut)`, the text the tagged siblings (1410, 1572 before shift) carry. | grep: 4 untagged lines matched and tagged |
| R5e-3 5: `to_buf` vs `buf.data()` | announcer_udp_test.rs (IPv4/IPv6 vs dual-stack) | Not changed. Each site already follows its upstream expression (upstream `buf.to_buf(std::data(arr), ...)` at the IPv4 tests, `reinterpret_cast<uint8_t const*>(std::data(buf))` → `buf.data()` at the dual-stack tests). | upstream mirror lines |

## Verification

- `target/host/debug/line-check --upstream upstream` on both files: `OK settings_test.rs (1 sections, 611 lines)`, `OK announcer_udp_test.rs (1 sections, 1253 lines)`.
- `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` (lock `<scratchpad>/cargo.lock`, released): `CI PASSED`, log ci-logs/ci-run-p2w5-RF5e-1.log.
- cargo test totals (sum of all `test result` lines): 615 passed / 0 failed / 9 ignored.
