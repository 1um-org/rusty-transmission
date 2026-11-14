# Phase 2 Wave 3: P0 plan (reach analysis of the wave-3 tests)

Scope: the 7 gtest files of wave 3 (plus the `subprocess-test-program.cc` helper). Method: read each test's fixture, the upstream module bodies it reaches, and the `#include` graph of wave-3 modules (`upstream/libtransmission/`, tag 4.1.4). Wave status from `LEDGER.csv` (`translated`), wave-3 set from D-059, stubs from `crates/libtransmission/src/stubs/`. No cargo run, no file edited besides this one.

Summary: **all seven wave-3 test files reach no forward stub at run time; each is SCHEDULE in W3.** The one exception is `serializer-tests.cc`, whose reach is entirely wave 2: it is schedulable now (W2), so its W3 placement has no support from its dependencies. No PULL-FORWARD is needed.

## 1. Run-time reach per test

Fixtures: `TransmissionTest::SetUpTestSuite` calls `tr_lib_init()` (`upstream/libtransmission/utils.cc:794`), which runs `tr_net_init_mgr::create()` (curl init, `utils.cc:777`) and `serializer::Converters::ensure_default_converters()` (`utils.cc:800`). Both are in translated modules (utils W1, serializer W2). `SandboxedTest` adds `Sandbox` (`tests/libtransmission/test-fixtures.h:130-190`), which only uses `tr_sys_*` (file.cc, W1). No wave-3 test uses `SessionTest` (test-fixtures.h:315), so `session` (W5) is never on a test's path.

| Test file | Fixture (file:line) | Upstream functions executed (file:line evidence) | Module of each, status | Verdict |
|---|---|---|---|---|
| buffer-test.cc | `TransmissionTest` (`buffer-test.cc:16`, alias) | `StackBuffer` add/starts_with/to_uintN: `tr-buffer.h` (header-only, W3 itself); `tr_rand_obj` (`buffer-test.cc:73-76`, crypto-utils.h, W1); `tr_htonll`/`tr_ntohll` (`tr-buffer.h`, utils.cc, W1) | tr-buffer (W3), crypto-utils (W1), utils (W1) | SCHEDULE W3 |
| dht-test.cc | `SandboxedTest` (`dht-test.cc:76`) | `tr_session_thread::tr_evthread_init()` (`dht-test.cc:392`, session-thread.cc:149, W3; libevent FFI only); `tr_dht::create` (`dht-test.cc:422` etc., tr-dht.cc:626, W3); `tr_variant_serde::benc().to_file` (`dht-test.cc:141`, variant.h, W2); `tr_rand_obj` (`dht-test.cc:84`, W1); `tr_sys_path_exists` (tr-dht.cc:474, W1); `tr_variantDict*` (tr-dht.cc:430+, variant.cc, W2). Mock API and Mediator replace libdht and peer-mgr: `MockDht::search` only records (`dht-test.cc:200-204`); `MockMediator::add_pex` is a mock (`dht-test.cc:333-372`). | tr-dht, session-thread (W3); variant, net (W2); utils, file, crypto (W1) | SCHEDULE W3 (see caveat below) |
| ip-cache-test.cc | `TransmissionTest` (`ip-cache-test.cc:25`) | `tr_ip_cache::create` (`ip-cache-test.cc:126`, ip-cache.cc:157, W3); `tr_address::from_string` (ip-cache.cc:119, 201, 333, net.cc, W2); `tr_net_close_socket`, `tr_ip_protocol_to_sv` (ip-cache.cc:95, 220, net.cc, W2); `tr_logAddInfo`/`tr_strv_strip` (utils/log, W1); `mediator_.fetch` is overridden by `LocalMockMediator::fetch` (`ip-cache-test.cc:213-240`), so the real `tr_web` is not run; timers are mocks. | ip-cache (W3); net (W2); utils, log, timer (W1) | SCHEDULE W3 |
| serializer-tests.cc | `TransmissionTest` (`serializer-tests.cc:22`) | `Converters::add/serialize/deserialize` (`serializer-tests.cc:78,84,88,93`, serializer.h, W2); `Field`/`save`/`load` (serializer.h, W2); `tr_port::from_host` (`serializer-tests.cc:~326`, net.h:84, W2); `tr_variant_serde::json().compact().to_string` (`serializer-tests.cc:~329`, variant.h:494, variant-json.cc, W2); `tr_variant` ops (variant.cc, W2). | serializer, net, variant, variant-json (W2); quark (W1) | **SCHEDULE W2 (eligible now)**; W3 placement not supported by reach (Q4) |
| subprocess-test.cc (+ subprocess-test-program.cc) | `TransmissionTest` (`subprocess-test.cc:43-44`) | `tr_spawn_async` (`subprocess-test.cc:92,119,188`; subprocess-posix.cc:115, W3); `tr_strerror` (subprocess-posix.cc:50, utils W1); `tr_sys_dir_get_current`, `tr_sys_path_resolve`, `tr_sys_path_dirname` (file-posix, W1). Helper program: `tr_env_get_string`, `tr_sys_path_rename`, `tr_sys_dir_get_current` (`subprocess-test-program.cc`, utils/file, W1). | subprocess, subprocess-posix (W3); utils, file (W1) | SCHEDULE W3 |
| watchdir-test.cc | `SandboxedTest` (`watchdir-test.cc:54-55`) | `Watchdir::create` / `create_generic` (`watchdir-test.cc:82-83`, watchdir.cc, W3); `set_generic_rescan_interval` (watchdir.cc, W3); `tr_sys_dir_get_files` (watchdir.cc:111, file.cc, W1); `tr_sys_path_get_info`, `tr_error_is_enoent` (watchdir.cc:48-49, W1); inotify/generic impls (watchdir-inotify.cc, watchdir-generic.cc, W3); `libtransmission::EvTimerMaker` (`watchdir-test.cc:67`, timer-ev.h, W1); libevent FFI. | watchdir, watchdir-base, watchdir-inotify/generic (W3); timer-ev, file, error (W1) | SCHEDULE W3 |
| web-test.cc | `TransmissionTest` (`web-test.cc:20`) | `tr_web::create` (`web-test.cc:73,89`, web.cc:880, W3); `is_idle`, `startShutdown`, `fetch` (`web-test.cc:74,90,~93`, W3); curl init/cleanup (web.cc, FFI); `tr_ssl_get_x509_store`, `tr_x509_*` (web.cc:106,141, crypto-utils-openssl, W1); `tr_urlParse` (web.cc:271,408; web-utils.cc:301, W2; reaches `tr_address::from_string`, web-utils.cc:243, net.cc, W2); `tr_env_get_string`, `tr_time_msec` (web.cc:190,540,684, utils, W1). `tr_web::Mediator` defaults are inline (web.h:121-170). `tr_sessionFetch` (web.h:184, defined session.cc:369, W5) is declared only, never called by the test or by web.cc. | web (W3); web-utils, net (W2); crypto, utils, log (W1) | SCHEDULE W3 |

