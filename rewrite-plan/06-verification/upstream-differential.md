# Upstream Parity, Differential Suites & Disk Compatibility

Covers upstream unit/asset parity (`58` suites / `59` `.cc` files), `difftest-{parsers,peer,lib}`, dual-profile
`rpc-diff`, and bidirectional `disk-compat` (`crates/tr-harness`). See [06-verification.md](../06-verification.md)
for tier ownership, [ci-gates.md](./ci-gates.md) for exact commands,
[tests-assets.md](../01-upstream/tests-assets.md) for the upstream suite/asset inventory, and
[deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md) for `DIFF-*` and `UB-*` details.

---

## 1. Upstream `58`-Suite (`59`-`.cc`) Parity & `0` Runtime Skips

- **Upstream baseline (`upstream/tests/libtransmission/CMakeLists.txt`)**: `59` `.cc` files = `57` compiled suites
  (`540` `TEST*`) + `1` helper binary (`subprocess-test-program.cc`) + `1` uncompiled suite (`dns-test.cc`, `4`
  `TEST_F`) = **`58` suites / `544` `TEST*` cases**.
- **Zero runtime skips (`0` skipped)**: All **`11` disabled upstream cases** (`10` `DISABLED_*` in `lpd-test.cc` `3`,
  `rpc-test.cc` `2`, `timer-test.cc` `4`, `watchdir-test.cc` `1` + `1` commented `AddShowTest` in
  `tests/utils/CMakeLists.txt`) and all **`6` `GTEST_SKIP()` sites** (`ip-cache-test.cc:181,205`, `json-test.cc:39`,
  `session-test.cc:235,368`, `torrent-metainfo-test.cc:259`) execute deterministically in Rust with **0 skips**:
  - Concrete `EngineSeams` (`ClockMode`, `RngMode`, `EnvMode`, `HookMode`, `UdpMode`,
    [seams-errors-logs.md](../02-architecture/seams-errors-logs.md)) eliminate sleeps, global `TZ`/`env` edits, and
    real child spawns while testing `timer`, `alt-speeds`, `env_clear()`, and `UdpMode::Relay`.
  - Storage/verify suites run real `SHA-1`, `openat`, `F_OFD_SETLK`, `inotify`, and `quotactl` (`nix`) inside `/tmp`
    `ConfinedDir` roots (`VerifyMode::TestScripted` and fake-FS traits dropped).
  - `serde_json` (`float_roundtrip` via `zmij`) eliminates C `LC_ALL` global locale flakiness
    (`port:crates/libtransmission/src/shim/locale.rs:65`, `json-test.cc`).
- **Embedded assets (`F-8`/`F-11`)**: `crates/tr-codec/tests/common/mod.rs` embeds all **`22`**
  `upstream/tests/libtransmission/assets/` and **`14`** `upstream/tests/utils/assets/` (`7` `.torrent` + `7` `.show`)
  via `include_bytes!`, alongside static binary extracts in `crates/tr-codec/tests/fixtures/`.
  `tr-codec/tests/{compat,resume}.rs` cover `api-compat-test.cc` fixtures (`:904-1200`), `canConvertRpc`
  (`:1205-1299`), and `canConvertBencDataFiles` (`:1342`).

### Upstream `.cc` -> `blueprint.md` §1.5 Rust Test Mapping (`59` `.cc` + `tests/utils/`)

