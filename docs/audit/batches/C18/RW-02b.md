# RW-02b values.rs, rest of RW-02

Changed (values.rs, tests/values_test.rs, tools/difftest/src/bin/difftest-lib.rs):
- `MemoryUnits`, `StorageUnits`, `SpeedUnits` are three distinct `#[repr(u8)]` enums (variants as before, discriminant = table index, `from_u8(i)` for difftest). `StorageUnits` is no longer an alias of `MemoryUnits`.
- `Value<U>` has one type parameter. `Values__UnitsEnum` gained `table()` (the unit table), so `Value__units_` and the `Config__*_ref` types are gone (only used by difftest-lib.rs). `Memory`/`Storage`/`Speed` are aliases of `Value<..Units>`.
- `to_string() -> String` now comes from `Display` (`ToString`); the inherent `to_string(buf)` is renamed `to_string_into(buf)` (same truncating NUL-terminated behaviour) and `to_text()` removed (values_test uses `to_string()`). `to_string__2()`, `new__2/new__3`, `count`, `operator_*` unchanged, so all other crates/files compile unchanged.
- Formatting output byte-identical (same `format()`/PRECISION table).

Tests: `cargo test -p libtransmission --lib -- values_test utils_test`: 29 passed, 0 failed (same assertions; only call names adapted). `cargo build --workspace --all-targets` rc 0 (incl. tools/difftest), fmt --check rc 0, clippy --workspace --all-targets -D warnings rc 0, devcheck 0 findings. Logs: ci-logs/gu-C18-RW-02b-{fmt,build,test,clippy,devcheck}.log.
Unsafe count in values.rs: 0 before, 0 after.
LEDGER: no line mapping change (values.rs already `//@ rewritten-from:` since RW-02; line-check skips it).
