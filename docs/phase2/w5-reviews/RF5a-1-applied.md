# RF5a-1 applied (review-fix, D-106 (a)-(f) for R5a-1 1c1b33c, R5a-2 051c2fc, R5a-3 2f306c4)

Files: crates/libtransmission/src/announcer_http.rs, tr_udp.rs, torrent_ctor.rs, tests/announcer_test.rs, tests/test_fixtures.rs, DEVIATIONS.md. The `//|` and `//@` lines were not changed. The changes that moved Rust lines are the import block of tr_udp.rs and the tag/SAFETY/staging reorders in announcer_http.rs. No test assertion was touched.

Result: CI PASSED (ci-logs/ci-run-p2w5-RF5a-1.log); `cargo test --workspace` 564 passed / 0 failed / 9 ignored (ci-logs/cargo-test-p2w5-RF5a-1.log, `--test-threads=1`); pass-compare 387/387/0/0, 7 extra (ci-logs/pass-compare-p2w5-RF5a-1.log; announcer-test 7/7, makemeta-test 13/13); `cargo fmt --check` clean; line-check OK for announcer_http.rs (1 section, 680), tr_udp.rs (1 section, 324), torrent_ctor.rs (2 sections, 477), tests/announcer_test.rs (309), tests/test_fixtures.rs (559); unsafe TOTAL 2630 / SAFETY 2619, no MISSING (BF5a: 2631 / 2620; the one fewer `unsafe` is the nested block removed in R5a-2 8).

## Findings

