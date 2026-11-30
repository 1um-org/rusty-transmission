# Wave 1 (`W1`): `crates/tr-codec` Pure Sync Codecs & Upstream Parity

## Wave Summary

- **Goal**: Build the zero-I/O pure-Rust `tr-codec` crate (`#![forbid(unsafe_code)]`, zero `tokio`/`std::fs`/
  `std::net`/`std::thread`/`nix`) and all `10` integration test `.rs` files (`tests/common/mod.rs` + `9` parity suites).
- **Depends On**: `W0-C1`.
- **Totals**: `58` `.rs` (`10,060`L), `3` non-Rust (`Cargo.toml`, `public_suffix_list.dat`, `PSL-LICENSE` + immutable
  `crates/tr-codec/tests/fixtures/`), `11` cards (`1A + 8B + 2C`).
- **Concurrency / Sub-Layers (`MaxW = 5`)**:
  - `Layer 0`: `W1-A1` -> `Layer 1`: `W1-B1`, `W1-B5`, `W1-B7` -> `Layer 2`: `W1-B2`, `W1-B8` -> `Layer 3`: `W1-B3`,
    `W1-B6` -> `Layer 4`: `W1-B4` -> `Layer 5`: `W1-C1` -> `Layer 6`: `W1-C2` (up to `5` concurrent Phase-B cards,
    e.g. `W1-B3,B5,B6,B7,B8`).
- **Wave Exit Gates**:
  - `T0`: `cargo xtask tier t0 --card <ID>` (`--locked --offline` after `W1-A1` updates `Cargo.lock`).
  - `T1`: `cargo xtask tier t1` (`codec-purity`, `check-dag --through-card W1-C2`, `audit`,
    `clippy --workspace --all-targets --locked --offline -- -D warnings`, workspace `--lib --bins` +
    `tr-codec --tests --locked --offline`, `0` skips).
- **Main Risks**: [R-03](../07-decisions-risks/risks-questions.md) (`bencode`/`tzif`/`url`/`upnp_xml` parity),
  [R-07](../07-decisions-risks/risks-questions.md) (`arm64` float/`c_char` parity).

---

### `W1-A1` (`W1` / Phase A | Role: `Arch` | LoE: `high`)
- **Depends On**: `W0-C1`
- **Owns (.rs)**: `crates/tr-codec/src/{lib.rs (65), error.rs (115), types.rs (215), types_tests.rs (185)}`,
  `crates/tr-codec/src/crypto_tests.rs` (`175`L), `bencode/{mod.rs (135), decode.rs (205), encode.rs (130)}`,
  `crypto/{mod.rs (150), stream.rs (135)}`, `{json,metainfo,resume,clients,wire}/mod.rs` (`185/155/150/155/85`),
  `crates/tr-codec/tests/common/mod.rs` (`160`L) (`16` files, `2,400`L)
- **Owns (non-Rust)**: `crates/tr-codec/Cargo.toml`
- **Modifies**: `Cargo.toml`, `Cargo.lock`
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md), [02-architecture.md](../02-architecture.md),
  [tree-codec-app.md](../02-architecture/tree-codec-app.md), [04-dependencies.md](../04-dependencies.md),
  [upstream-replacements.md](../04-dependencies/upstream-replacements.md),
  [rpc-catalog.md](../01-upstream/rpc-catalog.md), [tests-assets.md](../01-upstream/tests-assets.md),
  [seams-errors-logs.md](../02-architecture/seams-errors-logs.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Register `crates/tr-codec` in root `Cargo.toml` and re-resolve `Cargo.lock` offline
  against `vendor/`. Implement `CodecError`, validated newtypes (`InfoHash`, `InfoHashV2`, `PeerId` mod-36, `IpCidr`
  `~40`L `std`), depth-bounded iterative `bencode`, `crypto` (`tr_codec::crypto::dh768` inline submodule `pub mod dh768`
  inside `crates/tr-codec/src/crypto/mod.rs` using `crypto-bigint` `U768` DH fixing `D-177`, const-time
  `{<40-hex><salt>}` `ssha1` `8`-char write / `>=0` verify, RC4 `+drop1024`, CRC32C, `Xoshiro256`), `json`
  (`float_roundtrip`, `UB-rpc-402`), module contracts, and `tests/common/mod.rs` (strictly universal `asset(name)`
  reader used by every `mod common;` importer; suites without assets omit `mod common;` and suite-specific helpers
  stay in `tests/<suite>.rs`, compiled starting in `W1-C1` which extends it via `Modifies`).
- **Verify (T0)**: `cargo test -p tr-codec --offline`

### `W1-B1` (`W1` / Phase B | Role: `Codec` | LoE: `med`)
- **Depends On**: `W1-A1`
- **Owns (.rs)**: `crates/tr-codec/src/{bitfield.rs (205), geometry.rs (165), wildmat.rs (120), psl.rs (175)}`,
  `crates/tr-codec/src/{tzif.rs (160), tzif_posix.rs (115), misc_tests.rs (180)}` (`1,120`L)
- **Owns (non-Rust)**: `crates/tr-codec/data/public_suffix_list.dat`, `crates/tr-codec/data/PSL-LICENSE`
- **Modifies**: `crates/tr-codec/src/lib.rs`
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md), [settings-cli.md](../01-upstream/settings-cli.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md), [supply-chain.md](../04-dependencies/supply-chain.md),
  [upstream-replacements.md](../04-dependencies/upstream-replacements.md)