| Upstream `.cc` / Suite | Exact `blueprint.md` §1.5 Rust Unit & Integration Tests |
|---|---|
| `error-test.cc`, `values-test.cc`, `tr-peer-info-test.cc` | `crates/tr-codec/src/types_tests.rs` |
| `bitfield-test.cc`, `block-info-test.cc` | `tr-codec/src/misc_tests.rs`, `tests/crypto_bitfield.rs` |
| `file-piece-map-test.cc`, `utils-test.cc` | `tr-codec/src/misc_tests.rs`, `tests/crypto_bitfield.rs` |
| `strbuf-test.cc`, `buffer-test.cc`, `history-test.cc` | `tr-codec/src/misc_tests.rs`, `tests/crypto_bitfield.rs` |
| `web-utils-test.cc` | `crates/tr-codec/src/url_gzip_tests.rs` |
| `benc-test.cc`, `variant-test.cc` | `tr-codec/src/json/bencode_json_tests.rs`, `bencode_json.rs` |
| `json-test.cc`, `serializer-tests.cc` | `tr-codec/src/json/bencode_json_tests.rs`, `bencode_json.rs` |
| `api-compat-test.cc`, `settings-test.cc` | `tr-codec/src/compat_tests.rs`, `tests/{compat,resume}.rs` |
| `quark-test.cc` | `tr-codec/src/compat_tests.rs`, `tests/compat.rs` |
| `crypto-test.cc` | `tr-codec/src/crypto_tests.rs`, `tests/crypto_bitfield.rs` |
| `torrent-metainfo-test.cc`, `torrent-files-test.cc` | `tr-codec/src/metainfo/metainfo_tests.rs`, `metainfo.rs` |
| `makemeta-test.cc`, `magnet-metainfo-test.cc` | `tr-codec/src/metainfo/metainfo_tests.rs`, `{metainfo,magnet}.rs` |
| `resume-test.cc`, `blocklist-test.cc` | `tr-codec/src/resume_blocklist_tests.rs`, `{resume,blocklist}.rs` |
| `clients-test.cc` | `tr-codec/src/clients/clients_tests.rs`, `tests/clients.rs` |
| `peer-msgs-test.cc`, `handshake-test.cc` | `tr-codec/src/wire/wire_tests.rs`, `tests/wire.rs` (+ `tr-engine`) |
| `announcer-udp-test.cc`, `dht-test.cc` | `tr-codec/src/wire/wire_tests.rs`, `wire.rs`, `dht_tests.rs` |
| `config-dir-lock-test.cc`, `file-test.cc` | `tr-engine/src/disk/disk_confine_tests.rs`, `disk_cross_open.rs` |
| `copy-test.cc`, `open-files-test.cc` | `tr-engine/src/disk/disk_{confine,cache}_tests.rs`, `disk_cross_open` |
| `move-test.cc`, `rename-test.cc` | `tr-engine/src/disk/disk_cache_tests.rs`, `disk_cross_open.rs` |
| `completion-test.cc`, `remove-test.cc` | `tr-engine/src/torrent/torrent_core_tests.rs`, `verify_resume.rs` |
| `torrent-queue-test.cc`, `torrent-test.cc` | `tr-engine/src/torrent/torrent_{core,}_tests.rs`, `verify_resume` |
| `torrents-test.cc`, `torrent-magnet-test.cc` | `tr-engine/src/torrent/torrent_tests.rs`, `verify_resume.rs` |
| `session-test.cc`, `timer-test.cc`, `platform-test.cc` | `tr-engine/src/{seams_tests,session/session_core_tests}.rs` |
| `subprocess-test.cc`, `subprocess-test-program.cc` | `tr-engine/src/session/session_core_tests.rs` |
| *(cont.)* `env_clear` hooks & shutdown barrier | `session_core_tests.rs` (`env_clear` hooks), `shutdown_barrier.rs` |
| `session-alt-speeds-test.cc` | `tr-engine/src/bandwidth/bandwidth_tests.rs` |
| `net-test.cc`, `ip-cache-test.cc` | `tr-engine/src/net/bind_ip_tests.rs`, `tests/privacy_profiles.rs` |
| `dns-test.cc` (uncompiled), `web-test.cc` | `tr-engine/src/net/{net_ssrf,http_tls}_tests.rs`, `webseed_redirect` |
| `announce-list-test.cc`, `announcer-test.cc` | `tr-engine/src/discovery/tracker_tests.rs`, `tracker_local.rs` |
| `lpd-test.cc` | `tr-engine/src/discovery/lpd_portmap_tests.rs`, `portmap_ssrf.rs` |
| `peer-mgr-wishlist-test.cc` (+ `handshake`) | `tr-engine/src/peer/{wishlist,handshake/handshake}_tests.rs` |
| *(Wire / uTP loopback & MSE parity)* | `tr-engine/src/peer/{wire/wire,utp/utp}_tests.rs`, `tests/*.rs` |
| `getopt-test.cc`, `watchdir-test.cc` | `transmission-daemon/src/{cli,watchdir}_tests.rs`, `cli_flags.rs` |
| `rpc-test.cc` | `transmission-daemon/src/rpc/{rpc_gate,methods/methods}_tests.rs` |
| `tests/utils/` (`AddShowTest` x6+1, `14` assets) | `tr-codec/tests/metainfo.rs`, `tr-harness/src/difftest.rs` |

*(Full integration test lists live in [tree-codec-app.md](../02-architecture/tree-codec-app.md) and
[tree-engine.md](../02-architecture/tree-engine.md).)*

---

