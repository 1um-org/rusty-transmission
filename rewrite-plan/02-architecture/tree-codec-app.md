# 02a. File Tree & LOC Budgets: `tr-codec`, `daemon`, `xtask`, `tr-harness`, `fuzz`

**SSOT** for `.rs` manifests and LOC budgets of `crates/tr-codec`, `crates/transmission-daemon`, `xtask`,
`crates/tr-harness`, and `fuzz/` (`282` `.rs` files, `46,634`L budget). For `crates/tr-engine` (`430`
`.rs` / `70,650`L) and the Grand Workspace Rollup (`712` `.rs` / `117,284`L), see [tree-engine.md](tree-engine.md).
For wave card ownership, see [05-waves.md](../05-waves.md) and [task-dag.json](../05-waves/task-dag.json).

## Line Budget Policy

Planned `<=225`L; CI warns `>260`L / fails `>300`L (see `enforcement-budgets.md`);
splits keep `<=220`L siblings in the module/wave and sync `tree-*.md` + `task-dag.json`.

## 1. `crates/tr-codec` (`56` src + `18` unit + `18` integ = `92` `.rs`, `14,461`L budget, `W1`)

`tests/` (`18` `.rs`) holds parity/hardening/bench suites + `tests/common/mod.rs` (`asset`/`fixture` readers only).

