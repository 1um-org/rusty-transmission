# libraries.md

Rule IDs detailed here: §5.1 §5.2 §5.3 §5.4 §5.5 §5.6. Verbatim from RULEBOOK 1.1; the core RULEBOOK.md states each rule and points here for detail.

PLAN §2: only C++-only libraries are replaced. Every use of a replacement is recorded in `DEVIATIONS.md` with category `replaced-library` (§8). One entry per use site, not per file. Add `// [deviation: <id>]` on its own line above the Rust.

### 5.1 fmt to Rust formatting

`fmt::format`, `fmt::print`, `fmt::format_to`, `fmt::format_to_n`, `fmt::memory_buffer`, and the `fmt::formatter` specialisations (81 includes). Strings are bytes (R4.15). Byte-string arguments are wrapped in `shim::B(&x)`. `B`'s `Display` is lossless (D-031): valid UTF-8 is written verbatim, and every byte of an invalid sequence (and of a genuine U+10FF00..U+10FFFF character) is escaped as the private-use character U+10FF00+byte. `shim::bformat!(…) -> Vec<u8>`, `shim::bwrite!(vec, …)`, `shim::bprint!` and `shim::beprint!` format with Rust `format_args!` and then decode those escapes back to the original bytes, so output is byte-exact. Plain `format!` / `write!` remain only where the result is known to be text passed to a Rust `&str` API.

**Call mappings:**

| C++ | Rust |
|---|---|
| `fmt::format("…{}…", a, b)` returning `std::string` | `bformat!("…{}…", a, b)` (a `Vec<u8>`) |
| `fmt::format(fmt::runtime(s), fmt::arg("n", v), …)` (`announcer-udp.cc:421`, `blocklist.cc:85`; runtime string, named arguments) | `shim::fmt_runtime(&s, &[("n", &v as &dyn Display), …])` |
| `fmt::print(stderr, "…", …)` (`test-fixtures.h:242`) | `beprint!("…", …)` (stderr) / `bprint!(…)` (stdout, when the first argument is omitted or `stdout`); both write through C stdio `stdout`/`stderr` with `libc::fwrite` (D-045), so ordering with `printf` is as upstream |
| `fmt::format_to(std::back_inserter(buf), "…", …)` (`variant.cc`, `net.h:186`) | `bwrite!(buf, "…", …)` where `buf` is a `Vec<u8>` |
| `*fmt::format_to_n(buf, n, "…", …).out = '\0'` (`announcer.cc:1641,1648,1676`) | `shim::format_to_n(buf, n, format_args!("…", …))` returning `shim::FormatToNResult { out, size }` (`size` is the untruncated length), plus the explicit NUL write line translated as written (`unsafe { *out = 0 }`); `auto const [out, len] = fmt::format_to_n(…)` is `let FormatToNResult { out, size: len } = …` |
| `fmt::formatter<T>` specialisation (`interned-string.h:171`, `tr-strbuf.h:315`) | `impl fmt::Display for T` |
| `fmt::to_string(x)` | `bformat!("{}", x)` |
| string literal `"…"sv` as the format string | the same literal without `sv` |
| `fmt::runtime(_("…"))` / `fmt::runtime(tr_ngettext(…))` | the runtime form above |

**Format spec mapping.** `{}` is positional; `{name}` is named (only with `fmt::runtime`). Replace the spec, keep the argument:

