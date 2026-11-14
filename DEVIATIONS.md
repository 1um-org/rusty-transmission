# Deviations

Append-only ledger of every change that is not a direct translation (RULEBOOK §8). Rule-mandated mappings (glue trait impls, `Default` impls, shim calls named in a rule, struct emission at class end) are not deviations.

## Entry format

One line per entry:

```
DEV <id> | <path of .rs file> | <line> | <category> | <upstream file>:<line> | <reason>
```

- `<id>`: `<module>.<NNN>`, module stem plus a three-digit counter per module.
- `<line>`: line in the `.rs` file when written (informational). The anchor is a `// [deviation: <id>]` comment directly above the changed code.
- `<category>`: exactly one of `compile`, `test`, `replaced-library`, `platform`.
- `<reason>`: one sentence: what differs from a direct translation, and why.

## Entries

<!-- append below this line; do not reorder or edit earlier entries -->
DEV tr_strbuf.001 | crates/libtransmission/src/tr_strbuf.rs | 141 | replaced-library | libtransmission/tr-strbuf.h:77 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.002 | crates/libtransmission/src/tr_strbuf.rs | 153 | replaced-library | libtransmission/tr-strbuf.h:82 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.003 | crates/libtransmission/src/tr_strbuf.rs | 165 | replaced-library | libtransmission/tr-strbuf.h:87 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.004 | crates/libtransmission/src/tr_strbuf.rs | 177 | replaced-library | libtransmission/tr-strbuf.h:92 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.005 | crates/libtransmission/src/tr_strbuf.rs | 189 | replaced-library | libtransmission/tr-strbuf.h:97 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.006 | crates/libtransmission/src/tr_strbuf.rs | 203 | replaced-library | libtransmission/tr-strbuf.h:102 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.007 | crates/libtransmission/src/tr_strbuf.rs | 217 | replaced-library | libtransmission/tr-strbuf.h:107 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.008 | crates/libtransmission/src/tr_strbuf.rs | 231 | replaced-library | libtransmission/tr-strbuf.h:112 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.009 | crates/libtransmission/src/tr_strbuf.rs | 245 | replaced-library | libtransmission/tr-strbuf.h:117 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.010 | crates/libtransmission/src/tr_strbuf.rs | 268 | replaced-library | libtransmission/tr-strbuf.h:127 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.011 | crates/libtransmission/src/tr_strbuf.rs | 280 | replaced-library | libtransmission/tr-strbuf.h:132 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.012 | crates/libtransmission/src/tr_strbuf.rs | 412 | replaced-library | libtransmission/tr-strbuf.h:195 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.013 | crates/libtransmission/src/tr_strbuf.rs | 425 | replaced-library | libtransmission/tr-strbuf.h:201 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.014 | crates/libtransmission/src/tr_strbuf.rs | 440 | replaced-library | libtransmission/tr-strbuf.h:209 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.015 | crates/libtransmission/src/tr_strbuf.rs | 454 | replaced-library | libtransmission/tr-strbuf.h:216 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.016 | crates/libtransmission/src/tr_strbuf.rs | 576 | compile | libtransmission/tr-strbuf.h:280 | parent view detached from the borrow of self with a raw slice so resize()/assign() can borrow self; upstream aliases freely
DEV tr_strbuf.017 | crates/libtransmission/src/tr_strbuf.rs | 624 | replaced-library | libtransmission/tr-strbuf.h:309 | fmt::basic_memory_buffer replaced by Vec<Char>; inline capacity N not reproduced, NUL kept in spare capacity
DEV tr_strbuf.018 | crates/libtransmission/src/tr_strbuf.rs | 691 | replaced-library | libtransmission/tr-strbuf.h:315 | fmt::formatter specialisation replaced by impl Display via shim::B; invalid UTF-8 shown as U+FFFD (known fmt-replacement difference)
DEV crypto_utils_openssl.001 | crates/libtransmission/src/crypto_utils_openssl.rs | 120 | replaced-library | libtransmission/crypto-utils-openssl.cc:63 | fmt::format/fmt::runtime/fmt::arg replaced by shim::fmt_runtime with named args; invalid UTF-8 and float forms follow the known fmt-replacement differences
DEV crypto_utils_openssl.002 | crates/libtransmission/src/crypto_utils_openssl.rs | 214 | platform | libtransmission/crypto-utils-openssl.cc:109 | EVP_MD_CTX_create is a C macro alias of EVP_MD_CTX_new (OpenSSL >= 1.1), not exposed by bindgen; the function is called directly
DEV crypto_utils_openssl.003 | crates/libtransmission/src/crypto_utils_openssl.rs | 229 | platform | libtransmission/crypto-utils-openssl.cc:116 | EVP_MD_CTX_destroy is a C macro alias of EVP_MD_CTX_free (OpenSSL >= 1.1), not exposed by bindgen; the function is called directly
DEV crypto_utils_openssl.004 | crates/libtransmission/src/crypto_utils_openssl.rs | 278 | platform | libtransmission/crypto-utils-openssl.cc:139 | EVP_MD_CTX_create is a C macro alias of EVP_MD_CTX_new (OpenSSL >= 1.1), not exposed by bindgen; the function is called directly
DEV crypto_utils_openssl.005 | crates/libtransmission/src/crypto_utils_openssl.rs | 293 | platform | libtransmission/crypto-utils-openssl.cc:146 | EVP_MD_CTX_destroy is a C macro alias of EVP_MD_CTX_free (OpenSSL >= 1.1), not exposed by bindgen; the function is called directly
DEV values.001 | crates/libtransmission/src/values.rs | 204 | replaced-library | libtransmission/values.h:94 | fmt::format_to_n replaced by shim::format_to_n; known fmt-replacement differences: invalid UTF-8 shown as U+FFFD via shim::B
DEV values.002 | crates/libtransmission/src/values.rs | 533 | replaced-library | libtransmission/values.h:215 | fmt::format_to_n replaced by shim::format_to_n; known fmt-replacement differences: invalid UTF-8 shown as U+FFFD via shim::B; {:.0Lf} is shim::fmt_locale_float (locale grouping differs if locale is not C)
DEV values.003 | crates/libtransmission/src/values.rs | 546 | replaced-library | libtransmission/values.h:221 | fmt::format_to_n replaced by shim::format_to_n; known fmt-replacement differences: invalid UTF-8 shown as U+FFFD via shim::B; {:.2Lf} is shim::fmt_locale_float (locale grouping differs if locale is not C)
DEV values.004 | crates/libtransmission/src/values.rs | 559 | replaced-library | libtransmission/values.h:227 | fmt::format_to_n replaced by shim::format_to_n; known fmt-replacement differences: invalid UTF-8 shown as U+FFFD via shim::B; {:.1Lf} is shim::fmt_locale_float (locale grouping differs if locale is not C)
DEV crypto_utils.001 | crates/libtransmission/src/crypto_utils.rs | 708 | replaced-library | libtransmission/crypto-utils.cc:58 | fmt::format replaced by format!/shim::B; invalid UTF-8 shown as U+FFFD (known fmt-replacement difference)
DEV log.001 | crates/libtransmission/src/log.rs | 610 | platform | libtransmission/log.cc:42 | SFINAE variable template HasTmGmtoffV<std::tm> evaluated by hand: libc::tm has tm_gmtoff on Linux, so HasTmGmtoff is true
DEV log.002 | crates/libtransmission/src/log.rs | 332 | compile | libtransmission/log.cc:61 | queue_tail_ default initialiser &queue_ points into the object itself, which a static initialiser cannot express: it starts null and logAddImpl sets it to &queue_ before first use (null only until the first queued message)
DEV log.003 | crates/libtransmission/src/log.rs | 489 | replaced-library | libtransmission/log.cc:151 | fmt::print(stderr, ...) replaced by eprint! with shim::B (known fmt-replacement difference: invalid UTF-8 shown as U+FFFD)
DEV log.004 | crates/libtransmission/src/log.rs | 496 | replaced-library | libtransmission/log.cc:155 | fmt::print(...) replaced by print! with shim::B (known fmt-replacement difference: invalid UTF-8 shown as U+FFFD)
DEV log.005 | crates/libtransmission/src/log.rs | 615 | replaced-library | libtransmission/log.cc:214 | fmt::format_to_n with chrono specs {0:%FT%R:}{1:%S}{0:%z} replaced by shim::format_to_n over shim::fmt_strftime/fmt_strftime_gmt (seconds with 3-digit milliseconds computed by hand); the Fmt string itself is not interpreted
DEV log.006 | crates/libtransmission/src/log.rs | 694 | replaced-library | libtransmission/log.cc:256 | fmt::format("{:s}:{:d}", ...) replaced by format! with shim::B (known fmt-replacement difference: invalid UTF-8 shown as U+FFFD)
DEV log.007 | crates/libtransmission/src/log.rs | 731 | replaced-library | libtransmission/log.cc:278 | small::map<std::pair<std::string_view, long>, size_t> replaced by BTreeMap<(&[u8], i64), usize> (sorted, as small::map)
DEV log.008 | crates/libtransmission/src/log.rs | 671 | compile | libtransmission/log.cc:360 | parameter name rebound with let mut name: &[u8] = name so that it can later borrow the local name_fallback (a parameter's lifetime cannot be shortened by assignment)
DEV benc.001 | crates/libtransmission/src/benc.rs | 681 | compile | libtransmission/benc.h:271 | `if (error == nullptr) error = &local_error;` is a rebinding `let error: &mut tr_error = if error.is_none() { &mut local_error } else { error.unwrap() };` because a `&mut` parameter cannot be reassigned to a shorter-lived local borrow
DEV variant_test.001 | crates/libtransmission/src/tests/variant_test.rs | 1455 | test | tests/libtransmission/variant-test.cc:810 | Rust string literals are not NUL-terminated (C++ literals are), but the test reads *end() expecting '\0'; a NUL is appended to the literal and the view is trimmed back, so the view length and end() are unchanged (JSON table)
DEV variant_test.002 | crates/libtransmission/src/tests/variant_test.rs | 1464 | test | tests/libtransmission/variant-test.cc:814 | Rust string literals are not NUL-terminated (C++ literals are), but the test reads *end() expecting '\0'; a NUL is appended to the literal and the view is trimmed back, so the view length and end() are unchanged (benc table)
DEV variant_test.003 | crates/libtransmission/src/tests/variant_test.rs | 1473 | test | tests/libtransmission/variant-test.cc:819 | trim the appended NUL off the JSON input view (see variant_test.001)
DEV variant_test.004 | crates/libtransmission/src/tests/variant_test.rs | 1493 | test | tests/libtransmission/variant-test.cc:828 | trim the appended NUL off the benc input view (see variant_test.002)
DEV test_fixtures.001 | crates/libtransmission/src/tests/test_fixtures.rs | 118 | replaced-library | tests/libtransmission/test-fixtures.h:61 | fmt::format replaced by format! with shim::B; known fmt-replacement difference: invalid UTF-8 shown as U+FFFD
DEV test_fixtures.002 | crates/libtransmission/src/tests/test_fixtures.rs | 293 | replaced-library | tests/libtransmission/test-fixtures.h:156 | fmt::format replaced by format! with shim::B; known fmt-replacement difference: invalid UTF-8 shown as U+FFFD
DEV test_fixtures.003 | crates/libtransmission/src/tests/test_fixtures.rs | 472 | replaced-library | tests/libtransmission/test-fixtures.h:242 | fmt::print(stderr, ...) replaced by eprint! with shim::B; known fmt-replacement difference: invalid UTF-8 shown as U+FFFD
DEV test_fixtures.004 | crates/libtransmission/src/tests/test_fixtures.rs | 517 | replaced-library | tests/libtransmission/test-fixtures.h:263 | fmt::print with fmt::arg named arguments replaced by print! with Rust named arguments; known fmt-replacement difference: invalid UTF-8 shown as U+FFFD
DEV test_fixtures.005 | crates/libtransmission/src/tests/test_fixtures.rs | 295 | test | tests/libtransmission/test-fixtures.h:156 | a Vec<u8> has no NUL terminator, but std::string::data() has one and tr_sys_dir_create_temp()/tr_sys_path_native_separators() take a C string: push a NUL before the calls
DEV test_fixtures.006 | crates/libtransmission/src/tests/test_fixtures.rs | 301 | test | tests/libtransmission/test-fixtures.h:158 | pops the NUL pushed by test_fixtures.005 so the returned path has the length of the C++ string
DEV test_fixtures.007 | crates/libtransmission/src/tests/test_fixtures.rs | 697 | compile | tests/libtransmission/test-fixtures.h:356 | the raw this pointer for the [this] lambdas is taken before the lock guard borrows a field of self (borrow checker); no behaviour change
DEV test_fixtures.008 | crates/libtransmission/src/tests/test_fixtures.rs | 944 | compile | tests/libtransmission/test-fixtures.h:479 | same as test_fixtures.007 for blockingTorrentVerify
DEV test_fixtures.009 | crates/libtransmission/src/tests/test_fixtures.rs | 1069 | compile | tests/libtransmission/test-fixtures.h:542 | settings() and sessionInit() are two statements because the two &mut self uses cannot share one call expression; same order of evaluation
DEV test_fixtures.010 | crates/libtransmission/src/tests/test_fixtures.rs | 449 | compile | tests/libtransmission/test-fixtures.h:229 | 'let mut error = error;' re-binds the Option<&mut tr_error> parameter so that it can hold a borrow of the local local_error (lifetime); no behaviour change
DEV utils.001 | crates/libtransmission/src/utils.rs | 21 | replaced-library | libtransmission/utils.h:37 | std::locale replaced by a locale-name wrapper over libc setlocale/newlocale
DEV utils.002 | crates/libtransmission/src/utils.rs | 681 | compile | libtransmission/utils.cc:134 | parameter rebound so that &mut local_error (shorter lifetime) can be stored in it
DEV utils.003 | crates/libtransmission/src/utils.rs | 702 | replaced-library | libtransmission/utils.cc:140 | fmt::format/fmt::runtime replaced by shim::fmt_runtime (known fmt-replacement differences: invalid UTF-8 shown as U+FFFD)
DEV utils.004 | crates/libtransmission/src/utils.rs | 713 | replaced-library | libtransmission/utils.cc:151 | fmt::format/fmt::runtime replaced by shim::fmt_runtime (known fmt-replacement differences: invalid UTF-8 shown as U+FFFD)
DEV utils.005 | crates/libtransmission/src/utils.rs | 734 | replaced-library | libtransmission/utils.cc:160 | fmt::format/fmt::runtime replaced by shim::fmt_runtime (known fmt-replacement differences: invalid UTF-8 shown as U+FFFD)
DEV utils.006 | crates/libtransmission/src/utils.rs | 752 | replaced-library | libtransmission/utils.cc:172 | fmt::format/fmt::runtime replaced by shim::fmt_runtime (known fmt-replacement differences: invalid UTF-8 shown as U+FFFD)
DEV utils.007 | crates/libtransmission/src/utils.rs | 845 | replaced-library | libtransmission/utils.cc:231 | fmt::format replaced by format! (known fmt-replacement differences)
DEV utils.008 | crates/libtransmission/src/utils.rs | 1015 | replaced-library | libtransmission/utils.cc:334 | utf8::unchecked::replace_invalid replaced by shim::utf8_replace_invalid
DEV utils.009 | crates/libtransmission/src/utils.rs | 1287 | replaced-library | libtransmission/utils.cc:544 | fmt::format_to_n replaced by shim::format_to_n; DBL_DIG is f64::DIGITS
DEV utils.010 | crates/libtransmission/src/utils.rs | 1321 | replaced-library | libtransmission/utils.cc:559 | fmt::format replaced by shim::fmt_locale_float (known fmt-replacement difference: locale L)
DEV utils.011 | crates/libtransmission/src/utils.rs | 1330 | replaced-library | libtransmission/utils.cc:564 | fmt::format replaced by shim::fmt_locale_float (known fmt-replacement difference: locale L)
DEV utils.012 | crates/libtransmission/src/utils.rs | 1336 | replaced-library | libtransmission/utils.cc:567 | fmt::format replaced by shim::fmt_locale_float (known fmt-replacement difference: locale L)
DEV utils.013 | crates/libtransmission/src/utils.rs | 1377 | compile | libtransmission/utils.cc:595 | parameter rebound so that &mut local_error (shorter lifetime) can be stored in it
DEV utils.014 | crates/libtransmission/src/utils.rs | 1477 | replaced-library | libtransmission/utils.cc:648 | fmt::format/fmt::runtime replaced by shim::fmt_runtime (known fmt-replacement differences: invalid UTF-8 shown as U+FFFD)
DEV utils.015 | crates/libtransmission/src/utils.rs | 1855 | replaced-library | libtransmission/utils.cc:889 | std::from_chars replaced by an inline parser with the same grammar (optional leading - for signed types, digits in base 2..36, out-of-range and no-digit failures)
DEV utils.016 | crates/libtransmission/src/utils.rs | 1964 | replaced-library | libtransmission/utils.cc:921 | fast_float::from_chars replaced by shim::from_chars_f64
