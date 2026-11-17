# Audit improvement plan (Rusty Transmission, branch `port`)

Overview: rules, policy, decisions, gates, summary, batches and unit index. Unit details are in:
- `docs/audit/PLAN-units-hk.md`: housekeeping and tooling (HK-01..HK-14, UNS-00)
- `docs/audit/PLAN-units-bugs.md`: category 1, confirmed bugs (BUG-*)
- `docs/audit/PLAN-units-unsafe.md`: category 2, unsafe removal (UNS-*), with the C/FFI dependency table
- `docs/audit/PLAN-units-rewrites.md`: category 3, rewrites (RW-*)
- `docs/audit/PLAN-units-rustify-dc.md`: category 4, rustification and simplification (RS-*), and the final dead-code unit (DC-*)

Sources: `handover/coord-brief-audit.md` (STEP 4), `handover/phase-6.md` §1, 3a, 5-8, all 17 files in `docs/audit/review/`, `docs/audit/housekeeping.md`, `scripts/upstream-watch.py`, `handover/upstream-watch.md`, `docs/phase6/shutdown-timing.md`.

Live state and handovers: `handover/` (batch wip `handover/audit-batch-<id>-wip.md`, COORD handovers `handover/coord-<n>.md`; ops rules `RULEBOOK-OPS.md`).

## 1. Global rules (binding for every unit)

1. **No feature is removed.**
2. **No test is removed or weakened.** Tests may be added. A test may be adapted only where an internal API it calls is rewritten, and it keeps the same assertions. The single exception is the FINAL dead-code unit (DC-01..DC-05), under the user clarification quoted below.
3. **Behaviour is preserved**, except recorded bug fixes. Every behaviour change is a DEVIATIONS row; an upstream-inherited bug fix is a deliberate deviation from upstream and gets a DEV row, an UPSTREAM_BUGS note, a DECISIONS entry and a regression test that fails before the fix.
4. **DRY, YAGNI, KISS.** No over-engineering (fix over-engineering where found), keep cyclomatic complexity low, prefer the smallest change that removes a cause.
5. **Every unit is gated** by the full test suite, `scripts/ci.sh`, and the differential checks relevant to the unit (gate codes in §5). **Every batch** ends with `scripts/docker-ci.sh` on both platforms (`NO_CACHE=1` for the last batch of each category and for DC-05).
6. **Agents never run the public real-torrent download or a multi-day soak.** The user runs `scripts/real-torrent.sh rusty-transmission/transmission:latest` (acceptance test after the work) and then the 72 h soak (`handover/owner-handover.md` section 4a; harness unit HK-13).
7. Replacement order for anything replaced to remove `unsafe`: std, then an established, stable crate, then (port to safe Rust vs. adopt and improve a less-established crate). Wire compatibility with the C++ reference is kept and proven by the differential checks.
8. Modules still on the 1:1 mapping keep their `//|` line order (line-check stays green); a unit that cannot do so declares the module rewritten (§4).
9. Workers commit only their own paths, never push, and use the commit trailer the OWNER handover prescribes.

### The user's directive (verbatim)

"Re: Improvements not completed, do it. Also fix the bugs you are aware. Do the housekeeping. Investigate to remove as many as unsafe as possible. Write a handover so a new session can do the work since you are with a large context. Also plan: This was a simply idiomatic translation, now there are some improvements - rust like - that can and should be done. Spawn haiku agents to verify every file and check which one could be improved and if it could exist bugs or logic flaws on them, send them to an opus reviewer, which writes down what needs to be improved/fixed and where. Remember: safety is the core, no features should be removed. If a whole module can be re-written to be better, write it as part of the work. Do focus on DRY YAGNI KISS, and keeping thing simple and straight forward as possible, don't overengineer (if you find overengineering, fix it), try to keep low cyclomatic complexity; you are not allowed to remove tests (since they are all passing and valid)."

### The four user rulings (verbatim, from `handover/coord-brief-audit.md`)

