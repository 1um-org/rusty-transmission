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
