# Container Image & `rusty-transmission-rpc` Contracts (SSOT)

Single-source specification of the `port:docker/daemon/` container contract (verified against `port` @ `ab9000611`)
and the external `rusty-transmission-rpc` client contract (verified in `rusty-shared/crates/transmission-rpc/`).
Privacy hardening differences (`VpnStrict`) live in [privacy-hardening.md](../02-architecture/privacy-hardening.md);
deliberate behavioral deltas (`DIFF-01..DIFF-77`) live in [deltas-and-bugs.md](deltas-and-bugs.md).

---

## 1. Docker Image & Runtime Contract (`port:docker/daemon/`)

### 1.1 Build Stages, Base Images & Non-Root Identity
- **Builder (`Dockerfile`):** `FROM rust:1.100.0-trixie AS builder`; offline vendored build (`--locked --offline`)
  using `Cargo.toml`, `Cargo.lock`, `.cargo/config.toml`, `vendor/`, `crates/`, and `xtask/`.
  - `Dockerfile.dockerignore` retains `xtask/{Cargo.toml,src/main.rs}` and
    `crates/tr-harness/{Cargo.toml,src/main.rs,src/lib.rs}` in W7+ (implicit target discovery) so root
    `Cargo.toml`/`Cargo.lock` resolves offline in W6 and W7+.
- **Runtime (`Dockerfile`):** `FROM debian:trixie-slim`, `ARG UID=1000`, `ARG GID=1000`:
  - `groupadd --gid "$GID" transmission` and
    `useradd --uid "$UID" --gid "$GID" --no-create-home --home-dir /config --shell /usr/sbin/nologin transmission`.
  - Runs as `USER $UID:$GID` (never starts as root). `compose.yaml` inherits `USER 1000:1000` with no `user:` field.
  - Keeps `tzdata` and `ca-certificates` (providing `/etc/ssl/certs/ca-certificates.crt` plus `/bin/sh` for `#!/bin/sh`
    user hook scripts per `Q-05`/`F-15`); drops `libcurl4t64`, `libssl3t64`, and `jq`.
  - **`PUID`/`PGID` guard (`entrypoint`):** linuxserver-style `PUID`/`PGID` remapping is **not supported**. If either is
    non-empty and differs from `nix` `getuid`/`getgid`, entrypoint **exits `1`** instructing
    `docker run --user <uid>:<gid>` (or `user:` in compose). Equal `PUID`/`PGID` values are accepted.
  - **`/config` check:** `/config` must exist as a directory writable by the running UID/GID, else **exit `1`**.

### 1.2 Ports, Volumes, Environment & PID 1 (`compose.yaml` & `Dockerfile`)
- **Ports:** `EXPOSE 9091/tcp 51413/tcp 51413/udp`. Compose maps `"127.0.0.1:9091:9091"` (loopback-only RPC default),
  `"51413:51413/tcp"`, and `"51413:51413/udp"`.
- **Volumes:** `VOLUME ["/config", "/downloads", "/watch"]` (compose binds `./config`, `./downloads`, `./watch`).
  - Image pre-creates `/config`, `/downloads/complete`, `/downloads/incomplete`, `/watch` owned by `$UID:$GID`.
  - Host bind mounts on `/downloads` hide `complete/` and `incomplete/`, and entrypoint does **not** create them; hosts
    must pre-create `config downloads/complete downloads/incomplete watch` (`chown -R 1000:1000` on Linux).
- **Environment & PID 1:** `HOME=/config`; compose passes `TZ=${TZ:-UTC}`, `TRANSMISSION_RPC_USERNAME=${...:-}`,
  `TRANSMISSION_RPC_PASSWORD=${...:-}`, and `init: true` (reaps script-hook children and forwards `SIGTERM`).

### 1.3 Entrypoint Dispatch, Initial `settings.json`, `TR_SETTING_*` & Auth
- **Entrypoint dispatch (`ENTRYPOINT ["/usr/local/bin/transmission-daemon", "entrypoint"]`):** Non-flag `$1` executes
  `execvp` passthrough; otherwise runs `transmission-daemon -f -g /config <args>`. Direct `transmission-daemon`
  rejects positional args (`exit 1`, matching `upstream/daemon/daemon.cc:774-778` — parity, not a `DIFF`).
- **First-start seed (missing `/config/settings.json`):** Written under `0o600` (`umask 077` equivalent) with exact
  **`10`** keys (`VpnStrict` seeds `"127.0.0.1"` when unauth/open ACL, `DIFF-74`,
  [privacy-hardening.md](../02-architecture/privacy-hardening.md)):
  - `"rpc-bind-address": "0.0.0.0"`, `"rpc-whitelist-enabled": false`, `"rpc-host-whitelist-enabled": false`
  - `"download-dir": "/downloads/complete"`, `"incomplete-dir": "/downloads/incomplete"`,
    `"incomplete-dir-enabled": true`
  - `"watch-dir": "/watch"`, `"watch-dir-enabled": true`, `"peer-port": 51413`, `"umask": "002"`