USER RULING (added 2026-11-16, verbatim, binding): "No bugs should be kept, we must fix all of them."
Consequences: every confirmed bug gets a fix unit in the plan — including bugs inherited from upstream C++ (everything in UPSTREAM_BUGS.md, e.g. UB-peer_io-001, UB-session-551, UB-web_utils-001) and anything earlier recorded as "kept by decision" or "faithful translation". No "won't fix" category; a bug may only be listed as not-a-bug with written reasoning from an opus reviewer. Each upstream-inherited fix is recorded as a deliberate deviation from upstream. Reviewers also sweep DEVIATIONS.md, UPSTREAM_BUGS.md and DECISIONS.md for bugs that were knowingly left in. This ruling goes verbatim into the top-of-plan rules of `docs/audit/PLAN.md` and into `handover/owner-handover.md`.

USER CLARIFICATION (added 2026-11-16, verbatim, binding): "if a function is unused in the CODE and only on TESTS, it can be removed + the tests. This must be the last task so we ensure functionality"
Consequences: this is the single exception to "no test removed". The plan's FINAL unit (after every bug fix, unsafe removal, rewrite and simplification is done and green) is a dead-code sweep: functions/types with no caller in production code (non-test code of any binary or library crate, including FFI/exported entry points and anything reachable from the daemon, CLI tools or RPC) and referenced only from tests are removed together with exactly the tests that exercise only them. Each removal must be proven (compiler/tooling evidence of no production caller), listed in a removal log with the tests removed, and gated by the full suite, differential checks, docker-ci, and the user's acceptance test afterwards. Until that final unit, such functions and their tests stay. Auditors/reviewers tag candidates as TEST-ONLY in their findings so the final unit has a starting list. This clarification goes verbatim into the top-of-plan rules of `docs/audit/PLAN.md` and into `handover/owner-handover.md`.

USER RULE (added 2026-11-16, verbatim, binding): "if you are replacing something to remove an unsafe, prefer: std libs -> stabilished and well tested repos -> consider (migrate to RUST vs use a non-stabilished lib (and improve it))"
Consequences for reviewers and the plan: whenever an unsafe block or an FFI/C dependency (the tr-*-sys crates: libevent, libcurl, OpenSSL, libutp, dht, libnatpmp, miniupnpc, libdeflate, libpsl, libb64, wildmat, crc32c, and any hand-rolled unsafe container/helper) can be replaced, evaluate in this order and record the choice with a one-line justification: (1) the Rust standard library; (2) an established, well-tested, maintained crate (name it, with evidence: adoption, maintenance, audit status, its own unsafe footprint); (3) only if neither fits, compare porting the C code to safe Rust ourselves against adopting a less-established crate and improving it, and say which is recommended and why. The plan contains a table of every C/FFI dependency with its recommended replacement path, expected unsafe removed, risk and gate (wire-compatibility with the C++ reference must be kept — differential checks). This rule goes verbatim into the top-of-plan rules of `docs/audit/PLAN.md` and into `handover/owner-handover.md`.

USER CLARIFICATION on the replacement rule (added 2026-11-16, verbatim, binding): "it is OK to use a 'old' crate if the code is stable, no new issues, etc."
Consequence: for step (2) "established, well-tested crate", judge by stability, not recency — a crate with no recent releases still qualifies if it is finished and stable (no open correctness/security issues, no unresolved advisories, widely used, small or sound unsafe footprint). Do not reject a crate merely for being old or quiet; do reject one with unaddressed bugs or advisories. Goes verbatim next to the replacement rule in `docs/audit/PLAN.md` and `handover/owner-handover.md`.

## 2. Execution model

