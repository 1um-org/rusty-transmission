# RF5n-1: D-149 applied to crates/utils/src/remote.rs rs 1-3787 + DEVIATIONS (d)

Role RF (sonnet/low). Reviews R5n-1, R5n-2, R5n-3. Scope: findings located in the original rs lines 1-3787, the file-wide D-149 (b) items within that range, and all of D-149 (d) for every `remote.*` row. Line numbers below are the original (pre-fix) numbers; the file grew by about 27 lines in this range.

Not touched: D-149 (a) (stof, remote.316), (f) (aliasing), all findings of R5n-4/R5n-5, D-149 (e) items. `//|` and `//@` lines are byte-identical to the pre-fix file (diffed).

## Results

- `target/host/debug/line-check --upstream upstream crates/utils/src/remote.rs`: OK (1 section, 3650 lines).
- `python3 -I .../tools/devcheck.py . remote`: checked 251, bad 0 (withdrawn rows 006, 007, 100 are skipped as intended).
- Docker (D-104 lock taken, no wait needed; inside the container `timeout 2400`): `cargo fmt --all --check` OK; `cargo build --workspace --all-targets` OK, no warnings; `cargo clippy --workspace --all-targets -- -D warnings` OK.
- Full CI, cargo test and the Docker smoke were not run (RF5n-2 owns them).
- DEVIATIONS.md: 4 lines added (DEV remote.650, WITHDRAWN remote.006/.007/.100), no row deleted, no id changed; rs line column and, where it named a function or range, upstream locator of every remote row recomputed. UPSTREAM_BUGS.md: UB-remote-100 added.

## D-149 (b) items

| Item | Status |
|---|---|
| file-level `use tr_curl_sys::*;` after the `<curl/curl.h>` include (R1/K1) | applied (tag removed, web.rs form). The inner `use tr_curl_sys::*;` at rs 4427/4591 are later lines: left for RF5n-2 (the build is clean with both) |
| `use libc;` once after its include (R2) | applied, after `<cctype>` (the first C header; `libc::isdigit` and `EXIT_*` are used) |
| RemoteConfig after `//| };`, tagged field lines, create.rs form, no derive (R3) | applied (10 field tags, struct without `pub`, `impl Default` and remote.004 kept per (e)) |
| `SPEED_K_STR` / `MEM_M_STR` as `pub const`; `[deviation: remote.003]` at every expansion site, reason "literal concatenation" (R4/R5) | applied: 6 sites (options 972, 973, d, e, p (`TR_DEFAULT_PEER_PORT_STR`), u); row 003 rewritten |
| `shim::sv_find_first_of`, `libc::isdigit`, `shim::copy_n`, `*const c_char` parameter, `Vec::new()` (R6-R10) | applied. `copy_n` needs an `OutputIt<i32>` that assigns into a `tr_variant`, which no shim iterator does: a function-local `VariantOut` adapter drives `shim::copy_n`, new DEV remote.650. `get_encoded_metainfo(filename: *const c_char)`; its caller in process_args (later range) now passes `optarg` (as upstream), the one edit outside rs 1-3787 |
| `sv!("...")` for `"..."sv`; `b"\xE2\x88\x9E".to_vec()` / `b"lit".to_vec()` for `"..."s` (C2, R5n-2 1/16, R5n-3 2) | applied at every site in range (IdActive/IdAll, `-1`, `all`, Delimiter, BandwidthPriorityNames, Pristr arms, `value_or(""sv)` x5, `""s`, the infinity string). `"Yes"/"No"/", "` are `char const*` upstream and stay `b"..."` |
| `shim::slice_from_raw_parts` (R5n-2 2) | applied (write_func, parse_response_header) |
| R4.18 step 3 unsigned `+ - * ++ +=` to `wrapping_*`, signed i64 `+ -` plain | applied: `size * nmemb` (x2), `pos + len`, loop counters `i`, `it`, `piece`, `it + 1 < end` (x3), `len() - 1/2` in the 5 static_asserts; `i + j`, `j + i - k`, `i + 1` plain (R5n-2 4). `bit += 1` is `int`: plain |
| 3-clause `for` to `{ init; while cond { body; inc } }` (R5n-2 5, R5n-3 6) | applied: labels loop in print_details; print_trackers (with `'cont` block so `continue` still increments) |
| function-local static to `shim::Global` with SAFETY (R4.17), remote.100 withdrawn | applied: `session_id_header`, `rpc_version_header`; SAFETY above each read; WITHDRAWN remote.100 |
| `shim::sv_find` for find / `windows().position` (R5n-2 7) | applied (parse_header, warn_if_unsupported_rpc_version with `min(dot, len)` clamp). `rfind` site is in R5n-5: not mine |
| `shim::format_to_n` for remote.104 (R5n-2 8) | applied (`format_args!("{}", B(&fmt_strftime(..)))`, `.out`, `slice_from_raw_parts` of `end - begin`); row 104 text updated |
| non-const `auto` to `let mut` (R5n-3 1) | applied to every non-const `auto` binding in range that is a plain `let` (tmpstr, config, left_until_done, begin/end, t x2, sv, corrupt, name, peers, is_open, o_* x9, labels, preferred_protocols, loop `end`s). `if let Some(x)` forms are the accepted (e) shape |
| `col_width` C++ spelling (R5n-3 3) | applied |
| `(ch as i32) & (1 << (7 - bit))` (R5n-3 4) | applied |
| `Pristr` as closure (R4.16, R5n-3 5) | applied (`let Pristr = \|p: i64\| -> &'static [u8] { .. };`, no deviation) |
| 16-operand `&&` as `.is_some()` chain + `unwrap()` (R5n-3 8) | applied (print_session) |
| `let mut x: Vec<u8> = Vec::new();` for `std::string x;` (R5n-3 12) | applied (effective_up_limit, effective_down_limit, tmpstr) |
| `api_compat::Style::Tr5`, `c_void` import (R5n-2 14/15) | applied (`c_void` in the `std::ffi` import; the two callbacks use `*mut c_void`; the `std::ffi::c_void` casts at rs 4442-4451 are later lines) |
| `pub` dropped on anonymous-namespace items, `#[must_use]` removed (R5n-1 C3/C7) | applied: struct and fields, 6 `#[must_use]` removed. `pub` stays on `header_utils` items (nested namespace becomes a `mod`, its items must be visible to the parent) and on the two `pub const` macro values (R4.22). No dead-code lint fires (crate allows it) |
| non-const `get_if` at rs 4212, unsafe in macro args rs 4644, `to_string` rs 4145, tr_main/504/505, `c"".as_ptr()`, `shim::strings::c_str` | not mine (rs > 3787): RF5n-2 |

