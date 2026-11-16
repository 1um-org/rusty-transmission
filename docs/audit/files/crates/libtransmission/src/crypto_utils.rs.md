# crates/libtransmission/src/crypto_utils.rs
lines: 1066 | unsafe: 18

## BUG?
- crates/libtransmission/src/crypto_utils.rs:527 — `tr_rand_int(0)` computes `upper_bound.wrapping_sub(1)`, which is MAX, so the result spans the whole type instead of the empty range; upstream UB-crypto_utils-001 (line 508) is silently turned into a wrong value.
- crates/libtransmission/src/crypto_utils.rs:301 — `tr_rand_obj<T: Copy>` zero-initialises and then fills T with random bytes, but the bound admits bool, char, enums, references and NonZero types whose random bytes are invalid (UB), so the bound must be a sealed POD trait.
- crates/libtransmission/src/crypto_utils.rs:403 — the `tr_salt_shaker` refill writes random bytes into a generic `[T; N]`, carrying the same invalid-bit-pattern hazard for non-integer T.
- crates/libtransmission/src/crypto_utils.rs:423 — `#[derive(Copy)]` on the stateful `tr_salt_shaker` (and the same derive at line 481 on `tr_urbg`) makes a by-value copy silently replay the same salt stream.
- crates/libtransmission/src/crypto_utils.rs:1012 — `tr_crc32c` returns 0 for a null pointer even when `count` is nonzero, hiding a caller bug instead of failing.
- crates/libtransmission/src/crypto_utils.rs:819,848,1009,1023,1057 — these are safe `fn`s (`tr_binary_to_hex`, `tr_hex_to_binary`, `tr_crc32c`, `tr_rand_buffer_std`, `tr_rand_buffer`) that read or write through caller-supplied raw pointers with no bounds or validity contract, a lifetime and aliasing hole for the pub ones reachable from safe code.
- crates/libtransmission/src/crypto_utils.rs:710 — the salted-hash check compares with slice `==`, which is not constant-time (same as upstream `==`), and it guards the RPC password check in rpc_server.rs:1584.
- crates/libtransmission/src/crypto_utils.rs:736 — `base64AllocSize` returns `ret_length.wrapping_mul(8)`, allocating about eight times the encoded length on every encode (matches the C++ line, wasteful).
- crates/libtransmission/src/crypto_utils.rs:442 — the upstream `static_assert` that `tr_urbg`'s T is unsigned is not enforced by its impls (lines 446-472 only bound `T: CInt`), so a signed `tr_urbg<i32>` compiles.
- crates/libtransmission/src/crypto_utils.rs:862 — `tr_hex_to_binary` does no validation and shifts the unchecked `sv_find` nibble into the output byte (862-870); only the isxdigit checks at 936 and 970 keep the callers safe.

## UNSAFE
- crates/libtransmission/src/crypto_utils.rs:758,761,764,796,799 — FFI-required — calls into libb64 whose buffer-size and state contract the surrounding code upholds.
- crates/libtransmission/src/crypto_utils.rs:755,793 — removable-with-refactor (enable bindgen `derive_default` for `base64_encodestate`/`base64_decodestate` in tr-libb64-sys/build.rs, then use `Default::default()`) — zeroed C state that is immediately initialised.
- crates/libtransmission/src/crypto_utils.rs:304 — removable-with-refactor (sealed POD trait with per-type from-bytes conversion, replacing zeroed-then-overwritten T) — `mem::zeroed` on an unconstrained `T: Copy`.
- crates/libtransmission/src/crypto_utils.rs:828 — removable-with-refactor (iterate a `&[u8]` slice in `tr_binary_to_hex` instead of dereferencing a raw begin pointer) — pointer walk over memory the caller owns.
- crates/libtransmission/src/crypto_utils.rs:862,866 — removable-trivially (`u8::to_ascii_lowercase`) — `libc::tolower` on a single ASCII byte, which needs no FFI.
- crates/libtransmission/src/crypto_utils.rs:870 — removable-with-refactor (write into a `&mut [u8]` output by index in `tr_hex_to_binary`) — raw store through an output pointer.
- crates/libtransmission/src/crypto_utils.rs:936,970 — removable-trivially (`u8::is_ascii_hexdigit`) — `libc::isxdigit` on one byte, same result for ASCII input.
- crates/libtransmission/src/crypto_utils.rs:1016 — removable-with-refactor (`tr_crc32c` takes `&[u8]` instead of pointer plus count) — `from_raw_parts` on a caller pointer.
- crates/libtransmission/src/crypto_utils.rs:1036,1042,1045 — removable-with-refactor (`tr_rand_buffer_std` takes `&mut [u8]` and uses `chunks_mut(8)` with `copy_from_slice`) — manual pointer walk with `add`, `offset_from` and `copy_nonoverlapping` over the output buffer.