- One COORD per batch (§7), units closed fully one at a time or in parallel only where the unit says `Parallel: y` and the listed conflicts are not in flight. Work in worktrees `target/wt/<unit>` (D-602), integrate on `port`.
- A unit is **done** when: its code and tests are committed; its gates pass and their logs are in `ci-logs/<gate>-audit-<unit>.log`; its records exist (DEV/UPSTREAM_BUGS/DECISIONS/LEDGER as applicable); count-unsafe is reported.
- A batch is done when all its units are done and `scripts/docker-ci.sh` passes on both platforms from the batch's last code commit.
- Any newly found bug (e.g. by RS-01 or HK-12) becomes a new BUG unit; no won't-fix.

## 3. Plan decisions (recorded in DECISIONS by HK-01)

- **PD-1** Category order: HK litter/gate fixes → BUG → UNS → RW → RS → DC. Dependencies across categories are explicit per unit; nothing in a later category starts before its dependencies.
- **PD-2** The user's replacement rule supersedes D-605(4) (NO-GO on replacing kept C libraries) and the U11 Q4 "no crates.io dependency besides libc/paste" property. Adopted crates (`base64`, `flate2`/`miniz_oxide`, `publicsuffix`, `openssl`, `rustix`, `curl`, `mio`, `httparse`, `signal-hook`/`signal-hook-mio`) are vendored and gated by UNS-00; each adopting unit re-checks stability and advisories at adoption (crate facts in `deps.md` are from mid-2026). This also settles A05's "flate2 needs an owner ruling".
- **PD-3** Dead code and public API: a `pub use` re-export in `transmission.rs` is not a caller. The workspace has no `extern "C"`/`#[no_mangle]` exports from libtransmission and no external consumer crate, so public-API items with no production caller here are DC candidates; they are removed in DC-03 as one separate commit (revertable as a unit). Crate-internal dead code with no caller at all may go in the RS unit of its area.
- **PD-4** A14-B3: `transmission-remote --ssl` verifies certificates by default; opt-out by environment variable `TR_REMOTE_SSL_NO_VERIFY=1` (no new CLI flag, so usage output stays identical). DEV row.
- **PD-5** OpenSSL: use the `openssl` crate (same system library, D-002 unchanged). RustCrypto (A12 R4) is not adopted.
- **PD-6** Keep as FFI behind safe wrappers: libutp, jech dht, miniupnpc, and the libc calls listed in deps.md "Keep as FFI". Ports of libutp/dht and `igd-next` are not planned (YAGNI).
- **PD-7** libevent → `mio` is adopted, staged (RW-31a..f), with a go/no-go checkpoint after RW-31b.
- **PD-8** count-unsafe growth exceptions: BUG-15b (explicit `unsafe { AssertSend::new }` blocks) and BUG-55a/b/c (`unsafe fn` markers on raw-pointer APIs) may grow counts; UNS-05, RW-15c, RW-17, RW-20 remove them. Any other growth needs a DECISIONS entry (as D-610).

## 4. Policy for rewritten modules

- A rewritten module may drop its `// <original line>` (`//|`) mapping. It replaces the `//@ upstream: <path>` marker by `//@ rewritten-from: <path>` (same upstream path). `scripts/ci-inner.sh` step `[e]` selects files by `//@ upstream:`, so line-check skips rewritten files automatically; nothing else changes in CI.
- The 1:1 version stays retrievable at tag **`port-1to1-baseline`** (31c323b, local only, never moved or deleted). Because Phase 6 and this plan change modules after that tag, each rewrite also records the module's **last 1:1 commit** in LEDGER notes as `last-1to1:<sha>` (`git show <sha>:<rs_path>` gives the exact 1:1 text the rewrite started from).
- **How `scripts/upstream-watch.py` keeps working.** Today it classifies changed upstream files through `LEDGER.csv` (unchanged for rewritten modules: still `applies`), lists every `-U0` hunk with its upstream old/new lines and first changed line, and maps hunks to Rust lines through the `//@ upstream:` section and the N-th `//|` line. For a file without the section it currently prints `?` with the note "no '//@ upstream: …' section" (`upstream-watch.py:337-339`). HK-11 adds a fallback: map the hunk against `git show <last-1to1 or port-1to1-baseline>:<rs_path>` and print `<ref>@a-b`. The porter reads that 1:1 range to find the behaviour, then ports it semantically into the rewritten module, with a regression test derived from the upstream commit's test change; `docs/upstream-watch/RUNBOOK.md` gets a "Rewritten modules" section (HK-11). A dry rerun on `origin/4.1.x` must reproduce `docs/upstream-watch/worklist-4.1.x.md` byte for byte before any rewrite lands.
- **Records.** LEDGER row: notes `1:1 mapping dropped (<unit>), last-1to1:<sha>`, `line_checked` = `n/a (rewritten)`. DECISIONS: one entry per rewrite (why, target design, unit, gates). DEVIATIONS: a behaviour-preserving rewrite needs no per-line rows; DEV rows that point at lines of the old module are marked "superseded by <unit>" (withdrawn with a pointer) so devcheck stays green; every behaviour change gets a new row. UPSTREAM_BUGS: a note for every upstream bug fixed (deliberate deviation).