| Path (`crates/tr-codec/...`) | Responsibility | LOC |
|---|---|---:|
| `src/lib.rs` | Crate root (`#![forbid(unsafe_code)]`), module exports, zero I/O deps | 65 |
| `src/error.rs` | Typed `CodecError` (`Truncated`, `Invalid`, `TooDeep`, `TooLarge`, `Unsupported`) | 115 |
| `src/types.rs` | `InfoHash`, `InfoHashV2`, `PeerId`, `Port`, `CompactAddr`, `BoundedBody`, `Style` | 260 |
| `src/ip.rs` | `IpAddr`, `SocketAddr4/6`, `IpCidr`, IPv4/IPv6 parsers (`~40`L, pure Rust) | 225 |
| `src/bitfield.rs` | Piece `Bitfield` with `have_all`/`none` hints and `UB-bitfield-001`/`BUG-05` guards | 205 |
| `src/geometry.rs` | `BlockInfo` piece/block spans and `UB-file_piece_map-001` safe offset mapping | 165 |
| `src/wildmat.rs` | Wildmat `?`, `*`, `[]`, `[^...]` matcher with `ABORT` quadratic guard | 120 |
| `src/psl.rs` | Registrable domain matcher over embedded `public_suffix_list.dat` | 175 |
| `src/tzif.rs` | Pure-Rust TZif v1-3 binary timezone parser and `LocalZone` offset resolver | 160 |
| `src/tzif_posix.rs` | POSIX `TZ` rule parser and DST transition resolver (injectable, no global env) | 115 |
| `src/url.rs` | `web-utils.cc:200-215` `ValidChars` URL parser (`userinfo`) & `tracker_log_name` | 205 |
| `src/gzip.rs` | Bounded RFC 1952 gzip/gunzip via `miniz_oxide` + CRC-32 IEEE (`64M` HTTP/`256M` bl) | 160 |
| `src/upnp_xml.rs` | Bounded non-recursive UPnP SSDP/SOAP XML tag scanner (zero `quick-xml`) | 125 |
| `src/settings_schema.rs` | All `87` settings keys (`61+14+7+5`), defaults, type checks, legacy aliases | 195 |
| `src/rpc_types.rs` | Typed JSON-RPC 2.0 envelopes, `24` methods, `80` `torrent_get`, `62` `session_get` | 220 |
| `src/bencode/mod.rs` | `BencValue` AST, depth limits (`512`/`32`/`8`), and cursor API | 135 |
| `src/bencode/decode.rs` | Iterative depth-bounded bencode decoder (duplicate dict key last-wins) | 205 |
| `src/bencode/encode.rs` | Canonical sorted-key bencode encoder | 130 |
| `src/json/mod.rs` | `serde_json` (`float_roundtrip`, `UB-rpc-402` null), batch `[] -> -32600` | 185 |
| `src/json/state_files.rs` | `settings.json` (4-sp sorted), `bandwidth-groups.json` (`UB-session-552`), `queue` | 220 |
| `src/compat/mod.rs` | `Style::{Tr4, Tr5}` key/bencode translator, `State`, and `guess_error_code` | 175 |
| `src/compat/jsonrpc.rs` | JSON-RPC 2.0 <-> Tr4 envelope, error, encryption, and `wanted` translator | 190 |
| `src/compat/rpc_keys.rs` | Sorted `212`-pair `RPC_KEYS` Tr4/Tr5 lookup table (`api-compat.cc`) | 225 |
| `src/compat/session_keys.rs` | Sorted `139`-pair `SESSION_KEYS` + encryption/`wanted`/error value mappings | 175 |
| `src/crypto/mod.rs` | `sha1`/`sha256`, `pub mod dh768` (768b `crypto-bigint` `D-177`), const-time `ssha1` | 150 |
| `src/crypto/stream.rs` | Safe RC4 (+`drop1024`), Castagnoli CRC32C (BEP 40), `xoshiro256**` PRNG | 135 |
| `src/metainfo/mod.rs` | `TorrentMetainfo`, v1/hybrid hash, `sanitize_subpath` (`_`/`_.`/`_..`) + dup check | 155 |
| `src/metainfo/torrent.rs` | Streaming `.torrent` decode, webseed insert fix, `makemeta` builder | 220 |
| `src/metainfo/magnet.rs` | Magnet URI (`btih` hex/base32 LUT guard, `btmh` v2) & BEP 9 metadata parser | 195 |
| `src/resume/mod.rs` | `ResumeData` structs, bitmasks, legacy 16-hex & `paused` migration | 150 |
| `src/resume/codec.rs` | `.resume` decode/encode & `BUG-28`/`UB-resume-150` corrupt-field guards | 220 |
| `src/blocklist.rs` | Blocklist `.bin` v3 + PeerGuardian/DAT/CIDR (`types::IpCidr`) & range merge | 195 |
| `src/clients/mod.rs` | `identify_peer(&[u8;20])`, `decode_shad0w`, `decode_bitcomet` dispatch | 155 |
| `src/clients/table.rs` | `ClientRule`, `FormatterKind`, `131`-entry sorted `CLIENTS` table (`F-7` split) | 175 |
| `src/clients/formatters.rs` | `base62`, `ut_suffix`, `4` generic + `25` custom peer-ID formatters | 220 |
| `src/wire/mod.rs` | Wire frame caps (`1M` LTEP, `32M` metadata) & codec exports | 85 |
| `src/wire/bt_msg.rs` | BitTorrent peer wire frame codec (BEP 3/6/fast-ext) | 210 |
| `src/wire/ltep.rs` | LTEP handshake and `ut_metadata` codecs (re-exports `pex::*`) | 220 |
| `src/wire/pex.rs` | BEP 11 `ut_pex` encode/decode codec (`ltep.rs` `>300`L split) | 125 |
| `src/wire/handshake_frame.rs` | Owns stateless 68B BT+MSE encode/decode (`PadA..D`; `handshake::bt` = FSM) | 150 |
| `src/wire/tracker_dht.rs` | BEP 15 UDP tracker codec (re-exports `krpc::*`) | 195 |
| `src/wire/krpc.rs` | BEP 5/32 DHT KRPC types & encoder (`tracker_dht.rs` `>300`L split) | 205 |
| `src/wire/krpc_decode.rs` | BEP 5/32 DHT KRPC decoder & `PARSE_*` helpers (`krpc.rs` split) | 205 |
| `src/types_tests.rs` | Unit tests for `InfoHash`, `PeerId` mod-36, `CompactAddr`, `IpCidr`, and errors | 185 |
| `src/crypto_tests.rs` | KAT vectors for SHA1/256, 768b DH, SSHA1 `ct_eq`, RC4, CRC32C, PRNG | 175 |
| `src/misc_tests.rs` | Unit tests for `bitfield`, `geometry`, `wildmat`, `psl`, `tzif`, and `tzif_posix` | 180 |
| `src/url_gzip_tests.rs` | Unit tests for `url`, `tracker_log_name`, `gzip` (CRC-32 IEEE), and `upnp_xml` | 170 |
| `src/compat_tests.rs` | Unit tests for `87` settings, `212`/`139` compat tables, and RPC dialects | 185 |
| `src/resume_blocklist_tests.rs` | Unit tests for `.resume` round-trip, corrupt guards, and blocklist merge | 190 |
| `src/json/bencode_json_tests.rs` | Unit tests for bencode depth/sort and JSON float/batch/state codecs | 195 |
| `src/metainfo/metainfo_tests.rs` | Unit tests for `.torrent` sanitization, webseeds, makemeta, and magnets | 195 |
| `src/clients/clients_tests.rs` | Unit tests covering all `131` client IDs, Shad0w, BitComet, BitSpirit | 185 |
| `src/wire/wire_tests.rs` | Unit tests for BT, LTEP, `ut_pex`, `ut_metadata`, and BT/MSE handshakes | 225 |
| `src/wire/tracker_dht_tests.rs` | Unit tests for BEP 15 UDP tracker and DHT KRPC (`wire_tests.rs` split) | 225 |
| `tests/common/mod.rs` | Universal `asset(name)`/`fixture(name)` readers only (suite helpers in `<suite>.rs`) | 160 |
| `tests/bencode_json.rs` | Upstream `benc-test`, `variant-test`, `json-test`, `serializer-tests` parity | 175 |
| `tests/metainfo.rs` | Upstream `torrent-metainfo-test`, `torrent-files-test`, `makemeta-test` parity | 175 |
| `tests/metainfo/show.rs` | Upstream `.show` golden fixture assertions (`metainfo.rs` `>300`L split) | 100 |
| `tests/magnet.rs` | Upstream `magnet-metainfo-test` parity suite | 155 |
| `tests/resume.rs` | Upstream `resume-test` & `api-compat-test` binary fixtures (`include_bytes!`) | 170 |
| `tests/compat.rs` | Upstream `api-compat-test`, `settings-test`, `quark-test`, `rpc-test` parity | 180 |
| `tests/compat/rpc_vectors.rs` | Upstream JSON-RPC compat & error vectors (`compat.rs` `>300`L split) | 175 |
| `tests/blocklist.rs` | Upstream `blocklist-test` binary v3 and text range parity | 155 |
| `tests/clients.rs` | Upstream `clients-test` golden vector parity | 165 |
| `tests/crypto_bitfield.rs` | Upstream `crypto-test`, `bitfield-test`, `block-info-test`, `utils-test` parity | 170 |
| `tests/wire.rs` | Upstream `peer-msgs`, `handshake`, `announcer-udp`, `dht` wire frame parity | 165 |
| `src/bencode/decode/builder.rs` | Bencode decode value builder (H1) | 69 |
| `src/bencode/decode/scalar.rs` | Bencode decode scalar parser (H1) | 80 |
| `src/compat/rpc_keys_legacy.rs` | Const Tr4->Tr5 RPC key match table (H1) | 226 |
| `src/metainfo/announce_list.rs` | Bounded O(log N) AnnounceList (H1) | 107 |
| `src/resume/codec/stream.rs` | Single-buffer .resume encoder (H1) | 96 |
| `src/bencode/decode/budget_tests.rs` | Unit: bencode node budget cap (H1) | 16 |
| `src/bitfield/tests.rs` | Unit: bitfield flag buffer release (H1) | 19 |
| `src/compat/table_tests.rs` | Unit: Tr4 table & key roundtrip (H1) | 50 |
| `src/metainfo/announce_cap_tests.rs` | Unit: 256-tracker cap & dedup (H1) | 23 |
| `src/metainfo/torrent/tests.rs` | Unit: piece length overflow guard (H1) | 18 |
| `src/metainfo/webseed.rs` | O(1) bounded webseed dedup set (`256` cap) | 24 |
| `src/metainfo/hardening_tests.rs` | Unit: metainfo DoS, case-fold dup & sanitize | 48 |
| `tests/hardening_codec.rs` | Integ: F-01..F-03 bitfield/piece/announce hardening (H3) | 107 |
| `tests/hardening_codec/bench_budget.rs` | Integ: F-04 bencode decode node budget caps (H3) | 72 |
| `tests/hardening_codec/resume_compat.rs` | Integ: F-05..F-06 10 TiB resume & Tr4 table compat (H3) | 112 |
| `src/resume/codec/{encode,helpers,root,state,sub}.rs` | Split `.resume` codec encoder/root/state helpers | 897 |
| `src/resume/codec/tests.rs` | Unit: `.resume` codec split edge cases | 23 |
| `tests/opt_benchmarks.rs` | Codec hotpath optimization benchmarks (`>= 3%`) | 186 |
| `src/metainfo/limits.rs` | Metainfo name/path/total-path/piece-size caps & builder | 121 |
| `tests/hardening_codec/memleak_metainfo.rs` | Integ: AGY-10..14 metainfo/magnet/resume leak guards | 280 |
| `src/metainfo/torrent_files.rs`, `tests/blocklist_parse.rs` | Metainfo files split & blocklist parse | 317 |
| **Subtotal (`92` files)** | **`56` src (`9,224`L) + `18` unit (`2,307`L) + `18` integ (`2,953`L)** | **14,461** |

