# VR5m: verification of RF5m-1 (commit 9ac9c2e) against D-144 (a)-(e)

Verdict: **reject** (1 wrong-behaviour, 0 rule-violation, 2 cosmetic). Fix the UB-edit-300 text (item 1 below), then re-run the evidence.

Scope read: `git show 9ac9c2e` (all code, DEV, UB, Cargo and note hunks); crates/utils/src/create.rs 265-300, 566-584, 646-660; edit.rs 120-190, 205-335, 446-458, 760-790, 805-815; show.rs 580-590, 200-206, 330-336, 920-940; run_transmission_show.rs 1-80; DEVIATIONS.md (full, compared with 9ac9c2e^); UPSTREAM_BUGS.md 764-800; upstream/utils/edit.cc 55-58, 150-160, 320-323, 378-400; upstream/utils/show.cc 175-192, 296-306, 338-342, 460-478; upstream/utils/create.cc 266-276; R5m-1.md, R5m-2.md, R5m-3.md, R5m-common.md, RF5m-1-applied.md.

## Per D-144 item

- **(a) upstream bugs.**
  - UB-edit-300 (edit.rs:327-329): anchor present and upstream locator edit.cc:159 correct. **Reject**: the SAFETY note (edit.rs:328) says announce_list is live "unless the `-d` removal above erased it". This is false for a second reachable path: when the torrent has no `announce-list` key, `announce_list` stays null (edit.rs:213, set only inside the `tr_variantDictFindList` branch at 236), and `-d` of the only `announce` URL reaches the access at 329. Reproduced: `transmission-edit -d <announce> x.torrent` on an announce-only torrent aborts with `null reference produced` at crates/utils/src/edit.rs:329:71 (ci-logs/ub-edit-300-repro-p2w5-5m.log). Upstream reads an uninitialised pointer at edit.cc:159, the same UB class. The UB row and the SAFETY note must cover both cases (key erased, key never present).
  - UB-edit-301 (edit.rs:765, 784; upstream edit.cc:389, 399): correct. Minor (cosmetic): the row says a `-d` or `-r` change is lost with `-a` or `-s`; `-a` runs before `replaceURL`, so `-r` is lost only with `-s`.
  - UB-show-300 (show.rs:588; upstream show.cc:175, 300): correct. Upstream `compareSecondField` returns `l.substr(lpos) <= r.substr(rpos)` (show.cc:189), so ties are both-true as the DEV/UB text says.
  - COORD-b (no UB-edit-302): accepted. String payload is `Alt5(Vec<u8>)` (libtransmission variant.rs:989), so a map reallocation moves the header, not the bytes. I did not re-check AddList.
- **(b) switch arms.** edit.rs 97/100/114/115/86 literal patterns (edit.rs:133-180) match the upstream case letters. TR_OPT_UNK guard arms with an own-line reason: create.rs:290-291, edit.rs:187-189, show.rs:203 (show.100) and 334. No letter guard arms remain in create.rs or show.rs (grep). Pass.
- **(c) create.026** (create.rs:569-579): `while !is_ready && elapsed < 500 ms { sleep 5 ms }`, then break when ready. Returns within 5 ms of readiness, as upstream. DEV create.026 text is true. Pass. Cosmetic: the DEV locator is utils/create.cc:271, but `wait_for` is at create.cc:270 (271 is the `{`). Not changed by RF.
- **(d) F2-F5.**
  - F2: create.rs:651-652 comment has no tag, the same form as daemon.rs:2225-2226. Pass.
  - F3: run_transmission_show.rs:11 and :14 carry `[deviation: run_transmission_show.001]`; DEV locator "11, 14". Pass.
  - F4: run_transmission_show.rs:52-62 use `if let Ok` and `let _ = ...status()`; the compare step stays reachable, as upstream execute_process does. No DEV row needed. Pass.
  - F5: `tr-libevent-sys` removed from crates/utils/Cargo.toml and Cargo.lock (9ac9c2e). Build, clippy and tests pass without it. Pass.
- **(e) cosmetics.** edit.001/002/003 locators are now edit.cc:57, :322, :380 (verified). edit.004 text is updated (DEV row). T5m-2.md note updated. SAFETY "two lines above" (replaceURL, edit.rs:453) is correct. show.184 text names the extern stdout (show.rs:18). show.251 is utils/show.cc:10 with uses 341, 463, 477 (verified). Pass.
- **Rules checked across the commit:**
  - No `//|` or `//@` line removed or changed (git show 9ac9c2e: no removed `//|`/`//@` lines).
  - DEV ids: 1137 before and after, none deleted, none renamed. Changed rows are locator or text edits only.
  - Every DEV row in create, edit, show and run_transmission_show (95 rows) has its id on a tag line at or within 2 lines of the row locator (script check, 0 mismatches). The 3 bin-shim rows (create.250, edit.250, show.250) are out of scope.
  - New UB anchors exist: edit.rs:327, 765, 784; show.rs:588.
  - No new DEV rows were added.

## Evidence (sub-wave 5m, target/linux, lock held, foreground)

| step | log | result |
|---|---|---|
| cargo fmt --check | ci-logs/fmt-p2w5-5m-final.log | rc 0 |
| cargo build --workspace --all-targets | ci-logs/build-p2w5-5m-final.log | rc 0 |
| clippy -D warnings | ci-logs/clippy-p2w5-5m-final.log | rc 0 |
| line-check (all `//@` files, incl. create.rs 303, edit.rs 412, show.rs 479, run_transmission_show.rs 79) | ci-logs/line-check-p2w5-5m-final.log | all OK, rc 0; self-test good rc 0, altered rc 1 (expected) |
| cargo test --workspace | ci-logs/cargo-test-p2w5-5m-final.log | 741 passed / 0 failed / 14 ignored, rc 0 |
| pass-compare --ctest (same 58-file list as ci-logs/pass-compare-p2w5-BF5m.log) | ci-logs/pass-compare-p2w5-5m-final.log | 558/558/0/0 + ctest 6/6 = 564, rc 0 |
| count-unsafe | ci-logs/count-unsafe-p2w5-5m-final.log | unsafe 4191, SAFETY 4175, MISSING 0 (rc 0, no offenders) |
| count-stubs | ci-logs/count-stubs-p2w5-5m-final.log | 0 files, 0 items |
| UB-edit-300 reproduction (extra) | ci-logs/ub-edit-300-repro-p2w5-5m.log | panic at edit.rs:329:71, null reference (see (a)) |

CI PASSED was not printed as a single run (ci-inner.sh was not run as one script). Each step above ran separately with the same commands.

## Open items

1. **Blocker (RF5m-2 fix incomplete):** rewrite the SAFETY note at edit.rs:328 and the UB-edit-300 row (UB row "what"/"why-bug") to cover the null path (no `announce-list` key: announce_list is null) as well as the erased path. Access form may stay as ruled. Then re-run the line-check and the test step.
2. Cosmetic: UB-edit-301 "what" says `-r` is lost with `-a`; it is lost only with `-s`.
3. Cosmetic: DEV create.026 locator utils/create.cc:271; the `wait_for` line is create.cc:270.
4. COORD-b accepted on the Vec<u8> storage reading; AddList not re-read by VR5m.
