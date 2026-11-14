# P2W2 build-fix layer LA (BFA)

Worker BFA (role B, build-fix). Layer LA per D-053: modules `clients`, `torrent_files`, `net` (reassembled `src/net.rs`), `web_utils`; tests `clients_test`, `json_test`, `remove_test`, `web_utils_test`. Layer LB (`announce_list`, `magnet_metainfo`, `torrent_metainfo`, `makemeta`, `api_compat` and their tests) is excluded from the build with `GEN_MODS_EXCLUDE`, as the brief says.

## Result

- `scripts/ci.sh > ci-logs/ci-run-p2w2-LA.log`: CI PASSED (fmt, build, clippy -D warnings, workspace tests, line-check).
- `cargo test --workspace` log: `ci-logs/cargo-test-p2w2-LA.log`. All 46 test binaries report `ok`.
- `ci-logs/pass-compare-p2w2-LA.txt`: 42 expected, 42 passed, 0 failed, 0 missing, 0 extra.
- `cargo test -p libtransmission` (whole crate, 1 thread): 282 passed, 0 failed, 5 ignored. The 5 ignored are upstream `DISABLED_` cases (D-038: timer_test x4, shim_demo x1), not LA.

### Per test suite (pass-compare, vs upstream gtest cases)

| Suite (upstream file) | expected | passed | failed |
|---|---|---|---|
| clients-test.cc | 3 | 3 | 0 |
| json-test.cc (TEST_P x 7, 4 locales each; all 28 run, none GTEST_SKIP) | 28 | 28 | 0 |
| remove-test.cc | 6 | 6 | 0 |
| web-utils-test.cc | 5 | 5 | 0 |
| **LA total** | **42** | **42** | **0** |

JSON locale check: the dev image has `da_DK.utf8`, `fr_FR.utf8`, `ru_RU.utf8` (`scripts/dev.sh locale -a`). Running `json_test` with `--nocapture` prints no `Skipped` line, so no case returned through GTEST_SKIP.

## Build steps and what changed

1. `git status --short` at start: `M docs/phase2-effort.csv`, `?? crates/libtransmission/src/magnet_metainfo.rs`, `?? handover/phase-2-wave-2-wip.md`. During the run `announce_list.rs` was modified by T02 (in progress). None of these are mine; I did not touch them. `docs/phase2/w2-reviews/` was not touched either.
2. Deleted `crates/libtransmission/src/stubs/net.rs` (superseded by `src/net.rs`). Regenerated `lib.rs` and `tests/mod.rs` with `gen_mods.py` and the `GEN_MODS_EXCLUDE` list from the brief.
   - Note: the deletion was staged in the shared index with `git rm --cached` and was swept into the R12 reviewer's commit `3d333e6` (its message does not mention it). The resulting tree state is the intended one. The lesson for shared-index work: stage nothing that is not committed in the same command.
3. Stubs (D-022/D-030), all under `crates/libtransmission/src/stubs/`:
   - NEW `peer_socket.rs` (wave 3): `tr_peer_socket` opaque struct with `limit_reached(&tr_session) -> bool`. Named by `net.rs` (`tr_peer_socket::limit_reached`).
   - EXTENDED `session.rs` (wave 5): `use crate::net::*;`; `tr_session::allowsTCP(&self) -> bool` and `tr_session::bind_address(&self, r#type: tr_address_type) -> tr_address`, named by `net.rs`.
   - Not changed: `api_compat.rs`, `torrent_metainfo.rs` (LB stubs, still included as stub modules since those modules are excluded).
