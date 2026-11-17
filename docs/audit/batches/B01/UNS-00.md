# UNS-00: supply-chain gate for new crates (deps.md P2, PD-2)

## What changed
- `vendor/`: `cargo vendor --locked` of the 32 crates.io crates in Cargo.lock (23 MB).
- `.cargo/config.toml`: source replacement `crates-io` -> `vendored-sources` (directory `vendor`). The existing `[env]` section is kept.
- `docker/daemon/Dockerfile`: `COPY .cargo`, `COPY vendor` into the builder; `cargo build --release --locked --offline`.
- `docker/daemon/Dockerfile.dockerignore`: re-includes `.cargo` and `vendor/` (`vendor/**` comes last, so the `**/target` rule does not drop `vendor/cc/src/target/`).
- `docker/dev/Dockerfile`: `cargo install --locked cargo-deny --version 0.21.0`.
- `tools/advisory-db/`: RustSec advisory-db snapshot, no `.git`, commit 233155b4025b854c68a4b199c0e32d7fd53291a2 (2026-11-17), with `SNAPSHOT`.
- `deny.toml`: `[advisories] db-path = "tools/advisory-db"`, `version = 2`, `db-urls = []`, one accepted ignore (below).
- `scripts/ci-inner.sh` step `[h]` (after `[g]`, before "CI PASSED").
- `docs/audit/crates.md`: table of the 32 crates (version, purpose, advisories, own unsafe, date checked).
- `scripts/docker-ci.sh` and `scripts/count-unsafe.sh` are unchanged: `docker-ci.sh` has no COPY list (the context is filtered by `Dockerfile.dockerignore`), so no edit was needed.

## Decisions (not in DECISIONS.md; COORD to decide whether to record)
- U-00-1 cargo-deny 0.21.0 pinned (latest on crates.io on 2026-11-17, rust-version 1.89 <= toolchain 1.100).
- U-00-2 cargo-deny needs the advisory DB as a git clone. The snapshot in the repo has no `.git`. Step `[h]` therefore builds a throwaway clone in a temp dir (`git init`, commit, `origin` = itself, so the `fetch` stays local), and runs `cargo deny --config <temp>/deny.toml`, with `db-path` rewritten to that dir. Nothing is written into the repo.
- U-00-3 Accepted finding: `RUSTSEC-2024-0436` (paste 1.0.15 unmaintained, archived by its author, no safe upgrade). paste is a direct dependency of libtransmission. It is listed in `deny.toml` `ignore` with a reason. Revisit when `paste` is replaced (a `pastey` fork exists) or at the next crate re-check.
- U-00-4 Own-unsafe figure: cargo-geiger was not installed, so the figure is a regex count of lines with `\bunsafe\b` in each crate's `.rs` files under `vendor/` (includes comments and tests; approximate). Total 2068 lines (libc 811, memchr 340, aho-corasick 227, bindgen 187, libloading 112, ...).
- U-00-5 cargo-deny warns "unable to check for yanked crates" (no index offline). Warnings only; `check advisories` does not check yanks.
- Build note: the daemon image's `source-hash` covers `Cargo.toml Cargo.lock crates` (unchanged). `vendor/` is not in the hash; a vendor change is tracked by Cargo.lock (`cargo vendor` must be rerun with the lock).

## Evidence
- Full gate, dev image, `--network none`: `ci-logs/ci-B01-UNS-00.log`. Ends with `CI PASSED`, `rc=0`. Steps [a]..[h] all pass. Step [h] prints `advisories ok`. Tests: 836 passed, 0 failed, 14 ignored (sum of all `test result` lines). count-unsafe: `TOTAL unsafe=3830 SAFETY=3820` (unchanged; the 3830 total includes only workspace crates, not vendor/).
- Negative check: a fake advisory (RUSTSEC-9999-0001 against log < 0.4.36) injected into a temp copy of the snapshot. `cargo deny check advisories` exit 1 (`deny-exit=1`), log `ci-logs/deny-inject-B01-UNS-00.log`. The repo's snapshot was not changed.
- Daemon image: `docker build -f docker/daemon/Dockerfile -t b01-uns00-check` (local tag only, not pushed). Log `ci-logs/dockerbuild-B01-UNS-00.log`, `rc=0`, 44 `Compiling` lines, 0 `Downloading`. Built from a staged copy of the worktree (plus `upstream/` from the main tree, which the worktree lacks; the submodule is not committed).
- Dev image: rebuilt as `rusty-transmission/dev:uns00` (log `ci-logs/dockerdev-B01-UNS-00.log`), tagged `rusty-transmission/dev:latest` after it built (`cargo deny 0.21.0` runs in it).

## Not done / notes
- count-unsafe and other gates did not trip on `vendor/`.
- The advisory snapshot is dated 2026-11-17; refresh it by re-cloning (`--depth 1`), copying without `.git`, and updating `SNAPSHOT` in its own commit.
