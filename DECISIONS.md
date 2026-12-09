# Decisions

One line per decision. Older decisions live in `rewrite-plan/07-decisions-risks/decisions-adrs.md`.

## Unraid deploy, W2 (2026-12-09, plan `rusty-mediabox-docs/claude/unraid-deploy-plan.md`, approved by agy)

- W2-1 `TR_PEER_PORT_FILE`: a valid port in the file beats `settings.json`, `TR_SETTING_PEER_PORT` and `-p` at load (also on SIGHUP reload); the VPN's forwarded port is the only one peers can reach.
- W2-2 A missing/empty/0/invalid port file never blocks startup: the current port stays and one warning is logged per load, and once per distinct bad value while polling.
- W2-3 Polling is every 30 s through `session-set peer_port` (`rebind_network`); it only reacts to a file change, so a port set by RPC stays until the file changes. A failed rebind is retried each poll and logged once per port. A SIGHUP reload resets the poller to the reloaded port so the file port is re-applied if the reload fell back. The apply runs inside the drive-loop arm (blocks other arms for one rebind, same as `sync_session`).
- W2-4 `transmission-daemon` gets `tokio` `test-util` as a dev-dependency only (already used by `tr-engine`, no lockfile change) for paused-clock poll tests; approved by agy with the W2 plan.
- W2-5 `DaemonError::ConfigUnwritable` becomes `DirUnwritable`, naming owner, mode and the Unraid fix (Docker Safe New Perms / `chown -R 99:100`). `/config` is always checked; `/downloads` and `/watch` only when the merged settings write there, so setups that never use those image volumes keep starting.
- W2-6 IPv6-disabled netns is covered by a docker-smoke case in the Unraid template shape (`container:` netns with `disable_ipv6=1`), not a separate harness.
- W2-7 Publish: native per-arch `cargo xtask image` (keeps the t2 size/user/ELF/SBOM gates), arch tags joined by `buildx imagetools`; an arch that fails is skipped with a warning. Today arm64 fails the existing 96 MiB gate (local arm64 image 119.9 MB, Debian arm64 base 101 MB vs 79 MB amd64), so only amd64 publishes until that cap is decided.
- W2-8 Unraid template has no `TZ` variable: Unraid injects `TZ` into every container and a template value would override it.
- W2-9 The daemon serves no web UI (`/transmission/web/` is 404 by design); the template points users at a Transmission remote client on `:9091/transmission/rpc`.
- W2-10 The non-Rust allowlist grows from 32 to 34 (`xtask/src/rules_lines.rs`, `check_dag.rs`, `task-dag.json`) for `.github/workflows/publish.yml` and `unraid/rusty-transmission.xml`; the four new `.rs` files are registered in `task-dag.json`; `tree-codec-app.md` is at its 300-line cap so it gets no rows.

## Docker debug info (2026-12-09, plan `rusty-mediabox-docs/claude/docker-debug-info-plan.md` rev 2, approved by agy)

- DD-1 Only the Docker builder overrides the release profile (`CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`, `STRIP=none`, `SPLIT_DEBUGINFO=off`, `RUSTFLAGS=-C link-arg=-Wl,--build-id=sha1`); `Cargo.toml` is unchanged, so local and tr-harness release builds stay as they were.
- DD-2 The builder copies the binary out of the BuildKit cache mount to `/out` before `objcopy --only-keep-debug` and `strip --strip-all`, so the cached `target/` binary is never modified. The shipped binary stays stripped (arm64 already fails the 96 MiB gate, W2-7).
- DD-3 No `-C force-unwind-tables=yes`: the stripped binary keeps `.eh_frame` under `panic = "abort"` on both amd64 and arm64 (checked by the `cargo xtask image` round trip on 2026-12-09; arm64 then fails only the existing 96 MiB gate, W2-7).
- DD-4 `cargo xtask image` exports the `.debug` file from the `FROM scratch AS debuginfo` stage (same `--platform` and `--build-arg`s, so the builder layer is reused) to `target/debuginfo/<arch>/` and runs a round trip in `rust:1.100.0-trixie` (Build-ID equal, `.eh_frame` present, a `transmission_daemon::` symbol resolves to `file.rs:line`); `publish.yml` uploads it with `actions/upload-artifact` v4.6.2 pinned by SHA. Workflow artifacts expire after 90 days; attaching `.debug` files to GitHub Releases on `v*` tags is a follow-up.
- DD-5 The panic hook (`panic_report.rs`) is installed in `main.rs` right after `Cli::parse`, replaces the default hook (printed once), writes one report directly to stderr and, with `--logfile`, appends it to that file; it never uses `log` (no `LogRing` mutex, works at `message-level 0` and before logging starts) and ignores every I/O error so it cannot panic again. The logfile is opened blocking (no `O_NONBLOCK`, unlike `run_logging.rs`) so the report is fully written before the abort; a `--logfile` FIFO with no reader would block the crash, which the plan accepts. No `RUST_BACKTRACE` in the image: the hook always captures and prints `{:#}` raw frames.
- DD-6 `load_base` comes from `/proc/self/maps` without `unsafe`: the lowest mapping of `/proc/self/exe` at file offset 0, read before the backtrace capture; anything else prints `load_base=unknown`.
- DD-7 `tr-engine` re-exports `build_commit` so the daemon reuses the one commit sanitizer without reaching into `tr_engine::stats`.
- DD-8 The subprocess test panics with `assert!(black_box(false), ..)` because `clippy::panic` (which also covers `panic_any`) may not be silenced. `xtask/src/main.rs` (300/300) drops one blank line to declare `image_debug`.