| Finding | Status | Classification | What was done |
|---|---|---|---|
| R5a-1 1 / R5a-2 5 tag and SAFETY order, announcer_http.rs:1235-1237 (DEV announcer_http.500) | applied | rule-violation | Deviation tag, then `// SAFETY:`, then the `let rows = unsafe {...}` line (D-068(a)). |
| R5a-1 2 `let mut encoded` between tag and SAFETY, announcer_http.rs:481-484, 504-507 (DEV .113, .114) | applied | cosmetic | `let mut encoded = tr_urlbuf::new();` moved above the tag; tag, SAFETY and `unsafe` are now consecutive. |
| R5a-1 3 `scrape_data` private fields `pub` | not applied (accepted) | cosmetic | D-106(e): accepted; §2.3 has no form for a parent-module place read. RULEBOOK 1.5 candidate (COORD). No code change. |
| R5a-1 4 / R5a-2 7 DEV locators and part-file paths (announcer_http.100-119, .150-160; tr_udp.100-114) | applied | cosmetic | Path changed from `crates/libtransmission/parts/...` to `crates/libtransmission/src/<module>.rs`; locator set to the line of each `[deviation: id]` tag in that file (comma list where an id has several tags). Done by script from the tags in the source, not by hand (scratchpad RF5a-1/fixdev.py). |
| R5a-2 1 / C2 `Box::leak` per call in `tr_ctorGetSourceFile` and `tr_ctorGetDownloadDir` (DEV torrent_ctor.100 / .101) | applied | rule-violation | Precedent grep (D-106(b)): the done-module `c_str()` getters are `interned_string.rs:133` and `session_id.rs:432`; both return `as_ptr()` of storage that is NUL-terminated by construction, so there is no precedent for a `Vec<u8>`-backed string. Applied the owner-held copy: `tr_ctor.torrent_filename_c_: CStrTemp` and `tr_ctor__OptionalArgs.download_dir_c_: CStrTemp` (shim `CStrTemp`, one NUL-terminated copy each), set in `new()`, refreshed at each write (`set_metainfo` and `set_metainfo_from_magnet_link` clears, `set_metainfo_from_file` assignment, `set_download_dir`). The two getters return `as_ptr()` into the copy. No per-call allocation remains. RULEBOOK 1.5 candidate (C2). |
| R5a-2 2 / C1 trait-object re-entry in `event_callback` (tr_udp.rs DHT and announcer_udp calls) | not applied as code (accepted per D-106(a)) | (accepted risk, D-106(a)) | No restructuring. SAFETY notes at both call sites now state the outer `&mut dyn` across `handle_message` and the re-entry path, and cite the Phase 4 Miri list (D-106(a), next to D-103). The Miri list itself is in DECISIONS.md, which only the COORD edits. |
| R5a-2 3 `buf.len() - 1`, tr_udp.rs:197 | applied | rule-violation (mechanical, R4.18.3) | `buf.len().wrapping_sub(1)`. |
| R5a-2 4 `TR_ASSERT!(r#type == EV_READ as c_short)`, tr_udp.rs:167 | applied, with a different form from the reviewer's | rule-violation (mechanical, R4.18.2) | `TR_ASSERT!((r#type as i32 as u32) == EV_READ);`. The reviewer's form `(r#type as i32) == EV_READ` does not type-check: `EV_READ` is `u32` in the generated bindings (`target/linux/debug/build/tr-libevent-sys/*/out/bindings.rs`: `pub const EV_READ: u32 = 2`). R4.18.2 gives the common type of `i32` and `u32` as `u32`, so the operands are cast to `u32` after the `i32` promotion. Value is the same. |
| R5a-2 6 imports, tr_udp.rs:49-51 | applied | cosmetic | `use crate::shim::sys::evutil_socket_t;` replaced by the glob `use crate::shim::sys::*;` (D-039). Placed after `use crate::session::*;`, since session.h includes `<event2/util.h>` (evutil_socket_t) and `utils-ev.h` (evhelpers) for tr-udp.cc. `use crate::crypto_utils::*;` stays after the `utils.h` include (tr_base64_encode is used; there is no direct include line for it in tr-udp.cc). |
| R5a-2 8 nested `unsafe { (*to).sa_family }` inside the outer `unsafe`, tr_udp.rs:567-572 | applied | cosmetic | Inner block and its SAFETY line removed; the outer SAFETY note now covers `to`. |
| R5a-2 C3 stub signatures | noted | - | Stub signatures are authoritative for 5c/5d; no change. |
| R5a-3 1 `EXPECT_EQ!(addr, response.external_ip)`, announcer_test.rs:80 | applied | rule-violation (R4.11) | `EXPECT_EQ!(Some(addr.unwrap()), response.external_ip);` (`tr_address` is `Copy`; the `Some` wrap is the comparison's type). No DEV row needed (rule form type-checks). |
| R5a-3 A `tr_ctorSetMetainfo` metainfo type, torrent_ctor.rs:712 and test_fixtures.rs:798 | applied | translation error in the callee, see the classification correction below | Callee `metainfo: *const c_char` (upstream `char const* const metainfo`, transmission.h:814). The body casts for the byte view: `slice_from_raw_parts(metainfo as *const u8, len)` (R4.13 pointer cast). Fixture cast back to `benc.as_ptr() as *const c_char`. The only caller of `tr_ctorSetMetainfo` in the workspace is the fixture; the re-export at transmission.rs:1134 is unchanged. |

## BF5a classification correction (D-106(c))

BF5a.md and its commit message classed `tr_ctorSetMetainfo` taking `*const u8` as the correct upstream type and the fixture's `as *const u8` as a test translation error with no DEV row. The upstream type is `char const*` (torrent-ctor.cc:92, transmission.h:814), so the correct classification is: callee translation error in torrent_ctor.rs:712, fixed in place per D-093(a) (a correction of a translation error is not a deviation). The fixture cast is restored to `*const c_char`, so no DEV row is added for either site. The `as *const u8` in the body is a pointer cast (R4.13), not a deviation.

## DEV ids changed (DEVIATIONS.md, 50 rows)

- torrent_ctor.100, .101: reason text rewritten (owner-held NUL-terminated copy instead of the leak); locators now list every tag (.100: 6 sites incl. the new field, the `new()` initialiser, two clears, the assignment and the getter; .101: 4 sites). No new id.
- torrent_ctor.102: locator only (lines moved).
- tr_udp.100-114: path unchanged, locators to tag lines (were two lines above their tags).
- announcer_http.100-119, .150-160: path `parts/...` to `src/announcer_http.rs`, locators to tag lines.
- announcer_http.500: locator only (1236 to 1235).
- Not changed: 10 rows outside 5a that still name a deleted `parts/` file (web.012, handshake.150, peer_msgs.302, peer_mgr.154, .300, .350, .351, .401, .402, .403). Their ids have no `[deviation:]` tag in any `src/` file, so they cannot be re-anchored by tag. Left for the COORD sweep (D-103 lists such rows).

## Evidence

- `scripts/dev.sh timeout 3000 bash /w/scripts/ci-inner.sh` under the D-064 lock: `CI PASSED` (ci-logs/ci-run-p2w5-RF5a-1.log).
- `cargo test --workspace -- --test-threads=1` under `timeout 1500`: 564 / 0 / 9 (ci-logs/cargo-test-p2w5-RF5a-1.log).
- `tools/pass-compare` on the BF5a file list vs reference/pass-list.txt: 387 / 387 / 0 / 0, 7 extra (ci-logs/pass-compare-p2w5-RF5a-1.log).
