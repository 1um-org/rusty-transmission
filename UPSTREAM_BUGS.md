# Upstream bugs

Append-only list of bugs or undefined-behaviour sites found in upstream Transmission 4.1.4 while translating (RULEBOOK §3.2). They are translated faithfully and never fixed here.

## Entry format

```
## UB-<module>-<NNN>
- upstream: <path relative to upstream/>:<line>
- rust: <path of .rs file>   (anchor: `// [upstream-bug: UB-<module>-<NNN>]`)
- kind: <logic | ub-integer | ub-memory | race | leak | assertion-vacuous | other>
- what: <one or two sentences: what the code does>
- why-bug: <one or two sentences: why it is wrong or suspicious>
- translated-as: <faithful behaviour | panics>
- status: <open | confirmed-upstream | fixed-upstream>
```

## Entries

<!-- append below this line; do not reorder or edit earlier entries -->

## UB-bitfield-001
- upstream: libtransmission/bitfield.cc:153
- rust: crates/libtransmission/src/bitfield.rs (not yet translated; found while writing the rulebook)
- kind: assertion-vacuous
- what: `TR_ASSERT(ret <= (begin - end));` at the end of `tr_bitfield::count_flags(begin, end)`, where `begin < end` is asserted earlier and both are `size_t`.
- why-bug: `begin - end` wraps to a huge unsigned value, so the assertion can never fail. The intended bound is almost certainly `end - begin`.
- translated-as: faithful behaviour (`TR_ASSERT!(ret <= begin.wrapping_sub(end))`)
- status: open

## UB-tr_strbuf-001
- upstream: libtransmission/tr-strbuf.h:54
- rust: crates/libtransmission/src/tr_strbuf.rs   (anchor: `// [upstream-bug: UB-tr_strbuf-001]`)
- kind: logic
- what: The move constructor and move assignment move the fmt buffer and call ensure_sz() only on the destination.
- why-bug: The moved-from tr_strbuf is not re-terminated, so its c_str() may not be NUL-terminated and strlen(c_str()) != size().
- translated-as: faithful behaviour (Rust move; the moved-from value is unusable)
- status: open

## UB-tr_arc4-001
- upstream: libtransmission/tr-arc4.h:45
- rust: crates/libtransmission/src/tr_arc4.rs   (anchor: `// [upstream-bug: UB-tr_arc4-001]`)
- kind: ub-integer
- what: `init()` computes `i % key_length` with no check that key_length is non-zero, and reads `key` through a byte pointer at that index.
- why-bug: With key_length == 0 the modulo is a division by zero (undefined behaviour in C++); with a too-short key the read is out of bounds. Callers are not checked here.
- translated-as: panics
- status: open

## UB-crypto_utils-001
- upstream: libtransmission/crypto-utils.h:267
- rust: crates/libtransmission/src/crypto_utils.rs   (anchor: `// [upstream-bug: UB-crypto_utils-001]`)
- kind: logic
- what: tr_rand_int(0) computes upper_bound - 1 on an unsigned type, wrapping to T::MAX, and returns a value over the whole range.
- why-bug: The documented range [0...upper_bound) is empty for 0; callers such as peer-mgr.cc:2184 may pass 0.
- translated-as: faithful behaviour
- status: open

## UB-log-001
- upstream: libtransmission/log.cc:165
- rust: crates/libtransmission/src/log.rs   (anchor: `// [upstream-bug: UB-log-001]`)
- kind: race
- what: tr_logGetLevel, tr_logSetLevel and tr_logSetQueueEnabled read and write log_state.level and log_state.queue_enabled_ without taking message_mutex_, while logAddImpl reads queue_enabled_ under the lock.
- why-bug: Plain (non-atomic) accesses from several threads to the same variables are a data race, undefined behaviour in C++.
- translated-as: faithful behaviour
- status: open

## UB-log-002
- upstream: libtransmission/log.cc:211
- rust: crates/libtransmission/src/log.rs   (anchor: `// [upstream-bug: UB-log-002]`)
- kind: ub-memory
- what: tr_logGetTimeStr dereferences the result of std::localtime without a null check.
- why-bug: localtime returns null for times it cannot represent (null dereference), and its static result buffer is shared between threads.
- translated-as: faithful behaviour
- status: open

## UB-benc-001
- upstream: libtransmission/benc.h:218
- rust: crates/libtransmission/src/benc.rs   (anchor: `// [upstream-bug: UB-benc-001]`)
- kind: logic
- what: `ParserStack::current() const` returns `Node&` (non-const) from `stack[depth]`, where `stack` is a const member inside a const method.
- why-bug: This does not compile if the const overload is ever instantiated (binding `Node&` to a const element); it is never used in 4.1.4.
- translated-as: faithful behaviour (returns `&ParserStack__Node`, a shared reference, since safe Rust cannot return `&mut` from `&self`)
- status: open

