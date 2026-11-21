# COORD 90 handover (track B, cell B86 gated, NOT landed), 2026-11-21

State
- Branch `B86`, worktree target/wt/B86-gate (kept for the landing; no build dir, upstream/ copy present). Head = the commit that adds this file (records only above the gated code).
- Gated code commit b43017a7 (= `git diff b43017a7 B86 -- crates scripts tools vendor Cargo.toml Cargo.lock` empty). Stacked on A88's landing code 0a65912d (bec3d33d + one comment line), which contains C87's code 8f34bfb3 and port 18dc8d67 (D-19044).
- Gate passed (docs/audit/batches/B86/GATE.md, D-9690): G0 ci-logs/ci-B86.log CI PASSED 1903/0/12 summed (base A88 ci-A88g.log 1889/0/12, +14 new tests); unsafe ci-logs/unsafe-B86.log 1809 (production 1194, tests 615) vs 0a65912d 1834 (1218/616); full ASan ci-logs/asan-B86-full.log rc 0, 189 groups (A88 185); GP gp-B86.log = difftest-parsers-B72.log; GL gl-B86.log = gl-B92.log; GRPC grpc-B86.log = grpc-A88g (2944 requests, 254 differing, as base). Loads in the *.load files.
- Heavy slots heavyB4/heavyB5 released. No Docker objects left (compose -p swb empty).

Done (D-9600..D-9690)
- UNS-03 done, S0..S4 (D-9620..D-9626; design docs/audit/batches/B86/UNS-03-design.md r2, test changes UNS-03-test-changes.md, list handover/wide-files.md). OWNER ruling: web.rs:747-766 changed for tr_url_parsed_t<'a>.
- PORT-01 done: shim/fmt.rs time_t row (D-9610), blocklist.rs size row (D-9611); tests port01b_*, port01c_*.
- HK-20c done (DEV peer_mgr_wishlist_test.722, D-9600). HK-29 closed "not shown" after 5 tries (D-9650, D-9651). HK-30 closed deliberate, shim/ 98 sites = 81 production + 17 library tests (D-9660; D-19044).

Next: landing (COORD 91)
1. Wait until C87 and A88 are on `port`. Landing check, run in the main checkout: `git diff --stat 0a65912d port -- crates scripts tools vendor Cargo.toml Cargo.lock` must print nothing.
2. If it prints nothing: in target/wt/B86-gate `git rebase port` (only record files can conflict: DECISIONS.md, DEVIATIONS.md, docs/audit/*.md, handover/wide-files.md; keep both sides). Then check `git diff --stat b43017a7 B86 -- crates scripts tools vendor Cargo.toml Cargo.lock` equals `git diff --stat 0a65912d port -- ...` style: concretely `git diff <port> B86 -- crates scripts tools vendor Cargo.toml Cargo.lock` must equal `git diff 0a65912d b43017a7 -- <same paths>` (compare the two outputs). No re-run (D-19044, D-19034).
3. If it prints anything (C87 or A88 code changed after 0a65912d): rebase B86 onto `port`, then re-run G0 (scripts/ci.sh), the unsafe count, full `scripts/asan.sh test` (rc 0) and the differential gates GP, GL, GRPC, comparing with the new base; fmt and devcheck first (RULEBOOK "Gates", "Builds", load rule D-19005). Tell the OWNER before starting.
4. Integrate under the lock: `mkdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`; checks: `git log port..B86 -i --grep='co-authored-by' --format=%h` prints nothing; `grep -n '^<<<<<<<\|^=======\|^>>>>>>>' DECISIONS.md DEVIATIONS.md docs/audit/*.md handover/*.md` nothing; `grep -o '^- D-[0-9]*' DECISIONS.md | sort | uniq -d` and `grep -o '^DEV [^ ]*' DEVIATIONS.md | sort | uniq -d` nothing; devcheck findings 0; then fast-forward port to B86 (`git merge --ff-only B86` in the main checkout on `port`); `rmdir /Users/amartins/Desktop/1um/rusty-transmission/target/port.lock`.
5. Clean-up owed after landing: `git worktree remove --force /Users/amartins/Desktop/1um/rusty-transmission/target/wt/B86-gate` (after `git status` there shows nothing but logs/upstream); `git branch -D B86`; set target/sched/inflight-B.txt to the next cell. No Docker objects and no other branches remain.

Gotchas
- Workers (haiku and sonnet) added `Co-Authored-By` lines despite the rule in three commits; they were stripped on B86 with `git filter-branch --msg-filter` (D-9690 record). Always run the co-author grep before integrating.
- test-names.py reports ordering artefacts (tr-openssl-sys error_string_known_codes printed before its Running header; stderr-interleaved status lines); check the log lines by hand (GATE.md).
- Gate scripts overwrite tracked ci-logs/*-p4.log files: restore with `git checkout -- <path>` before committing.
- GRPC needs BUILD=1 in a fresh worktree (no release daemon).
- Worker rules file for track B: target/sched/b86-worker-rules.md (reusable).

Clean-up done by COORD 90
- Free disk on /: 68Gi at gate start (61Gi before clean-up), 71Gi after.
- Worktrees removed: target/wt/B86-U3, B86-U3b, B86-P1, B86-P1b, B86-H29, B86-H30, B86-R (scratch worktrees B86-H29x, B86-H29y removed by their worker). Build dir target/wt/B86-gate/target deleted.
- Branches deleted (all their commits are in B86, checked by subject and D-lines): B86-U3 0ebcbb4c, B86-U3b 0f54ae9e, B86-P1 17f27a5f, B86-P1b 5ca11e07, B86-H29 5ddd0d4f, B86-H30 d4a18f2c, B86-R 2042c616.
