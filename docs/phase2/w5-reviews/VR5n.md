# VR5n: verification of RF5n-1 (4ada049) and RF5n-2 (b57ecc5) against D-149 (a)-(f), and sub-wave 5n evidence

Scope read: `git diff 1d41c1c..b57ecc5` (crates/utils/src/remote.rs, DEVIATIONS.md, UPSTREAM_BUGS.md; full remote.rs hunk list read); the sites cited below; upstream/utils/remote.cc at the cited lines; crates/libtransmission/src/shim/{global,iter,strings,fmt}.rs; DECISIONS.md D-149; RF5n-1-applied.md, RF5n-2-applied.md; VR5m.md (precedent). Nothing was edited except this report and ci-logs/*-p2w5-5n-final.log.

## Verdicts

| D-149 item | Verdict | Findings |
|---|---|---|
| (a) stof (remote.316) | sign-off | none |
| (b) rule forms | sign-off | none (see per-form list) |
| (c) tags / rows / `//|` placement | **reject on the literal `//|` check** (no code defect) | F1 |
| (d) DEVIATIONS categories and locators | **reject, cosmetic** (2 rows) | F2, F3 |
| (e) not applied | sign-off | none |
| (f) aliasing | sign-off | none |

Counts: 3 cosmetic/check findings (F1 check, F2 locator, F3 reason text); 0 wrong-behaviour; 0 rule-violation in code.

## Item (a): std::stof at remote.rs:4116-4125 (filter_ids, `r:` arm)

- Code: `shim::strings::c_str(arg)` (NUL-terminated copy), `shim::set_errno(0)`, `libc::strtof(arg_c.as_ptr(), &mut stof_end)`, then `assert!(stof_end != arg_c.as_ptr(), "stof: invalid_argument")` and `assert!(shim::errno() != libc::ERANGE, "stof: out_of_range")`.
- Panic sites match what std::stof throws (libstdc++ `__stoa`: no conversion gives invalid_argument, checked first; ERANGE gives out_of_range). Leading whitespace and a numeric prefix are accepted as in upstream. A panic is the RULEBOOK "C++ exceptions" form.
- Only the `r:` arm is changed; the `if` sits at the same place as the upstream `else if (*ratio >= std::stof(...))` (utils/remote.cc:2192).
- DEV remote.316 is WITHDRAWN (appended row, DEV row kept, same form as tr_popcount.001). Tag removed from the code.
- Sign-off.

## Item (b): rule forms

Checked in the file (all present, all as ruled): file-level `use tr_curl_sys::*;` (remote.rs:47) and the inner copies removed (grep: no inner `use tr_curl_sys` left in remote.rs); `use libc;` once (remote.rs:15); RemoteConfig after `//| };` (remote.rs:155, no derive added, field tags); `pub const SPEED_K_STR` / `MEM_M_STR` (remote.rs:91, 93); `shim::sv_find_first_of`, `libc::isdigit` (SAFETY at the call is true: u8 range), `shim::copy_n` through a local `VariantOut` (remote.rs:1091-1103; the SAFETY notes are true: `n_values = values.len()` and copy_n panics if `n > len`); `Vec::new()`; `sv!` and `b"...".to_vec()` (the `"\xE2\x88\x9E"` bytes are U+221E); `shim::slice_from_raw_parts` (remote.rs:1542, 1613); `shim::Global` for the two function-local statics with a SAFETY read (remote.rs:1617-1619, reads near 1640-1650; `Global::get` is `unsafe fn` returning `&mut T`, init is once via OnceLock); `shim::format_to_n` (remote.rs:1794-1805); `Pristr` closure (remote.rs:2593); `(ch as i32) & (1 << (7 - bit))`; `col_width` spelling; `c"".as_ptr()` (remote.rs:6887); `api_compat::Style::Tr5`; `c_void` import; `*mut *mut c_char` argv with `add` (remote.rs:6788; `argc` decremented before the loop, indices in range); `shim::strings::c_str(&rpcurl)` (no CString); `let mut` on non-const `auto` (D-075(a)); `wrapping_*` on unsigned sites (every changed unsigned `+ - * ++ +=` in the diff is wrapping; the plain `+`/`-` left are i64/i32 per the operand types: `i`, `j`, `k` in print_details are `value_if::<i64>`, `min`/`hour` i32, `bit` int, `*argc`/`i` i32, `total_*` i64).
- Strings: no `"..."sv` / `"..."s` left in the Rust code (grep); the remaining `b"..."` are `char const*` upstream, as ruled.
- Sign-off.

## Item (c): tags, rows, `//|` lines

- Literal check: `git diff 1d41c1c..b57ecc5 -- crates/utils/src/remote.rs | grep '^[-+]//[|@]'` is **not empty**: 12 lines = 6 pairs. Each pair is a `//| break;` (or `//| break; /* no error */`) line moved below its `_ => {}` Rust line:
  - remote.rs:2113-2114 (print_details, error switch)
  - remote.rs:2408-2409 and 2456-2457 (print_details, default arms)
  - remote.rs:3275-3276 and 3346-3347 (print_trackers_impl, default arms)
  - remote.rs:4162-4163 (filter_ids, default)
- The content is intact: the full sequence of `^\s*//[|@]` lines is byte-identical before and after (md5 `fe8da3027bc9a98a8118da093be9df4a` at both 1d41c1c and b57ecc5, 3651 lines), so `//|`/`//@` order and text are unchanged; only their interleaving with Rust lines moved.
- The move is what D-149(c) asks ("`_ => {}` right after `//| default:`"), so the literal check and D-149(c) conflict. This is a COORD decision: accept the moved form and amend the check wording, or re-rule. Verdict: **reject on the check as written**; no code defect.
- RF5n-2-applied.md says the only moved line is the filter_ids one. That is wrong: six pairs moved (RF5n-1 did five of them).
- Other (c) items: `//| } // namespace` tags (remote.rs:194-195, 1774-1775); trailing break / default tags on their own line; fallthrough: `}` closing the `if __c <= 12` block moved before `//| [[fallthrough]];` (remote.rs:4436-4444), tag `[no-equivalent: fallthrough attribute; ...]` on its own line; brace count of the moved block is balanced (3 opens, 3 closes); tags are directly above the Rust line they describe (checked in the diff; the multi-line fmt statements keep the show.rs form); stale include tags removed; `[no-equivalent: using-directive]` text; UB-remote-100 anchor at remote.rs:1799, SAFETY above it; tr_curl_easy_init tag remote.651 (remote.rs:4470).