- **`0o600` start enforcement:** `0o600` is always enforced on `/config/settings.json` on start, tolerating read-only
  single-file bind mounts (`port:docker/daemon/entrypoint.sh:36,55`). `DIFF-04` also enforces `0o600` on daemon
  rewrites holding RPC credentials or `proxy_url` secrets (while downloads and non-secret saves honor `umask` `002`).
- **`TR_SETTING_<UPPER>` overrides (every start):**
  - Only exact uppercase `TR_SETTING_` is applied; mixed-case `tr_setting_*` logs a warning and is **ignored**.
  - `<KEY>` is lowercased and validated against `transmission-daemon -d -g /config` (`snake_case` schema) unioned with
    `tr_codec::settings_schema::SettingsSchema` (`87` keys, accepting `TR_SETTING_PREFERRED_TRANSPORTS` as `array`
    despite `upstream/libtransmission/session.cc:489` erasing `preferred_transports` from `-d`, `DIFF-55`); unknown key
    **exits `1`**.
  - JSON-typed against schema default (`SettingsSchema` type for `preferred_transports`): `string` forced string;
    `boolean`/`number`/`array`/`object` must parse as matching JSON type or **exit `1`**. Because `proxy_url` defaults
    to `null` in `-d` (`upstream/libtransmission/session.h:471`, `serializer.h:437`), Rust `entrypoint` explicitly
    accepts `str|null` for `TR_SETTING_PROXY_URL` alongside `string`/`boolean`/`number`/`array`/`object`.
  - Deletes `snake_case`, `kebab-case`, and legacy `cache-size-mb`/`peer-socket-tos` aliases before setting; `port`
    passes value via `ENV.V` (`jq`) and rewrites via temp file + `cat`. Rewrite `entrypoint` acquires `ConfigLock`
    (`acquire_config_lock`), runs `recover_settings_backup` once before `execvp`, passes `&ConfigLock` to
    `config_load`/`write_settings_atomic` (`EBUSY`-safe `0o600` `.bak` + `dirfd` `fsync`), treats `0`-byte
    `settings.json` w/o `.bak` as a fresh seed, and fails closed `exit 1` (`ConfigCorrupt`) on non-empty corrupt
    `settings.json` w/o valid `.bak` (`DIFF-77`; see [concurrency-storage.md](../02-architecture/concurrency-storage.md)
    §5.2/§5.3).
- **RPC credentials:** `TRANSMISSION_RPC_USERNAME` and `TRANSMISSION_RPC_PASSWORD` are paired (setting only one **exits
  `1`**). **ZERO `*_FILE` env vars** exist (`0` hits in `port:docker/`). Sets `rpc_authentication_required=true`,
  `rpc_username`, `rpc_password` — rewrite pre-salts `tr_ssha1` (`{<40-hex><salt>}`, 8-char random `[0-9a-zA-Z./]` salt;
  spec in [rpc-catalog.md](../01-upstream/rpc-catalog.md)) before writing (`DIFF-03`).

### 1.4 Healthcheck Contract (`port:docker/daemon/healthcheck.sh` -> `--healthcheck`)
- Schedule: `--interval=30s --timeout=10s --start-period=20s --retries=3` (`port:docker/daemon/Dockerfile:104`).
- Reads `/config/settings.json` (`port:docker/daemon/healthcheck.sh:13-17`):
  - `rpc-port`/`rpc_port` (default `9091`), `rpc-url`/`rpc_url` (default `/transmission/`; ensures leading `/`, strips
    trailing `/`), `rpc-bind-address`/`rpc_bind_address` (`""`, `0.0.0.0`, `::`, `[::]` map to `127.0.0.1`; IPv6
    literals are bracketed `[...]`).
- Probes `session_get` via pure-Rust `hyper` (`<=1` `409` CSRF retry) and adds `unix:` socket probes (`DIFF-47`;
  daemon honors `rpc_socket_mode` `0o750` default per `upstream/libtransmission/rpc-server.h:73`, `DIFF-30`).
- **Credentials & `401` rule:** Reads `TR_AUTH` (`user:pass`) or `TRANSMISSION_RPC_USERNAME` /
  `TRANSMISSION_RPC_PASSWORD` (no `*_FILE` suffix env vars).
  - HTTP `401` exits **`0`** **ONLY** if env credentials are **absent** (covers auth in mounted `settings.json`).
  - HTTP `401` exits **`1`** when env credentials are **supplied** (wrong credentials -> unhealthy).
- **IPv6 caveat (`port:docs/docker.md`):** `[::1]:9091` RPC binding logged on `port` but did not accept connections
  (rewrite tests explicit IPv6 bind); `docs/docker.md`'s stale amd64 note was superseded by `D-205` (`c_char` fixed).

