# Seams, Error Hierarchy, Logging & Type Safety

Defines the concrete non-generic `EngineSeams`, typed `thiserror` errors, single `LogRing`, local `TZ` injection,
and parse-don't-validate newtypes across `tr-codec`, `tr-engine`, and `transmission-daemon`. See
[architecture overview](../02-architecture.md) for crate boundaries,
[`concurrency-storage.md`](./concurrency-storage.md) for `SessionActor`/`DiskPool`/`ConfigLock`, and
[`privacy-hardening.md`](./privacy-hardening.md) for `PrivacyProfile`.

---

## 1. Concrete Non-Generic `EngineSeams` (`0` Type Parameters)

`crates/tr-engine/src/seams/mod.rs` defines a concrete struct `EngineSeams` with **`0` type parameters**. Every seam
variant serves `>=2` callers (production `transmission-daemon` + `tr-engine` / `tr-harness` tests):

- **`ClockMode::{System, Manual(ManualClock)}`**: Production uses `System`; unit/actor tests use `Manual` for
  deterministic reactor, choke, announcer, and turtle-schedule timing without `tokio::time::sleep`.
- **`RngMode::{Os, Seeded(u64)}`**: Uses `tr_codec::crypto::Xoshiro256` (`xoshiro256**`) when seeded for
  deterministic peer IDs, MSE DH keys/padding (`tr_codec::wire::handshake_frame` owns `PadA..D` codec framing with
  `PadA`/`PadB` sent `0..=511` bytes and `PadC`/`PadD` sent `0` bytes; `tr_engine::peer::handshake::mse` checks socket
  `read_buffer_size()` `usize<=512` before `u16` framing per `upstream/libtransmission/handshake.h:145-148,241-252`,
  `UB-handshake-101/102`), DHT IDs, and random ports.
- **`EnvMode::{Process, Fixed(BTreeMap<OsString, OsString>)}`**: Isolates `TZ`, `CURL_CA_BUNDLE`, and `TR_*`
  lookups in tests without mutating global process environment state.
- **`HookMode::{Exec, DryRun(HookRecorder)}`**: `Exec` runs hooks via `DnsProcPool(2)`; `DryRun` records `env_clear()`
  and allowlisted variables in tests without spawning OS child processes.
- **`UdpMode::{Kernel, Relay(SocketAddr)}`**: `tr-harness soak` runs `tr-engine` in-process over `UdpMode::Relay`
  (`udp_relay.rs`) for deterministic drop/reorder/jitter, whereas `docker/swarm` launches `transmission-daemon`
  binaries with real `Kernel` UDP sockets.

### `Clone` Newtypes Confining `Arc` & Local `TZ` Injection

- **Strict `Arc` encapsulation (`5` files)**: `LogRing`, `ManualClock`, `HookRecorder`, `SharedFd(Arc<File>)`,
  `SharedTlsConfig(Arc<ClientConfig>)`, and `SharedGate(Arc<Mutex<GateState>>)` are `Clone` newtypes encapsulating `Arc`
  strictly inside `4` `tr-engine` files (`tr-engine/src/log.rs`, `seams/mod.rs`, `disk/open_files.rs`, `net/tls.rs`)
  plus `crates/transmission-daemon/src/rpc/gate.rs`. Callers and tests never import or write `std::sync::Arc`
  (enforced by `clippy.toml` + `xtask check` `clippy-allow-audit`; see
  [enforcement-budgets.md](./enforcement-budgets.md)).
- **Local `TZ` injection**: Pure-Rust `tr-codec::{tzif, tzif_posix}` resolves `LocalZone` offsets via `EnvMode`
  with zero global `TZ` mutation, matching the only `3` upstream sites: `upstream/libtransmission/log.cc:211`,
  `session-alt-speeds.cc:82`, and `torrent.cc:416`.

### Dropped Abstractions (`<2` Callers or Generic Bloat)

