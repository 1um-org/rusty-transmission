# VR6b: Phase 3 verification report

Scope: commits 877bfa9, 716dd4b, 2f664da (code and comment changes), aef5715 (U6c unsafe hoist), and the 58 `WITHDRAWN` lines added to `DEVIATIONS.md` in Phase 3. Scratch scripts are in `/private/tmp/claude-501/vr6b/`.

## 1. Code changes vs upstream

| # | Commit / file | Verdict | Evidence |
|---|---|---|---|
| 1a | 716dd4b `crates/libtransmission/src/tr_dht.rs` port parse (tr_dht.020) | OK | Upstream `tr-dht.cc:548-549` reads `uint16_t hport` with `line_stream >> addrstr >> hport`. I compiled that extraction with the platform clang++ (libc++) and ran the Rust rules by hand. Results agree on every input tried: `6881`→6881, `-1`→65535, `+5`→5, `70000`→65535, `-70000`→65535, `x`→0, `12abc`→12, `-0`→0, `65536`→65535. Note: the new comment says "libstdc++", but the observable behaviour checked is libc++ (the platform here). The label is imprecise; the behaviour matches. |
| 1b | 2f664da `crates/libtransmission/src/session.rs` `QueueInterval` / `SaveInterval` (session.455) | OK | Upstream `session.cc:2234-2235`: `QueueInterval = 1s`, `SaveInterval = 360s`. Rust `pub const` values are 1000 ms and 360_000 ms, and the call sites use them. The `shim::milliseconds` tuple struct is const-constructible. Note: the upstream constants are in `session.cc`, not `session.h` as the brief said. |
| 1c | 2f664da `crates/utils/src/remote.rs` CURLAUTH_ANY (remote.361) | OK | Upstream `utils/remote.cc:2377` passes `CURLAUTH_ANY`. In curl, `CURLAUTH_ANY = ~CURLAUTH_DIGEST_IE` and `CURLAUTH_DIGEST_IE = 1<<4`. The Rust `!(1i64 << 4)` is `-17` as i64, which has the same bit pattern. It is passed as a `long`-width variadic value, so the bits match on LP64. Caveat: no curl header exists on this machine, so the curl definition is taken from curl's documented source, not from a local header. |

## 2. Comment-only check (877bfa9, 716dd4b, 2f664da)

Script: every added or removed `.rs` line that is not blank and not a `//` line, across the three commits.

| Commit | File | Line(s) | Finding | Verdict |
|---|---|---|---|---|
| 716dd4b | `tr_dht.rs` | port block (18+, 1-) | excluded by item 1a | expected |
| 2f664da | `session.rs` | const items and two call sites (4+, 2-) | excluded by item 1b | expected |
| 2f664da | `remote.rs` | CURLAUTH line (1+, 1-) | excluded by item 1c | expected |
| 2f664da | `torrent.rs` | `return unsafe { (*tor).name_c_.as_ptr() };` (1+, 1-) | A code line moved below the `// [deviation: torrent.201]` comment line in `tr_torrentName`. Same statement, same semantics, but this is an unexpected code change in a commit described as comment-only. | FINDING (benign: needs confirmation of intent) |
| 877bfa9 | `announcer_udp_test.rs` (12+, 12-), `rpc_test.rs` (1+, 1-), `settings_test.rs` (6+, 6-) | trailing comment tags only, e.g. `// [deviation: test]` → `// [deviation: settings_test.001]` | Code is identical once trailing `//` comments are stripped (checked by pairing). Not comment-only lines, but no code change. | Note only |
| 2f664da | `tests/peer_mgr_wishlist_test.rs` | 63 removed lines | All 63 are `//` or blank lines. No lines added. | OK |

No other non-comment changes were found in the three commits.

## 3. U6c aef5715 (inline unsafe hoisted from assertion macros)

Script: 127 diff hunks across 18 `.rs` files. For each, I checked the `//|` sequence (identical for every file), the `// SAFETY:` comment above each new `let`, and that substituting the `let` binding back into the macro line gives the old line.

| File | Hunk | Verdict | Reason |
|---|---|---|---|
| `crates/tr-libnatpmp-sys/tests/link.rs` (line 26) | `let uv = unsafe { closenatpmp(&mut n) };` | WRONG | No `// SAFETY:` comment above the new `let`. The rule requires one, and the original line had none either. |
| `crates/tr-openssl-sys/tests/link.rs` (line 25) | `let uv = unsafe { RAND_bytes(...) };` | WRONG | Same: no `// SAFETY:` comment above the new `let`. |
| `crates/libtransmission/src/tests/utils_test.rs` (line 395) | one `unsafe{A} \|\| unsafe{B}` split into `let uv1`, `let uv2`, `EXPECT_TRUE!(uv1 \|\| uv2)` | OK (note) | Both lets have `// SAFETY:`. The `\|\|` now evaluates both operands eagerly. Both are pure `strstr` calls on a live `c_str` result, so the change is not observable. |
| `net_test.rs`, `variant_test.rs` (several) | `(unsafe {...}) as T` became `unsafe {...} as T` after hoisting | OK | Parentheses dropped; the expression is the same. The reconstruction check flagged these only because of the parentheses. |
| All other 120+ hunks | pattern `// SAFETY:` / `let NAME = unsafe {...};` / macro line with NAME | OK | Reconstruction matches the old line. Each `let` has a SAFETY comment. |