## 2. `difftest-{parsers,peer,lib}` (`crates/tr-harness/src/difftest.rs`)

Runs deterministic corpora (`--count 3000 --seed 20261115`, `--session-count 1500` for peer) comparing the compiled
C++ `4.1.4` oracle (`cpp-driver` and `cpp-driver-nofma`, compiled with `-ffp-contract=off` on `variant-json.cc` for
`aarch64` float parity) against Rust **`release`** and **`debug`** (`overflow-checks` / `debug_assertions`) binaries.

- **`difftest-parsers`**: Modes `benc`, `json`, `metainfo`, `magnet` (batch `500`; `1` for quark-sensitive
  `metainfo`/`magnet`). Requires `0` Rust crashes/hangs, `0` unapproved diff classes vs `cpp-driver` /
  `cpp-driver-nofma`, and `debug == release`.
- **`difftest-peer`**: All **`8` peer modes** (`compact`, `bitfield`, `clientid`, `mse`, `announce`, `scrape`, `msgs`,
  `handshake`; batch `100` for session-backed `msgs`/`handshake`). Requires **`0` Rust crashes/hangs** (including
  batch teardown); **`mse` and `handshake` verify post-MSE decrypted wire byte parity**, not just crash-free runs.
- **`difftest-lib`**: **`14` library modes** (`pct`, `ratio`, `values`, `clients`, `addr`, `num`, `range`, `utf8`, `dh`,
  `observable`, `mime`, `transports`, `fpm`, `dht`) + `consts` (session/RPC constants) + daemon CLI/HTTP parity
  (`transmission-daemon` only; omitted `utils/` binaries `transmission-{remote,create,edit,show}` are NOT built or
  invoked per `DIFF-45`).

---

## 3. Dual-Profile `rpc-diff` (`crates/tr-harness/src/rpc_diff.rs`)

Executes the **`2,944`-request** corpus (`39` groups, `1,986` total / `1,799` distinct lines in
`crates/tr-harness/data/rpc-corpus.jsonl`, normalized by `crates/tr-harness/data/normalise.json`, which **masks the
`12`-char random tail of `-TR4140-` peer-IDs** while keeping `-TR4140-` unmasked) inside an isolated Docker `--internal`
network against C++ `4.1.4` (`oracle.rs`) and `transmission-daemon` across **both** `UpstreamCompat` and `VpnStrict`
([privacy-hardening.md](../02-architecture/privacy-hardening.md)).

- **Oracle baseline (`D-19090`, `SELF=1`)**: Matches the `port` `D-19090` split (`2,944` requests = `2,701` match /
  `243` diff across **`29` diff classes**, `port:docs/audit/batches/F123/GATE-F123.md`). `SELF=1` runs C++ oracle vs C++
  oracle to establish the timing/noise floor.
- **Bar `0` + pointer-scoped `allowlist.json` (`F-3`, `F-16`)**: Fails (`exit 1`) on any unallowlisted differing JSON
  pointer:
  - **`also` pointer scoping (`F-3`)**: Each entry in `crates/tr-harness/data/allowlist.json` permits only its primary
    JSON pointer plus explicit **`also`** pointers in that case; any unlisted pointer difference in that case fails.
  - **Stale-entry failure**: Any allowlist entry matching `0` requests in the run fails the gate.
  - **Reviewed literals only (`F-16`)**: The harness enforces structural predicates first (sorted keys, equal gunzip
    payload, fixture filename); expected literals are committed only via reviewed repository changes, never
    auto-copied.
  - **`--inject-diff` negative gate (`T1` only)**: Mutates an uncovered JSON pointer (`rpc_diff_tests.rs`) and asserts
    `rpc-diff` exits `1`.

### Key Covered Corpus Cases & Profile Deltas ([deltas-and-bugs.md](../03-current-port/deltas-and-bugs.md))