## UB-utils-001
- upstream: libtransmission/utils.h:97
- rust: crates/libtransmission/src/utils.rs   (anchor: `// [upstream-bug: UB-utils-001]`)
- kind: ub-integer
- what: `tr_strlower`/`tr_strupper` pass a `char` straight to `std::tolower`/`std::toupper`, which take an int that must be representable as unsigned char or EOF.
- why-bug: on platforms where `char` is signed, bytes above 127 give negative values, which is undefined behaviour.
- translated-as: faithful behaviour (char is u8, so values are 0..=255)
- status: open

## UB-utils-002
- upstream: libtransmission/utils.cc:572
- rust: crates/libtransmission/src/utils.rs   (not anchored; see tr_strratio)
- kind: logic
- what: `tr_strratio` tests `(int)ratio == TR_RATIO_NA` / `TR_RATIO_INF` on a truncated double.
- why-bug: any ratio in (-2, 0) truncates to -1 and (-3, -2] to -2, so values that are not the sentinels are reported as none/infinity.
- translated-as: faithful behaviour
- status: open

## UB-variant_benc-001
- upstream: libtransmission/variant-benc.cc:365
- rust: crates/libtransmission/src/variant_benc.rs   (anchor: `// [upstream-bug: UB-variant_benc-001]`)
- kind: ub-memory
- what: `write_real` formats a double with `fmt::format_to` into a 64-byte stack array with no bound.
- why-bug: `{:f}` of a large double (for example 1e300) writes more than 64 characters, overflowing the array.
- translated-as: faithful behaviour for outputs up to 64 bytes; longer output is truncated by shim::format_to_n instead of overflowing
- status: open
CORRECTION UB-tr_arc4-001 | translated-as: panics only when key_length == 0 (division by zero in `i % key_length`); a too-short key is an unchecked raw read of key[i % key_length] (in bounds for any key_length > 0 whose buffer is at least key_length bytes, so the 'out of bounds' reading in why-bug applies only to a caller passing a wrong length)
CORRECTION UB-bitfield-001 | rust: crates/libtransmission/src/bitfield.rs (anchor: `// [upstream-bug: UB-bitfield-001]`)
CORRECTION UB-utils-002 | upstream: libtransmission/utils.cc:572; rust: crates/libtransmission/src/utils.rs (anchor: `// [upstream-bug: UB-utils-002]` above the `(int)ratio == TR_RATIO_NA` test in tr_strratio)
CORRECTION UB-tr_strbuf-001 | translated-as: faithful behaviour; the moved-from buffer is left as an empty Vec by mem::take (new_move / operator_move_assign), not re-terminated, as upstream does not re-terminate it

## UB-quark-001
- upstream: libtransmission/quark.cc:796
- rust: crates/libtransmission/src/quark.rs   (anchor: `// [upstream-bug: UB-quark-001]`)
- kind: ub-memory
- what: `tr_quark_get_string_view(q)` indexes `my_runtime[q - TR_N_KEYS]` for any `q >= TR_N_KEYS` with no bounds check.
- why-bug: a quark that was never returned by tr_quark_new reads past the end of the runtime vector.
- translated-as: panics (Vec indexing out of range)
- status: open

## UB-crypto_utils_openssl-001
- upstream: libtransmission/crypto-utils-openssl.cc:46
- rust: crates/libtransmission/src/crypto_utils_openssl.rs   (anchor: `// [upstream-bug: UB-crypto_utils_openssl-001]`)
- kind: race
- what: `log_openssl_error` checks and sets the function-local `static bool strings_loaded` with no synchronisation.
- why-bug: two threads logging an OpenSSL error concurrently race on the plain bool (undefined behaviour in C++); the effect is a repeated, idempotent OPENSSL_init_crypto.
- translated-as: faithful behaviour
- status: open
CORRECTION UB-variant_benc-001 | translated-as: panics (write_real asserts that the formatted double fits the 64-byte buffer; RULEBOOK 3.1: an out-of-bounds write is translated to the operation that panics)

## UB-tr_strbuf-002
- upstream: libtransmission/tr-strbuf.h:95-113
- rust: crates/libtransmission/src/tr_strbuf.rs   (anchor: `// [upstream-bug: UB-tr_strbuf-002]`)
- kind: ub-memory
- what: `at()` and `operator[]` index `buffer_` unchecked, so a position past size() but within capacity reads buffer contents that are unspecified (uninitialised beyond size()).
- why-bug: reading past size() reads unspecified memory; in Rust that cannot be done soundly.
- translated-as: panics (at()/operator[] assert pos <= size(); COORD ruling per RULEBOOK 3.1 and R4.24)
- status: open

## UB-file_piece_map-001

- upstream: libtransmission/file-piece-map.cc:145

- rust: crates/libtransmission/src/file_piece_map.rs   (anchor: `// [upstream-bug: UB-file_piece_map-001]`)

- kind: ub-memory

- what: file_offset() dereferences it->begin after std::lower_bound, which returns end() when offset is at or past the total size of the torrent.

- why-bug: dereferencing the past-the-end iterator is undefined behaviour; no caller check guards it.

- translated-as: panics (the index into file_bytes_ is out of bounds, RULEBOOK 3.1 and R4.24)

- status: open