- **Objective & Edge Cases**: Implement `Bitfield` (`have_all`/`none`, `UB-bitfield-001`/`BUG-05`), `BlockInfo`
  (`UB-file_piece_map-001`), `wildmat` (`ABORT` quadratic guard), embedded `psl` (`MPL-2.0`), and injectable TZif v1-3 +
  POSIX `TZ` resolvers (no global env mutation) plus `misc_tests.rs`.
- **Verify (T0)**: `cargo test -p tr-codec misc_tests --offline`

### `W1-B2` (`W1` / Phase B | Role: `Codec` | LoE: `med`)
- **Depends On**: `W1-B1`
- **Owns (.rs)**: `crates/tr-codec/src/{url.rs (205), gzip.rs (160), upnp_xml.rs (125), url_gzip_tests.rs (170)}`
  (`660`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-codec/src/lib.rs`
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md), [04-dependencies.md](../04-dependencies.md)
- **Objective & Edge Cases**: Implement `url.rs` (`ValidChars` URL parser + `tracker_log_name` redacting even
  malformed tracker URLs), `gzip.rs` (`miniz_oxide` `simd` off + IEEE CRC-32 with `64M` HTTP / `256M` blocklist caps),
  non-recursive `upnp_xml.rs` (zero `quick-xml`), and `url_gzip_tests.rs`.
- **Verify (T0)**: `cargo test -p tr-codec url_gzip_tests --offline`

### `W1-B3` (`W1` / Phase B | Role: `Codec` | LoE: `high`)
- **Depends On**: `W1-B2`
- **Owns (.rs)**: `crates/tr-codec/src/{settings_schema.rs (195), rpc_types.rs (220), compat_tests.rs (185)}`,
  `crates/tr-codec/src/compat/{mod.rs (185), rpc_keys.rs (225), session_keys.rs (175)}` (`1,185`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-codec/src/lib.rs`
- **Read-Only Inputs**: [02-architecture.md](../02-architecture.md), [rpc-catalog.md](../01-upstream/rpc-catalog.md),
  [enums-and-rpc-wire.md](../01-upstream/enums-and-rpc-wire.md),
  [settings-cli.md](../01-upstream/settings-cli.md), [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Implement all `87` `settings_schema` keys (`61+14+7+5`), typed JSON-RPC 2.0 `rpc_types`
  (`24` methods, `80` `torrent_get`, `62` `session_get`), and `Style::{Tr4,Tr5}` compat (`212` `RPC_KEYS`, `139`
  `SESSION_KEYS`, `guess_error_code`) plus `compat_tests.rs` (citing `upstream/libtransmission/serializer.cc:99-135`,
  `upstream/libtransmission/serializer.cc:268-380`, `upstream/libtransmission/rpcimpl.cc:2816-2887`,
  `upstream/libtransmission/rpcimpl.cc:2927-2958`, `upstream/libtransmission/transmission.h:1436-1442`,
  `upstream/libtransmission/quark.cc:381-383`).
- **Verify (T0)**: `cargo test -p tr-codec compat_tests --offline`

### `W1-B4` (`W1` / Phase B | Role: `Codec` | LoE: `med`)
- **Depends On**: `W1-B3`
- **Owns (.rs)**: `crates/tr-codec/src/{blocklist.rs (195), resume_blocklist_tests.rs (190), resume/codec.rs (220)}`
  (`605`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-codec/src/lib.rs`, `crates/tr-codec/src/resume/mod.rs`
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md),
  [enums-and-rpc-wire.md](../01-upstream/enums-and-rpc-wire.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md), [workflows.md](../01-upstream/workflows.md)
- **Objective & Edge Cases**: Implement `.bin` v3 + PeerGuardian/DAT/CIDR blocklist parser/merger (reusing
  `types::IpCidr`), `.resume` codec (`BUG-28`/`UB-resume-150` corrupt-field guards, legacy `16`-hex/`paused` migration,
  `upstream/libtransmission/resume.cc:104-131`), and `resume_blocklist_tests.rs`.
- **Verify (T0)**: `cargo test -p tr-codec resume_blocklist_tests --offline`

### `W1-B5` (`W1` / Phase B | Role: `Codec` | LoE: `med`)
- **Depends On**: `W1-A1`
- **Owns (.rs)**: `crates/tr-codec/src/json/{state_files.rs (220), bencode_json_tests.rs (195)}` (`415`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-codec/src/json/mod.rs`
- **Read-Only Inputs**: [rpc-catalog.md](../01-upstream/rpc-catalog.md),
  [enums-and-rpc-wire.md](../01-upstream/enums-and-rpc-wire.md),
  [settings-cli.md](../01-upstream/settings-cli.md), [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Disjoint `json/state_files.rs` formats sorted 4-space JSON (`settings.json`,
  `bandwidth-groups.json` `UB-session-552`, `queue.json`, `stats.json` cumulative-only per
  `upstream/libtransmission/stats.cc:63-71`) with **zero `settings_schema` dependency** so `W1-B5` runs in parallel
  after `W1-A1` (key conversion `Style::Tr4`/`Tr5` runs via `tr-codec::compat` at callers `W5-B2`, `W6-B3`), plus
  `bencode_json_tests.rs` (batch `[] -> -32600`, `Inf->null`).
- **Verify (T0)**: `cargo test -p tr-codec bencode_json_tests --offline`

### `W1-B6` (`W1` / Phase B | Role: `Codec` | LoE: `med`)
- **Depends On**: `W1-B2`
- **Owns (.rs)**: `crates/tr-codec/src/metainfo/{torrent.rs (220), magnet.rs (195), metainfo_tests.rs (195)}` (`610`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-codec/src/metainfo/mod.rs`
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md), [workflows.md](../01-upstream/workflows.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Implement streaming `.torrent` decode, webseed insert fix, `makemeta` builder,
  `sanitize_subpath` (`_`/`_.`/`_..` + duplicate check), magnet URI (`btih` hex/base32 LUT guard, `btmh` v2), BEP 9
  metadata codec, and `metainfo_tests.rs`.
- **Verify (T0)**: `cargo test -p tr-codec metainfo_tests --offline`

### `W1-B7` (`W1` / Phase B | Role: `Codec` | LoE: `med`)
- **Depends On**: `W1-A1`
- **Owns (.rs)**: `crates/tr-codec/src/clients/{table.rs (175), formatters.rs (220), clients_tests.rs (185)}` (`580`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-codec/src/clients/mod.rs`
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md), [tests-assets.md](../01-upstream/tests-assets.md)
- **Objective & Edge Cases**: Implement `ClientRule` + sorted `131`-entry `CLIENTS` table (`table.rs` split), `base62`,
  `ut_suffix`, `4` generic + `25` custom peer-ID formatters (`Shad0w`, `BitComet`, `BitSpirit`), and `clients_tests.rs`.
- **Verify (T0)**: `cargo test -p tr-codec clients_tests --offline`

### `W1-B8` (`W1` / Phase B | Role: `Net` | LoE: `med`)
- **Depends On**: `W1-B1`
- **Owns (.rs)**: `crates/tr-codec/src/wire/{bt_msg.rs (210), ltep.rs (210), handshake_frame.rs (150)}`,
  `crates/tr-codec/src/wire/{tracker_dht.rs (220), wire_tests.rs (185)}` (`975`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: `crates/tr-codec/src/wire/mod.rs`
- **Read-Only Inputs**: [protocols.md](../01-upstream/protocols.md),
  [wire-mse-utp.md](../01-upstream/wire-mse-utp.md), [dht-tracker-lpd.md](../01-upstream/dht-tracker-lpd.md),
  [deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md)
- **Objective & Edge Cases**: Implement BEP 3/6/fast-ext BT wire (`1M` LTEP / `32M` metadata caps), LTEP (`ut_pex`,
  `ut_metadata`), stateless 68B BT handshake + MSE `crypto_provide`/select + `PadA..D` frame codec
  (`handshake_frame.rs`) with `usize` bounds (vs stateful socket `read_buffer_size()` check in `W4-B2` `mse.rs`),
  BEP 15 UDP tracker & BEP 5/32 DHT KRPC codecs, and `wire_tests.rs` (citing
  `upstream/libtransmission/handshake.h:103-148`, `upstream/libtransmission/peer-msgs.cc:70-96,169-182,760-797`,
  `upstream/libtransmission/peer-msgs.cc:1126-1226`, `upstream/libtransmission/announcer-udp.cc:482-560`,
  `upstream/third-party/dht/dht.c:165-213`).
- **Verify (T0)**: `cargo test -p tr-codec wire_tests --offline`

### `W1-C1` (`W1` / Phase C | Role: `QA` | LoE: `med`)
- **Depends On**: `W1-B4`, `W1-B5`, `W1-B6`, `W1-B7`, `W1-B8`
- **Owns (.rs)**: `crates/tr-codec/tests/{bencode_json.rs (175), metainfo.rs (175), magnet.rs (155), resume.rs (170)}`
  (`675`L)
- **Owns (non-Rust)**: *(none; creates immutable exempted binary fixture dir `crates/tr-codec/tests/fixtures/`)*
- **Modifies**: `crates/tr-codec/tests/common/mod.rs`
- **Read-Only Inputs**: [tests-assets.md](../01-upstream/tests-assets.md), [06-verification.md](../06-verification.md),
  [upstream-differential.md](../06-verification/upstream-differential.md)
- **Objective & Edge Cases**: Extract/store static binary `api-compat-test` fixtures under immutable
  `crates/tr-codec/tests/fixtures/` (`include_bytes!`), add universal `fixture(name)` to `tests/common/mod.rs` (used
  by every `mod common;` importer; suite-specific helpers stay in `tests/<suite>.rs`), and land upstream parity suites
  for bencode/JSON, metainfo/files/makemeta (`tests/utils/` `14` assets), magnet, and resume (`0` runtime skips).
- **Verify (T0)**:
```sh
cargo test -p tr-codec --test bencode_json --test metainfo --test magnet --test resume --offline
```

### `W1-C2` (`W1` / Phase C | Role: `QA` | LoE: `med`)
- **Depends On**: `W1-C1`
- **Owns (.rs)**: `crates/tr-codec/tests/{compat.rs (180), blocklist.rs (155), clients.rs (165)}`,
  `crates/tr-codec/tests/{crypto_bitfield.rs (170), wire.rs (165)}` (`835`L)
- **Owns (non-Rust)**: *(none)*
- **Modifies**: *(none)*
- **Read-Only Inputs**: [tests-assets.md](../01-upstream/tests-assets.md), [06-verification.md](../06-verification.md),
  [upstream-differential.md](../06-verification/upstream-differential.md)
- **Objective & Edge Cases**: Complete remaining `tr-codec` upstream parity integration suites (`api-compat`,
  `settings`, `quark`, `rpc`, `blocklist`, `clients`, `crypto`, `bitfield`, `block-info`, `utils`, `peer-msgs`,
  `handshake`, `announcer-udp`, `dht`) and pass full `W1` `T1` (`codec-purity` + `0` skips).
- **Verify (T0)**:
```sh
cargo test -p tr-codec --test compat --test blocklist --test clients --test crypto_bitfield --test wire --offline
```