## 5. Gate codes (used in all unit files)

| Code | Meaning |
|---|---|
| G0 | `scripts/ci.sh` PASS: fmt, build, clippy, `cargo test --workspace` (passed ≥ previous, 0 failed, ignored ≤ 14; baseline 836/0/14), line-check, count-unsafe (MISSING 0), devcheck (after HK-04), cargo-deny (after UNS-00) |
| GR | new regression test that fails on the parent commit and passes after (every BUG unit) |
| GD | DEV row; for upstream-inherited bugs also UPSTREAM_BUGS note + DECISIONS entry (every BUG unit) |
| GU | count-unsafe total and per module do not grow (PD-8 exceptions), removed count stated (every UNS/RW unit) |
| GT | test count ≥ before, same names, assertion lines unchanged except adapted call shapes (every RW unit) |
| GP | `scripts/difftest-parsers.sh` (benc, magnet, json, metainfo vs reference; only listed deviations differ) |
| GL | `scripts/difftest-lib.sh` (31212 cases + remote runs) |
| GPe | `scripts/difftest-peer.sh` (21455 inputs; msgs/handshake modes) |
| GRPC | `scripts/rpc-diff.sh` (2944 requests; only recorded deviations differ) |
| GK | `scripts/disk-compat.sh all` (18 runs; difference counts unchanged unless explained) |
| GS | `scripts/swarm.sh` set: rs-to-ref, ref-to-rs, tracker-smoke, tracker-smoke-utp, u8-verify, u8-speed-up, u8-speed-down, u8-blocklist, u8-move, u8-rename, u7-transport-mixed, u7-lpd-* ×2, u7-dht-* ×2 (route per HK-05); units name extra scenarios |
| GW | `scripts/smoke-webui.sh` |
| GM(x) | `scripts/miri.sh x`, Stacked Borrows and Tree Borrows (`MIRI_TREE=1`) clean for the named tests (known rows per HK-10 baseline) |
| GA | `scripts/asan.sh smoke` (and `test` where named) |
| GDC | `scripts/docker-ci.sh` both platforms (batch end) |

## 6. Summary

