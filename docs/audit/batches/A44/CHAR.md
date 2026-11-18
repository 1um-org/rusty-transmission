# A44 CHAR: does the port differ from C++ on x86_64 signed `char`?

Answer: YES, deliberately, for bytes >= 0x80 in three clients.rs sites (D-1663, BUG-45 / A12-B11 changed them from
`c_char` to `u8`). The magnet base32 site still follows the platform `char` and matches C++ on both. Three
Phase 5 tests (`phase5_regress.rs`) are now stale and FAIL on linux/amd64.

## 1. Sites (crates/, arithmetic or comparison on upstream C `char`)
| Site | C++ | Rust now |
|---|---|---|
| clients.rs `blizzard_formatter` (`int(id[3] + 1)`, `int(id[4])`) | char-promoted: signedness matters | `u8` on all targets (D-1663) |
| clients.rs `transmission_formatter` (`id[3] <= '3'`) | char compare | `id[3] <= b'3'` as u8 (clients.rs:810 comment "A12-B11") |
| clients.rs `tr_clientForId` BitSpirit (`int(peer_id[1])`) | char-promoted | `peer_id[1] as i32` (u8) |
| clients.rs `Compare` (string_view `<`) | `char_traits<char>::lt` = unsigned on every platform | bytes, same |
| clients.rs base62str/utSuffix/BitComet | explicit `uint8_t` | `u8`, same |
| clients.rs other `id[n]` uses (`buf_append` of a char, `strint`, `{:c}`) | byte copied/printed, no arithmetic | same bytes |
| magnet_metainfo.rs `bitzi::base32_to_sha1` (`in[i] - '0'`) | `char const*`, platform | `*const c_char` (platform-signed); out-of-table index skipped (magnet_metainfo.005, BUG-27) |
| utils.rs `wildmat_do_match` range compares | platform `char` | `b as c_char as i32` (platform) |
| shim/fmt.rs:171 `c_char::MAX` | platform | `libc::c_char::MAX` (platform) |
| rpc_server.rs:2072, port_forwarding_upnp.rs:1045 `*src as c_char` | byte copy into `char[]` | same bytes, no arithmetic |

## 2. C++ reference, both char semantics
`ci-logs/src-A44-CHAR-clients.cc` (calls upstream `tr_clientForId`; clients.cc recompiled with `-fsigned-char` / `-funsigned-char`
in `rusty-transmission/reference:4.1.4`, arm64; script `ci-logs/build-A44-CHAR-clients.sh`). Outputs: `ci-logs/cpp-A44-CHAR-clients-signed.txt`, `...-unsigned.txt`.

| peer id | C++ signed (x86_64) | C++ unsigned (arm64) | Rust arm64 | Rust amd64 |
|---|---|---|---|---|
| BLZ FE 81 | `Blizzard Downloader -1-127` | `255129` | `255129` | `255129` |
| BLZ 80 80 | `-127-128` | `129128` | `129128` | `129128` |
| BLZ FF FF | `0-1` | `256255` | `256255` | `256255` |
| BLZ 7F 7F | `128127` | `128127` | same | same |
| -TR 80 10Z- | `Transmission x.10 (Dev)` | `x.1.0 (Dev)` | `x.1.0 (Dev)` | `x.1.0 (Dev)` |
| -TR FF 10Z- | `x.10 (Dev)` | `x.1.0 (Dev)` | `x.1.0 (Dev)` | `x.1.0 (Dev)` |
| 00 90 'B' 'S' | `BitSpirit -112` | `BitSpirit 144` | `144` | `144` |
| 00 FF 'B' 'S' | `BitSpirit -1` | `BitSpirit 255` | `255` | `255` |
Rows with bytes < 0x80 are identical in all four columns. So: Rust == C++ unsigned on both platforms; Rust != C++ signed on x86_64.

## 3. Rust runs
Both: `cargo test -p libtransmission --lib -- a44_char phase5_regress clients magnet u4c_signedness Client`.
- linux/arm64 native (dev image): 29 passed, 0 failed. `ci-logs/test-A44-CHAR-arm64.log`.
- linux/amd64 emulated (throwaway `FROM rust:1.100.0-trixie` amd64 + apt build deps, cold build ~7 min): `uname -m` = x86_64,
  26 passed, 3 FAILED: `Phase5Regress_clients_{blizzard_formatter,transmission_formatter,bitspirit}_char_signedness`
  (they expect the signed C++ strings on a signed-`char` target, e.g. `Blizzard Downloader -1-127` vs got `255129`).
  The new a44 test, the magnet u4c tests and the other clients tests pass. `ci-logs/test-A44-CHAR-amd64.log`.

## 4. Verdict
- Difference exists only on x86_64 and only for bytes >= 0x80 in the Blizzard, Transmission (`<= '3'`) and BitSpirit
  formatters. It is the recorded decision D-1663; the library is unchanged here.
- Stale tests: the three `phase5_regress.rs` clients tests (from Phase 5, before BUG-45) still assert the signed values and
  fail on amd64 (not run on amd64 by any per-cell gate; docker-ci amd64 would show it if it runs lib tests).
- `tests/a44_char_regress.rs` (cfg-free, expected values from the C++ unsigned run) pins the D-1663 behaviour on both platforms; passes on both.
- magnet base32: Rust and C++ agree on x86_64 (signed, byte skipped). On arm64 C++ reads past `Base32Lookup` (UB); Rust skips. Not a signed/unsigned divergence.
- Owner choice not taken here: keep D-1663 (u8 everywhere; fix the tests) or revert it to follow x86_64 signed `char` for exact x86_64 parity.

## Proposed unit
- Id: BUG-NNN (placeholder). Title: phase5_regress clients tests follow D-1663 (fail on linux/amd64).
- Why: after BUG-45 the three `Phase5Regress_clients_*_char_signedness` tests assert signed-`char` C++ output on signed-char targets; Rust
  now gives the unsigned output, so they fail on amd64 (evidence above).
- Where: crates/libtransmission/src/tests/phase5_regress.rs (replace the `signed_char()` branches by the single unsigned expectation,
  or delete the three tests as superseded by `a44_char_regress.rs` and `Client_bug45_blizzard_is_unsigned`); update the module header comment.
- Deps: none. Gates: G0; the unit's own tests on arm64 and (emulated) amd64 as in section 3. Size: S.
- Alternative (needs an OWNER ruling that reverses D-1663): restore `c_char` in the three clients.rs sites; then a44_char_regress.rs expectations become per-platform.
