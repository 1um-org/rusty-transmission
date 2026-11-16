// Proof of the macro-visibility convention (see tools/gen-mods/gen_mods.py). This module is
// declared BEFORE macro_probe_b, yet uses b's #[macro_export] macro unqualified and by
// absolute path, and uses shim macros and `shim::` paths, with only the one `use` below.
use crate::*;

pub fn probe_a_value() -> i32 {
    static G: std::sync::LazyLock<i32> = std::sync::LazyLock::new(|| 5);
    let g = *G;
    assert_eq!(sv!("ab"), b"ab");
    PROBE_MACRO!(2) + crate::PROBE_MACRO!(1) + g - 5
}
