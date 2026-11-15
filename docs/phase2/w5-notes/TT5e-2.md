# TT5e-2 notes (Phase 2 Wave 5, sub-wave 5e, test translator TT)

Files:
- `crates/libtransmission/parts/settings_test.cc.02.rs.part` (upstream `tests/libtransmission/settings-test.cc` lines 326-611, 286 `//|` lines, no `//@` line).

Verification: `line-check scaffold` lines 1-326 (the `//@` line plus upstream 1-325) followed by this part, checked with `line-check --upstream upstream`: OK (611 lines). Part .01 was not present when this was checked, so the placeholder head is the scaffold text. No cargo run.

## Counts vs upstream

| File | TEST_F upstream / Rust | EXPECT+ASSERT upstream / Rust |
|---|---|---|
| settings-test.cc 326-611 | 12 / 12 | 45 / 45 |

Gaps: none. DEV ids: none. UB ids: none.

## Deviations (test-only, tag `[deviation: test]`)

1. `canLoadVerify`, second load: `tr_verify_added_mode` has no `tr_variant__Val` impl, so the value is stored as `ChangedValue.0 as i64` (the same integer C++ stores through the enum conversion).

Other non-rule forms (no tag): `std::optional` compared as `Option` (`Some(..)`/`None`); `std::make_unique` as `Box::new`; `small::max_size_vector` as `Vec`; `ASSERT_NE(l, nullptr)` as `ASSERT_TRUE!(l.is_some())`; `std::chrono::milliseconds{ x }` as `milliseconds(x)`; `ExpectedValue.count()` as `count()` (shim/time.rs:30).

## Signatures used (build-fix checks)

- `tr_session__Settings::new()` (session.rs:~919), `new__2(&tr_variant)`, `load(&mut self, &tr_variant)` (session.rs:1013), `save(&self) -> tr_variant__Map` (session.rs:1043).
- `fixup_to_preferred_transports(&mut self)` and `fixup_from_preferred_transports(&mut self)` (session.rs:5519, 5550). The build-fix must confirm they sit on `tr_session__Settings`.
- `tr_variant__Map::new__2(usize)`, `try_emplace(key, val)`, `value_if::<T>(key)` (variant.rs:102, 319, 392), `find_if::<T>(key)` (variant.rs:367), `tr_variant::new__2(map)` (variant.rs:471), `tr_variant__Vector::new()` (`Vec<tr_variant>`), `push`, `reserve`.
- `tr_variant__Val` for `tr_preferred_transport` (serializer.rs:1907), `nullptr_t` unit struct (shim/slice.rs:101), `&[u8]`, `i64`, `i32`, `tr_variant__Map`, `tr_variant__Vector`.
- `tr_diffserv_t::new__2(i32)` (net.rs:1244), `toString(&self) -> Vec<u8>` (net.rs:1605), derives `Clone, Copy` (net.rs:262 region).
- `TR_NUM_PREFERRED_TRANSPORT` is a `tr_preferred_transport` const (peer_io.rs:117); the array length uses `.0 as usize`.
- `TR_VERIFY_ADDED_FULL` (transmission.rs:133), `tr_verify_added_mode` derives `Clone, Copy, PartialEq, Debug` (transmission.rs:136).
- `milliseconds(x)` ctor and `.count()` (shim/time.rs:30).
- `tr_variant::StringIndex` (variant.rs:75), `tr_variant::StringViewIndex` (must exist; build-fix checks).
- `sv!` macro (shim/strings.rs:9).

## Rulebook problems

none.
