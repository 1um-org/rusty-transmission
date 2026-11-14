# Rusty Transmission: phased conversion plan

**Audience:** the agent (and sub-agents) executing the port. Read this whole document before starting; Phase 0 produces the detailed rulebook and ledger that later phases depend on.

## 1. Goal and scope

**Goal:** a fully functional Transmission client written in Rust, running in Docker: `transmission-daemon` with RPC and the web UI, plus the command-line tools.

**Method:** a line-by-line 1:1 translation that keeps names, structure and design, verified by the original tests, and only afterwards improved into idiomatic Rust.

Survey of upstream `main` at `e024d47` (9 Nov 2026); latest release tag at that time was `4.1.4`:

| Area | Size | Decision |
|---|---|---|
| `libtransmission/` | 181 files, ~66k lines (~46k `.cc`, ~20k `.h`) | Port (except `*-win32.cc`, `*.mm`) |
| `daemon/` | ~1.6k lines | Port (`daemon.cc`, `daemon-posix.cc`) |
| `utils/` (remote, create, edit, show) | ~4.9k lines | Port |
| `tests/libtransmission/`, `tests/utils/` | 68 files, ~25k lines + assets | Port tests; reuse `assets/` byte-for-byte |
| `web/` | JS | Not ported. Ship upstream's prebuilt web assets as-is |
| `gtk/`, `qt/`, `macosx/`, `libtransmission-app/`, `cli/`, `android/`, Windows and macOS code, NLS | | Out of scope |

Target platform is Linux only (x86_64 and arm64 containers). Windows and Apple `#ifdef` branches are kept as comments and marked out of scope, not translated.

Largest files, which need splitting across agent contexts: `peer-mgr.cc` (3.1k), `rpcimpl.cc` (3.0k), `torrent.cc` (2.7k), `peer-msgs.cc` (2.4k), `session.cc` (2.2k), `announcer.cc` (1.8k).

## 2. Third-party policy: do not migrate what can be linked

**Rule:** if a dependency has a C API, keep the exact library upstream uses and call it over FFI. Only replace a dependency when it is a C++ template/header-only library, which Rust cannot link.

**Kept as-is (C API, linked over FFI):**

| Library | Used for |
|---|---|
| libevent | Event loop, timers, evbuffer, HTTP server for RPC |
| libcurl | Tracker and web-seed HTTP |
| OpenSSL | Hashing, RNG, crypto (choose this one backend; drop mbedTLS/wolfSSL/CCrypto options) |
| libutp | µTP transport |
| dht | Mainline DHT |
| libnatpmp, miniupnpc | Port forwarding |
| libdeflate | RPC compression, blocklists |
| libpsl | Public-suffix lookups |
| libb64, wildmat, crcany (crc32c) | Small helpers |

