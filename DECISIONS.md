# Decisions

Format: `D-NNN (phase, date): decision. Reason.` Append only; supersede by a new entry.

## Owner decisions (from OPERATING_RULES.md)

- D-001 (P0, 2026-11-14): Baseline is upstream tag `4.1.4` = commit `a6d907d9ea2313143af714d7830feb6c1b60b84c`. Owner decision.
- D-002 (P0, 2026-11-14): Crypto backend is OpenSSL only. Owner decision.
- D-003 (P0, 2026-11-14): Upstream tracked as git submodule at `upstream/`, pinned to D-001 (third-party submodules initialised recursively). Upstream `COPYING` copied to repo root. Owner decision.

## Phase 0 coordination decisions

- D-004 (P0, 2026-11-14): Work happens on branch `port`; commits end with `Co-Authored-By: Claude <noreply@anthropic.com>` (OPERATING_RULES wins over the harness default trailer).
- D-005 (P0, 2026-11-14): **Line format (refines PLAN §3 rule 1).** A plain `// <original line>` cannot be told apart from translated comments, `// SAFETY:` notes and upstream `//` comments, so original lines use a dedicated marker:
  - Section start: `//@ upstream: <path relative to upstream/>` (e.g. `//@ upstream: libtransmission/bitfield.h`). A `.rs` file holds one section per upstream file it translates: header section first, then source section (PLAN §3 rule 2).
  - Original line: `//| <exact original text>`; an empty original line is `//|`. Leading whitespace before `//|` is ignored (rustfmt re-indents comments); everything after `//| ` is the original text verbatim, including its own indentation.
  - Only lines whose first non-whitespace characters are `//|` or `//@` are markers.
  - No-equivalent tag: an original line with no Rust counterpart is followed by `// [no-equivalent: <reason>]`. Blank and comment-only original lines need no tag.
  - Line checker compares, per section, the `//|` lines in order against the upstream file at the pinned commit. Comparison is exact except that trailing whitespace is stripped on both sides and the file's final newline is ignored.
- D-006 (P0, 2026-11-14): Ledger is `LEDGER.csv` (machine-editable) — one row per upstream file in scope (source, header and test files separately), with the target `.rs` path column linking `.h`/`.cc` pairs.
- D-007 (P0, 2026-11-14): Container base is Debian 13 "trixie" for both the C++ reference image and the Rust dev image, so both link the same system OpenSSL and libcurl. All images pinned by tag (and recorded digest).
- D-008 (P0, 2026-11-14): Workspace layout: root `Cargo.toml` with members `crates/*` and `tools/*`. FFI crates are named `tr-<lib>-sys` (prefix avoids crates.io name clashes such as `openssl-sys`, `curl-sys`, `libz-sys`).
- D-009 (P0, 2026-11-14): Vendored C libraries (libevent, libutp, dht, libnatpmp, miniupnpc, libdeflate, libpsl, libb64, wildmat, crcany) are built from `upstream/third-party/` in `build.rs`. OpenSSL and libcurl are not vendored upstream and are linked from the Debian system packages via pkg-config.
- D-010 (P0, 2026-11-14): The C++ reference is built with vendored third-party libraries (upstream `USE_SYSTEM_*=OFF` where offered) and `WITH_CRYPTO=openssl`, so the oracle runs the same C code as the Rust build.
- D-011 (P0, 2026-11-14): CI is defined as `scripts/ci.sh` (runs everything inside the dev container) plus a GitHub Actions workflow that calls it. Since nothing is pushed, evidence for CI is a local run of `scripts/ci.sh`.
- D-012 (P0, 2026-11-14): **Crate layout for translated code.** `upstream/libtransmission/<stem>.{h,cc}` → `crates/libtransmission/src/<stem_with_underscores>.rs`; `upstream/daemon/*` → `crates/daemon/src/…`; `upstream/utils/<x>.cc` → `crates/utils/src/<x>.rs` (binaries `transmission-remote|create|edit|show` declared in `crates/utils`); `upstream/tests/libtransmission/<stem>.{h,cc}` → `crates/libtransmission/src/tests/<stem_with_underscores>.rs` (in-crate `#[cfg(test)]` modules, so tests reach crate internals as upstream tests reach C++ internals); `upstream/tests/utils/*` → `crates/utils/src/tests/…`. Test assets are read from `upstream/tests/…/assets` in place, never copied.
- D-013 (P0, 2026-11-14): Rust toolchain pinned to image `rust:1.100.0-trixie` (rustc 1.100.0, 2026-11-09; digest `sha256:0b0ea86881537b3f645aace7e8e39556289f8787db057317c8d4978548213b9e` for `rust:1-trixie` at pin time). Base for reference image: `debian:trixie-slim` (`sha256:a72b4433de1cf7d6bae0c4cee74d0547f58601a643b3375f070c51600d63b6b2`).
- D-014 (P0, 2026-11-14): Root `Cargo.toml` excludes `tools/depgraph` (Python only). Shared bindgen/cc versions live in `[workspace.dependencies]`. Dev image `rusty-transmission/dev:latest` (`docker/dev/Dockerfile`), entered via `scripts/dev.sh`, with `CARGO_TARGET_DIR=/w/target/linux`.
- D-015 (P0, 2026-11-14): Line checker semantics: a section must cover its whole upstream file (missing/extra lines are errors); a duplicate section is an error; exit codes 0 pass, 1 check failure, 2 usage. `line-check scaffold` generates the starting skeleton for translators.
- D-016 (P0, 2026-11-14): Wave order is derived from the acyclic header (interface) include graph, not the full graph: the full graph has a 59-module SCC (~49k lines) formed by `.cc` includes, which would collapse waves 2–5 into one. The 31 `.cc` forward references to later waves are listed in DEPGRAPH.md; how a wave compiles despite them (Rust needs bodies, not declarations) is an open item for the Phase 1 rulebook revision. Out of scope additionally: crypto-utils-ccrypto/mbedtls/wolfssl, watchdir-kqueue, orphan tests/libtransmission/dns-test.cc (not in upstream's test CMake list). `version.h.in` is ported as a header.
- D-017 (P0, 2026-11-14): `test-fixtures.h` depends on session-level modules, which pulls 52 test files into wave 5. DEPGRAPH.md records the waves those tests would get without the fixture edge. Resolving this (e.g. splitting the fixture translation) is a Phase 1 rulebook item; Phase 0 keeps the strict assignment in LEDGER.csv.
