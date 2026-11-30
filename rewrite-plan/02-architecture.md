# 02. Workspace Architecture & Crate Boundaries

Pure-Rust `transmission-daemon 4.1.4` uses an acyclic `5+1` workspace topology (`edition = "2024"`,
`rust-version = "1.89"`, `resolver = "2"`; `fuzz/` excluded with `edition = "2021"`). For `.rs`
manifests and the `258`-file / `44,940`L rollup, see [tree-codec-app.md](02-architecture/tree-codec-app.md)
and [tree-engine.md](02-architecture/tree-engine.md).

## Sub-Document Index

- [tree-codec-app.md](02-architecture/tree-codec-app.md) — **SSOT**: `.rs` manifest & LOC for `tr-codec`,
  `transmission-daemon`, `xtask`, `tr-harness`, `fuzz/`, plus `>300`L split rule.
- [tree-engine.md](02-architecture/tree-engine.md) — **SSOT**: `.rs` manifest & LOC for `tr-engine` (`118`
  `.rs` / `21,880`L) + Grand Workspace Rollup (`258` `.rs` / `44,940`L).
- [concurrency-storage.md](02-architecture/concurrency-storage.md) — `current_thread` + `DiskPool(3)` /
  `DnsProcPool(2)`, `<=8.0s` stop, `openat`, `F_OFD_SETLK` (`ConfigLock`), `FileExt`, `.move.pending`,
  `quotactl`.
- [seams-errors-logs.md](02-architecture/seams-errors-logs.md) — Concrete `EngineSeams` (`0` generics),
  `thiserror` enums, single `LogRing` (`log::Log`), `A05-B11`, `tracker_log_name`, newtypes.
- [rpc-daemon.md](02-architecture/rpc-daemon.md) — `hyper` + `unix:` (`A05-B12`), 5-stage gate (`301`,
  `404` XSS, `A12-B8`, IPv4-mapped ACL, `4096` LRU), `47+4` CLI, `entrypoint`, `--healthcheck`, `inotify`.
- [privacy-hardening.md](02-architecture/privacy-hardening.md) — **SSOT**: `UpstreamCompat` vs `VpnStrict`
  behind `rusty-vpn-sidecar`, DNS/UDP-proxy/symlink rules, `4` CLI + `4` env vars, `cap_drop: [ALL]`.
- [enforcement-budgets.md](02-architecture/enforcement-budgets.md) — **SSOT**: `xtask` (`7` cmds, `12` rules,
  `clippy.toml` allowlist), `<=300`L/`<=120`c checks, RSS (`12`/`44`/`66 MiB`), `<=346` FDs, zero-copy.

## 2.1 Crate Granularity Evaluation (`>=2` Callers or Safety/Test Boundary)

| Candidate Topology | Verdict | Rationale (`>=2` Callers or Safety/Test Boundary) |
|---|---|---|
| `1` crate (`daemon` only) | **Rejected** | Couples pure codecs to `tokio`/`hyper`/`nix` and `fuzz/`. |
| `2` product (`tr-codec` + `daemon`) | **Rejected** | Forces `tr-harness` onto CLI/HTTP/RPC binary plumbing. |
| `3` product (`codec`/`engine`/`daemon`) | **Chosen** | `tr-codec` (`4` callers) sync; `tr-engine` (`2`) engine. |
| `13` micro-crates (early drafts) | **Rejected** | `Cargo.toml` drift & `From`/`dyn` bloat; `ENGINE_RULES` layers. |
| `xtask` + `tr-harness` (+ `fuzz/`) | **Chosen** | `xtask` (<1s target, `W0-C1`); `tr-harness` QA; `fuzz/` excluded. |

Details: `tr-codec` (`crates/tr-codec`) has `4` callers (`tr-engine`, `transmission-daemon`, `tr-harness`,
`tr-fuzz`). `tr-engine` (`crates/tr-engine`) has `2` workspace callers (`transmission-daemon`, `tr-harness`).
`xtask`'s `<1s` CI target is measured at `W0-C1`. `W0-A1` places `[workspace] exclude = ["fuzz"]` in root
`Cargo.toml`, while `fuzz/Cargo.toml` activates in `W8-A1` (`W0-B5` pre-vendors `fuzz/` and creates
`fuzz/Cargo.lock` via a transient probe) because `libfuzzer-sys` links C++ libFuzzer (`cc`) on nightly.
See [04-dependencies.md](04-dependencies.md) and [task-dag.md](05-waves/task-dag.md).

## 2.2 Acyclic `5+1` Workspace Crate DAG & Roles

