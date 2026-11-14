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
