# VR3d: verification of RF3d-3 (4ccd31a) and final Wave 3 evidence

Verifier: VR3d (role R). Read-only except this report and the logs listed in Part 2. Scope: `port_forwarding_natpmp.rs`, `port_forwarding_upnp.rs`, `port_forwarding.rs`, `tr_lpd.rs`, `tr_utp.rs` at HEAD 4ccd31a. Inputs: `docs/phase1/briefs.md` (role R), `docs/phase2/w3-briefs.md`, `DECISIONS.md` D-068..D-072, `RULEBOOK.md` §7 and §12, `docs/rulebook/classes-ctors.md` (glue-trait rule), `docs/rulebook/ffi-unsafe.md` (§7, item 36), `docs/phase2/w3-reviews/RF3d-3-applied.md`, `VC3d-1.md`, `VC3d-2.md`.

Commit 4ccd31a touches `port_forwarding.rs`, `tr_lpd.rs`, `tr_utp.rs`, `DEVIATIONS.md` and the RF3d-3 logs. `port_forwarding_natpmp.rs` and `port_forwarding_upnp.rs` were last changed in 669f8cf (RF3d-1) and are unchanged by 4ccd31a, so VC3d-1's verdict on them carries over.

## Part 1: verdicts

| file | verdict | residuals |
|---|---|---|
| `crates/libtransmission/src/port_forwarding_natpmp.rs` | **sign-off** (unchanged since 669f8cf; VC3d-1 verdict stands) | none |
| `crates/libtransmission/src/port_forwarding_upnp.rs` | **sign-off** (unchanged since 669f8cf; VC3d-1 verdict stands) | none |
| `crates/libtransmission/src/port_forwarding.rs` | **sign-off** | 1 minor (Miri item, see below) |
| `crates/libtransmission/src/tr_lpd.rs` | **sign-off** | 1 minor, 1 cosmetic |
| `crates/libtransmission/src/tr_utp.rs` | **sign-off** | 1 minor (not traced, W4 dependency) |

No blocking, major, or wrong-behaviour residual in 4ccd31a.

### RF3d-3 residuals, checked against 4ccd31a

- **tr_lpd.rs `if constexpr` (VC3d-2 residual 2): resolved.** Both blocks (`initImpl`, `:749` and `:780`) are glue traits, `tr_lpd__IfConstexprIpv6only` and `tr_lpd__IfConstexprJoin`, over the marker `tr_lpd_Af<const P: u8>` (`:885` onward). There is one impl each for `TR_AF_INET` and `TR_AF_INET6`. This is the classes-ctors.md "one impl per instantiation actually used" form, with no gap tag and no runtime `if`. Behaviour matches `upstream/libtransmission/tr-lpd.cc` (`:673-677` and the initImpl block): the IPv6-only call precedes the bind, `return false` maps to `run()` returning false, the IPv4 membership/TTL/IF/LOOP setsockopt sequence and the IPv6 equivalents keep their upstream order, and `event_new` reads `mcast_sockets_[ip]`, the same socket as the `sock` reference. The `//|` lines are unchanged.
- **tr_lpd duration_cast (VC3d-2 residual 3): recorded.** The gap tag at `:1341` says that `shim::duration_cast` is generic and not const-callable on stable, that the 5 s must be re-derived if `DosInterval` changes (upstream `tr-lpd.cc:673`, `5s`), and gives the shim follow-up. The value `5 *` is still hand-copied.
- **tr_utp.rs `utp_on_accept` (VC3d-2 residual 1): resolved.** Now `unsafe fn utp_on_accept(session: *mut tr_session, ..)` (`:148`). Every access goes through the raw pointer (`(*session).allowsUTP()`, `(*session).addIncoming(..)`), and `tr_peer_socket::limit_reached(&*session)` takes a shared borrow. The `utp_close` calls at `:160` and `:186` happen with no `&mut` to the session live. DEV tr_utp.009 is logged. The caller at `:236` passes the raw pointer. The SAFETY line above the fn says why.
- **port_forwarding.rs `&mut self` across mediator callbacks (VC3d-1 residual 2): resolved.** `natPulse` (`:436`) and `onTimer` (`:374`) are `unsafe fn(this: *mut Self, ..)` and use only `(*this).field` place expressions. The callers pass `self as *mut Self` (`:198`, `:266`). The mediator calls inside `natPulse` go through `(*(*this).mediator_)`. DEV port_forwarding.007.
- **port_forwarding.rs timer-closure pointer (VC3d-1 residual 1): partly resolved, see the Miri question below.**
- **port_forwarding.rs:289 indentation (VC3d-1 residual 3): resolved.** The SAFETY line is at the code's indentation.
- **`//` original lines:** no `//|` line was removed or changed. The only removed `//` lines are Rust `// SAFETY:` notes that were rewritten, and the `// [gap: if constexpr …]` tags that the glue removed.
- **SAFETY and tag order (item 36):** every `unsafe` in the five files has a `// SAFETY:` line or an anchored tag above it, checked by script. Where a deviation or UB tag and a SAFETY line share a site, the order is tag, then SAFETY, then code.
- **DEV ids:** 485 DEV entries, 0 duplicates. UB: 55 entries, 0 duplicates. DEV tr_lpd.017, tr_utp.009 and port_forwarding.007 are defined once and anchored.
- **Glue impl layout:** the bodies of the glue impls in tr_lpd.rs (`:885-:965`) are indented 12 spaces, not 8. Cosmetic.