- **Generic `EngineSeams<C, U, H>` & trait hierarchy**: Dropped `Clock`, `RngSource`, `EnvSource`, `FsSeam`,
  `UdpTransport`, `HookRunner`, and `PieceHashes` traits to eliminate monomorphization bloat and viral bounds.
- **`VerifyMode::TestScripted`**: Dropped; verification tests run real SHA-1 hashing inside `/tmp` `ConfinedDir`.

---

## 2. Typed `thiserror` Error Model & Zero-Panic Invariants

All errors derive `thiserror 2.0.21` (`default-features = false`), propagate explicitly via `Result`, and ban panics:

- **`CodecError`** (`tr-codec/src/error.rs`): `Truncated`, `Invalid`, `TooDeep`, `TooLarge`, `Unsupported`.
- **`EngineError`** (`tr-engine/src/error.rs`): `ConfigLockContended`, `ConfigCorrupt`, `PrivacyBlocked`,
  `TlsCpuFloor`, `PathEscape`, `InvalidUrl`, `ProxyRejected`, `Io`, `Codec(#[from] CodecError)`.
- **`TorrentError`** (`tr-engine/src/error.rs`): `Duplicate`, `NotFound`, `UnsupportedUrlScheme`, `Storage`,
  `VerifyAborted`, `RelocateFailed`, `InvalidState`.
- **`DaemonError`** (`transmission-daemon/src/lib.rs`, exported in `W6-A1` for `cli`, `entrypoint`, `healthcheck`,
  `run`): `Cli`, `UidGidMismatch`, `ConfigUnwritable`, `BindFailed`, `HealthcheckFailed`, `Engine(#[from] EngineError)`.
- **`RpcError`** (`transmission-daemon/src/rpc/methods/mod.rs`): JSON-RPC `-32700`..`-32603`, HTTP
  `400/401/403/409/413/421/431/503`, and `UnsupportedUrlScheme` mapped to RPC error code `8`.
- **Zero-panic enforcement**: `[workspace.lints.rust] unsafe_code = "forbid"`, `#![forbid(unsafe_code)]` on every
  workspace crate/test root, and `[workspace.lints.clippy]` denying `unwrap_used`, `expect_used`, `panic`,
  `unreachable`, `todo`, `unimplemented`, and `indexing_slicing`.

---

## 3. Single `LogRing` (`tr-engine/src/log.rs`) & Redaction

- **Single `log::Log` sink**: `LogRing` (`crates/tr-engine/src/log.rs`) implements `log::Log` directly, formats
  millisecond timestamps via `tr_codec::tzif::LocalZone` (`{0:%FT%R:}{1:%S}{0:%z}`, matching
  `upstream/libtransmission/log.cc:207-214`), and holds a `10,000`-entry ring (`TrLogMaxQueueLength = 10000U`,
  `upstream/libtransmission/log.h:71`, `log.cc:134-141`), shared via `Engine::log_ring() -> LogRing`. There is **no**
  `transmission-daemon/src/log.rs`.
- **Control-char stripping/escaping**: Strips or escapes `\r`, `\n`, `\x00..=\x1f`, `\x7f`, and ANSI escapes from
  peer strings, torrent names, paths, and tracker messages before ring insertion or output.
- **Salted password suppression (`A05-B11`)**: Never logs plaintext RPC passwords, `Authorization`/`Cookie` headers,
  or salted RPC password digests. Transmission's salted format is `{<40-hex><salt>}`—literal `{` + 40 lowercase hex
  chars of `SHA-1(plaintext || salt)` + variable-length `salt` (8 chars from `0-9a-zA-Z./` on new writes; accepts any
  salt length `>= 0` on verify per `upstream/libtransmission/crypto-utils.cc:46-99`,
  `tests/libtransmission/crypto-test.cc:174-175`, and `port:crates/libtransmission/src/crypto_utils.rs:666-682`).
  Suppressing the digest fixes `upstream/libtransmission/rpc-server.cc:944` (matching
  `port:crates/libtransmission/src/rpc_server.rs:2567`).
