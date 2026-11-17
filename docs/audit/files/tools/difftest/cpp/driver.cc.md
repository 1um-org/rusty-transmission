# tools/difftest/cpp/driver.cc
lines: 303 | unsafe: 4

## BUG?
- tools/difftest/cpp/driver.cc:269-270 — `std::ifstream f{ path, ... }` open failure is not checked; a missing input file becomes empty data and produces a parse record silently.
- tools/difftest/cpp/driver.cc:261-262 — `fdopen(dup(1))` and `dup2(2, 1)` return values are unchecked; a failed `fdopen` makes `rec_out` null and the `fprintf` at 267 and 299 crash.
- tools/difftest/cpp/driver.cc:119-121 — `*v.get_if<Map>()` is dereferenced in the `default` arm without a null check; any variant index other than the listed ones is UB.
- tools/difftest/cpp/driver.cc:80,83,87,97,105 — `*v.get_if<...>()` / `*v.value_if<...>()` dereferences rely on the preceding `switch(index())` being exact; no null check.
- tools/difftest/cpp/driver.cc:112,136 — `dump` recurses on untrusted nesting depth with no limit; deeply nested input overflows the stack instead of producing a record.
- tools/difftest/cpp/driver.cc:296-298 — `catch (...)` collapses every exception (including `bad_alloc`) into `STATUS PANIC`, losing the error detail.

## UNSAFE
- tools/difftest/cpp/driver.cc:80,83,87,97,105,121 — removable-with-refactor (typed accessors returning checked `optional`, or `std::visit` over the variant) — unchecked pointer/optional dereferences after a runtime index switch.
- tools/difftest/cpp/driver.cc:89 — removable-with-refactor (`std::bit_cast`, C++20; build is gnu++17, so `memcpy` stays) — type-punning double bits through `memcpy`.
- tools/difftest/cpp/driver.cc:261-262 — FFI-required — raw fd duplication to redirect libtransmission stdout into the record stream.
- tools/difftest/cpp/driver.cc:149 — removable-trivially (keep an offset, not a pointer difference) — pointer subtraction of `serde.end()` against `data.data()` to compute the end offset.

## RUSTIFY
- tools/difftest/cpp/driver.cc:71-79 — `switch (v.index())` on magic integers 0-7; a `match` over a variant enum replaces it.
- tools/difftest/cpp/driver.cc:68,144,174 — out-parameter `std::string& out/o` for `dump`, `do_variant`, `magnet_common`; return `String` instead.
- tools/difftest/cpp/driver.cc:192,207 — `do_magnet` / `do_metainfo` write into an out-param; return the record.
- tools/difftest/cpp/driver.cc:274-293 — mode string `if/else if` chain; an enum and `match` replace it.
- tools/difftest/cpp/driver.cc:265-270 — `argv` copy and `istreambuf_iterator` slurp; `fs::read` replaces it.
- tools/difftest/cpp/driver.cc:236-237 — `snprintf` into a fixed `buf[32]` for the hash; `format!("{:016x}")` replaces it.
- tools/difftest/cpp/driver.cc:86-90 — `memcpy` punning plus `snprintf` for the double bits; `f64::to_bits()` replaces it.
- tools/difftest/cpp/driver.cc:299 — `fprintf("%sEND\n")` record output; `writeln!` replaces it.
- tools/difftest/cpp/driver.cc:252-261 — raw `argc/argv` handling; a parsed CLI struct replaces it.

## DRY / YAGNI / KISS
- tools/difftest/cpp/driver.cc:27-48 — `esc` is byte-identical to tools/difftest/cpp/driver_lib.cc:51-72.
- tools/difftest/cpp/driver.cc:50-66 — `hex` (iterator and string_view overloads) duplicates tools/difftest/cpp/driver_lib.cc:74-90, which differs only by the `"-"` sentinel.
- tools/difftest/cpp/driver.cc:267-268,299-300 — identical `fprintf`/`fflush` pair written twice for record output.
- tools/difftest/cpp/driver.cc:158-160 — three separate `tr_variant_serde` constructions for benc/json/jsonc; one serde per format would be enough.
- tools/difftest/cpp/driver.cc:274-293 — mode dispatch repeats the pattern of tools/difftest/cpp/driver_lib.cc:622-677.

## COMPLEXITY
- tools/difftest/cpp/driver.cc:dump (68-142) — switch with 8 cases plus default, nested loops and ternaries, about 12 branches.
- tools/difftest/cpp/driver.cc:main (252-302) — nested loop with try and an if/else chain of 6 arms, about 11 branches.
- tools/difftest/cpp/driver.cc:do_metainfo (207-249) — two nested loops and about 6 branches.
- tools/difftest/cpp/driver.cc:do_variant (144-172) — about 4 branches.

## REWRITE?
no — this is the C++ oracle for the parser differential test and must stay C++; the fixes are the input-open and dump-null checks listed above.
