# BUG-99 code review (107-RC99)

Reviewer 107-RC99 (read only, no build). Subject: refs/heads/A106 d3b104db..e5712829 on A106-C99 (7 commits), plus the
test compile fix 77865331 / docs/audit/batches/A106/BUG-99-compile-fix.patch (f1395472) and the rustfmt commit 2f33fccc.
Rulings: D-19062 (BUG-99 (a), (b), (c)). Design A106-D99 ea18f6fd, design review and re-review A106-RD99 00faeac3.
Upstream: upstream/libtransmission (session.cc, web.cc:246-257, ip-cache.cc:197-209, ip-cache.h:72-77/133/142).
Line numbers are of e5712829.

**Verdict: ACCEPT WITH CHANGES.** Every code hunk is correct against upstream and the rulings, no reachable `expect` on
`ip_cache_` remains after the take, the tests are deterministic by design and the evidence shows base fail / head pass.
The unit's record rows are missing (M1).

## 1. Hunks vs rulings and upstream

| hunk | file:line | ruling | verdict |
|---|---|---|---|
| take in closeImplPart2 after `udp_core_ = None`, before `set_value` | session.rs:6508-6510 | main fix | Correct. Runs on the session thread (save_timer_ callback) on both exits; no return between 6506 and 6510; save_timer_ already taken (6483), so Part2 cannot run again and 6474's `expect` is never reached after the take. The closer's field drop of `ip_cache_` (3334) is now a no-op. |
| early `deadline_exists()` return at the head of `tr_web::fetch` | web.rs:742-749 | (a) | Correct. Upstream web.cc:250-253 returns before any mediator use (mediator reads are in `Task`, after it). Lockless atomic (web.rs:290-291, SeqCst); the locked check at 758 is kept as authoritative; mediator reads stay on the caller thread (not moved to the curl thread, as RD99 sec. 7 required). The deadline is set in Part1 (`startShutdown(10 s)`) before the take and is never cleared, so every fetch after the take returns here. Dropped `options` behave as at 758 (done function dropped unrun, `LeakUnrun`). Comment is a plain `// upstream web.cc:250-253` line (A4 applied; web.rs is `//@ rewritten-from`). |
| setSettings v4/v6 `if let Some` | session.rs:5163-5168, 5175-5180 | (b) | Correct; upstream effect is `update_addr` on a live cache whose fetch is then refused at web.cc:250, i.e. nothing observable; the port now does nothing. `//|` lines untouched. |
| `has_ip_protocol` None -> `true` | session.rs:2619-2621 | (c) | Matches upstream's initial value ip-cache.h:142 `{ true, true }`. |
| `source_address` None -> `None` | session.rs:2656-2658 | (c) | Matches ip-cache.h:133 (empty optional), returned by `source_addr()` ip-cache.h:72-77. |
| `bind_address` v4 None -> computed from `settings_.bind_address_ipv4` | session.rs:4238-4243 | (c) | Identical to ip-cache.cc:201-205 (and the port's `bind_addr`, ip_cache.rs:608-620) with `mediator_.settings_bind_addr(TR_AF_INET)` = `settings_.bind_address_ipv4` (session.rs:794-802, session.h:339). The v6 branch reaches `source_address` (None) and so gets `any(AF_INET6)` unless configured, as upstream with an unknown source. |

Nothing beyond the rulings: the diff touches only these hunks, two new test files, two `pub mod` lines in tests/mod.rs,
a proposed hang-loop row (BUG-99-hang-row.txt) and the readers list.

## 2. Every `ip_cache_` reader after the take (re-checked by grep at e5712829)

`grep -n 'ip_cache_' crates/libtransmission/src/**/*.rs` (non-`//|`, non-test) leaves these product readers:

- 2621, 2658, 4240: `match` (this change); 5165, 5177: `if let Some` (this change).
- 2635 `global_address`, 2645 `set_global_address`: `expect` kept. Callers are announcer/announcer_http, peer_msgs, peer_mgr
  (reset in Part2 before the take) and announcer.rs:2628 (gated on `announcer_.is_some()`). Not reachable after the take.
  The ruling lists only bind_address / source_address / has_ip_protocol for (c); keeping these two is within it.
- 6410 (Part1) and 6474 (Part2 condition): before the take on the same thread; not reachable after it.
- 6510: the take. 8148: construction. announcer_http.rs:1479: test code on a live session.
- Web path: `WebMediator::bind_address_V4/V6` (session.rs:3997/4017) are reached only from `tr_web::fetch` (now guarded) and
  never from the curl thread.

Conclusion: no `expect` on `ip_cache_` is reachable after close began (ruling satisfied).

## 3. `unsafe` and SAFETY

- Product unsafe +1 (session.rs:6510, the take; session.rs 286 unsafe / 291 SAFETY at head in BUG-99-count-unsafe*.log, no MISSING; by
  grep 232 -> 233 `unsafe {`). The design's "+0" assumed the pre-RS-01 shape; under the RS-01 per-statement wrapping a
  new field write is necessarily its own block, like its neighbours 6505/6507. Acceptable.
- SAFETY at 6509 is true: `this` is live per the fn contract; this is the session thread; at this point the only strong
  `Rc` is the field (all other clones are transient on this thread), the upkeep-timer `Weak`s are inside the cache, and
  the in-flight done closure's `Weak` is not count-touched until it runs on this thread (or is forgotten by `LeakUnrun`).
- 5163/5175: the SAFETY line is separated from its `unsafe` by the new `[deviation]` comment line. count-unsafe.sh
  accepts it (same `//` block) and the log shows no MISSING, but see S1.

## 4. `//|` placement (D-695)

No `//|` line is added, moved or removed in session.rs or web.rs (A1 and A4 applied in e5712829: the upstream quotes are
plain `// upstream ...` comments under `[deviation: session.617]`). BUG-99-line-check.log: rc=0. Each Rust line still sits
under its own `//|` line (2618/2655/4237 `return ip_cache_->...`, 5157-5160/5169-5172 the `update_addr` blocks).

## 5. Tests

- `bug99_deadline_close_drops_ip_cache_on_session_thread`: deterministic on base. The wrapper blocks the done closure
  (before `orig`, i.e. before `upgrade`) until `Redirect::drop` ran, plus 50 ms, so on the base the closer always drops the
  last strong `Rc` and `drop_thread` is the test thread (BUG-99-base-main-test.log: primary assertion, ThreadId(2) vs (3)).
  After the fix `dropped` is set in Part2 earlier on the same thread; the posted closure is drained by the
  `session_thread_` drop before `tr_sessionClose` returns; accepted stream held to force the deadline exit; `took >= 900 ms`
  guards the exit kind. Head: pass (BUG-99-head-bug99.log), 10/10 repeats (BUG-99-repeat.log), ASan clean apart from the
  accepted LEAK(harness) class (BUG-99-asan.log).
- Getter tests: take and restore inside one session-thread closure; on base the `expect` panics inside `catch_unwind` and
  `r.expect(..)` fails the test; deterministic. No base-run log for these three (S2).
- `bug99_fetch_after_deadline_reads_no_mediator_value`: base fails (`proxyUrl` read panics, BUG-99-webfetch-without-fix.log),
  head passes. The `web` is dropped before `mediator` on unwind (declaration order); the curl thread calls none of the
  armed methods, so no double panic / abort.
- Compile fix (77865331 = BUG-99-compile-fix.patch): `use crate::net::*`, `assert_eq!` -> `assert!(a == b)` (same
  predicates; only the Debug print of the operands is lost, needed because `tr_address` has no `Debug`), `seconds(10)` ->
  `milliseconds(10000)` (`startShutdown(&mut self, deadline: milliseconds)`, web.rs:794). Not weakened.
- 2f33fccc (rustfmt) is whitespace only (`git diff -w` shows only line breaks in the `TEST_F!` invocations).
- No existing test touched; tests/mod.rs gets two appended `pub mod` lines (one per new file).

## Must-fix

- **M1.** Record rows absent on A106-C99 (D-625: on the unit branch before G0). `git grep 'session.617\|BUG-99'` on
  A106-C99 finds nothing in DEVIATIONS.md / UPSTREAM_BUGS.md / LEDGER.csv, while the code carries
  `[deviation: session.617]` at session.rs:2619, 2656, 4238, 5164, 5176, 6508. Needed:
  - `DEV session.617` row (design sec. 3 text, extended per RD99 M2/A3: the setSettings `if let Some` at 5163/5175 and the
    three getter fallbacks named as "the cache's initial value" / the settings computation).
  - `DEV web.611` amended (D-19062 (a) says so): the early `deadline_exists()` return at web.rs:747 before the mediator reads.

## Should-fix

- **S1.** session.rs:5163-5165 and 5175-5177: put the `[deviation: session.617]` line above the `// SAFETY:` line so the
  SAFETY note sits directly above its `unsafe` (rule 11 wording); the script passes either way.
- **S2.** Commit a base-run log for the three getter tests (same command as BUG-99-base-main-test.log with the
  `tests::bug99_regress` filter), so each new test has its own fail-before evidence.
- **S3.** BUG-99-ip-cache-readers.md:30 says the upstream values are "quoted as `//|` above the fallback"; since
  e5712829 they are plain `// upstream ...` comments. Fix the text (and optionally refresh the pre-change line numbers).
- **S4.** bug99_regress.rs `bug99_bind_address_after_take_follows_settings`: `saved` is restored only on the success
  path; on a panic (the base) the fixture's `bind_address_ipv4` stays empty. Harmless for teardown; restore it in the
  `with_cache_taken` closure or accept as is.
- **S5.** UPSTREAM_BUGS residue row (RD99 S3 text) still not written; COORD's call.
