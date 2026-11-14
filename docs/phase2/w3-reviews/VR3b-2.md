# VR3b-2: re-verification of blocklist.rs after commit da01c06 (RF3b-5), sub-wave 3b (role R)

Reviewer: VR3b-2. Scope: VR3b residual 1 (`crates/libtransmission/src/blocklist.rs`, `save` reads uninitialised bytes). Read-only except this report. No cargo run.

## Checks

- Residual 1 (uninitialised bytes in `save`): fixed. `save` no longer views `AddressRangeMirror` memory as `u8`. `encode_address_range` (blocklist.rs:348) builds each 40-byte record in a zeroed `[u8; 40]`. `encode_address` (blocklist.rs:356) writes type at byte 0, leaves bytes 1-3 zero, and writes the active union member only: IPv4 `s_addr` at bytes 4-7 (bytes 8-19 stay zero), IPv6 `s6_addr` at bytes 4-19. The union member is chosen by `is_ipv4()` / `is_ipv6()` (net.rs:314, 323), which match `r#type`. No byte of the output is read from uninitialised memory.
- D-067 layout: first address at [0..20), second at [20..40). Matches upstream `std::pair<tr_address, tr_address>` with `tr_address` = 1-byte type, 3 bytes padding, 16-byte union at offset 4 (net.h:160-162, 415-419; union alignment 4 from `in_addr`). Size 40 is asserted (blocklist.rs:345). `tr_address` is `#[repr(C)]` with the same field order (net.rs:837-842).
- `ensureLoaded` (blocklist.rs:1061-1074): reads 40 bytes via `read_exact` into a `Default` `AddressRangeMirror`, then copies `range.first` / `range.second`. Consistent with the save layout. Every bit pattern is valid for the `u8` type wrapper and both union members, so the byte writes are sound.
- `save` payload: `for &(first, second) in src` copies `tr_address` values by value. This does not read padding as a typed value. Not flagged.
- SAFETY: each added `unsafe` (blocklist.rs:359, 363, 404-405 block) has a `// SAFETY:` line directly above it. Wording is accurate: the active-member claims are backed by the `is_ipv4()` / `is_ipv6()` branch directly above. Order is deviation tag, SAFETY, code (§7, item 36). See residual 1 for one weak note.
- No original `//|` / `//@` line changed. The commit's `-` lines are four Rust code / Rust `//` SAFETY lines in the old `save` body, all replaced. No upstream line was touched.
- DEV id: `DEV blocklist.022` present (DEVIATIONS.md:500). The commit adds `CORRECTION blocklist.022 | ...` (DEVIATIONS.md:530), which is the §8 form for fixing a DEV entry. Original DEV line kept, per append-only rule. Tag `[deviation: blocklist.022]` used throughout.
- CI: `ci-logs/ci-run-p2w3-RF3b-5.log` ends `CI PASSED`. `ci-logs/pass-compare-p2w3-RF3b-5.txt` TOTAL line `274 274 0 0 7` (274 expected, 274 passed, 0 failed, 0 missing, 7 extra). Matches the RF3b-4 baseline.

## Verdict

**blocklist.rs: SIGN-OFF.** VR3b residual 1 is resolved. Layout, load path and SAFETY placement are consistent.

## Residual findings

Format: `file:line — rule — what — severity`.

1. `crates/libtransmission/src/blocklist.rs:1067` — §7 SAFETY note format (why, not what) — the note reads "range is a plain-data pair of addresses; its bytes are written by the read below". It describes the buffer and the write, not why the precondition holds. Suggested wording: "range is a live, initialised AddressRangeMirror, so writing its 40 bytes through a u8 view is valid for any bit pattern". Non-blocking. — minor.
2. `ci-logs/ci-run-p2w3-RF3b-5.log` (`TOTAL unsafe=1430 SAFETY=1418`) — §7 counting (`scripts/count-unsafe.sh`: a mismatch fails CI) — the log shows 12 `unsafe` without a counted `SAFETY:`, yet ends `CI PASSED`. Either the script counts differently from the rule text or the gate does not fail on mismatch. This is the same open question as VC3b-2's SAFETY-count discrepancy (14 files, sum 18). Not caused by da01c06. Coordinator call. — minor.

## Notes for the COORD

- Residual 1 from VR3b is closed. blocklist.rs can be signed off.
- Compile and test were not run (no cargo, per brief). The `Default` derive on `AddressRangeMirror` relies on `tr_address: Default`; that is for the build to confirm.
