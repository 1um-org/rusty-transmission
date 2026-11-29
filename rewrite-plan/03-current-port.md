# Current `port` Assessment & Impact on the Rewrite

Evaluation of branch `port` (`ab90006112d72e49cbbc2ffedbdd89f549486b93`) in `rusty-transmission` (`port`) to
determine what the pure-Rust rewrite keeps, hardens, or replaces. Detailed specs live in
[image-rpc-contract.md](03-current-port/image-rpc-contract.md) and
[deltas-and-bugs.md](03-current-port/deltas-and-bugs.md).

---

## 1. Snapshot of `port` (`ab9000611`)

- **Scale & layout (`crates/`):** **`391`** `.rs` files totaling **`279,074` LOC** (~279k LOC):
  - `crates/libtransmission`: `327` `.rs` files
  - `crates/utils`: `19` `.rs` files (`transmission-{remote,create,edit,show}`)
  - `crates/daemon`: `12` `.rs` files (`transmission-daemon`)
  - `crates/tr-<lib>-sys`: `33` `.rs` files across **`11`** FFI crates (`3` `.rs` each: `3` runtime deps, `7` dev
    test-oracles, `1` excluded non-member; see [upstream-replacements.md](04-dependencies/upstream-replacements.md)).
- **Safety & translation method (`port:PLAN.md`, `port:RULEBOOK.md`):** Mechanical line-by-line C++ translation
  annotated with `//@ upstream:` and `//|` line markers (`line-check`), yielding ~2.9k `unsafe` occurrences (`2,917`
  `unsafe` lines across `crates/**/*.rs`; `2,554` excluding `shim/` and `tr-<lib>-sys` at `D-19090`).
- **Verification baseline (`D-19090`, `D-19091`):** `2,465` tests passed (`27` ignored), full ASan clean (`244` groups),
  `rpc-diff` (`2,944` requests), `swarm` (`52/52`), and manual Sintel `real-torrent` pass (`74.7s` Rust vs `97.3s` C++,
  `corruptEver == 0`, identical SHA-256).

---

## 2. Kept vs Changed Summary

- **Kept (`UpstreamCompat` default):** `4.1.4` wire/on-disk/RPC parity, the `port:docker/daemon/` non-root container
  contract (see [image-rpc-contract.md](03-current-port/image-rpc-contract.md)), the `rusty-transmission-rpc` client
  contract, all `UB-*` bug fixes, and the proving rigor of `difftest`/`rpc-diff`/`disk-compat`/`swarm`/`real-torrent`.
- **Changed / Hardened:** Pure-Rust `5+1` workspace (`tr-codec`, `tr-engine`, `transmission-daemon`, `xtask`,
  `tr-harness`, `tr-fuzz`), `#![forbid(unsafe_code)]`, `0` `-sys` crates (see [04-dependencies.md](04-dependencies.md)),
  `DIFF-01..DIFF-76` hardening (see [deltas-and-bugs.md](03-current-port/deltas-and-bugs.md)), and opt-in `VpnStrict`
  zero-leak profile behind `rusty-vpn-sidecar` (see [privacy-hardening.md](02-architecture/privacy-hardening.md)).

---

## 3. Does the Current `port` Change the Plan? (Item-by-Item)

### 3.1 Contracts, Verification & Operational Fixes Kept or Adopted

- **Docker container contract — Kept (Pure Rust):** Preserves UID/GID `1000`, `PUID`/`PGID` `exit 1`, `10`-key initial
  `settings.json`, `0o600` start permissions, `TR_SETTING_*`, paired `TRANSMISSION_RPC_USERNAME`/`PASSWORD` (strictly
  **ZERO `*_FILE` env vars** — `0` hits in `port:docker/`), `exec` non-flag escape hatch, `401` healthcheck rules,
  OCI/`org.rusty-transmission.*` labels, `source-hash.txt`, and CycloneDX 1.5 SBOM. Replaces `sh`/`jq`/
  `transmission-remote` with `transmission-daemon entrypoint`/`--healthcheck` (`DIFF-46`, `DIFF-47`) and `xtask sbom`,
  plus `DIFF-03` `{<40-hex><salt>}` (`tr_ssha1`) pre-salt, `DIFF-04` `0o600` credentialed rewrite, and `VpnStrict`
  `127.0.0.1` seed (`DIFF-74`, [image-rpc-contract.md](03-current-port/image-rpc-contract.md)).
- **`rusty-transmission-rpc` client contract — Kept (100%):** Preserves all `7` methods, `12` `TorrentField`s
  (`snake_case`), `TorrentStatus` `0..=6`, `TorrentFile`/`TorrentFileStat` (`wanted: bool`), `4` `Session` fields, `6`
  `TransmissionError` variants, 40-hex hash check, `<=1` `409` CSRF retry, and `401` -> `Http { status }`; tested in
  `tr-harness` `swarm` ([image-rpc-contract.md](03-current-port/image-rpc-contract.md)).
- **Differential / disk / swarm / real-torrent proving — Kept (Re-hosted):** Preserves `58` upstream suites
  (`22`+`14` assets), `difftest`, dual-profile `rpc-diff` (`2,944` reqs), `disk-compat` (`0` & `>=40`-node `dht.dat`),
  `52`-scenario `swarm`, `docker-smoke`, and manual Sintel `real-torrent` inside pure-Rust `tr-harness`
  ([06-verification.md](06-verification.md)).