```text
  xtask (publish=false, serde_json only)        tr-fuzz (fuzz/, excluded, ed=2021) -> tr-codec
                                                                                          ^
  transmission-daemon -> tr-engine -------------------------------------------------------+
         |                                           ^
         +-------------------------------------------+-- tr-harness (publish=false)
```

- **`tr-codec`** (`crates/tr-codec`, product lib): Workspace deps: *(none)*. Pure sync codecs; **0** `tokio`,
  `std::fs`, `std::net`, `std::thread`, or `nix`.
- **`tr-engine`** (`crates/tr-engine`, product lib): Workspace deps: `tr-codec`. Single-owner actor, single
  `LogRing`, disk confinement, net/TLS/proxy, discovery, peer/MSE/uTP, views. `lib.rs` declares all `13`
  `ENGINE_RULES` modules as `#[doc(hidden)] pub mod <name>;` (plus `pub mod` submodules), registered by
  each wave's Phase-A card (`W2-A1` `#1..#6, #8, #9`; `W3-A1` `#7, #10`; `W4-A1` `#11`; `W5-A1` `#12, #13`).
  `W2-A1` holds the full `tr-engine/Cargo.toml` dependency list upfront so `W3..W5` never edit `Cargo.toml`.
- **`transmission-daemon`** (`crates/transmission-daemon`, product bin+lib): Workspace deps: `tr-engine`,
  `tr-codec`. CLI (`47+4`), `entrypoint`, `--healthcheck`, signals, `inotify` watchdir, `hyper` RPC (`24`
  methods); `src/lib.rs` registers incrementally without `E0583` pre-declarations (`W6-A1`: `{cli, rpc}`; `W6-B3`:
  adds `{entrypoint, healthcheck, #[doc(hidden)] config_load}`; `W6-B5`: adds
  `#[doc(hidden)] {signals, watchdir, run}`).
- **`xtask`** (`xtask`, dev bin, `publish = false`): Workspace deps: *(none)* (`serde_json` only). `7` cmds:
  `check`, `check-dag`, `audit`, `tls-floor`, `sbom [--check]`, `image`,
  `tier <t0|t1|t2|t3> [--card <ID>] [--milestone <w0|w2..w7>] [--port-image <ref>|--waive-port-bench]`
  (default `rusty-transmission/port:ab9000611`).
- **`tr-harness`** (`crates/tr-harness`, dev bin+lib, `publish = false`): Workspace deps: `tr-codec`,
  `tr-engine`. Oracle runner, `difftest`, dual-profile `rpc-diff`/`disk-compat`, `swarm` (covers
  tracker/webseed/dhtlab — no separate `tracker`/`webseed`/`dhtlab`/`smoke` cmds), `docker-smoke`,
  `privacy-netns`, `soak`, `bench`, user `real-torrent`.
- **`tr-fuzz`** (`fuzz/`, excluded, `publish = false`, `edition = "2021"`): Path dep `tr-codec`. `13` targets.

Each wave registers only already-present modules in `lib.rs` (`W2..W5` Phase-A cards; `W6-A1`/`B3`/`B5` incrementally
in `W6`), using `#[doc(hidden)] pub mod` surfaces so intermediate `W2..W6` wave builds pass `--all-targets -D warnings`
with zero `#[allow(dead_code)]` and zero stubs (see [task-dag.md](05-waves/task-dag.md)). That choice carries **two**
explicit costs: (1) `pub` items remain Rust-accessible to workspace callers unless enforced by `xtask check`
`engine-boundary` (without it, external callers could compile against internal modules); and (2) `rustdoc` only hides
docs rather than emitting compiler privacy errors (`E0446`), requiring `engine-boundary` enforcement to prevent
accidental coupling to internal layout.

## 2.3 `tr-engine` `13`-Module `ENGINE_RULES` DAG

Putting **`discovery`** (`#10`) strictly before **`peer`** (`#11`) eliminates any forward exception for
`peer -> discovery::blocklist`. Every module may import `std`, `tr_codec`, `crate::error`, and `crate::log`.
`super::super::` is banned, and `lib.rs` holds module declarations and re-exports only.