| Category | Count | Notes |
|---|---|---|
| Confirmed bugs, total | **312** | 262 new review rows (221 + 41 HK-12 tools rows, D-621) + 50 ledger STILL-PRESENT (`ledger-bugs.md` §1); 8 review rows that restate ledger entries are not double-counted |
| … by severity | high 6, medium 58, low 248 | high: PW-B1, ANNOUNCER-B1, A07-B1, A07-B2, VARIANT-B1, DHT-UDP-B1 |
| … by area (new rows, H/M/L) | peer-mgr 10 (0/1/9), peer-wire 9 (1/3/5), torrent 12 (0/3/9), session 21 (0/7/14), rpc 15 (0/3/12), announcer 12 (1/1/10), metainfo 11 (2/1/8), variant 11 (1/4/6), disk-io 17 (0/3/14), net-web 9 (0/3/6), dht-udp 14 (1/3/10), core-utils 18 (0/3/15), shim-core 19 (0/4/15), utils-daemon 16 (0/3/13), tools-sys-infra 27 (0/2/25), HK-12 tools 41 (0/5/36) | ledger: 50 (0/9/41) |
| NOT-A-BUG with opus reasoning | 21 ledger entries + ~548 rejected haiku claims | in each review's "Rejected haiku claims" and `ledger-bugs.md` §3 |
| Investigation | 1 | BUG-54 (shutdown 10 s vs 15 s deadline, `shutdown-timing.md` open question) |
| BUG units | 71 | every confirmed id is in exactly one unit heading (`grep -n '<id>' docs/audit/PLAN-units-*.md`) |
| Unsafe now | **3926 incl. shim** (3830 excl. shim, 96 shim; tests included) | count-unsafe at VR (`handover/phase-6.md` §5); code unchanged since 153fc27 |
| Unsafe target | **≤ 950 incl. shim (−76 %)** | checkpoints: after cat. 1 ≤ 3926 + PD-8 exceptions; after cat. 2 ≤ 2,500; after cat. 3 ≤ 1,000; final ≤ 950. Floor: libutp, dht, miniupnpc, curl raw calls, kept libc (OFD lock, fork, getifaddrs, quotactl, localtime/strftime, set_errno), trampolines, sys link tests, test FFI |
| UNS units | 30 (+UNS-00) | reviewer estimate ~3,000 removable across areas |
| Rewrite candidates (reviews) | 50 | done as: 10 bug-fix units (observable, subprocess, bandwidth, alt_speeds, session_id, makemeta, file_capacity, tr_buffer, dht/lpd owner pattern, EvTimer), 6 UNS units (UnsafeGlobal, OutputIt, lru_cache, utils_ev, natpmp, peer_socket), torrent C-API as BUG-13, 33 RW units + 6 staged libevent→mio units |
| RS units | 17 | one per area + lints, tools, test DRY |
| Housekeeping/tooling units | 15 | HK-01..HK-14, UNS-00 |
| TEST-ONLY candidates | ~62 (+ ~60 items with no caller at all) | lists in each review's "TEST-ONLY candidates"; DC-01 re-derives them with compiler evidence |
| Batches | **24** | §7 |
| Units total | 176 | 14 HK + 71 BUG + 30 UNS + 39 RW + 17 RS + 5 DC |

**Top risks**
1. libevent → mio (RW-31*): threading model, timer ordering, HTTP edge cases. Mitigation: staged bridge, go/no-go after RW-31b, full gate set.
2. Event-order changes in peer_mgr R1 / peer_msgs R4 / torrent deferred emits / announcer core (RW-15*, RW-13b, BUG-11c, RW-20): mitigated by trace-log diffs of decisions and the swarm suite.
3. Session ownership (RW-19) crosses six areas; done last among session units.
4. web.rs + curl crate (RW-09): pause/resume, deadlines, shutdown (BUG-54 repro kept as a gate).
5. Intended rpc-diff/difftest deltas (BUG-19, BUG-23, BUG-26): every new difference must be listed in a DEV row before the gate counts as pass.
6. Aliasing fixes are mostly unverifiable by Miri today (FFI/fcntl stops); HK-10 baseline plus new session-less Miri tests narrow the gap; ASan cannot see aliasing.
7. Supply chain of new crates: vendored, cargo-deny, per-crate record (UNS-00).
8. line-check and `//|` order during simplifications of 1:1 modules (rule 8).

## 7. Batches (one COORD each, in order)