- **`D-177` (MSE DH `powm` CPU) — Adopted fix:** `port` suffered 5-7x soak CPU from bit-serial `wide-integer` `powm`
  (`20x` slower); rewrite mandates `crypto-bigint` `ConstMontyForm` `U768` (`<=0.25ms` DH768 gate).
- **`c_char` signedness (`D-203`/`D-205`) — Adopted fix:** Developing on `aarch64` (`u8`) masked `x86_64` (`i8`) bugs
  until Docker `amd64` runs; rewrite uses `#![forbid(unsafe_code)]` `[u8]`/`u8` slices and tests `amd64` + `arm64`.
- **UDP default route (`D-611`/`D-722`) — Adopted lesson:** Isolated Docker networks without a default route cause
  `libtransmission` to drop UDP trackers/uTP/DHT; `tr-harness` configures explicit routes (`swarm`) or `UdpMode::Relay`.
- **`RUST_TEST_THREADS=1` (`.cargo/config.toml`) — Eliminated:** `port` forced single-threaded tests because
  `JSONTest` mutated global C `LC_ALL` (`port:crates/libtransmission/src/shim/locale.rs:65`); pure-Rust `serde_json`
  (`float_roundtrip`) + injectable `tr-codec::tzif` allow parallel tests without process-global locale state.
- **`F_OFD_SETLK` (`port:crates/libtransmission/src/file_posix.rs:1725`) — Kept:** Retained via
  `nix::fcntl::FcntlArg::F_OFD_SETLK` (`#[cfg(target_os = "linux")]`) in `tr-engine/src/disk/lock.rs` (rejecting
  `rustix`, which lacks `F_OFD_SETLK`).
- **Upstream `UB-*` fixes — Kept:** All `104` `UPSTREAM_BUGS.md` classes (e.g., `UB-peer_io-001` drain,
  `UB-session-552`, `UB-rpc-400..402`, `BUG-28`, `UB-utils-114`) remain mandatory specs and tests
  ([deltas-and-bugs.md](03-current-port/deltas-and-bugs.md)).

### 3.2 Rejected `port` Patterns & Scope Omissions

- **Line-by-line C++ structure (`port:PLAN.md`/`port:RULEBOOK.md`) — Rejected:** Drops `//@`/`//|` line mapping,
  `279k` LOC bloat, and C++ class graphs for `5+1` acyclic crates: **`257` `.rs` (`212` product / `38,375`L + `45`
  tooling/QA/fuzz / `6,245`L = `44,620` LOC)**, max `225`L (`<=300`L hard cap), and a single-owner `tokio`
  `current_thread` actor.
- **`tr-<lib>-sys` FFI crates (`11` crates) — Rejected (`0` `-sys`):** `xtask check` (`build-rs-ban`) enforces **`0`
  first-party `build.rs`** (`0` `-sys` crates on Linux); replaced by pure-Rust `tr-codec`/`tr-engine`,
  `rustls-graviola`, `miniz_oxide`, `crypto-bigint`, `~40`L `std` `IpCidr` in `tr-codec::types` (**no `ipnet`**), and
  `nix` ([04-dependencies.md](04-dependencies.md)).
- **`RefCell` / `shim/` & shared-state patterns — Rejected:** `port` carries `215` `RefCell` hits and
  `crates/libtransmission/src/shim/` (`Mutex`/`SharedPtr`/`AssertSend`), which caused re-entrancy panics (`D-171`,
  `D-605`). Rewrite enforces `#![forbid(unsafe_code)]`, bans `OnceLock`/`LazyLock`/`Cell`/`RefCell`/`UnsafeCell`/`Rc`/
  `Once`/`Condvar`/`RwLock`/`static mut`, enforces `5`-file (`4` `tr-engine` + `rpc/gate.rs`) `Arc` newtype
  confinement and `12` `xtask check` rules via `clippy-allow-audit`
  ([enforcement-budgets.md](02-architecture/enforcement-budgets.md)).
- **`tr_verify_worker` missing `Drop` (`D-609`) — Rejected:** `port` had a UAF until P6 U19 added `impl Drop`
  (`port:crates/libtransmission/src/verify.rs:728`); rewrite eliminates detached raw verify threads via bounded
  `DiskPool(3)` and a `<=8.0s` shutdown drain barrier (`DIFF-01`).
- **`utils/` binaries (`crates/utils/`) — Omitted (`DIFF-45`):** `transmission-{remote,create,edit,show}` are dropped
  (`Q-04`); `entrypoint` and `--healthcheck` replace `transmission-remote` inside the container.
- **`public_html` Web UI — Omitted (`DIFF-44`):** `upstream/web/public_html` and `TRANSMISSION_WEB_HOME` are omitted
  (`Q-04`); RPC `web/` routes return HTML-escaped `404` (`A05-B10`, `DIFF-26`).
- **Shell / Python / `jq` scripts — Rejected:** `83` `port:scripts/`, `entrypoint.sh`, `healthcheck.sh`, and `sbom.jq`
  are replaced by `xtask` (`7` subcommands) and `transmission-daemon` subcommands (`DIFF-46`) under a closed `31`-file
  non-Rust manifest.