## 2. `crates/transmission-daemon` (`42` src + `19` unit + `26` integ = `87` `.rs`, `13,674`L, `W6`)

Uses `tr-engine`'s single `LogRing` directly — no `transmission-daemon/src/log.rs`.

| Path (`crates/transmission-daemon/...`) | Responsibility | LOC |
|---|---|---:|
| `src/lib.rs` | `#![forbid(unsafe_code)]`, public mods + `#[doc(hidden)] {config_load,signals,watchdir,run}` | 47 |
| `src/main.rs` | Dispatches CLI modes, container entrypoint, healthcheck, and `run::DaemonApp` | 85 |
| `src/cli.rs` | All `47` upstream flags (incl. `-d`) + `4` hardening flags (`--privacy-profile`, etc.) | 220 |
| `src/cli_flags.rs` | Upstream option table and longest-match lookup (`cli.rs` `CD-62` split) | 190 |
| `src/cli_settings.rs` | Upstream settings defaults and CLI/file/env merge (`cli.rs` `CD-62` split) | 207 |
| `src/entrypoint.rs` | PUID/PGID exit 1, 10-key init, `TR_SETTING_*`, `{<40-hex><salt>}`, `0o600`, `exec` | 215 |
| `src/healthcheck.rs` | TCP/v6/`unix:` RPC `session_get` (`rpc-port`/`url`/`bind-address`, `_`, `401`/`409`) | 175 |
| `src/signals.rs` | `SIGHUP` reload, `SIGINT`/`SIGTERM` stop, `SIGCHLD` safe handling | 145 |
| `src/watchdir.rs` | `watch_dir_force_generic` (`inotify`/`1000ms` poll), `.added`/del, symlink strict skip | 267 |
| `src/watchdir_backend.rs` | Generic poll and Linux inotify/AsyncFd wakeup (`CD-68`) | 112 |
| `src/config_load.rs` | Config dir, `settings.json` (`0o600`), locked `&ConfigLock` load/`EBUSY`, fail-closed | 291 |
| `src/config_credentials.rs` | RPC credential env overrides and `{<40-hex><salt>}` hashing (`CD-64`) | 65 |
| `src/run.rs` | `DaemonApp`, `#[cfg(linux)]` `prctl(PR_SET_DUMPABLE,0)`, pidfile, `LogRing`, `sd_notify` | 299 |
| `src/run_logging.rs` | LogRing registration, logfile rotation and draining (`CD-67`) | 85 |
| `src/rpc/mod.rs` | `RpcServer` builder, `RpcSettings`, and shutdown handle | 192 |
| `src/rpc/server.rs` | `hyper` HTTP/1.1 + `unix:` (`A05-B12`, `rpc_socket_mode` `0o750`, `64` conn `DIFF-49`) | 215 |
| `src/rpc/auth.rs` | Basic Auth, const-time `ssha1` (`A12-B8`), `4096`-IP LRU `300s` decay | 205 |
| `src/rpc/acl.rs` | IP `wildmat` + IPv4-mapped norm (`rpc-server.cc:409-419`), `Host` check (`unix:` bypass) | 175 |
| `src/rpc/csrf.rs` | `X-Transmission-Session-Id` 48-char `3600s` token rotation | 135 |
| `src/rpc/gate.rs` | 5-stage gate, `301` `{url}web/`, CSP/SAMEORIGIN, `A05-B10` HTML-escaped `404` URI | 299 |
| `src/rpc/{dispatch,dispatch_index_tests}.rs` | Sync/async `24`-method router, batch & `METHODS` order test | 216 |
| `src/rpc/codec.rs` | `16K` head (`431`), `32M` body (`413`), Tr4 compat, `miniz_oxide` gzip | 195 |
| `src/rpc/methods/mod.rs` | Method context, `PrivacyProfile` checks, and `RpcError` mapping | 110 |
| `src/rpc/methods/session.rs` | `session_{get,set,stats,close}` (`VpnStrict` locks discovery/blocklist/scripts) | 220 |
| `src/rpc/methods/torrent_get.rs` | `torrent_get` `80`-field selection & `table`/`object` format (always `200`) | 205 |
| `src/rpc/methods/torrent_add.rs` | `15` args, `ftp`/`sftp` reject, `VpnStrict` `AddSource::Path` (`DIFF-60`) | 210 |
| `src/rpc/methods/torrent_set.rs` | `torrent_set` `25` args & limit validation | 220 |
| `src/rpc/methods/torrent_ops.rs` | Start/now, stop, verify, remove, `set_location`, `rename_path` | 200 |
| `src/rpc/methods/queue_group.rs` | `queue_move_{top,up,down,bottom}` & `group_{get,set}` (`>=0` check) | 175 |
| `src/rpc/methods/net_ops.rs` | `free_space`, `blocklist_update` (`256M` cap), `port_test` (`VpnStrict` off) | 165 |
| `src/{cli_tests,cli_tests_probe}.rs` | Unit: `47+4` CLI flags, `-d`, `--telemetry`/`--healthcheck` | 315 |
| `src/cli_tests_file_types.rs` | Unit tests: wrong-typed settings.json values warn and default | 77 |
| `src/entrypoint_tests.rs` | Unit: PUID/PGID, VpnStrict 127.0.0.1, `TR_SETTING_*`, `{<40-hex><salt>}`, `0o600` | 195 |
| `src/healthcheck_tests.rs` | Unit: TCP/v6/`unix:` healthcheck probe, `401`/`409`/`200` (`CD-44`) | 125 |
| `src/watchdir_tests.rs` | Unit tests: `inotify`/`1000ms` `.torrent`/`.magnet` retry, `.added`/trash, symlinks | 267 |
| `src/watchdir_tests_links.rs` | Unit tests: symlink follow outside strict profile, nofollow in strict | 63 |
| `src/rpc/rpc_gate_tests.rs` | Unit tests: per-IP LRU, v4-mapped ACL, `401`/`403`/`409`/`421`, `301`, `404` XSS | 205 |
| `src/rpc/rpc_codec_tests.rs` | Unit tests: 16K/32M caps, Tr4/Tr5 batch, 256 limit, `503`, gzip (`CD-44`) | 165 |
| `src/rpc/rpc_listener_tests.rs` | Unit tests: 64-conn cap, `unix:` mode, conflict bind, healthcheck (`CD-44`) | 157 |
| `src/rpc/methods/methods_tests.rs` | Unit tests: all `24` RPC methods, `VpnStrict` locks, negative limits | 290 |
| `src/rpc/methods/methods_contract_tests.rs` | Unit tests: RPC method registry, error codes, Tr4/Tr5 (`CD-44`) | 280 |
| `src/rpc/methods/methods_async_tests.rs` | Unit tests: HTTP add/blocklist & tracker edits (`CD-44`) | 130 |
| `tests/cli_flags.rs` | Integration tests: `-d`, `-g`, `-x`, `--version`, invalid positional arg | 155 |
| `tests/entrypoint.rs` | Integration: PUID/PGID, env, 0600, and settings recovery cases 1–8 | 275 |
| `tests/healthcheck.rs` | Integration tests: TCP/IPv6/`unix:` `401`/`200`/`409` healthcheck probes | 180 |
| `tests/rpc_compat.rs` | Integration tests: JSON-RPC 2.0, Tr4 compat, `256` batch, `204` notify, `gzip` | 195 |
| `tests/rpc_security.rs` | Integration tests: `unix:` path and mode, Host/IP ACL, gate order, and escaped `404` | 195 |
| `tests/signals.rs` | Integration tests: `SIGHUP` reload & `<=8.0s` `SIGTERM` save-first exit | 206 |
| `tests/common/mod.rs` | Shared daemon subprocess and HTTP fixtures for the RPC and signal suites | 256 |
| `src/rpc/gate/{date,tests}.rs` | RPC gate date helper (H1); Unit: OPTIONS preflight order & live ABF | 80 |
| `src/rpc/server/bind.rs` | RPC server listener bind & ACL helpers (H1) | 101 |
| `src/rpc/server/timeout_io.rs` | RPC server 15s write timeout & offloading (H1) | 77 |
| `src/run_helper.rs` | Daemon boot load_torrents helpers (H1) | 93 |
| `src/watchdir_input.rs` | Watchdir symlink/size/retry-cache input (H1) | 83 |
| `src/{config_wildcard,run_boot}_tests.rs` | Unit: wildcard bind rejection (H1); boot load_torrents wiring | 91 |
| `src/rpc/codec/tests.rs` | Unit: RPC gzip threshold & 48M add cap (H1) | 94 |
| `src/rpc/server/tests.rs` | Unit: RPC per-IP cap & 15s write timeout (H1) | 58 |
| `src/watchdir/{cache,dup}_tests.rs` | Unit: watchdir symlink/mtime cache (H1) & duplicate disposition | 110 |
| `tests/hardening_daemon.rs` | Integ: daemon hardening suite root (H3) | 16 |
| `tests/hardening_daemon/boot.rs` | Integ: boot load_torrents restore (H3) | 68 |
| `tests/hardening_daemon/rpc_access.rs` | Integ: RPC ACL, per-IP cap, OPTIONS, /64 auth (H3) | 109 |
| `tests/hardening_daemon/rpc_limits.rs` | Integ: RPC 48M add, depth/batch, gzip (H3) | 130 |
| `tests/hardening_daemon/sighup.rs` | Integ: SIGHUP 0-byte config & peer_port rebind (H3) | 86 |
| `tests/hardening_daemon/support.rs` | Integ: daemon hardening test harness helpers (H3) | 157 |
| `tests/hardening_daemon/watch.rs` | Integ: watchdir symlink & failed-file cache (H3) | 89 |
| `tests/timing_daemon.rs` | Integ: W3 watchdir replacement & RPC stall isolation | 144 |
| `tests/basic_daemon_rpc.rs` | Integ: basic RPC CORS, brute-force clamp, live settings | 290 |
| `tests/parity_rpc_acl.rs` | Integ: RPC auth lockout, ::1 IPv6 ACL & watchdir Busy retry | 238 |
| `tests/persona_reload_auth.rs` | Integ: SIGHUP re-applies RPC auth & whitelists | 97 |
| `tests/persona_unix_socket.rs` | Integ: stale unix RPC socket reclaimed | 75 |
| `tests/persona_watch_settings.rs` | Integ: watchdir symlink ingest & wrong-typed settings log warning | 179 |
| `tests/sweep_daemon.rs` | Integ: Step C SIGHUP coalesced ABF & log-flush sweep | 288 |
| `tests/hardening_daemon/memleak_daemon.rs` | Integ: AGY-05..07 timeout/watchdir leak guards | 286 |
| `src/{rpc/prescan,run_reload,watchdir_err}.rs` | RPC JSON prescan, SIGHUP reload & watchdir errors | 412 |
| `src/{healthcheck_config,rpc/gate/reply}.rs` | `--telemetry` config validation; `GET telemetry` reply (W2) | 279 |
| `tests/{telemetry,telemetry_gate,telemetry_support/*}.rs` | Integ: telemetry gate, no-store, schema v1, CLI | 672 |
| **Subtotal (`87` files)** | **`42` src + `19` unit + `26` integ (`4,386`L)** | **13,674** |