## Item (d): DEVIATIONS.md categories, withdrawals, locators

Checked by a script (scratchpad `vr5n/dev_check.py`, not part of the repo) over 253 ids before, 255 after:
- ids: none deleted, none renamed; new rows DEV remote.650 (copy_n adapter) and DEV remote.651 (raw receiver). WITHDRAWN rows for 006, 007, 100, 313, 314, 315, 316, 504, 505 are appended with the DEV rows kept, as tr_popcount.001 does (precedent, not a defect).
- categories: no `fmt` category left; every row whose reason names `fmt::` is `replaced-library` (214 replaced-library, 41 compile). 051 is replaced-library; 001, 052, 057, 058, 105, 1317, 1318, 1319 are compile. 006/007/100 withdrawn with the R4.1/R4.23/R4.17 reasons.
- locators: every DEV row locator is a numeric `utils/remote.cc:<line>[-<line>]` list (remote.600 is the pre-existing bin-shim row, out of scope). Spot-checked against upstream: 104 (982 localtime, OK), 650 (595 copy_n, OK), 651 (2367 tr_curl_easy_init, OK), 317 (2118, 2144, OK), 003 (224, 225, 245, 278 OK; the 6 expansion sites match the 6 tags).
- F2 (cosmetic): DEVIATIONS.md:1486, DEV remote.250, locator `utils/remote.cc:1698`. The `time(nullptr)` line is utils/remote.cc:1697 (RF5n-1 flagged this and left it to RF5n-2/COORD; it was not fixed).
- F3 (cosmetic): DEVIATIONS.md:1342, DEV remote.003, reason says "SPEED_K_STR and MEM_M_STR (and TR_DEFAULT_PEER_PORT_STR in the `-p` option) are `pub const` byte-slice values". False for TR_DEFAULT_PEER_PORT_STR: it is a C macro (upstream/libtransmission/transmission.h:149), no const exists in remote.rs, and remote.rs:540 writes `51413` directly. Fix the sentence.
- Sign-off on everything else in (d).

## Item (e): not applied

- No `#[derive]` added (6 in both trees). `impl Default for RemoteConfig` unchanged (remote.rs:168). Existing `if let Some` / let-else forms unchanged (the 16-operand `&&` change at print_session is R5n-3 8, part of (b), not (e)). Switch literal arms unchanged (`break 'sw` forms). No `from_raw_parts` or `+= 1` change outside remote.rs (the diff touches only remote.rs, DEVIATIONS.md, UPSTREAM_BUGS.md).
- Sign-off.

## Item (f): aliasing