## RUSTIFY
- crates/libtransmission/src/crypto_utils.rs:819 — `tr_binary_to_hex` takes raw begin/end pointers and a glue trait `tr_binary_to_hex__OutIt` (839-844); iterate `&[u8]` and push directly into the output string, retiring the trait.
- crates/libtransmission/src/crypto_utils.rs:848 — `tr_hex_to_binary` uses raw input and output pointers plus a manual `while i < byte_length` loop (859-874); use `chunks_exact(2)` writing into `&mut [u8]`.
- crates/libtransmission/src/crypto_utils.rs:1009 — `tr_crc32c(data, count)` is a C pointer-plus-length API; take `&[u8]`.
- crates/libtransmission/src/crypto_utils.rs:1023 — `tr_rand_buffer_std` is a manual raw-pointer walk (1033-1050); use `chunks_mut(8)` with `copy_from_slice` on the random `u64` bytes.
- crates/libtransmission/src/crypto_utils.rs:1057 — `tr_rand_buffer(ptr, len)` is an out-param C idiom; take `&mut [u8]` (callers such as session.rs:4049 and peer_mgr.rs:1547 would pass slices).
- crates/libtransmission/src/crypto_utils.rs:670 — the `__f` closure plus `for` loop over `salt` is a C++ transform; `salt.map(|ch| SALTER[usize::from(ch) % SALTER.len()])` says the same thing.
- crates/libtransmission/src/crypto_utils.rs:774 — the `__pred` closure and explicit `for` push loop are a copy_if with back_inserter; `buf[..len].iter().copied().filter(|&c| c != b'\r' && c != b'\n').collect()` is the idiom.
- crates/libtransmission/src/crypto_utils.rs:128 — variadic-template emulation (`tr_sha1__Arg`, `tr_sha1__Args`, `tr_sha1__tuple_args!`, mirrored at 214) is a C++-ism; accept `&[&[u8]]` parts in `digest` instead.
- crates/libtransmission/src/crypto_utils.rs:390 — `operator_call` (also 468) is C++ call-operator naming; make `tr_salt_shaker` an `Iterator` and give `tr_urbg` a plain `next`/`gen` method.

## DRY / YAGNI / KISS
- crates/libtransmission/src/crypto_utils.rs:106 — the `tr_sha1::digest` and `tr_sha256::digest` impls (106, 192) are identical except for the type names.
- crates/libtransmission/src/crypto_utils.rs:129 — the `Arg`/`Args` traits, their impls for `[u8]`, `Vec<u8>`, `[u8; K]`, `tr_strbuf` and `&T`, and the four tuple-macro invocations (129-162 and 215-248) are duplicated for sha1 and sha256.
- crates/libtransmission/src/crypto_utils.rs:886 — `tr_sha1_to_string` and `tr_sha256_to_string` (886, 903) differ only in digest length and type; one generic helper would serve both.
- crates/libtransmission/src/crypto_utils.rs:920 — `tr_sha1_from_string` and `tr_sha256_from_string` (920, 954) are identical except for the expected length.
- crates/libtransmission/src/crypto_utils.rs:821 — the `Hex` table `"0123456789abcdef"` is defined twice (821 and 850).
- crates/libtransmission/src/crypto_utils.rs:35 — `use crate::tr_strbuf::*;` (35) and `use crate::tr_strbuf::tr_strbuf;` (37) import the same name twice.
- crates/libtransmission/src/crypto_utils.rs:39 — `use crate::crypto_utils_fallback::*;` glob-imports a module with no items, so it is a dead import.
- crates/libtransmission/src/crypto_utils.rs:441 — `tr_urbg__result_type` has no caller in any crate, so it is dead code (not TEST-ONLY).

## COMPLEXITY
- none

## REWRITE?
no — the structure is a faithful, mostly idiomatic port; the unsound raw-pointer APIs, the `Copy` derives on RNG buffers and the `tr_rand_obj` bound can be fixed in place.