## 3. `xtask` (`16` src + `3` unit + `0` integ = `19` `.rs`, `3,310`L, `W0`, `W6`, `W8`)

| Path (`xtask/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/main.rs` | CLI (`check`, `check-dag`, `audit`, `tls-floor`, `sbom`, `image`, `tier`) | W0 | 130 |
| `src/check.rs` | Gate + `tier <t0\|t1\|t2\|t3> [--card <ID>] [--milestone <w0\|w2..w7>]` (`current_exe`) | W0 | 215 |
| `src/tier_t3.rs` | Bounded codec property runs, result aggregation, bench and optional soak | W8 | 200 |
| `src/lexer.rs` | Shared Rust lexer (strips comments/strings, emits tokens/paths; `W0-B1`) | W0 | 135 |
| `src/rules_lines.rs` | Enforce `<=300`L `.rs`, `<=300`L/`<=120`c `.md`, `31`-file non-Rust allowlist | W0 | 145 |
| `src/rules_dag.rs` | Enforce `13`-mod `ENGINE_RULES` DAG, `lib.rs` exports, `tr-codec` purity via `lexer` | W0 | 155 |
| `src/rules_safety.rs` | Enforce `forbid(unsafe)`, `fuzz/`, `clippy::disallowed_*`, `build.rs`, stubs | W0 | 195 |
| `src/check_dag.rs` | Validate `task-dag.json`: acyclic, `ENGINE_RULES`, `0` overlap, 100% partition | W0 | 155 |
| `src/audit.rs` | `audit`: dep allowlist, no `rt-multi-thread`, offline `cargo-deny`, cap, `vendor/` | W0 | 170 |
| `src/tls_floor.rs` | W0 probe (incl. `fuzz/`) + `amd64`/`arm64` QEMU `rustls-graviola` floor test | W0 | 195 |
| `src/check_tests.rs` | Unit: line/unsafe, clippy-allow-audit, "phase-a", build.rs, non-Rust, tier t3 fuzz | W0 | 165 |
| `src/rules_tests.rs` | Unit tests: `ENGINE_RULES` DAG, codec purity, `audit`, and `task-dag.json` | W0 | 180 |
| `src/audit_tests.rs` | Unit tests: manifest allowlist, weak/active optional metadata, unsafe count | W0 | 60 |
| `src/sbom.rs` | Offline CycloneDX 1.5 SBOM (`cargo metadata` + piped `dpkg-query`) + `--check` verify | W6 | 180 |
| `src/image.rs` | Multi-arch Docker build, `copy-sources.txt`->`source-hash`, `DT_NEEDED`, `dpkg-query` | W6 | 190 |
| `src/check_t2.rs` | Tier `t2` integration & Docker runner split (`check.rs`) | W0 | 114 |
| `src/{check_suites,tls_floor_probe,tier_t3_host}.rs` | Suite floors, TLS floor probe & host settle | W0/W8 | 726 |
| **Subtotal (`19` files)** | **`16` src (`2,905`L) + `3` unit (`405`L)** | **W0/W6/W8** | **3,310** |

## 4. `crates/tr-harness` (`68` src + `3` unit + `0` integ = `71` `.rs`, `14,404`L, `W7` & `W8`)

CLI adds W8 `soak`, `bench`, `real-torrent`; no `tracker`/`webseed`/`dhtlab`/`smoke` cmds (`swarm` covers them).

| Path (`crates/tr-harness/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `src/lib.rs` | QA harness crate root (`#![forbid(unsafe_code)]`), module exports | W7 | 65 |
| `src/main.rs` | QA harness binary entry | W7 | 65 |
| `src/cli.rs` | `difftest`, `rpc-diff`, `disk-compat`, `swarm`, `docker-smoke`, `privacy-netns`, W8 cmds | W7 | 130 |
| `src/cli_w8.rs` | Validated `soak`, `bench` and `real-torrent` options | W8 | 160 |
| `src/oracle.rs` | Non-mutating C++ 4.1.4 `RelWithDebInfo` oracle launcher (`--entrypoint`) | W7 | 185 |
| `src/udp_relay.rs` | Unprivileged userspace UDP drop/reorder/jitter relay (zero `CAP_NET_ADMIN`) | W7 | 215 |
| `src/rpc_diff.rs` | Dual-profile `2,944`-req RPC differential runner + `--inject-diff` gate | W7 | 220 |
| `src/rpc_diff_compare.rs` | Structural comparison, reviewed JSON pointer pairs and stale-rule detection | W7 | 300 |
| `src/rpc_diff_http.rs` | Bounded HTTP exchange, session retry and gzip decoding | W7 | 190 |
| `src/rpc_diff_live.rs` | Isolated Docker profile pairs, mounts and runner | W7 | 275 |
| `src/disk_compat.rs` | Bidirectional daemon disk matrix and lock contract | W7 | 300 |
| `src/disk_compat_compare.rs` | Structural snapshots and persisted state comparison | W7 | 255 |
| `src/disk_compat_docker.rs` | Isolated daemon staging, RPC, and shutdown | W7 | 285 |
| `src/disk_compat_fixtures.rs` | Prepared and cold fixtures, 0/40-node DHT persistence | W7 | 295 |
| `src/difftest.rs` | Deterministic interop driver and debug/release comparison | W7 | 260 |
| `src/difftest_lib.rs` | Library, constants, daemon CLI and RPC envelope contracts | W7 | 285 |
| `src/difftest_parsers.rs` | Four parser modes and embedded upstream assets | W7 | 225 |
| `src/difftest_peer.rs` | Eight peer modes and post-MSE wire equality | W7 | 300 |
| `src/swarm.rs` | `52`-scenario swarm runner + `hyper` `7`-method RPC client parity (`RUSTY_SHARED_DIR`) | W7 | 299 |
| `src/swarm_servers.rs` | In-process HTTP/UDP tracker, webseed, and DHT bootstrap fixtures | W7 | 256 |
| `src/swarm_matrix.rs` | Scenario topology, payload matrix and peer transport combinations | W7 | 256 |
| `src/swarm_rates.rs` | Seven download and upload rate modes with whole-tick measurement | W7 | 238 |
| `src/swarm_rpc.rs` | Hyper Tr4/Tr5 client, session retry, wire schemas, and route checks | W7 | 297 |
| `src/swarm_run_transfer.rs` | Daemon roles, completed payloads, digests, and discovery evidence | W7 | 295 |
| `src/swarm_runtime.rs` | Isolated Compose project, daemon lifecycle, and local worker staging | W7 | 291 |
| `src/swarm_storage.rs` | Move, rename, verify, remove, queue, watchdir, and blocklist cases | W7 | 234 |
| `src/swarm_storage_verify.rs` | Verify corruption & re-download helper | W7 | 46 |
| `src/swarm_tracker.rs` | HTTP tracker, peer source routes, scrape, and statistics | W7 | 300 |
| `src/swarm_tracker_udp.rs` | BEP 15 tracker and deterministic raw-datagram impairment | W7 | 229 |
| `src/swarm_dht.rs` | Twelve BEP 5 fixture nodes and bound announce statistics | W7 | 268 |
| `src/swarm_webseed.rs` | BEP 17/19 range responses and per-client statistics | W7 | 268 |
| `src/docker_smoke.rs` | Container smoke suite (Steps `1..9`, `1b`/`5b`/`5c`, `amd64`/`arm64`, `404` XSS) | W7 | 195 |
| `src/docker_smoke_settings.rs` | Settings env, authentication, and pinned-inode smoke checks (`CD-78`) | W7 | 220 |
| `src/docker_smoke_transfer.rs` | Isolated image transfer and in-process SHA-256 selftest (`CD-78`) | W7 | 290 |
| `src/privacy_netns.rs` | Docker CLI 2-net (`net-vpn`/`net-phys`) & `AF_PACKET` observer (0 netlink) | W7 | 220 |
| `src/privacy_netns_docker.rs` | Docker fixtures, worker staging, RPC control, and cleanup (`CD-78`) | W7 | 280 |
| `src/privacy_netns_http.rs` | Worker entry points and bounded HTTP probe (`CD-78`) | W7 | 165 |
| `src/privacy_netns_vectors.rs` | Privacy controls, route-loss observation, and OS checks (`CD-78`) | W7 | 300 |
| `src/privacy_stubs.rs` | `--stub-worker` `:53`/`:1080`/`:8080`, mcast/SSDP/NAT-PMP, probe (`cfg(test)`) | W7 | 175 |
| `src/netns_pcap.rs` | Pure-Rust Ethernet/IP/TCP/UDP frame decoder & `V1..V8` leak matcher | W7 | 185 |
| `src/udp_relay_tests.rs` | Unit tests for deterministic PRNG drop/reorder replay | W7 | 150 |
| `src/rpc_diff_tests.rs` | Unit tests for JSON normalizer & exact pointer allowlist (no wildcard pointers) | W7 | 195 |
| `src/netns_pcap_tests.rs` | Unit tests for `V1..V8` leak detection & `AF_PACKET` frame parsing | W7 | 165 |
| `src/soak.rs` | `24h` in-process `tr-engine` soak (`UdpMode::Relay`, `100` tor, `200` peer, `16` RPC) | W8 | 210 |
| `src/bench.rs` | `amd64`/`arm64` 7-run bench vs C++ 4.1.4 & `port` (RSS, CPU, DH768, stop) | W8 | 210 |
| `src/real_torrent.rs` | Manual user-only Sintel `129.3M` download & per-file SHA-256 parity | W8 | 145 |
| `src/real_torrent_live.rs` | Manual daemon comparison and local fixture webseed | W8 | 300 |
| `src/bench_proc.rs` | Docker lifecycle and Linux process metrics for benchmark runs | W8 | 300 |
| `src/bench_live.rs` | Native daemon benchmark scenarios, workload and RPC rates | W8 | 300 |
| `src/soak_workload.rs` | Bounded in-process transfer workload and soak accounting | W8 | 300 |
| `src/soak_relay.rs` | Local UDP fixture traffic and seeded relay rotation | W8 | 225 |
| `src/bench_peers.rs` | Private torrent setup, two reference seeders and tracker lifecycle | W8 | 300 |
| `src/bench_tracker.rs` | Native private tracker worker and Docker staging | W8 | 200 |
| `src/docker_util.rs` | Shared Docker CLI invocation and cleanup helpers | W7 | 95 |
| `src/rpc_diff_pool.rs` | Concurrent HTTP client pool for `rpc-diff` | W7 | 101 |
| `src/disk_compat_{platform,pool}.rs` | Cross-arch platform probe & container pool (`disk_compat`) | W7 | 172 |
| `src/swarm_{batch,data,ops,teardown,transfer_exec}.rs` | Swarm batching, data, ops, teardown, exec | W7 | 467 |
| `src/swarm_{pool,pool_job,runtime_util}.rs` | Swarm container pool, job runner & runtime helpers | W7 | 387 |
| `src/swarm_rate_{peers,sample}.rs` | Multi-peer rate harness & per-tick rate sampler | W7 | 168 |
| `src/{rpc_diff_norm,soak_validate,privacy_netns_{route,vectors_strict}}.rs` | Diff/soak/netns splits | W7/W8 | 697 |
| **Subtotal (`71` files)** | **`68` src (`13,894`L) + `3` unit (`510`L)** | **W7/W8** | **14,404** |

## 5. `fuzz/` (`tr-fuzz`, `13` `.rs`, `785`L, `W8`, excluded `edition = "2021"`)

| Path (`fuzz/...`) | Responsibility | Wave | LOC |
|---|---|---|---:|
| `fuzz_targets/bencode.rs` | Fuzz `tr_codec::bencode` decode/encode round-trip | W8 | 55 |
| `fuzz_targets/metainfo.rs` | Fuzz `.torrent` parser, subpath sanitize, and makemeta | W8 | 65 |
| `fuzz_targets/magnet.rs` | Fuzz magnet URI and BEP 9 metadata codecs | W8 | 55 |
| `fuzz_targets/resume.rs` | Fuzz `.resume` decoder and corrupt-field migration | W8 | 60 |
| `fuzz_targets/json_rpc.rs` | Fuzz JSON-RPC 2.0 single/batch/state JSON codecs | W8 | 65 |
| `fuzz_targets/compat.rs` | Fuzz Tr4 <-> Tr5 key/value translator | W8 | 65 |
| `fuzz_targets/bt_wire.rs` | Fuzz BitTorrent peer wire frame codec | W8 | 60 |
| `fuzz_targets/ltep.rs` | Fuzz LTEP handshake, `ut_pex`, and `ut_metadata` codecs | W8 | 65 |
| `fuzz_targets/tracker_udp.rs` | Fuzz BEP 15 UDP tracker packet decoder | W8 | 55 |
| `fuzz_targets/dht_msg.rs` | Fuzz BEP 5/32 DHT KRPC message codec | W8 | 60 |
| `fuzz_targets/blocklist.rs` | Fuzz blocklist `.bin` v3 and text range parsers | W8 | 55 |
| `fuzz_targets/clients.rs` | Fuzz 20-byte peer-ID client identification | W8 | 50 |
| `fuzz_targets/wildmat_url.rs` | Fuzz `wildmat`, `tzif`, `psl`, `upnp_xml`, and `url` parsers | W8 | 75 |
| **Subtotal (`13` files)** | **`13` fuzz targets (`edition = "2021"`, excluded workspace)** | **W8** | **785** |