- tr_curl_easy_init (remote.rs:4471) takes `*mut RemoteConfig` and derives `cfg = &*config` only inside the function, before any transfer. flush (remote.rs:4629-4737) turns `config` into `cfg: *mut RemoteConfig` (4633) and uses it only through short place expressions and `&mut *cfg` after perform. `write_func`/`parse_response_header` build their `&mut` from the user-data pointers inside the callback. `buf` is borrowed through `&mut buf` only for the registering call and read after curl_easy_perform. No `&`/`&mut` to the write buffer or RemoteConfig is live across curl_easy_perform (checked in the code, not in Miri).
- Sign-off.

## SAFETY notes added in the range

29 added SAFETY lines were read against their code. None found false. Checked points: copy_n/`put` (remote.rs:1091-1103), isdigit (u8 range), static caches (single transfer thread), format_date (`localtime_r` never dereferences null, so the UB-remote-100 claim is true), stof (`strtof` reads up to NUL), `cstr_to_sv` (null gives empty view), argv indexing (tr_main returns early when argc < 2, before the call), `CURLOPT_*` value types (long as i64), copies vs no-copy options (USERAGENT, URL, UNIX_SOCKET_PATH, NETRC_FILE, USERPWD, ACCEPT_ENCODING copied by libcurl; POSTFIELDS and HTTPHEADER not copied; PRIVATE read back in tr_curl_easy_cleanup), `curl_easy_strerror` static.

## Evidence (sub-wave 5n final, Docker via scripts/dev.sh, build lock taken and released per command, foreground, no background jobs, no sub-agents)

Each command ran in its own foreground call. The lock was taken with a single `mkdir` (no wait loop; it was free) and released after each command. Host-side commands (pass-compare, count scripts, devcheck) have no `timeout` binary on macOS, so they ran under a `perl alarm` of 300 s.

| step | command | log | result |
|---|---|---|---|
| fmt | `scripts/dev.sh timeout 600 cargo fmt --all --check` | ci-logs/fmt-p2w5-5n-final.log | rc 0 |
| build | `scripts/dev.sh timeout 1500 cargo build --workspace --all-targets` | ci-logs/build-p2w5-5n-final.log | rc 0, 0 warnings |
| clippy | `scripts/dev.sh timeout 1500 cargo clippy --workspace --all-targets -- -D warnings` | ci-logs/clippy-p2w5-5n-final.log | rc 0 |
| line-check | `cargo build -p line-check`, then `line-check --upstream upstream` on all 163 `//@ upstream` files (as ci-inner [e]); self-test good.rs and altered.rs | ci-logs/line-check-p2w5-5n-final.log | 163 files OK (remote.rs OK, 3650 lines), good.rs OK, altered.rs rc 1 (expected), rc 0 |
| cargo test | `scripts/dev.sh timeout 1500 cargo test --workspace` | ci-logs/cargo-test-p2w5-5n-final.log | 741 passed / 0 failed / 14 ignored, rc 0 |
| pass-compare | `python3 -I tools/pass-compare/pass_compare.py --cargo-log ci-logs/cargo-test-p2w5-5n-final.log --upstream upstream --ctest <the 58 files of ci-logs/pass-compare-p2w5-BF5n.log>` | ci-logs/pass-compare-p2w5-5n-final.log | TOTAL 558 / 558 / 0 / 0 (extra 12), ctest-script 6 / 6 / 0 / 0, rc 0; result rows identical to ci-logs/pass-compare-p2w5-BF5n.log |
| count-unsafe | `bash scripts/count-unsafe.sh` | ci-logs/count-unsafe-p2w5-5n-final.log | unsafe 4263, SAFETY 4246, no offenders (MISSING 0), rc 0 |
| count-stubs | `bash scripts/count-stubs.sh` | ci-logs/count-stubs-p2w5-5n-final.log | 0 files, 0 items |
| devcheck | `python3 -I <scratchpad>/tools/devcheck.py . remote` | ci-logs/devcheck-p2w5-5n-final.log | checked 246, bad 0, rc 0 |

- The steps were run one by one, as in VR5m; ci-inner.sh was not run as one script, so "CI PASSED" is not printed by this evidence. No smoke run was requested.
- `git status` after the runs: only the nine new logs and this report; Cargo.lock unchanged.

## Required fixes before sign-off

1. (c) COORD decision on the six moved `//| break;` pairs (F1): accept the moved form and amend the check, or re-rule (D-149(c) asks for the move).
2. (d) DEVIATIONS.md:1486: remote.250 locator 1698 becomes 1697 (F2).
3. (d) DEVIATIONS.md:1342: remote.003 reason: TR_DEFAULT_PEER_PORT_STR is not a pub const; fix the sentence (F3).
4. Correct the RF5n-2 claim that one `//| break;` moved (six did).

No code change is required for (a), (b), (e), (f) or for the SAFETY notes.