| # | Theme | Units |
|---|---|---|
| B01 | Setup, litter, gate exit codes | HK-01, HK-02, HK-03, HK-04, HK-05, HK-06, HK-09, HK-11, UNS-00 · status: done (62a4b62) |
| B02 | Harness, Miri TB baseline, tools audit | HK-07, HK-08, HK-10, HK-12, BUG-53, BUG-56, BUG-57, BUG-58, BUG-59, BUG-60, BUG-61, HK-14 · status: done (HK-12 closed earlier by COORD 3) |
| B03 | Remote input and data loss | BUG-04, BUG-05, BUG-26, BUG-27, BUG-28, BUG-35, BUG-20, BUG-23 · status: done (B03) |
| B04 | Core soundness primitives | BUG-46, BUG-16a, BUG-15b, BUG-31, BUG-34, BUG-50a, BUG-08 |
| B05 | Concurrency | BUG-10, BUG-15a, BUG-29, BUG-40, BUG-44, BUG-47, BUG-07, BUG-06 |
| B06 | peer_mgr and torrent aliasing | BUG-01, BUG-02, BUG-03, BUG-11a, BUG-11b, BUG-11c, BUG-12 |
| B07 | Session and RPC | BUG-14, BUG-16b, BUG-16c, BUG-17, BUG-19, BUG-21, BUG-54 |
| B08 | Announcer, net, DHT/UDP | BUG-24, BUG-25, BUG-41, BUG-42, BUG-43a, BUG-43b, BUG-43c, BUG-43d |
| B09 | Disk, parsers, crypto | BUG-30, BUG-32, BUG-33, BUG-36, BUG-37, BUG-38, BUG-39, BUG-45 |
| B10 | Core APIs, shim, CLI, daemon | BUG-49, BUG-50b, BUG-50c, BUG-51a, BUG-51b, BUG-52 |
| B11 | uTP tail and API soundness | BUG-09, BUG-13, BUG-55a, BUG-55b, BUG-55c, BUG-63, BUG-64, BUG-65 |
| B12 | Global state, funnels, first C deps | UNS-01, UNS-02, UNS-03, UNS-05, UNS-06, UNS-21, UNS-22, UNS-23 |
| B13 | Ownership, more C deps | UNS-04, UNS-07, UNS-08, UNS-24, UNS-25 |
| B14 | Local removals I | UNS-09a, UNS-09b, UNS-10, UNS-11, UNS-12, UNS-13a, UNS-13b, UNS-13c |
| B15 | Local removals II, natpmp | UNS-14, UNS-15, UNS-16, UNS-17a, UNS-17b, UNS-18, UNS-19, UNS-20, UNS-26 |
| B16 | Data and parser rewrites | RW-01, RW-02, RW-02b, RW-03, RW-04, RW-05, RW-06, RW-07, RW-16, RW-11 |
| B17 | Network and web rewrites | RW-08, RW-09, RW-10, RW-28, RW-29, RW-30 |
| B18 | Peer layer rewrites | RW-12, RW-13a, RW-13b, RW-14, RW-15a, RW-15b |
| B19 | Torrent, session, announcer rewrites | RW-27, RW-17, RW-18, RW-19, RW-15c, RW-20, RW-21 |
| B20 | RPC and CLI rewrites | RW-22, RW-23, RW-24, RW-25, RW-26 |
| B21 | libevent → mio (PD-7) | RW-31a, RW-31b, RW-31c, RW-31d, RW-31e, RW-31f |
| B22 | Rustification I | RS-01, RS-02, RS-03, RS-04, RS-05, RS-06, RS-07, RS-08 |
| B23 | Rustification II | RS-09, RS-10, RS-11, RS-12, RS-13, RS-14, RS-15, RS-16, RS-17 |
| B24 | Final: dead code, soak harness, verification | DC-01, DC-02, DC-03, DC-04, HK-13, DC-05 |

Within a batch, run units in the listed order where a later unit depends on an earlier one (dependencies are in each unit); otherwise run up to 4-6 in parallel, respecting each unit's conflict list. Batches B04, B06, B07, B19 contain `Parallel: n` units on shared hot files (`session.rs`, `torrent.rs`, `peer_mgr.rs`, `variant.rs`): serialize those.

## 8. Unit index