4. Shim additions:
   - `shim/sys.rs` (D-039, not deviations): `INET_ADDRSTRLEN = 16`, `INET6_ADDRSTRLEN = 46` (i32), and the function-like macros `IN6_IS_ADDR_UNSPECIFIED`, `IN6_IS_ADDR_LOOPBACK`, `IN6_IS_ADDR_MULTICAST`, `IN6_IS_ADDR_LINKLOCAL`, `IN6_IS_ADDR_V4MAPPED`, each taking `&libc::in6_addr`. `net.rs` already named these through `shim::sys::`. The two `libc::INET*_ADDRSTRLEN` call sites were changed to `shim::sys::` (D-039 path; no deviation entry).
   - `tr_strbuf.rs`: the `HasCStr` glue for `tr_strbuf<u8, N>` already existed (added by T04/T05's translator). New glue: `impl PartialEq for tr_strbuf<u8, N>` comparing `sv()` (R4.21, rule-mandated, not a deviation). It is needed by `EXPECT_EQ` on `tr_pathbuf` values.
5. Test-only (rule-mandated items from the test translators):
   - `tests/test_fixtures.rs`: `depthFirstWalk` `fn` -> `pub fn` (§2.3, static in a header). Not a deviation.
   - `tests/remove_test.rs`: two `[gap: tr_sys_path_is_same/rename overload selection]` tags replaced by notes; see "Overloads" below.
   - `tests/web_utils_test.rs`: see failure 2.

## Failures and classification

Build (the first `cargo test -p libtransmission --no-run` gave 10 errors, then more after each fix):

| # | Where | Error | Class | Fix |
|---|---|---|---|---|
| B1 | net.rs 378, 796, 1158 | `TR_ASSERT_MSG!(false, "...")` passes `&str` (tr_assert wants `&[u8]`) | code translation (R4.15: `"lit"` -> `b"lit"`) | `b"..."`, same as the other 3 sites in the file (1460, 1488, 1516). Not a deviation. |
| B2 | net.rs 1400 | unresolved `crate::peer_socket` | forward stub | `stubs/peer_socket.rs` (above) |
| B3 | net.rs 1782, 1822 | `allowsTCP`, `bind_address` on `tr_session` | forward stub | `stubs/session.rs` extended (above) |
| B4 | net.rs 2172, 2552 | `libc::sockaddr` vs `tr_libevent_sys::sockaddr` for `evutil_parse_sockaddr_port` | compile (two Rust types for one C struct) | pointer cast to `tr_libevent_sys::sockaddr`; `net.019`, `net.020` |
| B5 | torrent_files.rs 720, 840 | `error.as_deref_mut()` on a non-mut `Option` parameter | compile | `mut error`; `torrent_files.005`, `.006` |
| B6 | net.rs 676-742 | `shim::sys::IN6_IS_ADDR_*` missing | system item (D-039) | added to `shim/sys.rs` |
| B7 | net.rs 2115-2117 | `tr_address`, `tr_peer_from`, `TR_PEER_FROM_*` not in scope in the anonymous-namespace module `is_valid_for_peers_helpers` | compile (module scope) | `use super::*;` in the nested module; `net.021`. `tr_peer_from` is in `transmission.rs` (wave 1). |
| B8 | net.rs 2243 | `libc::INET_ADDRSTRLEN` / `INET6_ADDRSTRLEN` missing from libc | system item (D-039) | `shim::sys::` constants (above) |
| B9 | remove_test.rs 397 | `depthFirstWalk` private | rule (§2.3) | `pub fn` in test_fixtures.rs |
| B10 | web_utils.rs 757, 822 | "implicit autoref creates a reference to the dereference of a raw pointer" (deny lint) on `(*parsed.scheme).is_empty()` and `(*parsed.host).len()` | compile | `(&*ptr).is_empty()` / `(&*ptr).len()`; `web_utils.003`, `.004` |
| B11 | net.rs 2022 | deprecated `libc::INT_MAX` (warning; `clippy -D warnings` fails) | compile (lint) | `libc::c_int::MAX` (same value); `net.022` |

Tests:

| # | Suite | Failure | Class | Fix |
|---|---|---|---|---|
| T1 | web_utils_test `WebUtilsTest_urlParse` (15 failures) | the IPv6 cases read scheme `[2001`, host `""`, path `0db8:...`: the test's `url` lacked the `http://` prefix | **test translation error** (TT03 dropped `http://` in three `url = sv!(...)` assignments; upstream web-utils-test.cc:144, 153, 162) | restored the `http://` prefix in the three literals (web_utils_test.rs 289, 309, 329). Assertions unchanged. Test passes 5/5. |
| T2 | utils_test `ratioToString`, values_test `toString` (failed only in a parallel run) | `0,00` vs `0.00`; `99,22 kB/s` vs `99.22 kB/s` | **harness difference, not one of the three classes**: JSONTest changes the process-wide locale (`tr_locale_set_global`, restored in TearDown). Upstream runs each gtest case in its own process (gtest_discover_tests, upstream/tests/libtransmission/CMakeLists.txt:89); cargo's harness runs them as threads in one process. With the locales installed (D-054), JSON cases now really change the locale and race with the others. | `.cargo/config.toml` sets `RUST_TEST_THREADS = 1` for cargo (`json_test.001`, category `test`). Run sequentially, the restore works: all 282 pass. |

No replaced-library failures (none of the LA tests exercise a replacement-library difference). No code translation failure reached a test.

## Overloads (remove_test)

The brief said C++ picks the `T const&` template for the `tr_pathbuf` argument, so the call should use the `__2` template and a HasCStr impl. Checking upstream: the template (`upstream/libtransmission/file.h:206`, `:260`) has `typename = decltype(&T::c_str)`. With `T = char const*` that is a SFINAE failure, so the template is removed. The call `tr_sys_path_is_same(parent, walk)` (char const* first argument) therefore resolves to the `char const*` overload, with the `tr_pathbuf` converted through `operator auto()` (`tr-strbuf.h:271`). The existing Rust call `tr_sys_path_is_same(parent, walk.operator_auto() as *const c_char, None)` is that same overload. The `HasCStr` impl for `tr_strbuf` already exists. So I changed no call. I replaced the two `[gap: ...]` tags with a note on the resolution. R12 (`docs/phase2/w2-reviews/R12.md`) reached the same conclusion for these two tags.

## Deviations added (DEVIATIONS.md)

- `net.019`, `net.020`: `compile`, sockaddr pointer cast (libevent bindings type).
- `net.021`: `compile`, `use super::*;` in the anonymous-namespace module.
- `net.022`: `compile`, `libc::c_int::MAX` for deprecated `libc::INT_MAX`.
- `torrent_files.005`, `torrent_files.006`: `compile`, `mut error`.
- `web_utils.003`, `web_utils.004`: `compile`, explicit `&*ptr` reads.
- `json_test.001`: `test`, `.cargo/config.toml` (`RUST_TEST_THREADS=1`). This entry has no `.rs` anchor; the file is the config file.

Not deviations (rule-mandated or fixes to the rule's mapping): the `b"..."` message fixes (B1), the shim::sys items (B6, B8, D-039), the `pub` on `depthFirstWalk` (B9), the `PartialEq` glue (R4.21), the forward stubs (D-022/D-030) and the `use crate::net::*` in the session stub.

## Stub count (`scripts/count-stubs.sh`)

9 stub files, 221 forward-stub items (`session.rs` 125, `torrent.rs` 67, `torrent_ctor.rs` 21, `torrent_magnet.rs` 2, `torrent_metainfo.rs` 5, `peer_socket.rs` 1, `peer_io.rs` 0, plus `api_compat.rs`, `open_files.rs`). The `net.rs` stub was removed; `peer_socket.rs` was added; `session.rs` grew by 2 items.

## Not done in this layer (left open)

- `torrent_files_test.rs` (LB, D-053): its four `[gap: tr_strbuf has no PartialEq glue]` tags are still there. The PartialEq glue now exists in `tr_strbuf.rs`. I tried to switch those four `EXPECT_EQ` to the whole-value form and build it, but the test needs the LB `torrent_metainfo` translation (only the stub is present). I reverted my edit, so this file is unchanged from HEAD. The LB build-fix must remove the tags and verify.
- Reviewer verdicts (reject) for LA modules, for the review-fix stage, not build-fix: R01 clients, R03 torrent_files, R06 web_utils, R08 net.h, R09 net.cc (one wrong-behaviour bug: `is_valid_for_peers` drops the `!` on the port-empty check), R10/R11/R12 tests. Build-fix made no change to behaviour.

## Rulebook problems

- `RULEBOOK.md` R4.26 / §6.2: no rule for a `libc::sockaddr_storage` pointer passed to a bindgen function that takes the libevent `sockaddr` (net.cc:485, 718). Two Rust types for one C struct; the fix is a cast (`net.019`, `net.020`).
- R4.15 / R4.26: no rule for `use super::*;` inside an anonymous-namespace nested module (net.cc:452) (`net.021`).
- R4.13 / §7: the deny-by-default autoref lint on `(*raw).method()` (web_utils.rs:757, 822) is not covered; suggest the form `(&*raw).method()` in the rule.
- R4.22 / R4.1: no mapping for libc-deprecated limits.h values such as `INT_MAX` (`c_int::MAX` used here).
- §2.2 / R4.13: the SFINAE-removed template overload (`decltype(&T::c_str)`) is not described. The translator's `[gap: overload selection]` tag was wrong (see Overloads). Suggest the rule say: an overload whose SFINAE removes it for the argument types is not a candidate.
- Test harness (tests-gtest.md, §9): no rule on per-process gtest isolation (gtest_discover_tests) when the Rust harness runs cases in threads. Process-wide state (locale) leaks between cases (`json_test.001`).
- TR_ASSERT_MSG: translators were inconsistent (3 sites with `"..."`, 3 with `b"..."`). R4.15 already decides it.
