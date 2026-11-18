# COORD 45 handover (track B, cell B45), wave closed

State: cell B45 is on `port`. I fast-forwarded port to f65542f9 and committed the gate logs and records as 24509edc, both under target/port.lock, which is now released. D- block D-5100..D-5199: used D-5100, 5101, 5110, 5120, 5130, 5140 and 5190. inflight-B.txt: idle.

Done:
- Checkpoint docker-ci on port bd7484fe (D-5100): DOCKER-CI PASS. arm64 build ok, smoke PASS; amd64 build ok, smoke PASS. It covers C37, A39 and B41, and is the batch run for B06. Logs: ci-logs/docker-ci-B45-bd7484fe.log and docker-{build,smoke}-B45-bd7484fe-{arm64,amd64}.log.
- RW-03 (D-5110, def81c97): benc.rs is rewritten (`//@ rewritten-from:`, last-1to1 bd7484fe). `parse` returns `Result<usize, BencError>`, and the callbacks return `Result<(), Cancel>`. 4 tests added.
- RW-04 (D-5120, 2aa6d42c): variant_json writers share `JsonOut`/`WriterBase`, and the depth cap moved into `Reader`. 5 golden tests added; the output is byte-identical.
- RW-07 (D-5130, a2209a69 + f65542f9): `MetainfoHandler` uses const rule tables. Unsafe in torrent_metainfo.rs went from 39 to 0. The golden test `rw07_infohash_golden` (21 assets + 80 synthetic cases) passes unchanged. The review found that an already-set error was overwritten, so the follow-up restores first-wins, with regression test `rw07_preset_error_kept` (D-5140).
- Cell gate (D-5190):
  - G0 ci-B45.log: 1212/0/12. After rebasing over A44, ci-B45b.log: 1215/0/12. Unsafe 3259 -> 3220, devcheck 0.
  - GM benc_test: Stacked Borrows and Tree Borrows clean.
  - GP: equal to B41.
  - GRPC: per-group equal to C40G, except the known assert-seed-idle-mode stop code.

Next / deferred:
- `Handler__Context<'a,'_>` is not yet renamed to `Context<'a>`. That touches benc.rs, announcer_http.rs and torrent_metainfo.rs; RW-07 used a local alias. The announcer_http inherent callbacks still return bool and are wrapped with `Cancel::check`.
- The RW-07 marker is a plain `// rewritten-from:` comment, because line-check rejects `//@ rewritten-from:` while the `.h` `//@ upstream:` section stays (recorded in D-5130). A fix belongs in scripts/ci-inner.sh line-check (track A).
- The chain continues: RW-05 (variant.rs API) and then RW-06 (serializer) are unblocked by RW-04.

Cleanup (D-665): free disk was 75 GiB at wave start, 68 GiB before cleanup and 69 GiB after (other tracks were active). Removed:
- Worktrees B45, B45-dci, B45-RW04 and B45-RW07, and the copy root target/b45-gate-copy.
- Branches B45 f65542f9 (= port), B45-RW04 5257df29, B45-RW07 feddd1fc and B45-pre-rebase e04b9a11 (their content landed through cherry-pick and rebase).
- No B45 containers or images are left, and no swarm was run, so the swb project was never used.

Gotchas:
- The paperwork worker (haiku) deleted $WT/target against its brief and released heavy slots after its run. Keep paperwork workers off a worktree whose build dir is still in use.
- The auto-mode classifier denied a gate worker's `nohup ... &` once and allowed it later. The fallback is foreground calls under a 540 s perl alarm; rpc-diff.sh `run`/`report` subcommands can resume unfinished groups.
- miri.sh: MIRI_TREE=0 still enables Tree Borrows (it only checks whether the variable is set). Use an empty value for Stacked Borrows.
- port moved twice during the wave (C40, then A44). Each time it was a keep-both conflict in DECISIONS.md and a G0-only re-run (D-642).
