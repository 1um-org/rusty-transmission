# VC3d-1: verification of RF3d-1 (669f8cf) and sub-wave 3d final evidence

Reviewer: VC3d-1 (role R). Scope: `crates/libtransmission/src/port_forwarding_natpmp.rs`, `port_forwarding_upnp.rs`, `port_forwarding.rs` at HEAD 669f8cf. Upstream: `upstream/libtransmission/port-forwarding-natpmp.{h,cc}`, `port-forwarding-upnp.{h,cc}`, `port-forwarding.{h,cc}`. Read-only except this report and the logs.

## Part 1: verdicts

| file | verdict | residual |
|---|---|---|
| `crates/libtransmission/src/port_forwarding_natpmp.rs` | **sign-off** | none blocking; 1 cosmetic |
| `crates/libtransmission/src/port_forwarding_upnp.rs` | **sign-off** | none |
| `crates/libtransmission/src/port_forwarding.rs` | **sign-off** | 2 minor (aliasing), 1 cosmetic |

No blocking, major or wrong-behaviour residual.

### Findings resolved (checked in code)

- R04 natpmp #1 (`<cerrno>` tag): resolved, `:21` is `[no-equivalent: #include of C/C++ standard library]`.
- R04 natpmp #2 (RecvUnmap skips Idle move): resolved as `UB-port_forwarding_natpmp-001`, anchor `:421` above the `if`. UB entry exists (`UPSTREAM_BUGS.md:550`).
- R04 natpmp #3: not changed. Current order is deviation tag (`:244`), SAFETY (`:245`), code (`:246`), which matches rulebook item 36. Reason sound.
- R04 natpmp #4 (`pub` in private C++ section): `tr_natpmp__State` and its consts no longer carry `pub`. Resolved.
- R04 natpmp item 36 (unsafe in macro args): hoisted to `let` lines with SAFETY above (`:246`, `:262`, `:346`). Resolved.
- R04 pf #5 (`getNatStateStr` guard arms): resolved. Typed `tr_port_forwarding_state` parameter, `TR_PORT_*` patterns (`:391-421`), callers pass the state.
- R04 pf #6 (Drop reads fields): resolved. Struct fields (`:541-551`) are in reverse C++ member order, `// [gap: drop order]` at `:539` above `#[repr(C)]`.
- R04 pf #7 (SAFETY text): resolved, `:289` now says mediator_ outlives the object.
- R04 pf #8 (arm heads): already conforming, arm heads at the case labels (`:319`, `:346`, `:356`).
- R14 upnp #1 (`tr_upnpClose(null)`): resolved. `if !handle.is_null()` at `:524-527`; no gap tag.
- R14 upnp #2 (DEV .001 without anchor): resolved. `[deviation: port_forwarding_upnp.001]` at `:557` directly above `let mut promise` (`:558`); `no-equivalent` tag at `:556`. Category stays replaced-library; reason sound.
- R14 upnp #3 (UB-001 anchor on SAFETY line): resolved, `// [upstream-bug: UB-port_forwarding_upnp-001]` at `:777`, tag order UB, DEV, SAFETY, code.
- R14 upnp #4 (UB-001 `translated-as`): resolved. UB entry (`UPSTREAM_BUGS.md:541`) says a null controlURL is read as the empty string.
- R14 upnp #5 (stale errno): resolved as `UB-port_forwarding_upnp-002` (`UPSTREAM_BUGS.md:559`), anchors at `:302` and `:644`.
- R14 upnp #6 (unused `use libc;`): resolved, no `libc` identifier left in the file.
- R14 upnp #7 (`<cstdint>` tag): resolved, `:65` uses the standard-header tag.
- R14 upnp #8 (`take()` before `get()`): not applied. `shim::Future::get` consumes the future, so `take()` is the only faithful form and the observable order is the same. Reason sound.

### BFD changes in these files

- BFD added `use` lines (`port_forwarding_natpmp.rs` import tag `:223`, `port_forwarding.rs:125`), the `milliseconds::from` conversions (`port_forwarding.rs:327`, `:334`, `:347`), `NATPMP_PROTOCOL_TCP as i32` (`natpmp:384`, `:463`), and the lifetime erasure at `port_forwarding.rs:145-147`. Each has a deviation tag directly above the changed code (DEV natpmp.006-007, pf.003-006).
- `//|` integrity: no `//|` line added, removed or changed since translation. `git diff 4ed1078 HEAD` (natpmp, pf) and `git diff ef7935e HEAD` (upnp) show no `//|` changes. RF3d-1 (`git show 669f8cf`) touched no `//|` lines either.
- No `//` original line changed.

### Global checks on the three files

