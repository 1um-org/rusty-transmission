# RF3d-1 applied: review-fix for port_forwarding_natpmp, port_forwarding_upnp, port_forwarding

Scope (own files only): `crates/libtransmission/src/port_forwarding_natpmp.rs`, `port_forwarding_upnp.rs`, `port_forwarding.rs`, plus my lines in `DEVIATIONS.md` and `UPSTREAM_BUGS.md`. Findings: R04 (natpmp and port_forwarding), R14 (upnp part only), rulebook 1.4 items 35 and 36 and the 1.4 drop-order rule (R4.7), rulebook item 13 (DEV per replaced-library use site), "Not rulebook" G and K. BFD open items: none in these files need a change (the upnp signatures compile; the mediator lifetime erasure stays as DEV port_forwarding.004 until wave 4).

## R04 (port_forwarding_natpmp.rs)

- #1 (`<cerrno>` tagged "already imported") → applied: `[no-equivalent: #include of C/C++ standard library]`.
- #2 (RecvUnmap success branch skips the Idle move when the port differs; suspected upstream bug, unlogged) → applied: `UB-port_forwarding_natpmp-001` in UPSTREAM_BUGS.md, anchor above the `if` (K).
- #3 (deviation tag above SAFETY) → already conforming: rulebook item 36 orders deviation tag, then SAFETY, then code, which is the current order.
- #4 (`tr_natpmp__State` and its consts `pub` inside a C++ `private:` section) → applied: no modifier (E).
- Item 36 (unsafe inside macro arguments, lines 246, 260, 346) → applied: hoisted to `let` lines with SAFETY above; no DEV needed for the hoist itself.

## R04 (port_forwarding.rs)

- #5 (`getNatStateStr` int switch with guard arms, no gap, no DEV) → applied (item 35): the function takes `tr_port_forwarding_state`, arms are `TR_PORT_*` patterns, both callers pass the state directly.
- #6 (Drop reads fields through `stopForwarding`, no drop-order gap) → applied (R4.7): fields in reverse C++ order, `// [gap: drop order]` above `#[repr(C)]`.
- #7 (SAFETY text describes the timer callback, the unsafe dereferences mediator_) → applied: the SAFETY line now says mediator_ outlives the object.
- #8 (arm heads after the first statement) → already conforming: each arm head follows its `//|` case lines, as in port_forwarding_natpmp.rs:515.

## R14 (port_forwarding_upnp.rs)

- #1 (`tr_upnpClose(null)` → `Box::from_raw(null)`) → applied: `if !handle.is_null()` guard; the gap tag is removed (R4.14 null guard is the faithful mapping).
- #2 (DEV port_forwarding_upnp.001 has no anchor; packaged_task category) → applied: the packaged_task line carries a `no-equivalent` tag pointing at the shim::Promise form, and `// [deviation: port_forwarding_upnp.001]` sits above the `let mut promise` line (item 25: the shim exists now, so the gap tag is replaced). The category stays replaced-library.
- #3 (UB-port_forwarding_upnp-001 anchor was a SAFETY line) → applied: `// [upstream-bug: UB-port_forwarding_upnp-001]` above the SAFETY line; UB entry anchor updated.
- #4 (UB-001 `translated-as: faithful behaviour`) → applied: the entry says null is read as the empty string.
- #5 (stale errno after upnpDiscover and UPNP_GetValidIGD) → applied: `UB-port_forwarding_upnp-002` (UPSTREAM_BUGS.md), anchors at both sites.
- #6 (`use libc;` unused) → applied: removed; the `<cerrno>` line is tagged standard header (format-files.md §1.1, D-047e: `libc` only where its names are used).
- #7 (`<cstdint>` tagged "already imported") → applied: standard header tag.
- #8 (`take()` before `get()` vs upstream `get()` then `reset()`) → not applied: the shim future's `get` consumes the future, so `take()` is the only faithful form; the observable behaviour is the same.

## Rulebook 1.4 items applied in these files

- Item 36 (unsafe in macro arguments hoisted, SAFETY above): natpmp 246, 260, 346; upnp 302, 431, 621, 630, 651, 720, 783.
- Item 13 / Not rulebook G (DEV for each replaced-library use site): upnp fmt sites now have DEV port_forwarding_upnp.002-.011 (upnpDiscover failed, Port forwarding failed, Found IGD, Local Address, UPNP_GetValidIGD failed, Local port not forwarded, Stopping, Transmission at, Port forwarding through, Forwarded local port). The `std::to_string` → `bformat!("{}")` sites are rule-mapped and get no DEV entry.
- DEV Rust-line columns refreshed to the current anchor lines (natpmp, port_forwarding, upnp).

## Counts

- Applied: 16 (natpmp #1, #2, #4; pf #5, #6, #7; upnp #1-#7; item 36 hoists at 14 sites grouped under those findings).
- Not applied: 1 (upnp #8, with reason). Already conforming: 2 (natpmp #3, pf #8).
- New UB entries: UB-port_forwarding_natpmp-001, UB-port_forwarding_upnp-002. Changed: UB-port_forwarding_upnp-001.
- New DEV entries: port_forwarding_upnp.002-.011 (10).

## Results

- `scripts/ci.sh` (`ci-logs/ci-run-p2w3-RF3d-1.log`): CI PASSED, rc=0. The `error:` line is the line-check self-test sample.
- `cargo test -p libtransmission -- --test-threads=1` (`ci-logs/cargo-test-p2w3-RF3d-1.log`): 402 passed, 0 failed, 9 ignored (same as BFD and RF3c-1).
- pass-compare (`ci-logs/pass-compare-p2w3-RF3d-1.txt`, same 31 upstream files as BFD): 274 expected, 274 passed, 0 failed, 0 missing; 7 extra (timer-test 4, watchdir-test 2, ip-cache-test 1).
- DEVIATIONS.md and UPSTREAM_BUGS.md are committed whole (D-066), including other workers' lines.