Housekeeping (`PLAN-units-hk.md`): HK-01 decisions record · HK-02 test litter · HK-03 ci-logs commit · HK-04 devcheck in CI · HK-05 swarm u7 route · HK-06 harness exit codes · HK-07 Docker/script hardening · HK-08 soak shutdown harness · HK-09 scratch/build dirs · HK-10 Miri TB baseline · HK-11 upstream-watch fallback · HK-12 tools audit gap · HK-13 soak harness for the 72 h run · UNS-00 crate supply-chain gate · HK-14 Miri sysroot vendor.

Bugs (`PLAN-units-bugs.md`): BUG-04 peer_msgs remote input · BUG-05 bitfield · BUG-26 metainfo parser · BUG-27 magnet · BUG-28 resume · BUG-35 block cache · BUG-20 blocklist gzip · BUG-23 announcer state · BUG-46 observable · BUG-16a EvTimer · BUG-15b shim Send/Sync · BUG-31 variant lifetimes · BUG-34 quark · BUG-50a shim API · BUG-08 MSE/arc4/peer-io slices · BUG-10 torrent cross-thread · BUG-15a session threads · BUG-29 makemeta worker · BUG-40 web tasks · BUG-47 subprocess · BUG-07 bandwidth · BUG-06 handshake · BUG-01 swarm doomed · BUG-02 peer_mgr counters · BUG-03 peer_mgr provenance · BUG-11a torrent casts/queue · BUG-11b torrent self-pointers · BUG-11c torrent emits · BUG-12 torrent misc · BUG-13 torrent C-API refs · BUG-14 session behaviour · BUG-16b session re-entrancy · BUG-16c alt speeds · BUG-17 session id · BUG-19 RPC validation · BUG-21 rpc_server lifetime · BUG-54 shutdown deadline · BUG-24 announcer soundness · BUG-25 UDP dual stack · BUG-41 net codecs/blocklist/mime · BUG-42 ip_cache/webseed provenance · BUG-43a DHT/LPD owner · BUG-43b UDP/uTP wrappers · BUG-43c DHT files · BUG-43d port forwarding · BUG-30 file maps · BUG-32 benc/JSON · BUG-33 serializer · BUG-36 file_posix loops · BUG-37 file capacity · BUG-38 tr_buffer/watchdir · BUG-39 disk tests · BUG-44 core utils · BUG-45 crypto/clients · BUG-49 core slice APIs · BUG-50b shim fmt/time · BUG-50c test infra · BUG-51a edit/show/create · BUG-51b remote · BUG-52 daemon · BUG-53 tools/sys crates · BUG-56 swarm lab servers · BUG-57 soak and stall measurement · BUG-58 rpcdiff and diskcompat harness · BUG-59 gate tools · BUG-60 difftest Python comparers · BUG-61 C++ reference drivers · BUG-09 uTP tail · BUG-55a session API marking · BUG-55b peer_mgr facade marking · BUG-55c metainfo/announcer API · BUG-63 load-tolerant verify waits · BUG-64 start after verify · BUG-65 block cache trim index.

Unsafe (`PLAN-units-unsafe.md`): UNS-01 UnsafeGlobal · UNS-02 RecursiveRawGuard · UNS-03 OutputIt · UNS-04 SharedPtr funnel · UNS-05 session work items · UNS-06 FetchOptions closure · UNS-07 torrent ownership · UNS-08 peer_mgr local · UNS-09a peer_socket/peer_io · UNS-09b peer_msgs · UNS-10 announcer · UNS-11 metainfo/resume · UNS-12 variant · UNS-13a file layer std · UNS-13b lru_cache · UNS-13c cache/watchdir/tests · UNS-14 net/web_utils/ip_cache/blocklist · UNS-15 core utils · UNS-16 shim · UNS-17a DHT/LPD/UDP · UNS-17b port forwarding/utils_ev · UNS-18 rpcimpl · UNS-19 daemon/utils · UNS-20 difftest · UNS-21 libb64 · UNS-22 wildmat · UNS-23 libdeflate · UNS-24 libpsl · UNS-25 OpenSSL · UNS-26 libnatpmp.

