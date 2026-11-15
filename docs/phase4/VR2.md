# VR2: review of commit c742e43 (P4 U2b Miri fixes)

Tool input for the coordinator. Read-only review; no code or doc other than this file was changed. Reviewed `git show c742e43` file by file against the upstream C++ quoted in the `//|` lines, against `DEVIATIONS.md` (rows added by the commit), and against the tests. Repo at HEAD `1fcc976`, branch `port`.

Files changed by c742e43: 22 code/test files plus `DEVIATIONS.md` (23 total).

## 1. Non-test code (`crates/libtransmission/src/**`, not tests)

Result: 14 files OK, 1 file FINDING (two items).

| File | Result | Notes |
| --- | --- | --- |
| `variant.rs` | OK | variant.005. `find__2` is the same `position(..).unwrap_or(len)` as `find`; `find_if__2` calls `find__2`, `end__2`, `get_if__2` exactly as `find_if` calls `find`, `end`, `get_if`; `get_if__2` and `get_if__4` call new `std_get_if__2` with the same arms as `std_get_if`; `value_if` specialisations use `get_if__4` / `value_if__2` where they used `get_if__3` / `value_if` (same lookups, `&self` instead of `&mut self`). Anchors present, DEV row matches. `//|` lines intact. |
| `torrent_metainfo.rs` | OK | torrent_metainfo.012. Line 702: `slice_from_raw_parts(token_begin_, token_end_ - token_begin_)` covers the same range as `context.raw()` (`benc.rs` `raw()` = `[token_begin_, token_end_)`). Lines 1436/1438: `end` is `token_end_` = old `&raw().back() + 1`. The removed `first().unwrap()` cannot fire: `info_dict_begin_` is checked non-empty at line 1366 earlier. SAFETY at 702 is true. |
| `benc.rs` | OK | benc.002. Visibility only (`pub(crate)` on two fields), anchored. |
| `api_compat.rs` | OK | api_compat.005. `convert_keys` visits `var` and edits the map in place, never assigns `var`, so the re-derived `top` is the same map. The `unwrap()` is inside `if let Some(top)`, so it cannot fail. |
| `clients.rs` | OK | clients.014. `id[N..].as_ptr()` has the same address as `&id[N] as *const u8`; `strint` reads at most 2 bytes from `N <= 7` in a 20-byte array. No `strint(&id[..])` left in code. |
| `file_posix.rs` | OK | file_posix.102. `addr_of!((*entry).d_name)` is the same address as the old `(*entry).d_name.as_ptr()`. SAFETY true. |
| `net.rs` | FINDING | See items below. |
| `shim/global.rs` | OK | global.001. `get_ptr` uses the same `OnceLock` init as `get()`, creates no `&mut`. |
| `log.rs` | OK | log.009. `unique_lock(*const)` locks the same `message_mutex_` via `addr_of!`, returns `RecursiveRawGuard` (D-080 form). The three call sites lock the same way. `queue_tail_` assignments give the same pointer (`addr_of_mut!((*p).queue_)` = old `&mut s.queue_`). Observation, not a finding: the unchanged line before the queue block (`*log_state.queue_tail_ = newmsg;`) still goes through `get()`. |
| `announcer_udp.rs` | OK | net.024 at 1528 and 1878. `from.as_ref()` and `(*info).ai_addr.as_ref()` replaced by the raw pointer; null still gives `None`. |
| `ip_cache.rs` | OK | net.024 at 407-409 only. |
| `tr_dht.rs` | OK | net.024 at 1400. |
| `tr_lpd.rs` | OK | net.024 at 1084. |
| `tr_udp.rs` | OK | net.024 at 186 and 536. |
| `tr_utp.rs` | OK | net.024 at 173. Null now gives `None`; previously `&*from` on null was UB. Non-null behaviour unchanged. |

### net.rs FINDING (two items)

