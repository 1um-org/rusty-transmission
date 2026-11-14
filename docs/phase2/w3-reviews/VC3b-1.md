# VC3b-1: verification of the 3b review-fix (role R)

Reviewer: VC3b-1 (verifier, Phase 2 Wave 3, sub-wave 3b). Scope: `crates/libtransmission/src/tr_dht.rs`, `tests/dht_test.rs`, `blocklist.rs`, `session_thread.rs`, `open_files.rs`. Inputs: R08, R18, R02, R05 (session_thread part), R13 (open_files part), RF3b-1-applied.md, RF3b-2-applied.md, BFB.md, DEVIATIONS.md, UPSTREAM_BUGS.md. No cargo run. HEAD at review: c602de1.

## Verdicts

| File | Verdict | Residual (major / minor / cosmetic) |
|---|---|---|
| tr_dht.rs | REJECT | 0 / 3 / 0 |
| tests/dht_test.rs | REJECT | 0 / 2 / 0 |
| blocklist.rs | REJECT | 1 / 1 / 0 |
| session_thread.rs | REJECT | 0 / 2 / 1 |
| open_files.rs | SIGN-OFF (note 11) | 0 / 1 / 0 |

Totals: 1 major, 9 minor, 1 cosmetic.

## Review-finding resolution

- R08 (tr_dht.rs): findings 1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 12, 13, 14, 16, 17, 18, 19, 20 verified resolved in the code (swarm_status tail present at 656-700; `line.clear()` at tr_dht.rs:1268; port-parse failure no longer drops the line; `OsStr::from_bytes` path; NUL-terminated state path at tr_dht.rs:1127-1128; `dht_blacklisted` body in place; SAFETY above every unsafe, checked by script; `cstr_to_sv` inside unsafe; no `tr_socket_address::new(` two-argument call left; `repr(C)` on Mediator; AnnounceInfo derives; drop-order gap at tr_dht.rs:1448; `unwrap_or("")` removed). Finding 10 (UB-tr_dht-001 kept as faithful read with UB anchor at tr_dht.rs:917) accepted: a safe panicking form would change the checked condition. Finding 21 is in docs/phase2/w3-notes/T12.md, outside this scope, not checked. Finding 15 remains open (see residual 7).
- R18 (dht_test.rs): finding 1 resolved (`impl tr_dht__Mediator { new }` at tr_dht.rs:197, DEV dht_test.009); 2-3 resolved (`unsafe { shim::copy_n }` with SAFETY at dht_test.rs:413, 435); 6-7 resolved (DEV dht_test.008 at dht_test.rs:1306, `OsStr::from_bytes`); 8 resolved (tag at dht_test.rs:48). Findings 4-5 not applied: the stated reason (`tr_port::from_host` not `const fn` in net.rs) is sound and a gap tag is present; kept as residual 8. Findings 9-10 (indentation, SAFETY wording) not re-checked.
- R02 (blocklist.rs): R-1 to R-5 resolved (find statements follow their `//|` lines; emule/cidr `if pos == usize::MAX` placed after its block); R-6 resolved; R-7/8/9 resolved (wrapping ops at 372, 443, 477, 545, 617, 729, 803, 817-819, 839-841, 966, 995, 1022); R-10 DEV blocklist.019; R-11 DEV blocklist.013-017, .021 with gap tags removed; R-12 DEV blocklist.018; R-13 `r#in` at 687, 711, 928, 952; R-14/15 no `pub` on `ensureLoaded`/`load_folder`; R-16 `assert!(pflen < 32)` at 629 with DEV blocklist.020; R-17 UB-blocklist-002 in UPSTREAM_BUGS.md (line 514) with anchors; C-1 `resize` at 819; C-3 tags at 256 and 282. C-2 (no `pub` on nested type) and C-4 (`find` mapping) not applied: reasons accepted (C-2 CI-evidenced `private_interfaces`; C-4 cosmetic). W-1 not applied: see residual 1, reason not accepted.
- R05 (session_thread.rs): 1 resolved (work-queue event created in constructor at session_thread.rs:433); 2 resolved (`self__` at 589-598); 3 resolved (`make_event_base` not `pub`); 4 resolved (`session_thread_func` 572, `on_work_available` 649 without `pub`); 6 resolved (`try_lock_raw`/`lock_raw`/`CondvarAny` used at 209-279); 8 DEV .008/.009 logged; 9 DEV .010 at 180; 10 drop-order gap at struct (711); 11 gap tags removed on trait methods (81-88); item 38 (`*mut Self`) applied at 572, 649; 5 (arity 16) not extended, DEV session_thread.007 logged, accepted; 7 (`FnOnce`) accepted as a semantic choice but see residual 9; 12 only partly applied (residual 10).
- R13 (open_files.rs): 2 resolved (`length: u64`, no `mut`, at 225); 6 already conforming. 1 (`let mut key`) rejected: control-types.md:7 says a never-assigned value passed by value takes no `mut`, and no warning is produced; reason accepted. 3 (u8 enumerator arithmetic) open as a rulebook question, residual 11.
- BFB (build-fix) in these files: every BFB id (tr_dht.006-017, blocklist.010-012, session_thread.001-005, dht_test.001-007) is present in DEVIATIONS.md with category `compile`. Minimality was judged from the logged list only; the diffs were not inspected line by line. Missing inline anchors are in residual 2-5.
- Tags and entries: every `[deviation: id]` and `[upstream-bug: id]` tag in the five files resolves to a DEVIATIONS.md or UPSTREAM_BUGS.md entry (checked by script). UB-tr_dht-001/002, UB-blocklist-001/002 exist with anchors.
- SAFETY: every `unsafe` line (and `unsafe fn`/`extern`) in the five files has a `// SAFETY:` line directly above it (checked by script).
- Test counts: dht_test.rs translates 36 of 36 upstream `EXPECT_*`/`ASSERT_*` assertions (ASSERT_EQ 3, EXPECT_EQ 19, EXPECT_FALSE 9, EXPECT_NE 1, EXPECT_NEAR 1, EXPECT_TRUE 3) and 12 of 12 `TEST_F` cases. No test weakened.

