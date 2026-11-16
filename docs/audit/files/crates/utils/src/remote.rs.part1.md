# crates/utils/src/remote.rs lines 1-1373
lines: 1373 | unsafe: 4

## BUG?
- crates/utils/src/remote.rs:358 — `tr_getRatio` takes `uint64_t` (upstream/libtransmission/utils.h:246), so `as u64` on the i64 inputs wraps negatives exactly as the C++ implicit conversion does; faithful, but a negative input gives a huge ratio.
- crates/utils/src/remote.rs:1289-1290 — `set_group` stores `group` via `tr_variant::unmanaged_string`, which keeps a raw `*const [u8]` (crates/libtransmission/src/variant.rs:541) with no lifetime tie to `args`, so a short-lived `group` can dangle; current callers (line 6091 optarg, line 6099 static "") are safe, the signature is not.

## UNSAFE
- crates/utils/src/remote.rs:1037 — removable-with-refactor (take `&CStr` in `get_encoded_metainfo` and convert once at the getopt call site) — a safe fn currently dereferences a caller-supplied `*const c_char` through `shim::cstr_to_sv`, sound only by convention.
- crates/utils/src/remote.rs:1087,1094 — removable-with-refactor (replace the raw `OutputIt` adapter and `shim::copy_n` with `values.iter().map(|&v| tr_variant::new__2(v)).collect()`) — the raw pointer write only emulates `std::copy_n` into a pre-resized Vec.
- crates/utils/src/remote.rs:1147 — removable-trivially (`ch.is_ascii_digit()`) — `libc::isdigit` is a locale-dependent FFI call on a byte widened to int; in the C locale it is identical to ASCII-digit testing.

## RUSTIFY
- crates/utils/src/remote.rs:1031 — `get_encoded_metainfo(filename: *const c_char)` takes a raw pointer in a safe fn; take `&CStr` (see UNSAFE).
- crates/utils/src/remote.rs:1081-1096 — pre-resize plus hand-rolled copy transliterates `std::copy_n`; a single `collect()` builds the `tr_variant` vector directly.
- crates/utils/src/remote.rs:1144-1148 — manual byte loop with a running `is_num` flag; `id_str.iter().all(u8::is_ascii_digit)`.
- crates/utils/src/remote.rs:766-1027 — `get_opt_mode` returns `c_int` sentinels (-1, -2, 0) and bit masks, matched on magic numbers (97, 98, 110, ...); use `Option<Mode>`, a bitflags type, and `b'a'` char literals.
- crates/utils/src/remote.rs:390-417 and 749-761 — C enums transliterated as `c_int` consts (`ID_*`, `MODE_*`); use a Rust enum for `ID_*` and bitflags for `MODE_*`.
- crates/utils/src/remote.rs:733-734 — `numarg` calls `std::process::exit` from a helper instead of returning `Result` to its caller.
- crates/utils/src/remote.rs:1266-1272 and 1300-1307 — get-or-insert written as insert-then-lookup with a second `unwrap()` lookup; a single entry-style helper removes both.
- crates/utils/src/remote.rs:423,120,1172 — C++-transliterated names (`Options`, `Usage()`, `add_id_arg__2`) do not follow Rust naming.

## DRY / YAGNI / KISS
- crates/utils/src/remote.rs:1260-1284 and 1294-1319 — `add_labels` and `set_preferred_transports` are the same comma-split-into-vector routine differing only by key; one helper taking the key.
- crates/utils/src/remote.rs:282-327 — the repeated `bformat!("{} {}", n, tr_ngettext(...))` blocks for hstr/mstr/sstr/dstr/totstr should be one `plural(n, singular, plural)` helper.
- crates/utils/src/remote.rs:91,93 — `SPEED_K_STR` and `MEM_M_STR` have no reference anywhere in crates/ beyond their definitions; unused, not test-only.
- crates/utils/src/remote.rs:432,434,465,469,661 — option descriptions hardcode "kB/s" and "MiB" instead of using the constants at lines 91 and 93.
- crates/utils/src/remote.rs:103-104 — `DefaultUrl` hardcodes "/transmission/rpc/", duplicating `TR_DEFAULT_RPC_URL_STR` (upstream/libtransmission/transmission.h:148) rather than deriving from one constant.
- crates/utils/src/remote.rs:535 — the `--port` description hardcodes "(Default: 51413)" instead of deriving it from the default-port constant.
- crates/utils/src/remote.rs:478,490 and 493,695 — `files`/`info-files` share val 940 and `info-peers`/`peer-info` share val 941; duplicated in the C++ table too, so faithful, but worth noting.
- crates/utils/src/remote.rs:192,251,334,342,350,357,382,739,1045,1096,1174,1354 — needless trailing `return` in tail position (clippy needless_return).

## COMPLEXITY
- crates/utils/src/remote.rs:766 — `get_opt_mode`, about 105 literal patterns across 11 arms plus default (flat but very wide match).
- crates/utils/src/remote.rs:257 — `tr_strltime`, about 9 branches (4-arm if/else-if chain, four nested ternaries, depth 2).
- crates/utils/src/remote.rs:1102 — `add_id_arg`, about 6 branches (two emptiness checks, active/all/else chain, loop, is_num/is_list split).

## REWRITE?
no — a near-literal transliteration of the C++; the local fixes above (copy_n block, isdigit, typed mode/ID enums, shared labels helper) are enough without restructuring.