- **F-VR2-1 (anchor missing), `net.rs:1008`.** `to_compact__3` signature changed from `Option<&libc::sockaddr>` to `*const libc::sockaddr` with no `// [deviation: net.024]` line at the signature. The nearest anchor is at 1031 (`to_compact__4`). Behaviour is unchanged (null gives `None` as before). Fix: add the anchor line above the signature.
- **F-VR2-2 (safety contract hidden), `net.rs:2598` `pub fn from_sockaddr(from: *const libc::sockaddr)`.** It is a safe public function whose body dereferences `from` (`unsafe { (*from).sa_family }` at about 2611 and 2621, and `(*sin).*` / `(*sin6).*` after). The SAFETY notes there say "from is non-null and points at a sockaddr", which is a precondition the safe signature does not enforce: any safe caller can pass a dangling non-null pointer. The notes are true only for the in-tree callers. The old `Option<&sockaddr>` signature enforced validity by type. Fix: make it `pub unsafe fn` with a `# Safety` section (as `to_compact__3` already is, `net.rs:1008`) and wrap the callers in `unsafe`, or keep the safe signature and document why it is sound. Behaviour is otherwise identical, so this is not a behaviour finding. Note that clippy's `not_unsafe_ptr_arg_deref` did not flag it in the CI run (possibly because `net` is not an exported module); the lint silence does not make the API sound.

All other `net.rs` edits (lines 1033, 2103, 2441, 2591) are OK: `ss.map_or(null, ..)` equals `Option::map`; `&sock as *const ..` is non-null, same as the old `Some(&..)`; `(*ifa).ifa_addr` coerces `*mut` to `*const` with null mapping to `None` as `as_ref()` did.

## 2. Test code (`crates/libtransmission/src/tests/**`)

Checked: no `EXPECT_*` / `ASSERT_*` line removed or altered except where an identical expression is re-spelled through a shared cell (below); no `#[ignore]` added; no assertion inputs changed. Automated check: `git show c742e43 -- crates/*/src/tests` contains no removed or added assertion other than the three `ip_cache_test.rs` re-spellings.

Result: 7 files OK.

| File | Result | Notes |
| --- | --- | --- |
| `completion_test.rs` | OK | completion_test.002. `makeCompletion` takes the raw `this`; call sites pass `&raw const torrent` (or the `torrent__p` made once). The four mutating tests write only through `torrent__p`; no direct `torrent.` access after the pointer is created (grep: only `//|` upstream comments). Assertions unchanged. SAFETY notes true. 16 test fns, same set. |
| `file_piece_map_test.rs` | OK | file_piece_map_test.001. Closures now take the captured locals as parameters; `n_files` is immutable so the `move` copy is the same value; all 25 call sites pass the same locals. EXPECT lines unchanged. |
| `ip_cache_test.rs` | OK | ip_cache_test.008. `j_`, `address_type`, `http_code`, `k_` are `Rc<Cell>` shared with the test body, so reads and writes see the same counters; the three changed EXPECT lines are the same expressions with `.get()`; `;` inside `EXPECT_EQ!` is the original's. Loop bounds and values unchanged. |
| `net_test.rs` | OK | net.024 call site: same non-null pointer. `Compact4` / `Compact6` `const` to `static` (no anchor; matches upstream `static auto constexpr`, values identical, test-only). |
| `variant_test.rs` | OK | variant_test.009. `full_in` is the NUL-terminated literal and `r#in` is its prefix `[..len-1]`, so `full_in[offset]` with `offset = end().offset_from(r#in)` is the same byte as `*end()` (the old read). Same `EXPECT_EQ!`. |
| `announcer_udp_test.rs` | OK | net.024. `from_sockaddr(sa)` gives the same `None` for null as `sa.as_ref()`. |
| `dht_test.rs` | OK (note) | `from_sockaddr(sa as *const sockaddr)` replaces `unsafe { ...as_ref() }`. The `// SAFETY:` comment at 392 now sits above a call with no `unsafe`. Cosmetic, not false; no action required. |

## 3. ip_cache.rs N-01

Left unchanged, as the report says. `ip_cache.rs` changes in c742e43 are only the net.024 call at 407-409. `update_global_addr(&mut self)` (line 681) and `on_response_ip_query(&mut self)` (line 826) are untouched. The `ip_cache_test.rs` change does not touch the re-entrant path.