### 1.5 Labels, Provenance, SBOM & Rewrite Image Changes
- **Labels:** `org.rusty-transmission.git-commit`, `org.rusty-transmission.git-dirty`,
  `org.rusty-transmission.source-hash-file=/usr/share/doc/transmission/source-hash.txt`,
  `org.rusty-transmission.sbom-file=/usr/share/doc/transmission/sbom.cdx.json`, plus
  `org.opencontainers.image.{title,description,licenses="GPL-2.0-only OR GPL-3.0-only",revision}`.
- **Metadata & SBOM:** `/usr/share/doc/transmission/{COPYING,PSL-LICENSE,source-hash.txt,sbom.cdx.json}`
  (`PSL-LICENSE` shipped explicitly per `DIFF-56`). `xtask image` reads `copy-sources.txt` -> `source-hash.txt`, runs
  `dpkg-query` inside the built runtime image, and pipes stdout into `xtask sbom` to merge sorted Debian packages with
  `cargo metadata --offline --locked` + `Cargo.lock` SHA-256 into deterministic CycloneDX 1.5 JSON (zero `jq`).
- **Omissions:** Omits `public_html` (`TRANSMISSION_WEB_HOME` removed; `404` HTML-escaped, `DIFF-44`), `utils/` binaries
  (`DIFF-45`), and `.sh`/`jq` scripts (`DIFF-46`).

---

## 2. `rusty-transmission-rpc` Client Contract

Verified in sibling repo `rusty-shared/crates/transmission-rpc/src/{lib,client,types,error}.rs`:

- **Types & Traits (`lib.rs`, `client.rs`):**
  - `TransmissionRead` (`torrent_get`, `session_get`) and `TransmissionWrite: TransmissionRead` (`torrent_add`,
    `torrent_set`, `torrent_stop`, `torrent_start`, `torrent_remove`).
  - `TransmissionClient` implements both; `ReadOnlyTransmission` wraps it privately and implements `TransmissionRead`
    only.
  - Constructors: `new(url)` and `with_http(url, reqwest::Client)` (**no built-in Basic Auth constructor**; callers
    requiring Basic Auth must pass a configured `reqwest::Client` via `with_http`). Default timeout: `10s`.

### 2.1 `7` Methods & Wire Validation (`client.rs`, `types.rs`)

| Method | Signature | Wire Behavior & Validation |
|---|---|---|
| `torrent_get` | `(TorrentIds, &[TorrentField]) -> Vec<Torrent>` | Non-empty `fields`; `All` omits `ids`; 40-hex |
| `session_get` | `() -> Session` | Empty `{}` params; decodes `4` optional `Session` fields |
| `torrent_add` | `(AddTorrent) -> AddedTorrent` | Omits `paused` if `None`; `torrent_added`/`torrent_duplicate` |
| `torrent_set` | `(Vec<String>, TorrentChanges)` | Sets `files_unwanted: Vec<u32>`; 40-hex non-empty `hashes` |
| `torrent_start` | `(Vec<String>)` | Non-empty `hashes`, each 40 ASCII hex digits |
| `torrent_stop` | `(Vec<String>)` | Non-empty `hashes`, each 40 ASCII hex digits |
| `torrent_remove` | `(Vec<String>, bool)` | Sets `delete_local_data`; 40-hex non-empty `hashes` |

- `AddTorrent` carries `{ filename, download_dir, labels, paused: Option<bool> }`; `AddedTorrent` returns
  `{ hash_string, name, duplicate: bool }` (`duplicate == true` when `torrent_duplicate` is returned).

### 2.2 Wire Schemas, CSRF Retry & Errors (`types.rs`, `error.rs`, `client.rs`)
- **`12` `TorrentField`s (`snake_case`):** `hash_string`, `name`, `status`, `error`, `error_string`, `labels`,
  `download_dir`, `percent_done`, `metadata_percent_complete`, `is_stalled`, `files`, `file_stats`.
- **`TorrentStatus` (`0..=6`):** `0` `Stopped`, `1` `CheckQueued`, `2` `Checking`, `3` `DownloadQueued`,
  `4` `Downloading`, `5` `SeedQueued`, `6` `Seeding` (any other integer -> `Unknown`).
- **File structs:** `TorrentFile { name, length, bytes_completed }` (`is_complete()` iff `bytes_completed == length`);
  `TorrentFileStat { bytes_completed, wanted: bool, priority: i64 }`.
- **`Session` (`4` `Option` fields):** `version`, `download_dir`, `rename_partial_files`, `incomplete_dir_enabled`.
- **CSRF & HTTP status rules (`client.rs`):** JSON-RPC 2.0 (`{"jsonrpc":"2.0","method","params","id"}`); caches
  `X-Transmission-Session-Id`; on HTTP `409`, performs **`<=1` retry** with the returned header (returns `Session` on
  missing header or repeat `409`); any status other than `200`/`409` (including `401`) returns `Http { status }`.
- **`6` `TransmissionError` variants (`error.rs`):** `Unreachable`, `Http { status: u16 }`, `Session`,
  `Rpc { code: i64, message: String }`, `Decode`, `InvalidArgument`.
