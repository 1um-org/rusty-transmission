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
