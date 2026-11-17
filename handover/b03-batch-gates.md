# B03 batch gate brief (track B, COORD 9; user rulings D-626, D-628)

Binding: `RULEBOOK-OPS.md` ("Waiting", "Gates", "Gate locks"). Waiting: never a background shell, except a job over ~9 min started as `nohup sh -c '<cmd>; echo $? > <log>.rc' > <log> 2>&1 &` and then blocked on with repeated foreground calls (`perl -e 'for(1..53){exit 0 if -e $ARGV[0]; sleep 10} exit 1' <log>.rc`) until it exists; never end your turn while a job or wait is pending.

Locks: only the machine-wide gate locks, empty directories: `mkdir <full path>` to take (if it fails, wait with `perl -e 'for(1..53){exit 0 if mkdir $ARGV[0]; sleep 10} exit 1' <full path>`, repeated, never give up); release with the standalone command `rmdir <full path>`. No files inside, no other lock names. disk-compat: `/Users/amartins/Desktop/1um/rusty-transmission/target/gk.lock`; difftest-peer: `.../target/gpe2.lock`; docker-ci: `.../target/gdc.lock`. Never touch target/gpe.lock, target/heavyB.lock, target/heavyB2.lock. No heavy-slot locks: the COORD runs at most 2 gate workers at once.

MAIN=/Users/amartins/Desktop/1um/rusty-transmission. Batch tree WT=$MAIN/target/wt/B03 (branch B03, rebased on port; all 8 units). If `$WT/upstream` is empty: `cp -cR $MAIN/upstream/. $WT/upstream/` (never `git submodule update`). Docker for G0:
```
perl -e 'alarm shift; exec @ARGV or die' 5400 docker run --rm -i --name B03-gate-<n>-build -v "$WT":/w -v "$MAIN/upstream":/w/upstream:ro \
  -v rusty-transmission-cargo-registry:/usr/local/cargo/registry -w /w -e CARGO_TARGET_DIR=/w/target/linux -e CARGO_BUILD_JOBS=4 \
  rusty-transmission/dev:latest bash /w/scripts/ci-inner.sh
```
Do not edit code or commit. A transient build/link failure (e.g. missing rcgu.o): retry once. A gate failure: stop that gate and report (log path, failing lines, unit concerned); continue with your other gates unless the failure is a build failure.

Baselines (port, after B02 and B04a): G0 `ci-logs/ci-audit-B04a.log` (842/0/14, unsafe TOTAL 3810). GPe `ci-logs/GPe-B02-batch.log`. GK `ci-logs/disk-compat-B02-batch.log` (57 file / 41 view). GP `ci-logs/GP-B02-batch.log`. GRPC `ci-logs/rpc-diff-B02-batch.log`. GS `ci-logs/swarm-B02-batch-*.log`. Expected B03 differences: GPe per `docs/audit/batches/B03/gpe-differences.md` (BUG-04, BUG-05, BUG-23, BUG-27 inputs only); GP only BUG-26's rejected input classes (docs/audit/batches/B03/BUG-26.md) and BUG-27; GRPC possibly `manualAnnounceTime` (BUG-23); GK changes only if explained by a B03 DEV row (BUG-05, 26, 28, 35).

Gates (run from WT: `cd $WT && ...`; outputs to `$MAIN/ci-logs/<name>`):
- G0 -> `ci-B03-batch.log`: CI PASSED; passed >= 842 + the batch's new tests, 0 failed, ignored <= 14; MISSING 0; unsafe TOTAL and per-module production counts not above port's (test-file growth: list it); devcheck 0.
- GPe (gpe2.lock): `bash scripts/difftest-peer.sh`; copy its summary log to `GPe-B03-batch.log`.
- GK (gk.lock): `bash scripts/disk-compat.sh all` -> `disk-compat-B03-batch.log`.
- GP: `bash scripts/difftest-parsers.sh` -> `GP-B03-batch.log`.
- GRPC: `bash scripts/rpc-diff.sh` -> `rpc-diff-B03-batch.log`. GW: `bash scripts/smoke-webui.sh` -> `smoke-webui-B03-batch.log`.
- GS: `PROJ=swb bash scripts/swarm.sh <scenario>` (lowercase PROJ) for: rs-to-ref ref-to-rs tracker-smoke tracker-smoke-utp u8-verify u8-speed-up u8-speed-down u8-blocklist u8-move u8-rename u7-transport-mixed and the u7-lpd-* / u7-dht-* scenarios (`bash scripts/swarm.sh list`); one run per scenario; copy each to `swarm-B03-batch-<scenario>.log`.

Report (max 5 lines): per gate log path + verdict line (+ counts for G0, difference counts vs baseline for GPe/GK/GP/GRPC); failures with the unit concerned.