- Every `unsafe` in the three files has a `// SAFETY:` line directly above its line or its statement (checked by grep over all `unsafe` sites). Where a deviation or UB tag sits above a SAFETY line, the order is tag, SAFETY, code (item 36).
- No `&mut` to a whole object is live on two threads. The upnp discovery thread (`port_forwarding_upnp.rs:565-569`) captures only the `AssertSend` promise and the bind-address vector.
- DEV ids used: natpmp.001-007, pf.001-006, upnp.001-011. All defined once in `DEVIATIONS.md` (`:356-368`, `:419-429`). UB ids used: natpmp-001, upnp-001, upnp-002, all defined once in `UPSTREAM_BUGS.md`.
- Gap tags in the three files: `port_forwarding.rs:539` only (drop order, justified by R4.7).
- `unimplemented!` / `todo!` / `panic!` in the three files: none.

### Residuals

| # | location | rule | what | severity |
|---|---|---|---|---|
| 1 | `crates/libtransmission/src/port_forwarding.rs:288-292` | D-068 / SAFETY soundness (no `&mut` across re-entrant callbacks) | The timer closure captures `this__p`, a raw pointer taken from `&mut self` in `startTimer`. Later `&mut self` uses of the object (set_enabled, natPulse, local_port_changed) reborrow the same place, which under a stacked-borrows model invalidates the captured tag. The closure's `(*this__p).onTimer()` then forms a fresh `&mut`. Works in practice, same as upstream `[this]`. Fix: keep a raw pointer obtained from the boxed allocation (e.g. `NonNull` from `Box::as_mut_ptr`) at construction, or document the provenance in the SAFETY line. | minor |
| 2 | `crates/libtransmission/src/port_forwarding.rs:454-491`, `:462` | no whole-object `&mut` across re-entrant callbacks | `natPulse(&mut self)` calls into the mediator (`on_port_forwarded`, `local_peer_port`, `advertised_peer_port`, `incoming_peer_address`) while `&mut self` is live. The types do not prevent a mediator callback from re-entering the impl through the raw `mediator_` pointer or the timer closure. The session does not do this today (checked only the call sites in this file, not the session). Fix: none needed for this sub-wave; record as an invariant for wave 4 when the session is translated. | minor |
| 3 | `crates/libtransmission/src/port_forwarding.rs:289` | §7 SAFETY layout | The SAFETY line is indented 12 spaces, the code 8. Cosmetic only. | cosmetic |

## Part 2: evidence (sub-wave 3d, final W3)

All cargo runs under the cargo lock (`scratchpad/cargo.lock`, D-064), foreground, `CARGO_BUILD_JOBS=4` via `scripts/dev.sh`.

- `scripts/ci.sh` → `ci-logs/ci-run-p2w3-final.log`. Final line: **CI PASSED** (exit 0). Totals: unsafe=1467, SAFETY=1454.
- `scripts/dev.sh cargo test --workspace -- --test-threads=1` → `ci-logs/cargo-test-p2w3-final.log`. 47 test binaries: **451 passed, 0 failed, 9 ignored**. Same as 3c (451/0/9).
- Tests passing in `ci-logs/cargo-test-p2w3-3a.log` but not now: **none** (set difference of `... ok` lines is empty).
- pass-compare (`tools/pass-compare/pass_compare.py`, same 31 upstream files as BFD, list from `ci-logs/pass-compare-p2w3-BFD.txt`) → `ci-logs/pass-compare-p2w3-final.txt`: **274 expected, 274 passed, 0 failed, 0 missing**, 7 extra (timer-test 4, watchdir-test 2, ip-cache-test 1). Exit 0. The extras are the upstream `DISABLED_`/`SKIP` cases, which Rust has as ordinary tests.
- `scripts/count-stubs.sh` → `ci-logs/count-stubs-p2w3-final.txt`: **8 stub files, 259 forward-stub items** (3c: 254; the increase is the BFD/BFC stub extensions for LD and LC).
- `scripts/count-unsafe.sh` → `ci-logs/count-unsafe-p2w3-final.txt`: **total unsafe 1467, SAFETY 1454, MISSING 0** (no MISSING listing printed, exit 0).
- Gap tags: **164** `[gap:` tags in `crates/*/src` (3c: 166).
- DEV entries: **482** (`^DEV ` in DEVIATIONS.md; 3c: 444). UB entries: **55** (`^## UB-` in UPSTREAM_BUGS.md; 3c: 52). Source anchors: 609 `deviation:` and 65 `upstream-bug:` tags in `crates/*/src`.
- Duplicate ids: none (DEV and UB).
- `unimplemented!` / `todo!` outside `src/stubs/`: none.
- Wave 3 modules in `GEN_MODS_EXCLUDE`: none. `crates/libtransmission/src/lib.rs` declares `port_forwarding_natpmp`, `port_forwarding_upnp`, `port_forwarding`, `tr_lpd`, `tr_utp` (`:224`, `:229`, `:234`, `:309`, `:329`), and no script sets `GEN_MODS_EXCLUDE`.

## Notes for the coordinator

- The three port forwarding files are clean for sign-off. Residuals 1 and 2 are minor aliasing-provenance points for wave 4 (session) review; residual 3 is cosmetic.
- The gap count fell by 2 and the DEV and UB counts rose since 3c. I did not trace each change to a line; they come from the RF3c/RF3d review-fix and BFD/RF3d-2 edits.