| fmt spec | Rust | Notes |
|---|---|---|
| `{}` | `{}` | integers, strings (`B`), bools equal; floats differ (see below) |
| `{:s}` (353 uses) | `{}` | string types |
| `{:d}` (148) | `{}` | integers; enums must be cast first (R4.23) |
| `{:02d}` | `{:02}` | |
| `{:3d}`, `{:>6d}` | `{:3}`, `{:>6}` | integers right-align by default in both |
| `{:>8s}`, `{:>9s}`, `{:>5s}` | `{:>8}`, … | |
| `{:<5s}`, `{:<40s}`, `{:<s}` | `{:<5}`, `{:<40}`, `{}` | |
| `{:9s}` | `{:<9}` | **strings** left-align by default in fmt and in Rust, so equal |
| `{:c}` | `{}` with `(x as u8 as char)` | |
| `{:02X}`, `{key:08X}` | `{:02X}`, `{:08X}` | |
| `{:#x}`, `{:#08x}` | `{:#x}`, `{:#010x}` | fmt's width includes the `0x` prefix, Rust's `#0N` width includes it too: write the same width; check the first test that prints it |
| `{mode:#o}`, `{:#03o}` | `shim::fmt_alt_octal(mode, width)` | **known difference:** fmt `#o` prefixes `0`, Rust `#o` prefixes `0o` |
| `{:f}` | `{:.6}` | fmt `f` is six decimals |
| `{:.2f}`, `{:.0f}`, `{:.4f}`, `{:8.1f}` | `{:.2}`, `{:.0}`, `{:.4}`, `{:8.1}` | rounding is half-to-even on the exact binary value in both |
| `{}` on `float`/`double` | `shim::fmt_float(x)` | **known difference:** fmt `{}` prints the shortest round-trip form with exponent form for large/small values (`1e+21`), Rust `{}` prints the shortest digits without exponent |
| `{piece_count:L}`, `{file_count:L}`, `{:.2Lf}`, `{:.1Lf}`, `{:.0Lf}` | `shim::fmt_locale_int(x)` / `shim::fmt_locale_float(x, prec)` | locale grouping follows `tr_locale_set_global` (`utils.h:37`); the shim reads the process locale set by that function; **known difference** if the locale is not `C` |
| `{:%a %b %d %T %Y}`, `{:%a %b %d %T %Y%n}` (chrono formats, `variant`-unrelated: `log.cc`, `utils`) | `shim::fmt_strftime("%a %b %d %T %Y", t)` using libc `strftime` in the C locale (`shim::fmt_strftime_gmt` for UTC) |
| other chrono specs (`{:%S}` on a millisecond `time_point` prints `SS.mmm`) | `shim::fmt_chrono` helpers, added by the shim role when first needed; until then a hand-written equivalent is a `replaced-library` deviation with a unit test |
| `{:<12s}` with `std::string_view` etc. | `{:<12}` |

Known differences, to log once per file in the deviation entry reason: float `{}` form, `#o`, locale `L`, `{:s}` applied to non-strings (rejected by fmt at compile time; if you see it, it is a typo upstream: `// [gap: fmt spec]`).

Positional arguments with explicit indices (`{0}`) are the same in Rust. Braces are doubled `{{` `}}` in both.

### 5.2 small to Rust containers

