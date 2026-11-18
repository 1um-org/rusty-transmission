# COORD 55 handover (track C, cell C55): wave closed

State: cell C55 is on `port` (fast-forward ae1ce980 -> 1904f0d0 under target/port.lock, released; records 90cde7a0). Rebased over A52 and B54 (D-642). D- block D-6100..D-6199: used D-6110 (BUG-49), D-6120 (UNS-14), D-6130 (UNS-16), D-6140 (UNS-17a), D-6190 (gate). inflight-C.txt is cleared. Briefs: target/sched/c55-toolkit.md, c55-gates.md, c55-gate0.md.

Done:
- Step 0 on port e5c08de4 (de924c16): checkpoint docker-ci cached PASS arm64+amd64 (ci-logs/docker-ci-C55-e5c08de4.log), AMD64-TESTS PASS 1266/0/12, GK 57/41 = C49 (disk-compat-C55.log).
- BUG-49 rest + UNS-15 rest (D-6110): callers moved to the safe forms; deleted `set_from_bools`, `tr_clientForId`. tests/log_queue.rs uses the Vec API (list form kept in its last phase). Notes docs/audit/batches/C55/.
- UNS-14 free files (D-6120): net.rs 88->58, blocklist.rs 6->0, web_utils_test 54->0, web_test 2->0; blocklist .bin format unchanged (GK equal); safe `tr_url_parsed_t` byte accessors for tests.
- UNS-17a lpd rest (D-6140): `info_hash_str` is an owned `[u8; 40]`; closes D-5230.
- UNS-16 part (D-6130): shim clocks on SystemTime/Instant (DEV shim.003), errno via std, stderr via std::io, TestInfo &CStr, C stdout/stderr statics gone from daemon.rs and create.rs, test_fixtures part.
- Gates (D-6190), final on ae1ce980: G0 ci-C55r.log CI PASSED 1285/0/12 = B54r, MISSING 0, devcheck 0, unsafe 3144 -> 3023 (no module grew); GRPC = B54 (2944/2690/254/29); GL 57 = B54; GS lpd x2 PASS. Round 1 on 20aef877: GP = base (difftest-parsers-C55base/C55), GPe = A52r, GK 57/41, GS dht PASS.

Next / deferred:
- Batch B10 is NOT complete. BUG-49 wrappers kept for callers in other files: `tr_env_key_exists` (web.rs:648-650), `tr_sha1::add` (makemeta.rs:958), `tr_rand_buffer` (tr_dht.rs:420 callback, tr_salt_shaker, tests/makemeta_test.rs:92), `tr_logGetQueue`/`tr_logFreeQueue` (tests/torrent_files_test.rs:375-404). B54 and A52 are on port now, so web.rs, makemeta.rs and the two tests are free unless B57/A56 hold them. TEST-ONLY wrappers (raw tr_logAddMessage, set_raw, set__3, tr_sha256::add, tr_rand_buffer_std, tr_rand_buffer_crypto raw, tr_crc32c raw) stay until DC. When B10 completes, the NO_CACHE docker-ci plus scripts/amd64-tests.sh is owed (D-675, D-677).
- UNS-14 rest: ip_cache.rs, tests/ip_cache_test.rs and the session.rs `ip_cache_` sites (B54 landed only after UNS-14 ran); `tr_url_parsed_t<'a>` (announcer.rs, announce_list.rs store it); `unsafe fn tr_urlPercentEncode*`; blocklist_test.rs raw `session_` (23 unsafe; `SessionTest::session()` already exists in test_fixtures.rs).
- UNS-16 rest: show.rs C stdout (`fflush`/`fputc`, so shim stdout stays C stdio), daemon `log_stream_` FILE*, test_fixtures depthFirstWalk/rimraf/blockingFileWrite (remove_test.rs raw callbacks), SHIM-B16, libtransmission tr_getopt.rs:104.
- UNS-17a rest: announcer_udp Mediator sendto (BUG-43b rest). UNS-15 rest: tzset in log.rs tests (no std form), platform *ToBuf -> DC.
- The step-0 docker-ci was the D-649 checkpoint (cached); C55 counts toward the next one.

Gotchas:
- The BUG-49 fixer first deleted wrappers whose only caller was a test, together with the test legs; review caught it (PLAN §1 rule 2: such functions and tests stay until DC). Tell fixers explicitly.
- A reviewer's "closed stderr regression" was not real: Rust std reopens closed fds 0-2 as /dev/null before main.
- A fixer commit carried a Co-Authored-By trailer (UNS-14 part 2); reworded on the unit branch before assembly (D-681). Put the rule in every worker prompt.
- The copy-root worktree checkout fails on the upstream submodule path: `git -c diff.ignoreSubmodules=all -c submodule.recurse=false checkout --detach <sha>` works.
- difftest-parsers had no recent baseline; one was made on e5c08de4 (difftest-parsers-C55base.log).

Cleanup (D-665): free disk 122 GiB at wave start, 111 GiB before cleanup, 114 GiB after (other tracks active). Removed worktrees target/wt/C55, C55-BUG49, C55-UNS14 (with build dir), C55-UNS16, C55-UNS17a, C55-gate (copy root, build dir deleted by the gate worker); scratch dirs target/wt/C55-BUG49-scratch, C55-gate-logs, file C55-gate-SYNCED. Branches deleted (content on port; rebased ids differ): C55 1904f0d0, C55-BUG49 dd564b6f, C55-UNS14 7c65b11d, C55-UNS16 95c89549, C55-UNS17a 10194164. `docker compose -p swc down -v` found nothing; no C55 containers or images. No locks held.