| # | Module | Wave | Allowed `crate::` Imports (`+ error, log`) | `tokio` Allowed (`spawner` sole spawn site) |
|---:|---|---|---|---|
| 1 | `error` | W2 | *(none)* | No |
| 2 | `log` | W2 | *(none)* (`LogRing` impls `log::Log`) | No |
| 3 | `seams` | W2 | *(none)* (`mod.rs`, `privacy.rs`) | No |
| 4 | `stats` | W2 | `seams` | No |
| 5 | `spawner` | W2 | `seams` | **Sole** `tokio::spawn`/`JoinSet`/`spawn_blocking` site |
| 6 | `disk` | W2 | `seams, stats, spawner` | `mpsc`/`oneshot` to `DiskPool(3)` only |
| 8 | `bandwidth` | W2 | `seams, stats` | No |
| 9 | `torrent` | W2 | `seams, stats, disk, bandwidth` (`limits`: `bandwidth` only) | No |
| 7 | `net` | W3 | `seams, spawner` | `net` sockets, timers, `sync` |
| 10 | `discovery` | W3 | `seams, stats, spawner, disk, net` | Timers, sockets, channels (spawns via `spawner`) |
| 11 | `peer` | W4 | `seams, stats, spawner, disk, net, bandwidth, torrent, discovery::blocklist` | See note below |
| 12 | `view` | W5 | `seams, stats, bandwidth, torrent, discovery, peer` | No |
| 13 | `session` | W5 | All modules (`#1..#12`) | `session/{actor,init,shutdown,timers,listeners,scripts}` |

- **`peer` (`#11`) isolation**: `tokio` allowed only in `peer::{io, handshake/*, wire/*, utp/mux, webseed}`;
  `peer::utp` imports `seams, net` only (plus `std, tr_codec, error, log`).
- **`spawner` (`#5`)**: sole `tokio::spawn`/`JoinSet` + `DiskPool(3)`/`DnsProcPool(2)` `spawn_blocking` site.

## 2.4 Exact Public Crate APIs

### `tr-codec` (`crates/tr-codec`)

- Primitives & errors: `CodecError`, `InfoHash([u8;20])`, `InfoHashV2([u8;32])`, `PeerId`, `SocketAddr4/6`,
  `CompactAddr`, `IpCidr`, `Bitfield`, `BlockInfo`.
- Leaf parsers & schemas: `wildmat::matches`, `psl::registrable_domain`, `tzif::LocalZone`, `url::{Url,
  tracker_log_name}`, `gzip::{decode_capped, encode, crc32_ieee}`, `upnp_xml::parse_igd`,
  `settings_schema::SettingsSchema`, `rpc_types`.
- Wire, crypto & formats: `bencode::{BencValue, decode, decode_prefix, encode}`, `json::{parse_rpc,
  encode_rpc, state_files}`, `compat::{Style, convert_incoming, convert_outgoing, convert_jsonrpc}`,
  `crypto::{sha1_digest, sha256_digest, ssha1, rc4, crc32c, Xoshiro256}` + `crypto::dh768` (inline `pub mod dh768`
  inside `crates/tr-codec/src/crypto/mod.rs`),
  `metainfo::{TorrentMetainfo, parse_torrent, parse_magnet, makemeta, sanitize_subpath}`, `resume::{ResumeData,
  decode, encode}`, `blocklist::{Range, parse_v3, parse_text, lookup}`, `clients::identify_peer`, `wire::{bt_msg,
  ltep, handshake_frame, tracker_dht}`.

### `tr-engine` (`crates/tr-engine`)

- Core types (see [seams-errors-logs.md](02-architecture/seams-errors-logs.md)): `VERSION = "4.1.4 (0)"`,
  `PrivacyProfile::{UpstreamCompat, VpnStrict}`, `StorageRoots`, `ConfigLock`, `EngineConfig`, `EngineSeams` (`0`
  generics), `LogRing`, `EngineError`, `TorrentError`.
- Lifecycle: `tr_engine::{ConfigLock, acquire_config_lock, recover_settings_backup, write_settings_atomic}`,
  `Engine::start(cfg, seams, lock) -> Result<Engine, EngineError>`, `Engine::handle() -> EngineHandle`,
  `Engine::events()`, `Engine::died()`, `Engine::close(deadline) -> (CloseReport, ConfigLock)` (see
  [concurrency-storage.md](02-architecture/concurrency-storage.md) §5.2).
- `EngineHandle` (`20` bounded `mpsc(64)` async commands):
  - Torrents (`8`): `load_torrents`, `torrent_add`, `torrent_get`, `torrent_set`, `torrent_action`,
    `torrent_remove`, `torrent_set_location`, `torrent_rename_path`.
  - Session & groups (`5`): `session_get`, `session_set`, `session_stats`, `group_get`, `group_set`.
  - Ops, config & state (`7`): `blocklist_update`, `port_test`, `free_space`, `reload`, `settings`,
    `save_state`, `drain_log`.

### `transmission-daemon` (`crates/transmission-daemon`)