Caveats:
- `dht-test.cc`: `tr-dht.cc:393-408` (`callback`, `DHT_EVENT_VALUES`) calls `tr_pex::from_compact_ipv4/6` (`peer-mgr.cc:1493,1516`, peer-mgr is **W4**) and `mediator_.add_pex`. It is never reached because `MockDht::search` does not invoke the callback (`dht-test.cc:200-204`; no `callback(` call anywhere in the test). If a future test drove a DHT callback, this path would hit a `peer-mgr` stub: RE-WAVE to W4.
- `ip-cache-test.cc`: `IPCacheTest.globalSourceIPv6` (`ip-cache-test.cc:189`) exists upstream but is absent from `reference/pass-list.txt`; not investigated here.

Verdicts (wave-3 scope, D-052/D-060 rule "a test runs only where nothing it executes is a stub"):
- buffer-test, dht-test, ip-cache-test, subprocess-test (+ helper), watchdir-test, web-test: **SCHEDULE W3**. No executed function is in a W4/W5 module or in a current stub (`stubs/`: open_files.rs, peer_io.rs, peer_socket.rs, rpcimpl.rs, session.rs, torrent.rs, torrent_ctor.rs, torrent_magnet.rs). The W3 stubs `open_files` and `peer_socket` are not reached by any W3 test.
- serializer-tests: **SCHEDULE W2** (move-earlier candidate; needs no W3 module).
- No RE-WAVE and no PULL-FORWARD candidate among the seven.

## 2. Pass-list counts

`reference/pass-list.txt` is keyed `libtransmission-test:<Suite>.<case>` (binary `libtransmission-test`). Counts from the grep of the suite names:

| Test file | Suite(s) defined | Pass-list cases | Defined cases | Note |
|---|---|---|---|---|
| buffer-test.cc | `BufferTest` | 3 | 3 | |
| dht-test.cc | `DhtTest` | 12 | 12 | |
| ip-cache-test.cc | `IPCacheTest` | 4 | 5 | `globalSourceIPv6` absent |
| serializer-tests.cc | `SerializerTest` | 15 | 15 | |
| subprocess-test.cc | `SubprocessTest` (TEST_P) | 6 | 6 x 1 instantiation | keys `Subprocess/SubprocessTest.*/0` |
| watchdir-test.cc | `WatchDirTest` (TEST_P) | 6 | 3 x 2 instantiations (+1 DISABLED) | keys `WatchDir/WatchDirTest.*/0,1`; `DISABLED_retry` absent |
| web-test.cc | `WebTest` | 3 | 3 | |
| subprocess-test-program.cc | none (helper, not gtest) | 0 | 0 | |
| **Total** | | **49** | | |

