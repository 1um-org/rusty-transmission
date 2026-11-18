# A11 cell gate brief (track A, COORD 11; D-626, D-628). Binding: /Users/amartins/Desktop/1um/rusty-transmission/RULEBOOK-OPS.md ("Waiting", "Gates", "Gate locks")

MAIN=/Users/amartins/Desktop/1um/rusty-transmission ; WT=$MAIN/target/wt/A11 (branch A11, all units). Run everything from WT. Do not edit code or commit. Never touch the main checkout or `port`.

Waiting: never a background shell except the nohup form: `nohup sh -c '<cmd>; echo $? > <log>.rc' > <log> 2>&1 &`, then repeated foreground calls `perl -e 'for(1..50){exit 0 if -e $ARGV[0]; sleep 10} exit 1' <log>.rc` until the .rc exists. Never end your turn while a job or wait is pending.

Heavy slots: the COORD runs at most 2 gate workers; you run ONE docker/cargo job at a time. Gate locks (empty dirs; `mkdir <full path>` to take, wait with `perl -e 'for(1..50){exit 0 if mkdir $ARGV[0]; sleep 10} exit 1' <full path>` repeated, release with a standalone `rmdir <full path>`): difftest-peer `$MAIN/target/gpe2.lock`, disk-compat `$MAIN/target/gk.lock`. Never touch target/gpe.lock, target/heavyB*.lock, target/heavyC*.lock, target/heavyA*.lock. Swarm: `PROJ=swa` (lowercase).

G0 docker (host has no `timeout`):
```
perl -e 'alarm shift; exec @ARGV or die' 5400 docker run --rm -i --name A11-gate-<n>-build -v "$WT":/w -v "$MAIN/upstream":/w/upstream:ro \
  -v rusty-transmission-cargo-registry:/usr/local/cargo/registry -w /w -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 \
  rusty-transmission/dev:latest bash /w/scripts/ci-inner.sh
```
A transient build/link failure: retry once. A gate failure: report log path, failing lines, unit concerned (unit docs docs/audit/batches/A11/*.md); continue your other gates unless the build fails.

Baselines: G0 = latest port gate `ci-logs/ci-TB15.log` (read its counts + unsafe TOTAL; A11 is rebased on port 36509ac, head 3fdb57f), GRPC also `ci-logs/rpc-diff-TB15.log`; older, GL `ci-logs/GL-B02-batch.log`, GRPC `ci-logs/rpc-diff-B02-batch.log`, GS `ci-logs/swarm-B02-batch-*.log`.
Expected cell differences: GRPC alt-speed-time with begin>end wrap now like the reference (BUG-16c); GL `dht` cases may differ only by BUG-43c (bad/overflowing bootstrap ports skipped, DEV tr_dht.023); unsafe total may move: up in ip_cache.rs/webseed.rs (BUG-42) and torrent.rs test module (BUG-01), down in subprocess_posix.rs (BUG-47), peer_mgr*.rs (BUG-03): list per-module changes.

FRESH BINARIES (binding; the first run used stale daemons cloned from the base): before GRPC and GS, build from WT at its current HEAD: `bash scripts/dev.sh cargo build -p daemon -p utils` and `bash scripts/dev.sh cargo build --release -p daemon -p utils` (or the docker run above with those cargo commands), then check `ls -l target/linux/{debug,release}/transmission-daemon` is newer than `git log -1 --format=%ci`; run GRPC with `BUILD=1`. Put HEAD sha and binary timestamps at the top of your report.

Gates (outputs to $MAIN/ci-logs/):
- G0 -> `ci-A11-cell2.log`: CI PASSED; passed >= ci-TB15 passed + A11 new tests, 0 failed, ignored <= 14; MISSING 0; devcheck 0; per-module unsafe vs ci-TB15.log.
- GL: `bash scripts/difftest-lib.sh` -> `GL-A11-cell2.log`.
- GRPC: `bash scripts/rpc-diff.sh` -> `rpc-diff-A11-cell2.log`.
- GS: `PROJ=swa bash scripts/swarm.sh <scenario>` one run each: rs-to-ref ref-to-rs tracker-smoke tracker-smoke-utp u8-verify u8-speed-up u8-speed-down u8-blocklist u8-move u8-rename u7-transport-mixed u7-ws-rs u7-ws-ref and the u7-lpd-* / u7-dht-* scenarios (`bash scripts/swarm.sh list`) -> `swarm-A11-cell2-<scenario>.log`.
- GA: `bash scripts/asan.sh smoke` -> `asan-A11-cell2.log`.
- GM: `scripts/miri.sh` (read its header for usage), Stacked Borrows and Tree Borrows (`MIRI_TREE=1`) each: `MIRI_ONLY=PeerMgrWishlistTest MIRI_TIMEOUT=3000 peer_mgr_wishlist_test`, `session_alt_speeds_test`, `ip_cache_test` -> `miri-A11-cell2-<test>-{sb,tb}.log`; known TB rows: docs/audit/miri-tb-baseline.md. Plus `ip_cache_test` SB on the base (worktree `git -C $MAIN worktree add --detach $MAIN/target/wt/A11-base 36509ac`, clone target with `cp -cpR $MAIN/target/linux`) -> `miri-A11-base-ip_cache_test-sb.log` (BUG-42 before evidence).

Report (max 5 lines): per gate log path + verdict line (+ counts for G0, difference counts vs baseline for GL/GRPC); failures with the unit concerned.