| Case / ID | Profile | Verified Oracle vs Rust Behavior |
|---|---|---|
| `A05-B10` (`<` path, `F-12`) | Both | `<` URI path returns HTML-escaped `404` vs raw C++ (`rpc-server.cc:649`) |
| Status `0` paused (`F-4`) | Both | Legacy resume sans usable `blocks` stays status `0` (`torrent.cc:1031-1043`) |
| `DIFF-23` (`ftp`/`sftp`) | Both | `torrent_add` rejects `ftp://`/`sftp://` (`UnsupportedUrlScheme`, RPC code `8`) |
| `DIFF-33..43` (RPC/caps) | Both | `16K` `DIFF-33`, `32M` `DIFF-34`, `256` batch `DIFF-35`, `[]->-32600` `DIFF-36` |
| *(cont. `DIFF-33..43`)* | Both | `Inf->null` `DIFF-41`, `group_set >= 0` `DIFF-42`, `bandwidth-groups` `DIFF-43` |
| `DIFF-44` (no WebUI) | Both | `web/` requests return HTML-escaped `404` (no `public_html`; `301` `{url}web/` kept) |
| `VpnStrict` (`DIFF-68..76`) | `VpnStrict` | `port_test` blocked (`DIFF-68`); `blocklist_url=""` (`DIFF-71`) |
| *(cont. `DIFF-68..76`)* | `VpnStrict` | `session_set` locks discovery/`blocklist_url` (`DIFF-72/73`) |
| *(cont. `DIFF-68..76`)* | `VpnStrict` | No unauth `0.0.0.0` (`DIFF-74`); scripts off/locked (`DIFF-75..76`) |

---

## 4. Bidirectional `disk-compat` (`crates/tr-harness/src/disk_compat.rs`)

Tests full on-disk interoperability for `settings.json`, `.torrent`, `.resume`, `queue.json`, `stats.json`,
`bandwidth-groups.json`, blocklists (`.bin` v3), and `dht.dat` across both profiles on an isolated `--internal` net.

- **Non-mutating `--entrypoint` launch (`F-17`)**: Launches BOTH the C++ `4.1.4` oracle (`oracle.rs`) and the product
  image with **`--entrypoint /usr/local/bin/transmission-daemon`**, asserting exact file owner and mode (`0o600` when
  holding RPC creds or `proxy_url` secrets per `DIFF-04`, else `0o664` under `umask 002`).
- **Bidirectional salted RPC password parity**: Verifies **`{<40-hex><salt>}`** across C++ and Rust writers (`8`-char
  random salt from `0-9a-zA-Z./` on new writes, variable salt length `>= 0` accepted on verify per
  `up:libtransmission/crypto-utils.cc:46-99`, `tests/libtransmission/crypto-test.cc:174-175`,
  `port:crates/libtransmission/src/crypto_utils.rs:666-682`).
- **Stage pipeline (`prep -> A -> B -> C -> cold1..4 -> compare`)**:
  1. `prep`: Generate payload content, `.torrent` fixtures, partial `web` file, initial `settings.json`, `rd-list`.
  2. `A`: Populate rich state independently on C++ (`A-ref`) and Rust (`A-rust`), stop via `SIGTERM` (`<=8.0s`),
     snapshot.
  3. `B`: Boot `4` matrix runs (`ref->ref`, `ref->rust`, `rust->ref`, `rust->rust`) on `A` snapshots, collect RPC views,
     stop, snapshot.
  4. `C`: Boot `ref` on `B-ref-by-rust` and `rust` on `B-rust-by-ref` to prove lossless cross-writer round-trip.
  5. `cold1..4`: `cold1` (`settings.json` cross-read), `cold2` (alt-speeds schedule + random port), `cold3` (`torrents/`
     `.torrent`/`.magnet`/garbage, no `.resume`/`queue.json`), `cold4` (orphan/truncated/garbage `.resume`, corrupt
     `stats.json`/`bandwidth-groups.json`, no `queue.json`).
  6. `compare`: Structural diff of all on-disk files + RPC views (`0` unallowlisted diffs).
- **Linux FS safety**: Verifies `F_OFD_SETLK` contention, `EBUSY` `.bak` (`0o600` + `dirfd` `fsync`), locked startup
  restore into the same pinned inode, dual-corrupt fail-closed (`EngineError::ConfigCorrupt` / exit `1`, `0` RPC
  bind), and `VpnStrict` `O_NOFOLLOW` symlink rejection (dirs & files), regular-file `S_ISREG` `st_nlink <= 1`
  hardlink rejection, and nested directory `st_nlink >= 2` acceptance.
- **`dht.dat` guard parity (`up:libtransmission/tr-dht.cc:169-172,251-272`)**:
  - **Isolated `--internal` net (`0` nodes)**: Pre-seeded `dht.dat` is **not overwritten** on shutdown (`good < 40`).
  - **Seeded `>=40`-node save**: Bootstraps `>=40` good local nodes, verifies `dht.dat` (capped at `MaxNodes = 300`)
    **is** written on shutdown, and confirms clean bidirectional reload.