## 4. Test runs (Docker, `scripts/dev.sh`, timeouts via `perl -e 'alarm N; exec @ARGV'`)

Command: `cargo test --workspace --no-fail-fast` in `/w` at HEAD `1fcc976`, then `tools/line-check` built and run over every `.rs` with an `//@ upstream:` marker, as `scripts/ci-inner.sh` [e] does (`line-check --upstream upstream <files>`). Log: `/private/tmp/claude-501/-Users-amartins-Desktop-1um-rusty-transmission/96768dc3-05a5-40b3-a7a5-4a509df7d704/scratchpad/ci-run.log`.

Results (HEAD `1fcc976`, c742e43 included):

- `cargo test --workspace --no-fail-fast`: exit 0. Summed over all 54 `test result:` lines (libtransmission, daemon, utils, line-check, the other crates and doctests): **741 passed, 0 failed, 14 ignored**. libtransmission alone: 686 passed, 0 failed, 14 ignored, which matches U2-memcheck.md 7.5.
- `tools/line-check --upstream upstream <163 translated files>`: exit 0 (`line-check: 163 files`). The `good.rs` / `altered.rs` self-test from `ci-inner.sh` [e] was not run by this review.

## 5. Summary

- Non-test files: 14 OK, 1 FINDING file (2 items: F-VR2-1 anchor missing, F-VR2-2 safe fn dereferences raw pointer, `net.rs`).
- Test files: 7 OK (one note).
- ip_cache.rs N-01: unchanged, as reported.
- Test totals: 741 passed, 0 failed, 14 ignored (workspace); line-check 163 files, exit 0.

## RF2: fixes for F-VR2-1 and F-VR2-2 (net.rs)

Worker fix on `port`, after VR2 (commit `2b7f31e`). No behaviour change; only the anchor and the safety contract.

- **F-VR2-1 (anchor).** `net.rs` `to_compact__3` now carries `// [deviation: net.024]` above its `// SAFETY:` line and signature. The text matches the DEVIATIONS.md `net.024` row (`from_sockaddr` and `to_compact(sockaddr const*)` take `*const sockaddr`).
- **F-VR2-2 (safe fn dereferences raw pointer).** `tr_socket_address::from_sockaddr` is now `pub unsafe fn`, with a `// SAFETY:` line above it, following the same file's `to_compact__3` precedent. Rulebook: `docs/rulebook/ffi-unsafe.md` §7 allows raw-pointer dereference only in `unsafe` code, and the SAFETY note format applies to `unsafe fn`. The body's existing inner `unsafe` blocks are unchanged.
- **Callers.** Every call now sits in `unsafe { }` with a `// SAFETY:` line directly above it, ordered deviation tag, then SAFETY, then code (§7 item 36). Changed: `net.rs` (4 sites: `to_compact__3`, `tr_netAccept`, `from_string`, the getifaddrs loop), `announcer_udp.rs` (2), `ip_cache.rs`, `tr_lpd.rs`, `tr_dht.rs`, `tr_udp.rs` (2), `tr_utp.rs`, tests `announcer_udp_test.rs`, `net_test.rs`, `dht_test.rs`. No `// <original line>` comment was touched.
- **Checks (Docker, `scripts/dev.sh`, with `perl alarm` timeouts):**
  - `cargo fmt --all --check`: clean.
  - `cargo clippy --workspace --all-targets -- -D warnings`: clean.
  - `cargo test --workspace`: 741 passed, 0 failed, 14 ignored.
  - `scripts/ci-inner.sh` (line-check on 163 translated files; good.rs passes; altered.rs fails with exit 1; count-unsafe with no MISSING): CI PASSED. Log in the scratchpad.
  - `scripts/count-unsafe.sh`: TOTAL unsafe=4263, SAFETY=4247, no MISSING.
  - `tools/devcheck/devcheck.py /w`: 1429 DEV rows, 0 findings.