## Residual findings

Format: `file:line — rule — what — severity`.

1. `crates/libtransmission/src/blocklist.rs:334, 372, 1027` — R4.1 with the byte-level file format (RULEBOOK 0.3 escalation, RF3b-2 W-1) — `address_range_t = (tr_address, tr_address)` is written as raw bytes by `save` and read back into a tuple by `ensureLoaded` through a `*mut u8` view. Rust tuple layout is unspecified, so the `.bin` blocklist format is not the upstream `std::pair` layout and reading into the tuple is not sound. No DECISIONS.md entry records the owner decision that RF3b-2 asks for. — major.
2. `DEVIATIONS.md:478-487` (tr_dht.007-016) — bugs-deviations.md:49 — each has a logged entry but no `// [deviation: id]` line above the changed Rust in tr_dht.rs. — minor.
3. `DEVIATIONS.md:488-490` (blocklist.010-012) — bugs-deviations.md:49 — same missing anchors in blocklist.rs. — minor.
4. `DEVIATIONS.md:500-504` (session_thread.001-005) — bugs-deviations.md:49 — same missing anchors in session_thread.rs. — minor.
5. `DEVIATIONS.md:513-519` (dht_test.001-007) — bugs-deviations.md:49 — same missing anchors in dht_test.rs. — minor.
6. `crates/libtransmission/src/tr_dht.rs:682-690` — §1.2 (Rust follows its `//|` line) — in `swarm_status` the Rust `if let Some(setme_node_count)` block sits above the `//| if (setme_node_count != nullptr)` lines it translates. Line-check passes, so this is layout only, but the rule is not met. — minor.
7. `crates/libtransmission/src/tr_dht.rs:482, 500` — R4.6 (variadic `tr_pathbuf` tuple form, RF3b-1 finding 15) — `tr_pathbuf::new__2(((...), b"/dht.dat"))` uses no `&`, while the rulebook example and config_dir_lock.rs use it. RF3b-1 gives "CI compiles" as the reason, which does not answer the rule. — minor.
8. `crates/libtransmission/src/tests/dht_test.rs:963-964, 1302-1303` — R4.17 (const-evaluable local statics are `const`) — `ArbitraryPeerPort` and `BootstrapNodePort` stay `shim::Global<tr_port>`. The gap is honest and `tr_port::from_host` in net.rs is not `const fn`; tracked as a follow-up in net.rs, which is outside these files. — minor.
9. `crates/libtransmission/src/session_thread.rs:81-82, 526, 544` — R4.16 (`std::function` maps to `Box<dyn FnMut>`) — the queue and run callbacks are `Box<dyn FnOnce()>`. The choice is semantically sound for one-shot queued work, but it is a non-direct mapping with no DEVIATIONS.md entry and no gap tag. — minor.
10. `crates/libtransmission/src/session_thread.rs:44, 47, 50, 53, 64, 75, 90` — §1.1 (standard tag text, R05 finding 12) — tags such as `pure virtual; implemented in ...`, `trait member; body in trait ...` and `glue; std::apply ...` are not in the RULEBOOK §1.1 table. — cosmetic.
11. `crates/libtransmission/src/open_files.rs:51-56` — R4.18 items 1 and 4 against R4.23 (RF3b-2 open_files finding 3, rulebook question) — the `u8` enumerator uses `prev + 1` (R4.23 form) and is not wrapped. Open rulebook question to route to the COORD. Sign-off noted, not blocking. — minor.

## Not checked

- `docs/phase2/w3-notes/T12.md` (R08 finding 21), outside the five files.
- R18 findings 9-10 (indentation, SAFETY wording), not re-checked.
- Build-fix minimality: judged from the DEV ledger, not from the diffs.
- No cargo or CI run (per brief). RF3b-1/RF3b-2 pass claims are taken as reported, not re-run.

## Notes for the COORD

- Residual 1 needs an owner decision (byte layout of the blocklist `.bin` file) and a DECISIONS.md entry before blocklist.rs can sign off.
- Residuals 2-5 are mechanical: add the `// [deviation: id]` line above each changed block, and no code change is needed.
- Residual 8 needs a `const fn` on `tr_port::from_host` in net.rs, which is outside this sub-wave.