- **Peer-ID masking boundary**: `LogRing` does **not** mask peer IDs; 12-char random peer-ID masking (keeping the
  `-TR4140-` prefix) lives solely in the `tr-harness` normalizer, NOT in product `LogRing`. Product `LogRing`
  sanitizes control characters, salted passwords `{<40-hex><salt>}`, `Authorization`/`Cookie` headers, and
  `tracker_log_name` passkeys/userinfo only.
- **`tracker_log_name` (`tr-codec/src/url.rs`)**: Strips `userinfo`, `?query` (passkeys), and `#fragment` from
  tracker URLs—**including malformed tracker URLs**, fixing `upstream/libtransmission/web-utils.cc:440-449`, which
  returned the raw unredacted string on parse failure.

---

## 4. Parse-Don't-Validate Newtypes & Typestates

Untrusted inputs convert once at parse/init boundaries into validated witness types accepted by internal APIs:

| Type | Crate | Witness Invariant |
|---|---|---|
| `InfoHash([u8; 20])` | `tr-codec` | Validated from `40`-hex, `32`-base32, or `20`-byte digest |
| `InfoHashV2([u8; 32])` | `tr-codec` | Validated `btmh` SHA-256 multihash (`1220` + 64 hex) |
| `PeerId([u8; 20])` | `tr-codec` | `-TR4140-` prefix + `12` mod-36 characters (`RngMode`) |
| `IpCidr` | `tr-codec` | `~40`L `std` CIDR type shared by `blocklist` and `net::ssrf` |
| `ConfinedDir(OwnedFd)` | `tr-engine` | `O_DIRECTORY \| O_CLOEXEC`; `VpnStrict` `O_NOFOLLOW`, no `nlink` on dirs |
| `ValidatedRootPath` | `tr-engine` | Path/dir inside startup `StorageRoots` (`VpnStrict` add/loc/free/`session_set`) |
| `AllowedUrl` | `tr-engine` | Enforces `ValidChars` + valid scheme + post-DNS pinned `SocketAddr` + hop count |
| `BoundedBody` | `tr-codec` | Capped bytes: `<=32 MiB` RPC, `<=64 MiB` HTTP, `<=256 MiB` blocklist gunzip |
| `Port(NonZeroU16)` | `tr-codec` | Non-zero TCP/UDP port for binds, trackers, DHT, and portmap |
| `ConfigLock(OwnedFd)` | `tr-engine` | Exclusive `F_OFD_SETLK` witness passed to `Engine::start` |
| `TorrentState` | `tr-engine` | Typestate: `Stopped \| Queued \| Verifying \| Running \| Relocating(MoveJournal)` |
| `Style` | `tr-codec` | `Style::{Tr4, Tr5}` RPC/settings dialect translation witness |
| `PrivacyProfile` | `tr-engine` | `UpstreamCompat` (default) vs `VpnStrict` engine & RPC policy witness |

- **`ValidatedRootPath` (`VpnStrict` `DIFF-60..63`)**: Confines `AddSource::Path`, `torrent_add.download_dir` across all
  `AddSource` variants (`Metainfo`/`Magnet`/`Url`/`Path`), `set_location`, `free_space`, and
  `session_set.{download_dir, incomplete_dir}` inside immutable startup `StorageRoots` (`[download, incomplete, watch]`
  + `TR_ALLOWED_FILE_ROOTS`), blocking `/config` writes or escapes.
- **`AllowedUrl` validation (`tr-codec/src/url.rs` + `tr-engine/src/net/ssrf.rs`)**: Enforces
  `upstream/libtransmission/web-utils.cc:200-215` `ValidChars` (RFC 2396 + ``<>#%<"`` + ``{}|\^[]` ``),
  pre-validated scheme (`http`/`https`/`udp` per context; rejects `ftp`/`sftp`), post-DNS pinned `SocketAddr`, and
  `<=10` redirect hop counter.
- **`TorrentState` + `MoveJournal`**: `Relocating(MoveJournal)` carries the `<infohash>.move.pending` relocation
  journal so a relocating or verifying torrent cannot concurrently mutate open FDs or run peer I/O.