### Miri question: timer-closure pointer (port_forwarding.rs:288-296, DEV port_forwarding.007)

Ruling: **acceptable as a Phase 4 Miri item, not a defect for 3d sign-off. Severity minor.** Conditions:

1. It is the same class as items already deferred to Miri and accepted by the reviews: `cache.rs` `read_block` (VR3c, "sign-off conditional on Miri"), the web.rs Impl raw-pointer items (VR3a, RF3a-1), and the inout.rs session borrow (DEV inout.005). Those are Stacked-Borrows provenance questions that the rulebook leaves to Miri. The rulebook gives no separate "defect" class for them.
2. The residual is real under the Stacked-Borrows model. The raw pointer `this__p` is derived from the `&mut self` of `startTimer`. A later `&mut self` use before the timer fires (for example `set_enabled` or `local_port_changed`) invalidates it. So the item is not just "unknown", and Miri may not reach it: no W3 test drives port forwarding.
3. Required action: COORD adds it to the RULEBOOK §12 open list (it is absent from that list now, which holds only "const_cast this sites", "Box<Self> retag" and the Q-items), and DEV port_forwarding.007 already names the Miri pass. The cheap fix is the VC3d-1 option (take the raw pointer once from the boxed object at construction). Recommended for Wave 4, when the factory and `tr_port_forwarding` trait are reworked anyway.

### Residuals (file:line — rule — what — severity)

1. `crates/libtransmission/src/port_forwarding.rs:288-296` — §7 / Not-rulebook A (no whole-object `&mut` live across re-entry) and §12 Miri item — the timer closure's pointer comes from the `&mut self` of `startTimer`; later `&mut self` calls invalidate its tag under Stacked Borrows. Acceptable as a Miri item only if COORD lists it in §12 (see above). — **minor**
2. `crates/libtransmission/src/tr_lpd.rs:1341-1343` — integers-concurrency.md (const-fn rule) and R4.19/R4.20 — the `5 *` is hand-copied from `DosInterval` (`tr-lpd.cc:673`). The gap tag records the follow-up and the re-derive condition. The VC3d-2 request was to also record the follow-up in the handover or ledger; I could not confirm that from the repo, so it stays open for COORD. — **minor**
3. `crates/libtransmission/src/tr_lpd.rs:885-965` — layout (§7 rustfmt-like form, cosmetic) — glue impl bodies are indented 12 spaces instead of 8. — **cosmetic**
4. `crates/libtransmission/src/tr_utp.rs:161-178` — §7 / DEV tr_utp.009 — `(*session).addIncoming(..)` forms a temporary whole-session `&mut`. The current `addIncoming` is a forward stub (`stubs/session.rs:62`), so I could not verify it does not re-enter libutp. Re-check when the session is translated (Wave 4). — **minor**

## Part 2: final Wave 3 evidence on HEAD (4ccd31a)

All cargo runs were foreground under the cargo lock (`scratchpad/cargo.lock`, D-064).

- `scripts/ci.sh` → `ci-logs/ci-run-p2w3-final.log`: **CI PASSED** (exit 0). Totals `unsafe=1471 SAFETY=1458`.
- `scripts/dev.sh cargo test --workspace -- --test-threads=1` → `ci-logs/cargo-test-p2w3-final.log`: 47 binaries, **451 passed, 0 failed, 9 ignored** (previous 451/0/9). Test set difference against `ci-logs/cargo-test-p2w3-3a.log` (`... ok` lines): **no test that passed in 3a is missing now**.
- pass-compare (`tools/pass-compare/pass_compare.py`, the 31 upstream files of `ci-logs/pass-compare-p2w3-BFD.txt`) → `ci-logs/pass-compare-p2w3-final.txt`: **274 expected, 274 passed, 0 failed, 0 missing**, 7 extra (timer-test, watchdir-test, ip-cache-test: upstream `DISABLED_`/`SKIP` cases that Rust runs as ordinary tests).
- `scripts/count-stubs.sh` → `ci-logs/count-stubs-p2w3-final.txt`: **8 stub files, 259 forward-stub items**.
- `scripts/count-unsafe.sh "$PWD"` → `ci-logs/count-unsafe-p2w3-final.txt`: **total unsafe 1471, SAFETY 1458, MISSING 0**. The 13 excess `unsafe` tokens are multi-site notes (for example tr_lpd.rs:1207 and :1225, two `unsafe` under one SAFETY line, as §7 allows). I did not trace each of the 13 individually; the CI gate (MISSING 0) holds.
- Gap tags: **162** `[gap:` tags in `crates/*/src`.
- DEV entries: **485** (0 duplicates). UB entries: **55** (0 duplicates). Anchors in `crates/*/src`: 622 `[deviation:`, 65 `[upstream-bug:`.
- `unimplemented!` / `todo!` outside `src/stubs/`: **none**.

## Commit

Pathspec commit of this report and the five logs in Part 2, message "P2W3 VR3d: verify RF3d-3, final W3 evidence", trailer per w3-briefs.md: `Co-Authored-By: Claude <noreply@anthropic.com>`.