Evaluation order: in every hunk the unsafe now runs before the other operands of the macro. Each of those other operands is pure (literals, field reads, `.len()`, `as_ptr()`, `sv!`, or `tr_strratio` on literal arguments), so no side effect changes order. Verdict: OK.

Hunks failing: 2 (both `link.rs` files, missing SAFETY comment).

## 4. WITHDRAWN lines added in Phase 3 (58 ids)

4a. No `[deviation: <id>]` tag remains in `crates/` for any of the 58 ids. Result: all pass.

4b. Each reason must cite a RULEBOOK rule or a `docs/rulebook/` topic item.

| id | Problem |
|---|---|
| `ip_cache_test.001` | Cites only "D-093 a" (a decision entry, not a rule). |
| `watchdir_base.002` | "rule-mandated import form" with no rule cited. |
| `watchdir_generic.002` | "rule-mandated import form" with no rule cited. |
| `peer_msgs.405` | Cites "D-022" and the stub deletion. No rule. |
| `tr_dht.012` | Cites only "D-093(a)". |
| `remote.001`, `remote.003`, `peer_msgs.452`, `session.201`, `rpc_test.004` | Cite "R4.22 (string value macros: concatenation is one literal, ...)". RULEBOOK R4.22 (`docs/rulebook/preprocessor.md` and RULEBOOK line 860) covers macros one-for-one and says nothing about string-value concatenation. The concatenation rule is `docs/rulebook/strings-containers.md` item 9 (R4.15: adjacent literals become one literal). Wrong citation. |

Other reasons cite a real rule or topic item. Labels `R4.18.3` and `R4.18.5` (peer_msgs.304, peer_mgr_wishlist_test.700/701/720) do not exist as IDs. The content matches R4.18 (integers) steps 3 and 4, so these are noted only.

4c. Sample of 15 across modules (anchor site from the commit that removed the tag, plus cited rule):

| id | Removed in | Verdict | Judgement |
|---|---|---|---|
| ip_cache_test.005 | 716dd4b | OK | `display_name__2()` is the overload ordinal scheme (names.md 2.2). |
| peer_msgs.405 | c59cb11 | WRONG | Tag was on forward stubs of `tr_session` members. No rule cited; the reason is a deletion fact. |
| tr_dht.012 | 716dd4b | WRONG | Pointer null check became `if let Some`. Covered by the Option rules (R4.11 / pointer rules), but the cited D-093(a) is not a rule. |
| bandwidth.003 | 716dd4b | OK | `static thread_local` is `thread_local!` with `RefCell` (callbacks-statics.md item 2, R4.17). |
| session_thread.002 | 716dd4b | OK | Binding field names kept (names.md 2.1). |
| rpc_server.011 | 716dd4b | OK | Custom-deleter unique_ptr becomes a guard struct with `Drop` (classes-ctors.md item 19). |
| net.021 | 716dd4b | OK | `use super::*;` in a nested module (names.md 2.3). |
| show.189 | 2f664da | OK | `time(nullptr)` → `shim::time_now()`; `time_now` is in the shim Time group (shim.md). |
| remote.001 | 2f664da | WRONG | Inlined literal. Substance is right (R4.15 item 9), but the cited R4.22 does not state it. |
| remote.004 | 2f664da | OK | DEVIATIONS.md header excludes `Default` impls. |
| remote.600 | 2f664da | OK | Binary `fn main` wiring (format-files.md 1.3). |
| edit.003 | 2f664da | OK | `*opt` → `opt.unwrap()` (control-types.md R4.11). |
| peer_msgs.411 | 2f664da | OK | Newtype enumerator used as an integer is `e.0` (R4.23). |
| peer_mgr_wishlist_test.700 | 2f664da | OK | Cast where types differ (R4.18 step 4). |
| torrent_magnet.100 | 716dd4b | OK | `use` needed by no `#include` is rule-mandated (preprocessor.md R4.26). |

Sample result: 12 OK, 3 WRONG (`peer_msgs.405`, `tr_dht.012`, `remote.001`).

## Findings summary

| Check | Findings |
|---|---|
| 1 | 0 |
| 2 | 1 (`torrent.rs` code-line move, benign) |
| 3 | 2 (`link.rs` x2, missing SAFETY) |
| 4a | 0 |
| 4b | 10 (wrong or missing rule citation, see table above) |
| 4c | 3 (`peer_msgs.405`, `tr_dht.012`, `remote.001`; same as 4b) |

Total: 13 findings. Items 4c repeat 4b; they are counted once, under 4b. Counting unique findings: 1 + 2 + 10 = 13.

VR6b: FAIL (13 findings)