## 3. Dependency order and layers

Wave-3 include graph (`#include "libtransmission/..."`), with the wave of each later-wave name:

| Module | Wave-3 includes | Names of later-wave modules (compile time, `file:line`) | Forward stub needed |
|---|---|---|---|
| tr-buffer.h | (none in W3) | none | no |
| blocklist | none | none | no |
| open-files | none | none | no (stub exists, supersede) |
| subprocess / subprocess-posix | subprocess.h | none | no |
| session-thread | none | none | no |
| web | web.h | `tr_sessionFetch(struct tr_session*)` declared web.h:184, defined session.cc:369 (W5) | session stub (`session.rs` exists) |
| watchdir.h | none | none | no |
| watchdir-base.h | watchdir.h | none | no |
| watchdir-generic / watchdir-inotify | watchdir-base.h, watchdir.h | none | no |
| verify | verify.h | `torrent-metainfo` is W2 (done) | no |
| tr-lpd | tr-lpd.h | none | no |
| port-forwarding-upnp / -natpmp | own .h | none | no |
| port-forwarding | port-forwarding-natpmp.h, port-forwarding-upnp.h, port-forwarding.h | none | no |
| peer-common.h | none | none (W1/W2 only) | no |
| bandwidth | bandwidth.h | `peer-io.h` (bandwidth.cc, W4) | peer_io stub (exists) |
| inout | inout.h | `session.h` (inout.cc, W5), `torrent.h` (inout.cc, W5) | session, torrent stubs (exist) |
| cache | cache.h, inout.h | `torrents.h` (cache.cc, W4), `torrent.h` (cache.cc, W5) | torrents (new), torrent (exists) |
| ip-cache | ip-cache.h -> web.h, net.h | none beyond web | no |
| peer-socket | peer-socket.h -> tr-buffer.h | `session.h` (peer-socket.cc, W5) | session stub (exists) |
| tr-dht | tr-dht.h | `peer-mgr.h` (tr-dht.cc:41,401-407; W4) | peer-mgr (new) |
| tr-utp | tr-utp.h, peer-socket.h | `peer-io.h` (tr-utp.cc, W4), `session.h` (tr-utp.cc, W5) | peer_io, session (exist) |

Later-wave names to stub (wave >= 4), deduplicated: `peer-io` (W4), `peer-mgr` (W4), `torrents` (W4), `session` (W5), `torrent` (W5), plus `tr_sessionFetch` (W5). Existing stubs cover peer_io, session, torrent; `torrents` and `peer_mgr` need new stubs (not in `stubs/` today).

Build layers (a layer compiles before the next):
- **Layer 1 (leaves):** tr-buffer, blocklist, open-files, subprocess (+posix), session-thread, web, watchdir (+base, generic, inotify), verify, tr-lpd, port-forwarding-upnp, port-forwarding-natpmp, peer-common, bandwidth.h, inout.h, cache.h, tr-dht.h, tr-utp.h. Their `.cc` files that name W4/W5 items (bandwidth, inout, cache) compile against forward stubs.
- **Layer 2:** ip-cache (needs web), port-forwarding (needs natpmp/upnp), peer-socket (needs tr-buffer), tr-dht.cc (needs peer-mgr stub), inout.cc, cache.cc, bandwidth.cc.
- **Layer 3:** tr-utp.cc (needs peer-socket and the peer-io/session stubs).

Only the test-side compile names later waves too: `test-fixtures.h` includes `torrent.h`, `torrent-ctor.h` (W5), covered by the D-023 fixture stubs; no wave-3 test includes a W4/W5 header other than through that fixture.

## 4. Why serializer-tests.cc is in wave 3

Its non-fixture dependencies are `serializer.h`/`serializer.cc` (W2), `net.h` (`tr_port`, W2, pulled forward in D-052), `variant.h`/`variant-json.cc` (W2), and `quark.h` (W1). The newest of these is wave 2, and all are translated. Its reach (section 1) has no wave-3 module. Under the D-023 rule ("scheduled in the wave of its latest non-fixture dependency") the test should be W2. D-059 does not justify the W3 assignment; the LEDGER row ("D-023: strict wave 5") carries only the strict-wave note. Recommendation: move the LEDGER `wave` of `serializer-tests.cc` from 3 to 2 (the COORD edits LEDGER; this plan does not).

## Handover notes

- Stubs to supersede in W3 (per D-059): `stubs/open_files.rs`, `stubs/peer_socket.rs`. No W3 test reaches them.
- New stubs needed for W3 compile: `peer-mgr` (tr-dht.cc), `torrents` (cache.cc); `session`, `torrent`, `peer_io` already exist.
- W3 test files are all runnable with W3 modules plus translated W1/W2 modules; run order per layer is not constrained by test execution.