Build these from the same vendored submodules (Transmission's own forks) with `cc`/`cmake` in a `build.rs`, and generate bindings with `bindgen`, so the Rust build links the same code as the C++ build. Put all bindings in dedicated `*-sys` crates in the workspace; no other crate declares `extern "C"`.

**Must be replaced (C++-only, cannot be linked):**

| Library | Uses | Rust replacement |
|---|---|---|
| fmt | 81 includes | `format!`/`write!`; document any format-spec differences |
| small (vector/map/set) | 21 | `smallvec` or plain `Vec`/`BTreeMap` |
| rapidjson | 8 | `serde_json`; output must match byte-for-byte where tests demand it |
| sigslot | 3 | Small hand-written observer type with the same names |
| fast_float, utfcpp, wide-integer | 1 each | std parsing, std `str`/`bstr`, `u128` or a big-int crate if needed |
| googletest | tests | Rust built-in test harness |
| C++ standard library | everywhere | Rust `std`, mapped per the rulebook |

Each replacement is a behavioural risk. Every one gets an entry in `DEVIATIONS.md` and targeted differential tests in Phase 4.

## 3. Translation rules (rulebook seed)

Phase 0 expands these into `RULEBOOK.md`. Phase 1 revises it. After that, changes go through the orchestrator only.

1. **Line format.** Every original line appears as `// <original line>` immediately followed by its Rust line(s). Lines with no Rust equivalent (`#include`, forward declarations, out-of-scope `#ifdef` branches) are kept as comments with a `// [no-equivalent: <reason>]` tag.
2. **File mapping.** One `.rs` module per `.h`/`.cc` pair, header lines first, then source lines, same order as upstream. Module names mirror file names (`peer-mgr.cc` becomes `peer_mgr.rs`).
3. **Names.** Identifiers are kept exactly (`tr_torrentStart`, `tr_peerMgr`), with naming lints disabled crate-wide. Overloads get a suffix scheme defined in the rulebook.
4. **Design.** Same types, same functions, same control flow. No reordering, merging, or "while I'm here" fixes. Upstream bugs are translated, then logged in `UPSTREAM_BUGS.md`.
5. **Construct mapping.** The rulebook must define one mapping each for: classes and inheritance (traits; the `Mediator` interfaces matter because tests inject through them), templates, destructors/RAII, `std::optional`/`variant`/`string_view`, callbacks with `void*` user data, macros, integer conversions and overflow (C++ wraps or truncates silently; Rust panics in debug).
6. **`unsafe` policy.** Raw pointers and `unsafe` are allowed through Phase 5 wherever a safe form would change the design. Each block carries a `// SAFETY:` note. The count is tracked as the main Phase 6 metric.
7. **Deviation log.** Any change that is not a direct translation (to compile, to pass tests, a replaced library) is recorded in `DEVIATIONS.md` with file, line, and reason.

## 4. Phases

### Phase 0: Baseline and foundations

- Pin the baseline: a release tag (recommended) and its commit hash. Re-run the survey above against it.
- Build the C++ reference in Docker; run its test suite; store the results as the reference pass list. Keep this image, since Phase 4 uses it as the oracle.
- Generate the module dependency graph from `#include`s and derive the wave order.
- Create `LEDGER.md` (or CSV): one row per source and test file with upstream commit, wave, owner, and status (translated, line-checked, compiles, tests pass, reviewed).
- Write `RULEBOOK.md` from section 3.
- Build the tooling: the **line checker** (extracts `//` original-line comments from a `.rs` file and diffs them against the upstream file; must match exactly and in order), the cargo workspace, the `*-sys` crates for section 2, and CI running build, tests and line checker.

**Exit:** reference image and pass list exist; all `*-sys` crates build and link in a Linux container; line checker works on a sample; ledger is populated.

### Phase 1: Pilot

Take three modules through the full pipeline (translate, line-check, compile, translate tests, pass): a pure leaf module (e.g. bitfield), a parser (e.g. benc/variant), and one that touches FFI (e.g. crypto utilities over OpenSSL).

**Exit:** all three pass their translated tests; the rulebook is revised with everything learned; per-line effort is measured so the waves can be sized.

### Phase 2: Translation in dependency-ordered waves

The "translate, then compile with minimal changes, then pass tests with minimal changes" sequence is applied **per wave, not repo-wide**, so errors do not compound across 90k lines. A wave starts only when the previous one compiles and passes.

The grouping below is indicative; the Phase 0 dependency graph is authoritative.

| Wave | Contents |
|---|---|
| 1. Foundations | Utilities, errors, quarks, strings, values, logging, bitfield, block info, POSIX file layer, platform paths, timers, crypto |
| 2. Data formats | Variant, benc, JSON, serializer, settings, api-compat, torrent metainfo, magnet, makemeta, announce list, web utils, blocklist, client IDs |
| 3. I/O and network | Net, peer socket and I/O, bandwidth, DNS, web (curl), µTP glue, port forwarding, LPD, DHT glue, IP cache, watchdir, subprocess, open files, cache, verify |
| 4. Core protocol | Handshake, encryption, peer messages, peer manager, wishlist, announcers (HTTP/UDP), torrent, torrents, resume, completion, session, queueing, BEP 55 |
| 5. RPC and programs | `rpcimpl`, `rpc-server`, daemon, remote, create, edit, show |

Per module, in order:

1. Translator agent produces the `.rs` file following the rulebook.
2. Line checker passes.
3. A **different** agent translates the module's test file (same line format). Separate agents reduce the chance that the same misreading lands in both code and test.
4. Build-fix agent makes it compile with minimal changes, logging each in `DEVIATIONS.md`.
5. Tests run. Each failure is classified as a code translation error, a test translation error, or a replaced-library difference, then fixed minimally.
6. Reviewer agent spot-checks the translation against the original and signs off in the ledger.

**Exit per wave:** every module is line-checked, compiling, passing, and reviewed.

### Phase 3: Whole-system green

- Full workspace builds with no stubs left.
- Every test in the reference pass list has a passing Rust counterpart. Any test skipped or changed needs a written justification.
- The Rust daemon starts, serves the web UI, and answers `transmission-remote`.

**Exit:** test parity with the reference pass list; `DEVIATIONS.md` reviewed end to end.

### Phase 4: Differential and integration validation

The unit tests mostly cover parsing and internal logic, not live network behaviour, so this phase is what establishes "fully functional".

- **Test swarm in Docker Compose:** a private tracker, C++ reference daemons, and Rust daemons. Scenarios: download and seed in both directions between implementations, magnet links, encryption modes, µTP and TCP, DHT, LPD, PEX, web seeds, UDP and HTTP trackers, move/rename/verify/remove, queueing, speed limits, watch directory, blocklist.
- **RPC differential:** send the same request sequence to both daemons and diff the JSON responses.
- **On-disk compatibility:** a config directory (`settings.json`, resume files, torrents) written by one implementation must load in the other.
- **Differential fuzzing:** benc, JSON, metainfo, magnet and peer-message parsers fed identical inputs; outputs must agree.
- **Memory checks:** sanitizers on the full binary and Miri on the modules that do not cross FFI.
- **Soak:** multi-day run with many torrents, watching memory, file descriptors, and CPU against the reference.

**Exit:** all scenarios pass; no unexplained RPC or file-format differences; soak is stable.

### Phase 5: Docker delivery

- Multi-stage Dockerfile: builder with the Rust toolchain and C build tools; slim runtime with only the binaries, the required shared libraries, CA certificates, and the web assets.
- Non-root user; volumes for `/config`, `/downloads`, `/watch`; RPC port 9091 and peer port 51413 (TCP and UDP); health check on RPC; settings overridable by environment or mounted `settings.json`.
- Images for amd64 and arm64; example Compose file; CI builds and runs a smoke test from the Phase 4 suite on every image.

**Exit:** a fresh `docker run` downloads and seeds a real torrent and is manageable from the web UI and `transmission-remote`.

### Phase 6: Rust improvements (only after Phase 5)

- One module at a time, with unit tests and the Phase 4 suite as the guard.
- Priorities: remove `unsafe`, replace raw pointers with ownership and lifetimes, introduce `Result`-based errors, then consider concurrency and API changes.
- Replacing a kept C library is considered only here, and only with a concrete benefit.
- **Trade-off to accept explicitly:** once a module is refactored it loses its 1:1 line mapping, and upstream changes to it must then be ported by hand. Refactor stable modules first.

### Continuous track: following upstream (starts with Phase 2)

- The ledger records the upstream commit each file was translated from.
- On each upstream release tag (not every `main` commit), diff the in-scope files against the recorded commits.
- Classify each change: applies (port it in the same line format and update the ledger), out of scope (GUI, Windows, macOS), or defer (touches a module not yet translated; just bump its target commit).
- New upstream tests are ported with the change they accompany.

## 5. Agent sessions

| Session | Responsibility | Key rules |
|---|---|---|
| Orchestrator | Owns ledger, rulebook, wave scheduling | Only role allowed to change the rulebook |
| Dependencies/FFI | `*-sys` crates and library replacements | No logic outside bindings and thin shims |
| Translator | One module per task | Rulebook only; no fixes, no improvements; must pass line checker |
| Test translator | One test file per task | Never the same agent instance that translated the module |
| Build-fix | Compile and test failures | Minimal change; every change logged as a deviation |
| Reviewer | Translation fidelity and sign-off | Reads original and translation side by side; does not edit |
| Validation | Phase 4 swarm, differential tools, fuzzing | Treats the C++ reference as the oracle |
| Docker/CI | Images and pipelines | |
| Upstream watch | Continuous track | Files tasks; does not port directly |

Files over ~1,500 lines are split at function boundaries into several translator tasks, with the line checker run on the reassembled file.

## 6. Decisions needed from the project owner

1. **Baseline:** latest release tag (recommended, stable) or `main` (newer, still moving).
2. **Crypto backend:** OpenSSL is assumed.
3. **Licence:** the port is a derivative work of Transmission and should keep its licensing (see upstream `COPYING`); confirm before publishing anything. This is not legal advice.
4. **Repository:** where the Rust workspace lives and whether upstream is tracked as a submodule (recommended, so the line checker and upstream diffs have a fixed reference).

## 7. Main risks

- **Translated tests share translation errors with the code.** Only a handful of the 68 test files go through the public session API; most exercise internal C++ classes directly, so they cannot be run unmodified against Rust and must be translated. Mitigations: separate agents, the reviewer, and the Phase 4 differential suite against the real C++ binary.
- **Replaced C++ libraries change behaviour subtly** (number formatting, JSON escaping, container ordering). Mitigation: deviation log plus differential fuzzing.
- **Callback-heavy libevent code against Rust ownership.** Mitigation: the Phase 1–5 `unsafe` policy; do not redesign early.
- **Upstream drift during a long port.** Mitigation: pinned baseline, per-file commits in the ledger, release-tag cadence.
