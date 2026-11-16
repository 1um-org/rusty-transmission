# crates/libtransmission/src/tr_getopt.rs
lines: 604 | unsafe: 4

## BUG?
- crates/libtransmission/src/tr_getopt.rs:487 — a null argv (or one shorter than argc) returns TR_OPT_DONE silently instead of reporting an error, so caller misuse is ignored.
- crates/libtransmission/src/tr_getopt.rs:88 — opt_table scans for the val == 0 sentinel with no length bound, so an unterminated table reads past its allocation (same contract as tr-getopt.cc; the invariant is only documented, not enforced).
- crates/libtransmission/src/tr_getopt.rs:457 — the caller's usage text is passed as a printf format string, so a '%' in that text is undefined behaviour (same as tr-getopt.cc:456, so not a new divergence).
- crates/libtransmission/src/tr_getopt.rs:220 — when the only space in the first maxlen bytes is at index 0, get_next_line_len returns 0 and the rest of the description is dropped (inherited behaviour of tr-getopt.cc:219).
- crates/libtransmission/src/tr_getopt.rs:523 — `optind_get() as usize` panics on index if the public tr_optind static was set negative externally, since no lower-bound check precedes it (C would read out of bounds; low likelihood).

## UNSAFE
- crates/libtransmission/src/tr_getopt.rs:80,100 — FFI-required — they turn C string and argv pointers from the public tr_getopt contract into slices, which needs the caller's NUL-termination and argc guarantees.
- crates/libtransmission/src/tr_getopt.rs:88 — FFI-required — raw pointer reads up to the val == 0 sentinel of the caller's option table; no bound exists on the C side.
- crates/libtransmission/src/tr_getopt.rs:104 — FFI-required — calls the C variadic libc::printf with a caller-supplied format string.

## RUSTIFY
- crates/libtransmission/src/tr_getopt.rs:173 — global mutable state: `tr_optind` is a process-wide AtomicI32 mirroring the C global; an explicit cursor passed through the call would remove it (accessors at 106-111 go with it).
- crates/libtransmission/src/tr_getopt.rs:33-38 — integer-as-enum: tr_option__Arg is a repr(transparent) u8 newtype with associated consts; a #[repr(u8)] enum has the same layout and makes out-of-range values unrepresentable.
- crates/libtransmission/src/tr_getopt.rs:123-125 — sentinel integer codes (0 / -1 / -2) for tr_getopt results; an enum internally, mapped to i32 only at the C-facing boundary.
- crates/libtransmission/src/tr_getopt.rs:475 — out-param `setme_optarg: &mut *const c_char` plus integer return; internally a (code, Option<&CStr>) return would be idiomatic, with the C shim doing the out-param.
- crates/libtransmission/src/tr_getopt.rs:326 — findOption uses an out-param `setme_arg: Option<&mut *const c_char>`; returning (match, arg) as a tuple is simpler.
- crates/libtransmission/src/tr_getopt.rs:494-510 — manual index loop `let mut i = 1; while i < argc` over argv; `for arg in &args[1..]` expresses the same scan.
- crates/libtransmission/src/tr_getopt.rs:457-459 — usage header and "Options:" go through libc::printf (c_printf) while the body uses bprint!; routing all output through bprint! gives one output path.
- crates/libtransmission/src/tr_getopt.rs:505 — std::process::exit(0) called from inside a library function; returning a status to the caller would be the idiomatic form (C-ism carried over from exit()).

## DRY / YAGNI / KISS
- crates/libtransmission/src/tr_getopt.rs:531-535,595-599 — the identical "consume argv[optind] and advance" block is written twice; one helper covers both.
- crates/libtransmission/src/tr_getopt.rs:555,562 — `optind_set(optind_get() + 1)` is repeated and duplicates the consume helper above.
- crates/libtransmission/src/tr_getopt.rs:106-111 — optind_get/optind_set are one-line wrappers used only in this file; they add indirection without abstraction.
- crates/libtransmission/src/tr_getopt.rs:216 — `description[..description.len().wrapping_sub(len.wrapping_sub(maxlen))]` equals `description[..maxlen]` under the guard on line 214.
- crates/libtransmission/src/tr_getopt.rs:279,285 — the indent is a freshly allocated Vec<u8> on each call; a repeated-space format width or a single reusable buffer is simpler.
- crates/libtransmission/src/tr_getopt.rs:301-318 — maxWidth repeats the same `if !null { max(...) }` pattern three times; a loop over the three (field, width) pairs would do.

## COMPLEXITY
- crates/libtransmission/src/tr_getopt.rs:475 tr_getopt — about 14 branch points (argv check, help-scan loop with -h/--help test, argc/optind check, unknown-option branch, has_arg, embedded-arg checks, lookahead findOption, Required check), nesting depth 3.
- crates/libtransmission/src/tr_getopt.rs:326 findOption — about 12 branch points (two compound long/short matching conditions, three-arm match, let-if on setme_arg, loop), nesting depth 3.
- crates/libtransmission/src/tr_getopt.rs:230 getopts_usage_line — about 5 branch points (two ternaries on short/long prefix, description wrap loop), nesting depth 2.

## REWRITE?
no — tr_option and tr_getopt are the pointer-based C ABI of the port (raw name/description fields, out-params, i8/i32 sentinels) and the internal helpers are already safe views; the worthwhile changes are local refactors (explicit cursor instead of the tr_optind global, shared consume helper, Result-style internal return), not a rewrite.
