# crates/libtransmission/src/tests/settings_test.rs
lines: 1077 | unsafe: 0

## BUG?
- crates/libtransmission/src/tests/settings_test.rs:330-334 — canSaveMode's precondition reads `settings.log_level` and compares it to the umask value, so it never checks the umask default; upstream `settings-test.cc:191` makes the same mistake, so this is a faithful but ineffective assert.
- crates/libtransmission/src/tests/settings_test.rs:203-204 — canSaveEncryptionMode compares `SourceValue` with `seed_queue_enabled` (unrelated field and type) as integers, so the precondition is meaningless; matches upstream and is tagged settings_test.001.

## UNSAFE
- none

## RUSTIFY
- crates/libtransmission/src/tests/settings_test.rs:73,77,120,124,170,174,300,304,1029,1033 — mangled overload constructor names `tr_variant__Map::new__2(1usize)` and `tr_variant::new__2(map)` repeated in every load test; a typed constructor or a `From` impl removes the `__2` suffix.
- crates/libtransmission/src/tests/settings_test.rs:645,654,665,681 — `.operator_int()` used to compare `tr_diffserv_t` values; a `PartialEq` derive would let these compare directly.
- crates/libtransmission/src/tests/settings_test.rs:204,237,280,334 — enums compared via `.0 as i64` casts in assertions; `PartialEq` on the enum removes the integer detour (the casts are documented as settings_test.001).
- crates/libtransmission/src/tests/settings_test.rs:776-782,809-815 — manual `for ele in ... { push(new__2(*ele)) }` loops; `.iter().map(...).collect()` builds the same vector.
- crates/libtransmission/src/tests/settings_test.rs:875-885 — manual index loop `for i in 0..n` indexing `ExpectedValue[i]` and `l[i]`; `zip` over `ExpectedValue.iter()` and `l.iter_mut()` avoids the index arithmetic.

## DRY / YAGNI / KISS
- crates/libtransmission/src/tests/settings_test.rs:50-1077 — about 45 TEST_F bodies repeat the same skeleton (build Settings, build Map, `try_emplace`, `load`, assert; then `save`, `value_if::<T>`, `ASSERT_TRUE(is_some)`, `EXPECT_EQ(unwrap)`); two helpers (`load_one(key, value)` and `saved::<T>(&settings, key)`) would shrink most bodies.
- crates/libtransmission/src/tests/settings_test.rs:52,55,68 — `let mut` bindings that are never mutated in some tests (e.g. `map` in canInstantiate at 55), which gives unused-mut warnings.
- TEST-ONLY: none (every item in this file is a test body).

## COMPLEXITY
- none (every test is straight-line; the longest, canLoadPreferredTransport at 764-838, has two loops and no branches).

## REWRITE?
no — this is a 1:1 port of settings-test.cc; the helper and idiom cleanups above are enough.