| C++ | Rust |
|---|---|
| `small::vector<T, N, …>` (`peer-mgr.cc:2319`, `variant-benc.cc:285`) | `Vec<T>` (inline capacity `N` is not reproduced) |
| `small::max_size_vector<T, N>` (`handshake.h:263`, `cache.h:31`, `session.h:466`) | `Vec<T>` (the maximum is not enforced; add `debug_assert!(len <= N)` only where upstream asserts it) |
| `small::map<K, V, N>`, `small::max_size_map<K, V, N>` (`peer-mgr.cc:371`, `rpcimpl.cc:2058`) | `BTreeMap<K, V>` (sorted, as upstream) |
| `small::set<T, N, Cmp>`, `small::max_size_set` (`file-piece-map.cc:41`, `peer-mgr-wishlist.cc:92`) | `BTreeSet<T>` (`std::greater<>` wraps in `Reverse`, R4.15) |
| `small::unordered_map<K, V, N>`, `small::unordered_set`, `small::max_size_unordered_set` (`torrent-files.cc:162`, `serializer.cc:355`) | `shim::small::UnorderedMap<K, V>` / `UnorderedSet<T>`, an **insertion-ordered** linear map/set (small's documented behaviour, `serializer.cc:367`) |
| `small::default_inline_storage_v<T>` | not needed |

Each use is a `replaced-library` deviation.

### 5.3 rapidjson to `shim::rapidjson`

Used only in `variant-json.cc`. The SAX parser handler class `json_to_variant_handler` (`variant-json.cc:45`) is translated like any class and keeps its method names (`String`, `Key`, `EndObject`, …).

- **Reader.** `rapidjson::GenericReader<…>::Parse<rapidjson::kParseStopWhenDoneFlag>(stream, handler)` (`variant-json.cc:229-232`) is `shim::rapidjson::Reader::parse(stream, &mut handler, ParseFlags::StopWhenDone)`. The shim API is authoritative: `shim::rapidjson` provides `Reader`, `Handler`, `Writer`, `PrettyWriter`; `Handler::String` and `Handler::Key` take `(&[u8], bool)`. The shim calls the handler's `Null/Bool/Int/Uint/Int64/Uint64/Double/String/Key/StartObject/EndObject/StartArray/EndArray` in order. `reader.GetParseErrorCode()` and `GetParseError_En(code)` map to the shim's `ParseErrorCode` with rapidjson's message strings. `kParseErrorDocumentEmpty`, `kParseErrorTermination` keep their names. Input is the byte range of the stream (`MemoryStream`, `AutoUTFInputStream`: UTF-8 assumed after BOM/UTF-16 detection by the shim).
- **Writers.** `rapidjson::Writer`, `rapidjson::PrettyWriter<FmtOutputStream>` (`variant-json.cc:383,390`) use `shim::rapidjson::Writer` / `PrettyWriter` (hand-written to match rapidjson: 4-space indent, `\uXXXX` escapes for control characters, `/` not escaped, shortest round-trip doubles, integers verbatim). Output must match byte-for-byte where tests demand it (`json-test.cc`).
- Each use is a `replaced-library` deviation; the Phase 4 differential fuzz targets this.

### 5.4 sigslot / observable

`observable.h` is an upstream header (`ObserverTag`, `SimpleObservable<Args…>`) that uses `small::map` and `std::function`. It is translated like any file (`SimpleObservable<Args>` generic over a tuple, R4.6; `ObserverTag` as a `Drop` guard, R4.7; the `small::map<Key, Observer, 4U>` member is a `BTreeMap`, §5.2). There is no separate sigslot replacement beyond that file: `sigslot` is not included anywhere in 4.1.4 libtransmission outside third-party. If a sigslot include is found, replace it by the hand-written `shim::sigslot` observer (same names `signal`, `connect`, `emit`).

### 5.5 fast_float, utfcpp, wide-integer

| Use | Rust |
|---|---|
| `fast_float::from_chars(begin, end, val)` (`utils.cc:921`) | `shim::from_chars_f64(&[u8]) -> FromCharsResult` |
| `utf8::unchecked::replace_invalid(first, last, out, replacement)` (`utils.cc:334`) | `shim::utf8_replace_invalid(&[u8], u32)` |
| `math::wide_integer::uintwide_t<…>`, `powm` (`peer-mse.cc:35,100`) | `shim::wide::UintWide` (Vec-backed); `powm(base, exp, modulus)` is `shim::wide::powm` |

Each use is a `replaced-library` deviation.

### 5.6 googletest

See §9.


## 1.3 additions (D-056)

**Item 1 (§5.1): `char` through fmt.** A C++ `char` value formatted by fmt (`{}`, `{:c}`) is passed as a one-byte slice, `shim::B(&[c])`, byte-exact (D-031). Never `c as char`: it maps 0x80..0xFF to the wrong code points. Existing clients that format `char` must be re-checked (output-changing).
```rust
// C++: fmt::format("{}", c) with char c
bformat!("{}", shim::B(&[c]))
```

## 1.4 additions (D-064)

**Item 12 (§5): file streams.** `ofstream` → `File::create`/`OpenOptions`; `ifstream` → `File` + `BufReader`; `getline` → `read_until(b'\n', …)`. Each use site is a §5 replaced-library use with a DEV entry, and carries no gap tag.
```rust
// [deviation: blocklist.013]
let mut out = std::fs::File::create(path)?;            // C++ std::ofstream
// [deviation: blocklist.014]
let mut line = Vec::new(); reader.read_until(b'\n', &mut line)?;   // C++ std::getline
```

**Item 18 (§5.1): positional runtime format.** `fmt::runtime` with positional arguments is `shim::fmt_runtime(&s, &[&a as &dyn Display, …])`. Named arguments keep the form above.
```rust
bformat!("{}", shim::fmt_runtime(&s, &[&a as &dyn Display, &b]))
```