Rewrites (`PLAN-units-rewrites.md`): RW-01 tr_strbuf · RW-02 values · RW-02b values rest · RW-03 benc · RW-04 variant_json · RW-05 variant API · RW-06 serializer · RW-07 MetainfoHandler · RW-16 resume · RW-11 cache · RW-08 net + sockets · RW-09 web + curl · RW-10 webseed · RW-28 upnp · RW-12 handshake · RW-13a/b peer_msgs · RW-14 wishlist · RW-15a/b/c peer_mgr · RW-27 torrent model · RW-17 session C-API · RW-18 setSettings · RW-19 session ownership · RW-20 announcer core · RW-21 UDP tracker · RW-22 rpcimpl · RW-23 rpc_server · RW-24 remote · RW-25 daemon · RW-26 edit · RW-29 test fixtures · RW-30 soak-long.sh · RW-31a..f libevent → mio.

Rustification and dead code (`PLAN-units-rustify-dc.md`): RS-01 lints · RS-02 peer-mgr · RS-03 peer-wire · RS-04 torrent · RS-05 session · RS-06 rpc · RS-07 announcer · RS-08 metainfo · RS-09 variant · RS-10 disk-io · RS-11 net-web · RS-12 dht-udp · RS-13 core-utils · RS-14 shim · RS-15 utils/daemon · RS-16 tools/scripts · RS-17 test DRY · DC-01 evidence · DC-02 internal removal · DC-03 public-API removal · DC-04 sys crates/oracles · DC-05 final verification.

## 9. Phase 6 open items and other mandated inputs → units

| Item (`handover/phase-6.md` §6/§8, brief) | Unit(s) |
|---|---|
| U12 webseed not merged | RW-10 (real raw-pointer removal, not block merging) |
| Large modules on 1:1 mapping (session, torrent, peer_mgr, rpcimpl, announcer*, web, webseed, peer_msgs, handshake, resume) | RW-17..19, RW-27, RW-15*, RW-22/23, RW-20/21, RW-09, RW-10, RW-13*, RW-12, RW-16 |
| peer_mgr / rpcimpl statics on `UnsafeGlobal` | BUG-02 (n_known_connectable), UNS-01 |
| Funnel modules (D-608) | UNS-02, UNS-03, UNS-05, UNS-12, UNS-13a, UNS-17a, RW-01, RW-08, RW-09; counted only when raw use is removed |
| libb64 / wildmat | UNS-21 / UNS-22 |
| Miri Tree Borrows not run; Miri sites M-02, N-01, F-08 | HK-10, DC-05; M-02 → BUG-24; N-01 → BUG-42; F-08 is NOT-A-BUG (ledger §3; `cfg(miri)` stub optional in RS-11) |
| `tr_torrent` cross-thread fields | BUG-10 |
| Quark lookup-then-push race | BUG-34 |
| UB-session-551 | BUG-16b |
| UB-web_utils-001 | NOT-A-BUG with opus reasoning (`ledger-bugs.md` §3: host is ASCII-validated before `getSiteName`); pinned by `web_utils_sitename_of_mixed_case_hosts_matches_lowercase_host`; bounded slicing added as hardening in BUG-41 |
| UB-peer_io-001 completeness (residual tail) | BUG-09 |
| swarm.sh `u7-*` glob | HK-05 |
| devcheck not in ci.sh | HK-04 |
| 193 `transmission-test-*` dirs and cause; .gitignore; scratch files; stale branches/worktrees | HK-02, HK-09 (no stale branches/worktrees exist) |
| `docs/phase6/shutdown-timing.md` (soak exit 14 s later) | HK-08 (harness), BUG-54 (open 10 s vs 15 s question) |
| Native x86_64 runner, multi-day soak | the run is out of scope for agents (user); its harness (stop order, final image, disk hygiene) is HK-13 |
