# VR3b: verification of RF3b-4 (commit f648471), sub-wave 3b (role R)

Reviewer: VR3b. Scope: sub-wave 3b files and the residuals in VC3b-1 items 1-11, VC3b-2 Part 1, as reported in RF3b-4-applied.md. Read-only except this report. No cargo run.

## Checks

- Item 1 (D-067 `.bin` layout): `AddressRangeMirror` is `#[repr(C)]`, `first` then `second`, with `const _` size assertion 40 (blocklist.rs:340-345). `tr_address` (net.rs:837-842) is `#[repr(C)]` with `r#type` then `addr`, matching upstream net.h:160-162 and `enum tr_address_type : uint8_t` (net.h:148, Rust `tr_address_type(pub u8)`). Size is 1 + 3 pad + 16 union = 20, pair 40. `ensureLoaded` pushes `(range.first, range.second)` and does not reinterpret tuple memory. The save-side `from_raw_parts(ranges, n_ranges)` reads tuples by value. Soundness problem remains on the save side (see residual 1).
- Item 10 (glue tag): the new text `trait member; body in trait tr_session_thread at class end` is in the RULEBOOK 1.1 table (RULEBOOK.md:47), but that row is for a line with no Rust. The tag sits above `pub trait tr_session_thread__Args` which carries Rust (`fn apply`). Tag text is valid; row fit is weak (residual 2).
- `//` original lines: the only removed `//` lines are the replaced glue tag (item 10), the moved `// SAFETY: event_base_new()` line (text unchanged), and one duplicate `[no-equivalent: preprocessor directive]` (watchdir_generic.rs). No upstream `//|` line was changed.
- SAFETY: every added `unsafe` line in the commit has `// SAFETY:` directly above it (scripted check over the new file contents).
- DEV ids: every `[deviation: X]` / `[upstream-bug: X]` id added by the commit resolves to a DEVIATIONS.md or UPSTREAM_BUGS.md entry. `grep -oE '^DEV [^ ]+' DEVIATIONS.md | sort | uniq -d` prints nothing. blocklist.022 and session_thread.011 are new and unique.
- CI: `ci-logs/ci-run-p2w3-RF3b-4.log` ends `CI PASSED`. `ci-logs/pass-compare-p2w3-RF3b-4.txt` TOTAL 274 expected, 274 passed, 0 failed, 0 missing, 7 extra.
- Not checked: the VC3b-2 SAFETY-count discrepancy (14 files, sum 18) is a separate open question for the coordinator; not re-run here.

## Verdicts per file

| File | Verdict | Residuals |
|---|---|---|
| crates/libtransmission/src/tr_dht.rs | SIGN-OFF | none new (VC3b-1 items 2, 6, 7 resolved) |
| crates/libtransmission/src/tests/dht_test.rs | SIGN-OFF | residual 3 (carried, minor) |
| crates/libtransmission/src/blocklist.rs | REJECT | residual 1 (major) |
| crates/libtransmission/src/session_thread.rs | SIGN-OFF | residual 2 (minor), residual 4 (carried, cosmetic) |
| crates/libtransmission/src/open_files.rs | SIGN-OFF (unchanged by f648471) | residual 5 (carried, minor) |
| crates/libtransmission/src/watchdir.rs | SIGN-OFF | none (line 78 spacing fixed) |
| crates/libtransmission/src/watchdir_base.rs | SIGN-OFF (unchanged by f648471) | none |
| crates/libtransmission/src/watchdir_generic.rs | SIGN-OFF | none (duplicate tag removed) |
| crates/libtransmission/src/watchdir_inotify.rs | SIGN-OFF | residual 6 (carried, cosmetic, D-068(a)) |
| crates/libtransmission/src/tests/watchdir_test.rs | SIGN-OFF | none (SAFETY now directly above unsafe) |

## Residual findings

Format: `file:line — rule — what — severity`.

1. `crates/libtransmission/src/blocklist.rs:385-387` — R4.1 soundness (unsafe block rules, §7) — `save` builds `AddressRangeMirror` values and reads their bytes as `u8` through `from_raw_parts`. The mirror's padding (3 bytes after `tr_address.type`, and union bytes not covered by the active member) is never initialised by the struct literal, and `tr_address` values from `from_string` and similar paths do not zero it. Reading uninitialised bytes as `u8` is UB in Rust. Fix: write each record into a zeroed `[u8; 40]` (or zero-init the mirror and union bytes) field by field before the write, and keep the same 40-byte layout. — major.
2. `crates/libtransmission/src/session_thread.rs:91` — RULEBOOK 1.1 row fit (RULEBOOK.md:47) — the `trait member; body in trait ... at class end` row is for lines with no Rust; the tag sits above `pub trait tr_session_thread__Args` which has Rust. Tag text is in the table, so this is a fit question; either keep with a DEV note or use a gap tag. Coordinator call. — minor.
3. `DEVIATIONS.md` / `crates/libtransmission/src/tests/dht_test.rs` (static constexpr `tr_port::from_host` gap, dht_test gap tag kept) — R4.17 — carried from VC3b-1 residual 8, decided under D-068(d); no change in this commit. — minor.
4. `crates/libtransmission/src/session_thread.rs:81-82, 526, 544` — R4.16 — carried from VC3b-1 residual 9; now logged as session_thread.011 (DEV entry present), so resolved. Listed for the record only; no action. — cosmetic.
5. `crates/libtransmission/src/open_files.rs:51-56` — R4.18 / R4.23 — `u8` enumerator uses `prev + 1` unwrapped; open rulebook question (VC3b-1 residual 11, D-068(b)). Carried, not blocking. — minor.
6. `crates/libtransmission/src/watchdir_inotify.rs:171-174 and others` — rulebook item 36 order (tag / SAFETY / code) — carried from VC3b-2 Part 1, deferred by D-068(a). — cosmetic.

## Notes for the COORD

- Residual 1 blocks blocklist.rs sign-off. The D-067 layout and the size assertion are correct; only the byte-copy of uninitialised padding needs fixing.
- Residual 2 is a tag-row choice; a `[no-equivalent: ...]` tag on a line with Rust may be rejected by a strict reader.