## D-149 (c) items in range

| Item | Status |
|---|---|
| `//| } // namespace` tagged as show.rs:131 (R5n-1 R4) | applied (rs 700); the one at rs 6832 is R5n-5: not mine |
| trailing `//| break;` / `//| default:` forms, `_ => {}` right after `//| default:` (R5n-3 13) | applied at the flagged site (print_trackers_impl announce_state) and at the 4 other sites of the same shape in range (print_details x3, print_trackers_impl scrape_state), so the file is uniform. Fallthrough tag (R5n-4) is later: not mine |
| stale "include not needed" tags, tag texts C1/C4/C5/C6 | applied: 5 stale include tags removed; `tr-assert.h` gets `use libtransmission::tr_assert::*;` (the 55-file precedent); using-directive tags are exactly `[no-equivalent: using-directive]`; the four anonymous-namespace tags use "anonymous namespace; items are private"; both anonymous-enum tags read "anonymous enum; enumerators are module-level consts" (no remote.007 mention) |
| tags directly above the Rust line (R5n-3 10, 62 sites) | applied: 51 single-line sites moved below their `//|` line; the 11 multi-line fmt statements (292-298, 1600-1608) keep the show.rs form (tag above the `//|` run). print_details (R5n-2 range) was not flagged and keeps its existing form |
| new DEV rows from 650; UB-remote-100 | remote.650 (copy_n adapter) and UB-remote-100 (unchecked `*std::localtime(&now)`, remote.cc:982; true SAFETY at the format_to_n block) done. The tr_curl_easy_init raw receiver, the 358-360 reason extensions and the SAFETY notes at 4444/4447/4531/4534 are later lines: RF5n-2 |

## D-149 (d) DEVIATIONS rows (all remote.*)

- Categories: every `fmt` row (45) and 051 `exit` became `replaced-library`; 052 (`switch`), 057, 058 (`structure`) and 001 (reason is literal concatenation) became `compile`; 105 and 1317-1319 stay `compile` (R5n-2 12 not applied). Only `compile` (40) and `replaced-library` (214) remain.
- Withdrawals in the WITHDRAWN form: remote.006 (R4.1), remote.007 (R4.23), remote.100 (R4.17, from (b)); tags removed from the code, rows kept.
- Locators: every row whose locator named a function or a whole range (remote.001-022, 050-059, 101-105, 150-215, 500-503, 504/505, 1300-1319, and 003/004/006/007/100) now reads `utils/remote.cc:<line>` or `<line>-<line>`, taken from the `//|` count above the tag (multi-site rows list all sites, e.g. remote.003). 004 is `70-84`, 006 `128`, 007 `199-215`, 100 `882-883`, 504 `3620`, 505 `3649` (read from upstream, their tags sit elsewhere and RF5n-2 may move them).
- Rows that already had a numeric locator keep it (not named by (d)); two are known to differ from the count and are left for RF5n-2/COORD: remote.250 (`1698`, count 1697) and remote.358-360 (their tags sit after the closing brace, RF5n-2 re-tags them under (c)).

## D-149 (e) (not applied, as ruled)

`if let Some` for `if (auto x = e)`, let-else for `if (!x) return/continue` (R5n-2 13, R5n-3 7/11), `impl Default` holding the literal, derive(Clone), switch literal arms (R5n-2 12), repo-wide `from_raw_parts` and plain unsigned `+= 1` in create/show.