- Entry & subcommands (see [rpc-daemon.md](02-architecture/rpc-daemon.md)): `DaemonApp::run(argv, env) ->
  ExitCode`, `cli::parse(&[OsString]) -> Result<CliArgs, DaemonError>`, `entrypoint::prepare(args, config_dir,
  env) -> Result<EntryAction, DaemonError>`, `healthcheck::probe(config_dir, env) -> Result<ProbeOutcome,
  DaemonError>`.
- HTTP/JSON-RPC server: `rpc::{serve, RpcServer, RpcSettings, RpcError}`.

## 2.5 Cross-Card Signatures & `24 -> 20` Command Map

Concrete signatures pinning cross-wave interfaces (matching [tree-codec-app.md](02-architecture/tree-codec-app.md)
and [tree-engine.md](02-architecture/tree-engine.md)):

- **`tr_codec::settings_schema::SettingsSchema`**:
  - `pub fn canonical() -> &'static Self`
  - `pub fn lookup(&self, key: &str) -> Option<&SettingSpec>`
  - `pub fn validate_env(&self, key: &str, raw: &str) -> Result<(&'static str, Value), CodecError>`
- **`tr_codec::compat` (`Style::{Tr4, Tr5}`)**:
  - `pub fn convert_incoming(val: &mut Value, style: Style)`
  - `pub fn convert_outgoing(val: &mut Value, style: Style)`
  - `pub fn convert_jsonrpc(env: Value, style: Style) -> Result<Value, CodecError>`
- **`tr_codec::crypto::dh768::Dh768` (inline `pub mod dh768` inside `crates/tr-codec/src/crypto/mod.rs`)**:
  - `pub fn from_private(priv_key: [u8; 20]) -> Self`
  - `pub fn public_key(&self) -> [u8; 96]`
  - `pub fn shared_secret(&self, peer_pub: &[u8; 96]) -> Result<[u8; 96], CodecError>`
  - `pub fn session_keys(secret: &[u8; 96], ih: &InfoHash) -> ([u8; 20], [u8; 20])`
- **`tr_engine::discovery::dht::{DhtConfig, DhtHandle}`**:
  - `pub struct DhtConfig { pub port: Port, pub bootstrap_file: PathBuf, pub bootstrap_host: String,`
    `pub max_nodes: usize, pub state_dir: ConfinedDir, pub v4_enabled: bool, pub v6_enabled: bool }`
  - `pub fn start(cfg: DhtConfig, seams: &EngineSeams, udp: UdpTx, peers_tx: mpsc::Sender<DhtEvent>)`
    `-> Result<Self, EngineError>`
  - `pub fn handle_packet(&self, src: SocketAddr, buf: &[u8])`
  - `pub fn announce(&self, ih: InfoHash, port: Port)`
  - `pub fn add_node(&self, addr: SocketAddr)`
  - `pub fn shutdown_save(&self, dir: &ConfinedDir, write_dat: bool) -> Result<bool, EngineError>`
- **`transmission_daemon::rpc::methods::MethodCtx`**:
  - `pub struct MethodCtx { pub engine: EngineHandle, pub profile: PrivacyProfile, pub roots: StorageRoots,`
    `pub allow_scripts: bool, pub hook_root: Option<PathBuf>, pub close_tx: mpsc::Sender<()> }`
  - `pub async fn dispatch(method: &str, params: Value, ctx: &MethodCtx) -> Result<Value, RpcError>`

Exact **`24` RPC methods -> `20` `EngineHandle` commands** mapping:

| RPC Method Group (`24`) | `EngineHandle` Cmd (`20`) | Mapping Rule |
|---|---|---|
| `free_space`, `group_{get,set}`, `session_{get,set,stats}`, | `14` matching cmds | `1:1` direct RPC-to-engine cmd |
| `torrent_{get,remove,set,set_location,add,rename_path}`, | *(same `14` names)* | *(same `1:1` dispatch)* |
| `blocklist_update`, `port_test` | *(same `14` names)* | *(same `1:1` dispatch)* |
| `torrent_{start,start_now,stop,verify,reannounce}`, | `torrent_action` | `9` -> `torrent_action(ids, TorrentAction)` |
| `queue_move_{top,up,down,bottom}` | *(same `torrent_action`)* | *(part of the `9` folded methods)* |
| `session_close` (`1`) | *(none — `DaemonApp`)* | Signals `close_tx` -> `Engine::close` |
| *(daemon-internal only, `0` RPC)* | `load_torrents`, `reload`, | `5` daemon-internal engine commands |
| *(daemon-internal only)* | `settings`, `save_state`, `drain_log` | (`14 + 1 + 5 = 20` cmds; `14 + 9 + 1 = 24`) |
