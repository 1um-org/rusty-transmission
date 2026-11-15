# TT5e-1 notes (Phase 2 Wave 5, sub-wave 5e, test translator)

Files:
- `crates/libtransmission/parts/settings_test.cc.01.rs.part` (upstream `tests/libtransmission/settings-test.cc` lines 1-325; holds the `//@` line). Part .02 (326-611) is TT5e-2.

Verification: `line-check` on the part alone reports only the missing tail (326+, owned by part .02). Assembled with `line-check scaffold` lines for upstream 326-611 (scratch: `scratch tt5e1/assembled.rs`), `line-check --upstream upstream assembled.rs` prints OK (611 lines). The part has 325 `//|` lines. No cargo run. No `lib.rs`, `tests/mod.rs` or module edits.

## Counts vs upstream (1-325)

| File | TEST_F upstream / Rust | EXPECT+ASSERT upstream / Rust |
|---|---|---|
| settings-test.cc 1-325 | 19 / 19 | 44 / 44 |

Gaps (`[gap:`): 0. DEV ids: none. UB ids: none.

## Deviations (tag `[deviation: test]`, test-only)

1. `canSaveEncryptionMode`: `EXPECT_NE(SourceValue, settings.seed_queue_enabled)` compares an enum with a bool (C++ int promotion); Rust compares `SourceValue.0 as i64` with `seed_queue_enabled as i64`.
2. `canLoadLogLevel`, `canSaveLogLevel`: `tr_log_level` is an unscoped enum; C++ converts it to `int64_t` implicitly in `try_emplace` / `EXPECT_EQ`. Rust uses `.0 as i64`. No `tr_variant__Val` impl for `tr_log_level` is needed.
3. `canSaveMode`: `ASSERT_NE(ExpectedValue, default_value)` compares `tr_mode_t` with `settings.log_level` (upstream bug kept, the test compares the wrong field). Rust compares `ExpectedValue as i64` with `default_value.0 as i64`.

Other non-rule forms (no tag): `std::make_unique<tr_session::Settings>()` as `Box::new(tr_session__Settings::new())`; `tr_variant{ std::move(map) }` as `&tr_variant::new__2(map)`; `std::optional` deref `*val` as `val.unwrap()` after `ASSERT_TRUE!(val.is_some())`; `std::string_view` as `&[u8]`; `static auto constexpr` as `const` items in the closure; `std::empty(map)` as `map.empty()`; `static_cast<size_t>(*val)` as `val.unwrap() as usize`.

## Signatures used (assumed; build-fix checks)

- `tr_session__Settings::new()` (session.rs:920), `new__2(&tr_variant)` (session.rs:996), `load(&mut self, &tr_variant)` (session.rs:1013), `save(&self) -> tr_variant__Map` (session.rs:1043). Struct fields at session.rs:1805 onward (`encryption_mode`, `log_level`, `umask`, `preallocation_mode`, `peer_port`, `bind_address_ipv4: Vec<u8>`, `queue_stalled_minutes: usize`, `ratio_limit: f64`).
- `tr_variant__Map::new__2(usize)` (variant.rs:103), `try_emplace` (variant.rs:319), `value_if::<T>(&self, key)` on the map (variant.rs:392), `empty()` (variant.rs:223).
- `tr_variant::new__2(value)` (variant.rs:471), with `tr_variant__Val` impls for `bool`, `f64`, `usize`, `u16`, `i64`, `&[u8]`, `tr_variant__Map` (variant.rs:571-630) and `tr_encryption_mode` (api_compat.rs:1472).
- `tr_variant__ValueIf` for `bool`, `i64`, `f64`, `&[u8]` (variant.rs:1497, 1528, 1593, 1642).
- `tr_port::from_host(u16)` (net.rs:133), `host(&self) -> u16` (net.rs:151).
- `tr_open_files__Preallocation::Full` (open_files.rs:55), `.0` is `u8`.
- `TR_LOG_DEBUG` (log.rs:61), `tr_log_level(pub u8)` (log.rs:55).
- `TR_ENCRYPTION_REQUIRED` (transmission.rs:146), `tr_mode_t = u16` (transmission.rs:63).
- `TR_KEY_*` constants used (`seed_queue_enabled`, `ratio_limit`, `encryption`, `message_level`, `umask`, `peer_port`, `preallocation`, `queue_stalled_minutes`, `bind_address_ipv4`) all exist in quark.rs.
- Fixtures: `TransmissionTest` (test_fixtures.rs:234), `TEST_F!` and `EXPECT_*!`/`ASSERT_*!` from `crate::shim::gtest`.

## Build-fix reconcile points

- Test name `SettingsTest` type alias: `pub type SettingsTest = TransmissionTest;` (as TorrentsTest in torrents_test.cc.01).
- The `//|` include lines map to `use crate::<module>::*;` for transmission, log, net, open_files, peer_io, quark, session, variant. All those modules exist in `crates/libtransmission/src`. Confirm the `use` set compiles.
- `tr_variant__Map::new__2(1usize)` must exist in the test scope (`crate::variant::*`).
