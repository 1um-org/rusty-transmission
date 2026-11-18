# A56 UNS-01 rest: remove shim/global.rs

No user of `UnsafeGlobal` / `shim::global` was left in crates/ or tools/ (grep). Deleted
crates/libtransmission/src/shim/global.rs (with its `Rc` test) and `pub mod global;` / `pub use global::UnsafeGlobal;`
in shim/mod.rs; the doc example name in the mod.rs header now uses `shim::BytePtr`.

Unsafe count: shim/global.rs 4 -> 0 (file removed); crate/baseline TOTAL 3281 -> 3277.
Checks (ci-logs/gate-A56-FIX-uns01.log): `cargo build --workspace --all-targets`, clippy -D warnings, fmt --check all clean.
