# COORD 47 handover (track A, cell A47, D-5300..D-5399), 2026-11-18

## State
- Cell A47 INTEGRATED: `port` fast-forwarded 336b7d8a -> 7bb1c5fc, gate logs + D-5390 in c8b7d17b. Records D-5300..D-5308, D-5390. Next free D-5391.
- Final gate on 7bb1c5fc (over B48, B50; D-642): G0 ci-logs/ci-A47c.log 1258/0/12 summed (ci-B50 1257/0/12), MISSING 0, devcheck 0, unsafe 3484 -> 3437 (no module grew); GS 15/15 gs-A47c-summary.log. Round 2 (over C46): GPe difftest-peer-A47b.log = C46; GS 15/15; GM SB+TB no UB (gm-A47b-peer-*.log). HK image gate: amd64 build+smoke PASS, arm64 build+smoke PASS, SBOM deterministic (img-/smoke-/sbom-A47-HKGATE*.log). HK-17 lane green (hk17-A47-HK17-run.log). No docker-ci.
- Cleanup: worktrees A47, A47-HK17, A47-HKIMG, A47-UNS04, A47-UNS04b, A47-UNS05b removed; no copy roots, containers, cell-tag images or swa resources left. Branches deleted (content on port, rebased ids differ): A47 7bb1c5fc, A47-HK17 45a27e9f, A47-HKIMG 530e502f, A47-UNS04 3dcc23ea, A47-UNS04b 1155471f, A47-UNS05b 4cedb173. Free disk: 69 GiB at start, 77 before round-2 gate, 107 GiB after cleanup. inflight-A.txt cleared. Briefs kept: target/sched/a47-toolkit.md, a47-gates.md.

## Done (notes docs/audit/batches/A47/*.md)
- HK-17 scripts/amd64-tests.sh (amd64 emulated `cargo test --workspace`; 2 Subprocess SpawnAsync* tests skipped under qemu-user, NOSKIP=1 runs them; D-5301). Run it with every checkpoint docker-ci.
- HK-15 entrypoint PUID/PGID guard + smoke 5c (D-5302). HK-16 offline CycloneDX SBOM, label, smoke 1b; sbom.jq in copy-sources.txt (D-5303). No DEV rows for image-only changes (D-5306).
- UNS-04: make_shared_cyclic/from_box_cyclic (Arc::new_cyclic), tau_announce_data -> Rc + cells (DEV announcer_udp.603), tr_peer_info -> Rc<RefCell> (PeerInfoPtr) in peer_mgr/peer_msgs (D-5304, D-5307).
- UNS-05: AssertSend gone from peer_io.rs, tests/peer_msgs_test.rs, session_modes.rs (file-private SessionCell with one documented unsafe impl Send) (D-5305, D-5308).

## Next
- UNS-04 raw sites left, with re-entrancy reasons (D-5307): SharedPtr<dyn tr_peerMsgs__virtual> (-> RW-14/15), session.rs ip_cache_.get() x9 and tr_ip_cache timers (-> UNS-14 / its file's unit), SharedPtr<tr_peerIo> flush callback (-> UNS-09a). UNS-05: only the non-pointer payloads of schedule-3 §3 remain (RS units).
- Per schedule-3 §4b row 9: UNS-14 -> UNS-09a -> UNS-09b are now unblocked by UNS-04.
- Owed: peer_mgr_wishlist_test under Miri times out (3 tests at 3000 s); peer_mgr has no Miri-runnable unit tests otherwise.

## Gotchas
- Keep-both rebase of record files re-adds rows a later commit deleted (docker_entrypoint.001, duplicate DEV id): after every rebase check `grep -o '^DEV [a-z_]*\.[0-9]*' DEVIATIONS.md | sort | uniq -d` and withdrawn rows.
- Fixers drop `//|` lines when rewriting code (line-check fail in G0 only): tell fixers of 1:1 modules to keep them and run line-check.
- scripts/docker-build.sh retags :latest: cell image builds use `docker buildx build` directly under a cell tag.
- A haiku gate worker gave up waiting for a slot and left a poll loop running; sonnet low did the same job fine.
- Two tracks' DEV ids collide after rebase (announcer_udp.602): pick ids after rebasing.
