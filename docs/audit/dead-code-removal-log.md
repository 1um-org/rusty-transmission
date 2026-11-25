# Dead-code removal log (DC-01 -> DC-02..DC-04)

**Refreshed by B118 (COORD 118) on C115 1f64db24b after the RS units.** Nothing in this log has been removed; the commit column stays empty until DC-02/DC-03.

Rerun: `tools/dc01/dc01.py` (see its header), then `tools/dc01/mklog.py`. Raw rustc output: `docs/audit/batches/B118/DC-01-rustc.txt`.

## Method

- Scratch copy of `port` (detached worktree, never committed): `allow(dead_code)` lifted in every crate (libtransmission `lib.rs` through `tools/gen-mods/gen_mods.py`), then every `pub` item, field and `pub use` re-export of libtransmission, daemon and utils turned into `pub(crate)` (`pub mod` and glob re-exports stay). `cargo check --workspace --keep-going` was repeated, and every item a downstream crate (daemon, utils bins, difftest, `subprocess-test`) names was set back to `pub`, until no privacy error was left. A `pub use` re-export is therefore not a use (PD-3): only an item that a downstream crate names itself stays public. FFI/`#[no_mangle]` exports count as uses (rustc does not report them).
- The final non-test `cargo build --workspace` (no cfg(test)) gave the `dead_code` warnings below; every item here has no use in the non-test build of any binary or library crate.
- pub lines in libtransmission/daemon/utils non-test sources: base 893, narrowed to pub(crate) at the fixed point 0, kept pub (downstream use) 893.
- Restoration is conservative: it names items by their compiler messages, and for glob-import failures it restores every definition of that name. Items kept `pub` that way are live roots for rustc, so the table is a lower bound: more dead code may be found at the DC step once the RS units have removed such roots.
- Double check by deletion: all deletable candidates (fn, method, associated const, const, static, type alias, trait with its impls) were deleted at once in the scratch copy, together with `use` lines that only named a deleted item, and the workspace was checked. A deletion that broke the build was put back (by the name in the error) and the rest rebuilt until clean (4 rounds). This covers generic impls (`impl<'a, T> ...`), trait impls and `impl Trait for` methods; the `context` of each row shows the enclosing impl.
- `tests refs` = word occurrences of the item name in test code (tests/ dirs, `*_test.rs`, `test_fixtures.rs`; `//` lines excluded). It is a hint to tell TEST-ONLY (>0) from no-caller (0); common names (`new`, `get`) overcount. DC-02 lists the tests exactly.

## Summary

- Compiler candidates: 607 (libtransmission 601, daemon 2, utils 1, tool crates difftest/difftest-lib 3: tools are not narrowed, their findings are DC-04 input).
- Deletion check: 533 confirmed by deletion, 47 put back (deleting them broke the build: not candidates until resolved), 27 not auto-probed (struct, enum, variant, field: need hand deletion with their impls and initialisers).
- Of the 533 confirmed by deletion: 61 are methods in generic impls (`impl<...>`), 0 in trait impls (`impl Trait for`), 0 in trait definitions, the rest free functions, inherent methods, consts, statics and type aliases. rustc never reports methods inside trait impls (they are used through the trait), so trait cases are covered by the 6 dead traits, each deleted together with all its `impl Trait for` blocks.
- By kind: const 36, enum 1, field 3, fn 512, struct 14, trait 6, type 26, variant 9.
- With test references (TEST-ONLY by the hint) 381, without any test reference (no caller at all) 226.
- Reviewer lists (TEST-ONLY and no-caller sections of `docs/audit/review/*.md`): 193 names that are current item definitions; 124 confirmed by the compiler (126 compiler rows match them), 69 NOT confirmed (below). Compiler-only rows (not named by any reviewer): 481. Reviewer names are matched by last path segment (qualified `Type::name` must also match the impl or file), so noise names such as `main`, `None`, `reset`, `benc` appear among the unconfirmed ones.

Per file counts by crate are in the table (sorted by crate, file, line).

## Reviewer-list items the compiler did NOT confirm

These are not removal candidates until the DC step re-derives them. Reasons: *kept pub* = a downstream crate (or the conservative name match) uses or names it; *narrowed and still not reported* = reached from a live root in the non-test build (many were TEST-ONLY by the reviewers' scan but are reached through a non-test caller that is itself live, or the reviewer scan used the `transmission.rs` re-export as the only definition).

| area | reviewer name | evidence |
|---|---|---|
| announcer | `StopsCompare::operator_call` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in ; 71 non-test occurrences incl. definition |
| announcer | `tier_update_announce_priority` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in announcer.rs; 4 non-test occurrences incl. definition |
| announcer | `tr_announcerChangeMyPort` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in announcer.rs; 2 non-test occurrences incl. definition |
| announcer | `tr_announcerManualAnnounce` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in announcer.rs; 2 non-test occurrences incl. definition |
| announcer | `tr_announcerParseHttpAnnounceResponse` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in announcer_http.rs; 5 non-test occurrences incl. definition |
| announcer | `tr_announcerParseHttpScrapeResponse` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in announcer_http.rs; 4 non-test occurrences incl. definition |
| core-utils | `tr_bitfield::intersects` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in bitfield.rs; 1 non-test occurrences incl. definition |
| core-utils | `tr_bitfield::operator_bitand_assign` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in bitfield.rs; 1 non-test occurrences incl. definition |
| core-utils | `operator_bitor_assign` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in bitfield.rs; 2 non-test occurrences incl. definition |
| core-utils | `tr_num_parse__Float` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in utils.rs; 4 non-test occurrences incl. definition |
| dht-udp | `release` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in conc.rs,lock_file.rs,web.rs; 15 non-test occurrences incl. definition |
| dht-udp | `Timer::interval` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in port_forwarding.rs,timer.rs,timer_ev.rs; 60 non-test occurrences incl. definition |
| dht-udp | `EvTimer::interval` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in timer_ev.rs; 60 non-test occurrences incl. definition |
| dht-udp | `EvTimer` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in timer_ev.rs; 22 non-test occurrences incl. definition |
| dht-udp | `interval` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in port_forwarding.rs,timer.rs,timer_ev.rs; 60 non-test occurrences incl. definition |
| dht-udp | `Timer::is_repeating` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in port_forwarding.rs,timer.rs,timer_ev.rs; 6 non-test occurrences incl. definition |
| dht-udp | `EvTimer::is_repeating` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in timer_ev.rs; 6 non-test occurrences incl. definition |
| dht-udp | `Timer::set_callback__2` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in timer.rs; 2 non-test occurrences incl. definition |
| dht-udp | `TimerMaker::create__3` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in timer.rs; 1 non-test occurrences incl. definition |
| dht-udp | `create__2` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in timer.rs; 19 non-test occurrences incl. definition |
| dht-udp | `create__3` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in timer.rs; 1 non-test occurrences incl. definition |
| disk-io | `status` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in completion.rs,config_dir_lock.rs,lock_file.rs; 157 non-test occurrences incl. definition |
| disk-io | `tr_configDirIsContended` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in config_dir_lock.rs; 4 non-test occurrences incl. definition |
| disk-io | `tr_lock_file::is_held` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in config_dir_lock.rs,lock_file.rs; 4 non-test occurrences incl. definition |
| disk-io | `generic_rescan_interval` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in watchdir.rs; 2 non-test occurrences incl. definition |
| disk-io | `SetUp` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in gtest.rs; 3 non-test occurrences incl. definition |
| disk-io | `create_generic` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in watchdir_generic.rs; 3 non-test occurrences incl. definition |
| disk-io | `BaseWatchdir::setRetryDuration` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in watchdir_base.rs; 2 non-test occurrences incl. definition |
| metainfo | `reset__2` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in file_piece_map.rs; 3 non-test occurrences incl. definition |
| metainfo | `benc` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in makemeta.rs,variant.rs; 170 non-test occurrences incl. definition |
| metainfo | `build_metainfo_except_info_dict` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in torrent_magnet.rs; 2 non-test occurrences incl. definition |
| peer-mgr | `to_variant__2` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in peer_mgr.rs; 3 non-test occurrences incl. definition |
| peer-mgr | `get_canonical_priority` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in peer_mgr.rs; 3 non-test occurrences incl. definition |
| peer-mgr | `is_connectable` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in peer_mgr.rs; 2 non-test occurrences incl. definition |
| peer-mgr | `tr_pex::to_compact__2` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in peer_mgr.rs; 6 non-test occurrences incl. definition |
| peer-mgr | `from_variant` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in peer_mgr.rs; 2 non-test occurrences incl. definition |
| peer-mgr | `CompareAtomsByUsefulness__Type::operator_call__2` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in peer_mgr.rs; 22 non-test occurrences incl. definition |
| peer-wire | `tr_pathbuf` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in tr_strbuf.rs; 89 non-test occurrences incl. definition |
| peer-wire | `pulse_read_with_utp_socket` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in peer_io.rs; 3 non-test occurrences incl. definition |
| peer-wire | `drop_last_ref_can_read` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in peer_io.rs; 2 non-test occurrences incl. definition |
| peer-wire | `byps` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in bandwidth.rs; 3 non-test occurrences incl. definition |
| peer-wire | `P6_UTP_READ_DRAINED_AFTER_PULSE` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in peer_io.rs; 4 non-test occurrences incl. definition |
| peer-wire | `try_read` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in peer_io.rs,peer_socket.rs; 8 non-test occurrences incl. definition |
| rpc | `tr_rpc_request_exec` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in rpcimpl.rs; 2 non-test occurrences incl. definition |
| rpc | `tr_rpc_request_exec_impl` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in rpcimpl.rs; 3 non-test occurrences incl. definition |
| rpc | `None` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in open_files.rs,torrent.rs,tr_getopt.rs; 1147 non-test occurrences incl. definition |
| rpc | `tr_rpc_response_func` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in rpcimpl.rs; 6 non-test occurrences incl. definition |
| rpc | `tr_rpc_address::is_inet_addr` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in rpc_server.rs; 5 non-test occurrences incl. definition |
| rpc | `api_compat::convert` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in ; 7 non-test occurrences incl. definition |
| session | `queue__2` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in session_thread.rs; 1 non-test occurrences incl. definition |
| session | `run__2` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in session_thread.rs; 1 non-test occurrences incl. definition |
| shim-core | `system_clock` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in time.rs; 28 non-test occurrences incl. definition |
| shim-core | `time_now` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in time.rs; 14 non-test occurrences incl. definition |
| shim-core | `steady_clock` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in time.rs; 15 non-test occurrences incl. definition |
| shim-core | `steady_clock::now` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in time.rs; 352 non-test occurrences incl. definition |
| shim-core | `BITS` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in cint.rs; 54 non-test occurrences incl. definition |
| shim-core | `cast` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in cint.rs; 18 non-test occurrences incl. definition |
| shim-core | `wrapping_sub` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in cint.rs; 163 non-test occurrences incl. definition |
| shim-core | `wrapping_mul` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in cint.rs; 56 non-test occurrences incl. definition |
| shim-core | `wrapping_neg` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in cint.rs; 11 non-test occurrences incl. definition |
| shim-core | `leading_zeros` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in cint.rs; 6 non-test occurrences incl. definition |
| shim-core | `trailing_zeros` | not a plain item definition (trait-impl method, macro or variant): reached or not reportable; def in cint.rs; 4 non-test occurrences incl. definition |
| shim-core | `RecursiveMutex` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in conc.rs; 31 non-test occurrences incl. definition |
| shim-core | `Int64` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in announcer_http.rs,benc.rs,rapidjson.rs; 31 non-test occurrences incl. definition |
| shim-core | `HasFailure` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in gtest.rs; 2 non-test occurrences incl. definition |
| tools-sys-infra | `psl_registrable_domain` | narrowed to pub(crate) and still not reported: reached from a live root in the non-test build; def in web_utils.rs; 3 non-test occurrences incl. definition |
| torrent | `tr_ctor::set_verify_done_callback` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in torrent_ctor.rs; 1 non-test occurrences incl. definition |
| utils-daemon | `main` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in create.rs,daemon.rs,edit.rs; 23 non-test occurrences incl. definition |
| variant | `tr_variantDictFindInt` | kept pub in the scratch (named by a downstream crate, or restored by the loop's name match): treated as live; def in variant.rs; 8 non-test occurrences incl. definition |

## Hand deletion checks of the 27 not-auto-probed rows (B118 118-W3, Part A)

Method: each item deleted by hand in the B118 worktree (decl removed or renamed so no name resolves, its impls left to error), `scripts/dev.sh cargo check --workspace --keep-going` (non-test build), errors read by location, tree restored with `git restore -- crates`. "confirmed" = every error is in the item's own impls, a re-export, a match arm of the item, or a function that is itself a confirmed row; "not confirmed" = a live non-candidate site breaks.

| item | result | evidence (error sites) |
|---|---|---|
| `Once` (EvCb, ev_loop.rs:139) | confirmed | turn arm ev_loop.rs:528 and the two constructors in `event_base_once` (confirmed row) |
| `event` (struct, ev_loop.rs:1449) | not confirmed | named by the signatures of `event_del`, `event_free` (put-back rows, still used) |
| `next` (field, log.rs:104) | not confirmed | live `tr_logGetQueue` (log.rs:549) and the initialiser 572; read by `tr_logFreeQueue` (588, kept for tests) |
| `tr_peer_socket__Type` | confirmed | no error (only its own `socket_type()` impl) |
| `RequestCanceled` (rpc_http.rs:7257) | confirmed | match arms rpc_http.rs:8658, 8737 (arm edits) |
| `Timeout` (rpc_http.rs:7264) | confirmed | match arm rpc_http.rs:8245 (arm edit) |
| `BufferError`, `RequestCancel` | confirmed | no error |
| `ServiceUnavailable` | confirmed (non-test) | no error; test rpc_server.rs:3230 uses it (stays at DC-02) |
| `CStrTemp` (field, session.rs:3380, `ScriptSlot.0`) | not confirmed | the field owns the C string `tr_sessionGetScript` hands out; never read but its Drop is the lifetime (not compiled, by reading) |
| `SharedMutex`, `SharedGuard`, `ExclusiveGuard` | confirmed | own impls (conc.rs 404-459) and the re-exports shim/mod.rs:28, 37 |
| `out` (field, fmt.rs:26) | confirmed | initialiser fmt.rs:54 only |
| `Minus` (fmt.rs:417) | confirmed | no error |
| `SliceCursor`, `BackInserter` | confirmed | own impls (iter.rs), re-export shim/mod.rs:37 |
| `DeleteGuard` (ptr.rs:238) | confirmed | own impls and the construction in `with_deleter` (confirmed row, ptr.rs:225) |
| `kParseErrorUnspecificSyntaxError` | confirmed | match arm rapidjson.rs:1184 (by grep, not compiled) |
| `Default` (rapidjson.rs:3277) | confirmed | no error |
| `tr_popcnt` | confirmed | own impl tr_popcount.rs:68 |
| `tr_webseed_view` | confirmed | `tr_peerMgrWebseed`, `tr_torrentWebseed` (confirmed rows) and the trait method `tr_webseed__virtual::get_view` (webseed.rs:56, 440, 700; trait-impl row below) |
| `tr_torrent_view` | confirmed | `tr_torrentView` (confirmed row) and its own impls |
| `EventBaseDeleter`, `EventDeleter` | confirmed | utils_ev.rs:75, 80 (`EvFree` impls), 171, 187 (`operator_call`, the put-back rows exist only for them); `EvOwned` is never constructed |
| `EvOwned` (utils_ev.rs:98) | not confirmed | named by `sys_event_add` (sys_net.rs:42, not a candidate row; only tests call it) and by aliases `evbase_unique_ptr`/`event_unique_ptr` used by 8 test files |
| `Config` (values.rs:149) | confirmed | no error |

Total: 23 confirmed, 4 not confirmed.

### Trait-impl methods rustc does not report (B118 118-W3, Part A)

Method: every `fn` declared inside a non-test `trait` of libtransmission was listed (339 names); for each, word occurrences on non-comment, non-`#[cfg(test)]` lines of libtransmission, daemon and utils sources, excluding `fn name` definition lines; names with at most 2 hits were read by hand and checked against tests. Result, trait methods with no caller in the non-test build:

- No caller anywhere (tests included): `add_uint16_n`, `add_uint32_n`, `add_uint64_n` (tr_buffer.rs:599, 607, 615); `dns_lookup` (announcer.rs:313 default, announcer_udp.rs:1863, test mock announcer_udp_test.rs:210); `queue__2`, `run__2` (session_thread.rs:107, 111, trait decls only); `create__3` (timer.rs:181) and its only callee `set_callback__2` (timer.rs:135).
- Only caller is a confirmed-dead function: `tr_webseed__virtual::get_view` (webseed.rs:56, 440, 700), called only by `tr_peerMgrWebseed` (peer_mgr.rs:5036).
- Test-only: `set_retry_duration` (watchdir.rs:113, tests/watchdir_test.rs:163, 487).

These are trait-method rows for DC-02/DC-03 (a trait method is removed from the trait and every impl). None was removed in this step.

### tr_dht `self_` (B118 118-W3, Part A)

`tr_dht_impl::self_` (tr_dht.rs:1582): written at tr_dht.rs:528 (null initialiser) and 546 (`(*this_ptr).self_ = this_ptr`), read nowhere; the one mention in tests/dht_test.rs:1563 is a comment. Dead (write-only); removed in DC-02.

## DC-02 removals (B118 118-W3, Part B)

Selection: confirmed rows not named by a `pub use` of transmission.rs whose name occurs exactly once (its definition) in all non-comment `.rs` lines of crates/ and tools/ (tests, in-file test modules, benches, examples included). Every removal passed `cargo fmt --check`, `clippy --workspace --all-targets -D warnings` and `cargo check --workspace --all-targets` with 0 warnings (ci-logs/B118-dc02-N-{fmt,clippy,check}.log/.rc). No test was touched.

| batch | commit | removed |
|---|---|---|
| 1 | aee222c68 | version.rs: `VCS_REVISION`, `VCS_REVISION_NUM`, `VERSION_STRING_INFOPLIST`, `BUILD_STRING_INFOPLIST`, `MAJOR_VERSION`, `MINOR_VERSION`, `PATCH_VERSION`, `TR_STABLE_RELEASE`; crypto_utils.rs `tr_ssl_ctx_t`, `tr_x509_store_t`, `tr_x509_cert_t`, `tr_urbg__result_type`; quark.rs `tr_quark_runtime_len`; log.rs `HasTmGmtoff`; peer_io.rs `read_u8`, `read_u16`; port_forwarding_upnp.rs `UPNP_IGD_NONE`, `UPNP_IGD_VALID_NOT_CONNECTED`, `UPNP_IGD_INVALID`; `tr_rpc_server__Settings__Field`, `tr_session_alt_speeds__Settings__Field`, `tr_session__Settings__Field`, `tr_session__Memory`, `tr_session__Speed`, `FmtOutputStream__Ch`, `tr_torrent_files__FileFunc` |
| 2 | b5ee83e39 | tr_dht.rs `tr_dht_impl::self_` (field, its two writes and its INVARIANT comment); tr_buffer.rs `add_uint16_n`, `add_uint32_n`, `add_uint64_n`; variant.rs `as_int`, `as_bool`, `as_real`; tr_getopt.rs `tr_getopt_ptr`; web_utils.rs `tr_addressIsIP`; rpc_server.rs `MY_REALM` |

Total removed: 41 items.

Kept, used by a test (name occurs outside its definition in test code or an in-file test module):
- kept: used by test rw18_regress (crates/libtransmission/src/tests/rw18_regress.rs:2901, 2953): `tr_torrent::set_files_wanted` (torrent.rs:940). The `tr_torrent_ctor::set_files_wanted` (torrent_ctor.rs:150) is a different, live function.
- kept: used by test `mod tests` of shim/conc.rs (lines 811-820): `Mutex::lock_raw`, `unlock_raw`, `try_lock_raw`.
- kept: used by tests (name count above 1): every other row of the 199 confirmed rows with 0 test refs in the DC-01 hint whose name occurs elsewhere (63 not re-exported rows with a second occurrence, e.g. `try_acquire`, `operator_lt`, `copy_n`, `transform`, `try_c_stderr_write`).

Batches 3-5 (B118 118-W5 records; commits as the previous worker made them):

| batch | commit | removed |
|---|---|---|
| 3 | e5effc326 | announcer_udp.rs `fail_all`; benc.rs `ParserStack::current__2`; crypto_utils.rs `base64AllocSize`; ev_loop.rs `registry_clone`, `am_in_loop_thread`; interned_string.rs `operator_assign__3`, `rbegin`, `rend`, `operator_ne__3`, `operator_string_view`; net.rs `tr_address::operator_le`; peer_mgr.rs `ComparePeerByLeastActive`; peer_msgs.rs `set_peer_id`; peer_socket.rs `socket_type`; rpc_server.rs `get_salted_password`, `set_url`, `get_bind_address`; session.rs `torrent_queue__2`, `useAnnounceIP__2`, `preallocationMode`; shim/strings.rs `try_c_stdout_write`; torrent.rs `on_tracker_response`; torrent_metainfo.rs `make_filename__2`, `fix_webseed_url`; utils.rs `tr_htonll`, `tr_ntohll`; values.rs `operator_mul_assign`, `operator_div_assign`; variant.rs `tr_variantGetRaw__2`, `tr_variantDictFindBool`, `tr_variantDictFindReal`, `tr_variantDictFindRaw__2`, `tr_variantListAddStrView`, `tr_variantDictAdd`; watchdir_base.rs `setTimeoutDuration`, `retryDuration` |
| 4 | e622113a6 | announcer_http.rs `scrape_data::response`, `scrape_data::log_name`; announcer_udp.rs `ipp_t`; bandwidth.rs `deparent`; peer_mgr.rs `CompareAtomsByUsefulness__Type::operator_call__2`, `ChokeData::operator_lt`, the two `operator_call` of the choke/peer comparators; peer_msgs.rs `peer_request::new`; rpc_conn.rs `local_addr` (crate-internal, not the Listener one); shim/fmt.rs variant `Minus`; torrent_files.rs `file_func_t` |
| 5 | 514ae57ad | peer_socket.rs `tr_peer_socket__Type` (enum); session_thread.rs trait methods `queue__2`, `run__2`; timer.rs `set_callback__2`, `create__3`; values.rs `Config` |

Kept after batches 3-5, each verified by grep for a test use:
- kept: used by test bug07b_regress (tests/bug07b_regress.rs:20): `is_parented`.
- kept: used by test a91_r3_bandwidth_share (tests/a91_r3_bandwidth_share.rs:107): `child_count`.
- kept: used by test uns07r_regress (tests/uns07r_regress.rs:223): `has_parent`.
- kept: used by test bug07_regress (tests/bug07_regress.rs:35): `set_parent`.
- kept: used by test bug107_session_thread (daemon/tests/bug107_session_thread.rs:4): `CompletionGate::queued`.
- kept: used by test rw20c_regress (tests/rw20c_regress.rs:804): `completion_gate`.
- kept: used by test port_forwarding_natpmp_test (tests/port_forwarding_natpmp_test.rs:146): `set_forced_gateway`; same file :137: `reset_command_wait`.
- kept: used by tests in rpc_server.rs (`mod tests`, lines 2927, 2963, 2979): `EvRequest::has_connection`.
- kept: used by tests in rpc_server.rs (`mod tests`, lines 2987, 2993): `EvBuf::len`.
- kept: used by test timer_test (tests/timer_test.rs:1037): `Bridge::for_base`.
- kept: used by test rw31d_codec (tests/rw31d_codec.rs:1092): `evhttp_uri_parse`.
- kept: used by test rw31d_conn_core (tests/rw31d_conn_core.rs:99): `conn_count`.
- kept: used by tests bug51a, rw24_remote_golden (utils/tests; daemon/tests rw31e_daemon, bug89_daemon, rw25_daemon): `Listener::local_addr`.
- kept: used by test rw31d_conn_core (tests/rw31d_conn_core.rs:884): `CloseFlush::len`.
- kept: used by tests in shim/fmt.rs (line 1694) and shim/fmt_libtests.rs (line 992): `FormatToNResult::out`.
- kept: used by test `the_limiter_pauses_after_four_failures_and_a_success_resets_it` (webseed.rs:842, in-file `mod tests`): `ConnectionLimiter::new`.
- kept: used by test announcer_udp_test (tests/announcer_udp_test.rs:162, mock at 210): `dns_lookup`.
- kept: used by test `mod tests` of shim/conc.rs (lines 811-817): `lock_raw`, `unlock_raw`, `try_lock_raw`.

Unsure, kept, with reason:
- `BUG55C_ANNOUNCER_API_DOC`, `BUG55C_ANNOUNCER_UDP_API_DOC`: unsure, kept: the constants carry doctests (a doctest is a use rustc's non-test build does not see).
- rpc_http variants `RequestCanceled`, `Timeout`, `BufferError`, `RequestCancel`: unsure, kept: C case-label mirrors (the evhttp enum values); removing them needs match-arm edits in the 1:1 port.
- Hand-confirmed rows not attempted (need impl, re-export or arm edits, left for a follow-up): `SharedMutex`/`SharedGuard`/`ExclusiveGuard`, `SliceCursor`/`BackInserter`, `DeleteGuard`, `tr_popcnt`, `EventBaseDeleter`/`EventDeleter`, `Once`, `kParseErrorUnspecificSyntaxError`, rapidjson `Default`.

Earlier unsure list (batches 1-2 note): the rows of the unreferenced list (76 names, 41 removed above) that were not edited yet (`try_c_stdout_write`, `fail_all`, `BUG55C_*_API_DOC` constants, `current__2`, `base64AllocSize`, `operator_assign__3`, `rbegin`, `rend`, `operator_ne__3`, `operator_string_view`, `operator_le`, `ComparePeerByLeastActive`, `set_peer_id`, `socket_type`, `get_salted_password`, `set_url`, `get_bind_address`, `torrent_queue__2`, `useAnnounceIP__2`, `preallocationMode`, `make_filename__2`, `fix_webseed_url`, `on_tracker_response`, `tr_htonll`, `tr_ntohll`, `operator_mul_assign`, `operator_div_assign`, `tr_variantGetRaw__2`, `tr_variantDictFindBool`, `tr_variantDictFindReal`, `tr_variantDictFindRaw__2`, `tr_variantListAddStrView`, `tr_variantDictAdd`, `setTimeoutDuration`, `retryDuration`, `registry_clone`, `am_in_loop_thread`): no caller anywhere, removal not yet done (multi-line functions with interleaved C comment lines), pending a follow-up pass. Part A: the 23 hand-checked struct/enum/variant/field rows were not removed here (they need arm and impl edits).

## DC-03 removals (B118 118-W5, PD-3)

Selection: confirmed rows re-exported by `pub use` in transmission.rs whose name occurs only at its definition and its re-export on non-comment lines of crates/ and tools/ (word count 2), and that are not one member of a C-API family whose other members stay. Method: delete, then `scripts/dev.sh cargo check --workspace --all-targets`. Gates: ci-logs/B118-dc03-{fmt,clippy,check}.log (+ `.rc`), all rc 0, 0 warnings. No test touched.

Removed (5, with their re-export line and C declaration comment): `tr_sessionLock`, `tr_sessionSetDefaultTrackers`, `tr_sessionSetPeerPortRandom`, `tr_sessionGetPortForwarding` (session.rs), `tr_ctorGetSourceFile` (torrent_ctor.rs). Commit: the "B118 DC-03: remove dead public-API items (PD-3)" commit.

Kept, used by test (deletion test broke `--all-targets`):
- kept: used by test rw10_webseed_golden (tests/rw10_webseed_golden.rs:262, 525): `tr_webseed__virtual::get_view` and `tr_peerMgrWebseed`; hence `tr_webseed_view` stays.
- kept: used by test torrents_test (tests/torrents_test.rs:191, 211): `tr_torrentWebseed`, `tr_torrentView`; hence `tr_torrent_view` stays.

Left, public-surface judgement (confirmed rows with no production caller, but one member of a C-API family whose other members stay, or with a test/extra use): the Get/Set/Is accessors of `tr_session*` (e.g. `tr_sessionGetEncryption`, `GetPaused`, `GetPeerLimit`, `GetPeerLimitPerTorrent`, `GetIdleLimit`, `GetRatioLimit`, `IsIdleLimited`, `IsRatioLimited`, `GetQueueEnabled`, `GetQueueStalledEnabled`, `GetPeerPortRandomOnStart`, `SetSpeedLimit_KBps`, `IsIncompleteFileNamingEnabled`, `GetRPCWhitelistEnabled`, `SetRPCWhitelistEnabled`, `IsRPCPasswordEnabled`, `SetRPCPasswordEnabled`, `ClearStats`, `GetCumulativeStats`), `tr_ctor*` getters (`GetDownloadDir`, `GetPaused`, `SetDeleteSource`, `SetPeerLimit`), `tr_torrentFindFileToBuf`, `tr_torrentGetMagnetLinkToBuf`, `tr_torrentGetQueuePosition`, `tr_torrentGetRatioMode`, `tr_getDefaultConfigDirToBuf`, `tr_getDefaultDownloadDirToBuf`; confirmed rows whose name has a third occurrence (likely tests) were not attempted. `tr_sessionInitWithRPCCallback` not touched.

### DC-03 OWNER ruling (D-12401), applied by B118 118-W6

Rule: an item declared in upstream/libtransmission/transmission.h stays, although dead in the port (parity); an item not declared there with no caller goes. `tr_sessionInitWithRPCCallback` is not in transmission.h and stays unexported from transmission.rs (port constructor of BUG-89).

RESTORED (the 5 removed above, code and re-export lines exactly as before 924eda6b9; `git diff 924eda6b9^` of the three source files is empty): all declared in transmission.h.

| item | transmission.h line | status |
|---|---|---|
| `tr_sessionLock` | 163 | RESTORED (D-12401) |
| `tr_sessionSetDefaultTrackers` | 410 | RESTORED (D-12401) |
| `tr_sessionSetPeerPortRandom` | 507 | RESTORED (D-12401) |
| `tr_sessionGetPortForwarding` | 521 | RESTORED (D-12401) |
| `tr_ctorGetSourceFile` | 858 | RESTORED (D-12401) |

DC-02 check: none of the 67 items removed by aee222c68, b5ee83e39, e5effc326, e622113a6, 514ae57ad is declared in transmission.h (checked by name); nothing from DC-02 is restored.

The "Left" family members above are dead in the port, kept for parity with transmission.h (OWNER ruling, D-12401); each is declared in transmission.h at the line shown:
`tr_sessionGetEncryption` 496, `GetPaused` 599, `GetPeerLimit` 593, `GetPeerLimitPerTorrent` 596, `GetIdleLimit` 590, `GetRatioLimit` 584, `IsIdleLimited` 587, `IsRatioLimited` 581, `GetQueueEnabled` 665, `GetQueueStalledEnabled` 680, `GetPeerPortRandomOnStart` 509, `SetSpeedLimit_KBps` 534, `IsIncompleteFileNamingEnabled` 338, `GetRPCWhitelistEnabled` 393, `SetRPCWhitelistEnabled` 394, `IsRPCPasswordEnabled` 407, `SetRPCPasswordEnabled` 408, `ClearStats` 473, `GetCumulativeStats` 456; `tr_ctorGetDownloadDir` 826, `GetPaused` 844, `SetDeleteSource` 806, `SetPeerLimit` 823; `tr_torrentFindFileToBuf` 997, `tr_torrentGetMagnetLinkToBuf` 1093, `tr_torrentGetQueuePosition` 636, `tr_torrentGetRatioMode` 1022; `tr_getDefaultConfigDirToBuf` 122, `tr_getDefaultDownloadDirToBuf` 143.
The two "kept, used by test" rows: `tr_torrentWebseed` (1371) and `tr_torrentView` (963) are declared in transmission.h; `tr_peerMgrWebseed` and `tr_sessionInitWithRPCCallback` are not (the latter stays by ruling Q1).

### DC-05 link-test retargets (D-19073, D-19074)

Rule (D-19074): a sys binding without any caller may go; a test that goes with it is replaced by one of equal or stronger value; a test of a binding that still has a caller never goes. Commit 3a5d16fca had retargeted the link tests.

| item | file | status | note |
|---|---|---|---|
| `error_string_known_codes` (tr-miniupnpc-sys) | crates/tr-miniupnpc-sys/tests/link.rs | old test restored exactly as on `port` (D-19074) | `strupnperror` still has a caller: port_forwarding_upnp.rs:813; `discover_symbol_links` stays beside it |
| `crc32_check_value` (tr-libdeflate-sys) | crates/tr-libdeflate-sys/tests/link.rs | retired (D-19073); CRC property carried by `gzip_compress_header_and_trailer`, which asserts the gzip trailer CRC32 (0xCBF43926) and ISIZE (9) for "123456789" | tr-libdeflate-sys still has a caller: crates/libtransmission/src/tests/uns23_gzip_parity.rs (dev-dependency oracle, uses `libdeflate_gzip_compress`/`gzip_decompress`/alloc/free/`deflate_compress_bound`); crate stays, no removal now |

## Candidates

| item | file:line | evidence | production callers (must be 0) | tests removed or adapted | commit |
|---|---|---|---|---|---|
| `from_raw` (fn, daemon) | daemon/src/daemon.rs:108 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 64 (listed at DC-02) | |
| `on_file_added` (fn, daemon) | daemon/src/daemon.rs:396 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `refuse_closed_stdout` (fn, difftest) | tools/difftest/src/common.rs:63 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (cannot find function `refuse_closed_stdout` in module `common`), not a candidate yet | 0 (rustc), but deletion broke the build | none | |
| `dh_with_peer` (fn, difftest) | tools/difftest/src/common.rs:85 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (cannot find function `dh_with_peer` in module `common`), not a candidate yet | 0 (rustc), but deletion broke the build | none | |
| `status_err` (fn, difftest-lib) | tools/difftest/src/common.rs:52 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (unresolved import `common::status_err`), not a candidate yet | 0 (rustc), but deletion broke the build | none | |
| `operator_lt` (fn, libtransmission) | libtransmission/src/announce_list.rs:86 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `begin` (fn, libtransmission) | libtransmission/src/announce_list.rs:137 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 246 (listed at DC-02) | |
| `end` (fn, libtransmission) | libtransmission/src/announce_list.rs:147 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 355 (listed at DC-02) | |
| `clear` (fn, libtransmission) | libtransmission/src/announce_list.rs:236 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 61 (listed at DC-02) | |
| `set` (fn, libtransmission) | libtransmission/src/announce_list.rs:343 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 290 (listed at DC-02) | |
| `remove` (fn, libtransmission) | libtransmission/src/announce_list.rs:364 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 71 (listed at DC-02) | |
| `find` (fn, libtransmission) | libtransmission/src/announce_list.rs:615 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 38 (listed at DC-02) | |
| `dns_lookup` (fn, libtransmission) | libtransmission/src/announcer.rs:313 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `queued` (fn, libtransmission) | libtransmission/src/announcer.rs:718 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 37 (listed at DC-02) | |
| `completion_gate` (fn, libtransmission) | libtransmission/src/announcer.rs:724 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `inner_ptr` (fn, libtransmission) | libtransmission/src/announcer.rs:1038 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `torrent_announcer` (fn, libtransmission) | libtransmission/src/announcer.rs:1919 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `BUG55C_ANNOUNCER_API_DOC` (const, libtransmission) | libtransmission/src/announcer.rs:4137 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `response` (fn, libtransmission) | libtransmission/src/announcer_http.rs:961 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 454 (listed at DC-02) | |
| `log_name` (fn, libtransmission) | libtransmission/src/announcer_http.rs:971 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `ipp_t` (type, libtransmission) | libtransmission/src/announcer_udp.rs:126 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `fail_all` (fn, libtransmission) | libtransmission/src/announcer_udp.rs:1027 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `BUG55C_ANNOUNCER_UDP_API_DOC` (const, libtransmission) | libtransmission/src/announcer_udp.rs:2255 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/bandwidth.rs:413 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `is_parented` (fn, libtransmission) | libtransmission/src/bandwidth.rs:529 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 17 (listed at DC-02) | |
| `child_count` (fn, libtransmission) | libtransmission/src/bandwidth.rs:533 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `has_parent` (fn, libtransmission) | libtransmission/src/bandwidth.rs:537 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 9 (listed at DC-02) | |
| `deparent` (fn, libtransmission) | libtransmission/src/bandwidth.rs:817 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `set_parent` (fn, libtransmission) | libtransmission/src/bandwidth.rs:825 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `current__2` (fn, libtransmission) | libtransmission/src/benc.rs:305 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `parse` (fn, libtransmission) | libtransmission/src/benc.rs:423 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 148 (listed at DC-02) | |
| `set_raw` (fn, libtransmission) | libtransmission/src/bitfield.rs:801 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `num_lists` (fn, libtransmission) | libtransmission/src/blocklist.rs:87 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `stats` (fn, libtransmission) | libtransmission/src/cache.rs:100 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 23 (listed at DC-02) | |
| `len` (fn, libtransmission) | libtransmission/src/cache.rs:104 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1018 (listed at DC-02) | |
| `is_empty` (fn, libtransmission) | libtransmission/src/cache.rs:108 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no method named `is_empty` found for struct `TaskSlab` in the current ), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 144 (listed at DC-02) | |
| `errno_of` (fn, libtransmission) | libtransmission/src/cache.rs:316 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `set_limit` (fn, libtransmission) | libtransmission/src/cache.rs:328 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `flush_file` (fn, libtransmission) | libtransmission/src/cache.rs:332 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 8 (listed at DC-02) | |
| `flush_torrent` (fn, libtransmission) | libtransmission/src/cache.rs:336 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 10 (listed at DC-02) | |
| `read_block_slice` (fn, libtransmission) | libtransmission/src/cache.rs:340 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `write_block_in` (fn, libtransmission) | libtransmission/src/cache.rs:362 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 17 (listed at DC-02) | |
| `amount_done` (fn, libtransmission) | libtransmission/src/completion.rs:622 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 7 (listed at DC-02) | |
| `is_held` (fn, libtransmission) | libtransmission/src/config_dir_lock.rs:55 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 9 (listed at DC-02) | |
| `tr_ssl_ctx_t` (type, libtransmission) | libtransmission/src/crypto_utils.rs:247 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_x509_store_t` (type, libtransmission) | libtransmission/src/crypto_utils.rs:250 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_x509_cert_t` (type, libtransmission) | libtransmission/src/crypto_utils.rs:253 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_urbg__result_type` (type, libtransmission) | libtransmission/src/crypto_utils.rs:477 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `min` (fn, libtransmission) | libtransmission/src/crypto_utils.rs:484 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 34 (listed at DC-02) | |
| `max` (fn, libtransmission) | libtransmission/src/crypto_utils.rs:494 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 22 (listed at DC-02) | |
| `base64AllocSize` (fn, libtransmission) | libtransmission/src/crypto_utils.rs:800 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_crc32c` (fn, libtransmission) | libtransmission/src/crypto_utils.rs:1029 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_rand_buffer_std` (fn, libtransmission) | libtransmission/src/crypto_utils.rs:1044 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_rand_buffer` (fn, libtransmission) | libtransmission/src/crypto_utils.rs:1074 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `digest_add_bytes` (fn, libtransmission) | libtransmission/src/crypto_utils_openssl.rs:196 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `add` (fn, libtransmission) | libtransmission/src/crypto_utils_openssl.rs:247 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 134 (listed at DC-02) | |
| `clear` (fn, libtransmission) | libtransmission/src/crypto_utils_openssl.rs:288 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 61 (listed at DC-02) | |
| `add` (fn, libtransmission) | libtransmission/src/crypto_utils_openssl.rs:304 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 134 (listed at DC-02) | |
| `tr_rand_buffer_crypto` (fn, libtransmission) | libtransmission/src/crypto_utils_openssl.rs:382 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `new__2` (fn, libtransmission) | libtransmission/src/error.rs:38 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 515 (listed at DC-02) | |
| `set__3` (fn, libtransmission) | libtransmission/src/error.rs:112 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `event_of` (fn, libtransmission) | libtransmission/src/ev_loop.rs:76 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (unresolved import `super::event_of`), not a candidate yet | 0 (rustc), but deletion broke the build | none | |
| `Once` (variant, libtransmission) | libtransmission/src/ev_loop.rs:139 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (variant) | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `del` (fn, libtransmission) | libtransmission/src/ev_loop.rs:995 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no method named `del` found for struct `Arc<LoopCore>` in the current ), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 17 (listed at DC-02) | |
| `registry_clone` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1280 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `run` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1316 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 200 (listed at DC-02) | |
| `once_now` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1325 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `am_in_loop_thread` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1329 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `event` (struct, libtransmission) | libtransmission/src/ev_loop.rs:1449 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | test refs: 64 (listed at DC-02) | |
| `evutil_socket_t` (type, libtransmission) | libtransmission/src/ev_loop.rs:1454 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 10 (listed at DC-02) | |
| `event_callback_fn` (type, libtransmission) | libtransmission/src/ev_loop.rs:1457 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `EV_TIMEOUT` (const, libtransmission) | libtransmission/src/ev_loop.rs:1459 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 36 (listed at DC-02) | |
| `EV_SIGNAL` (const, libtransmission) | libtransmission/src/ev_loop.rs:1462 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `EV_PERSIST` (const, libtransmission) | libtransmission/src/ev_loop.rs:1463 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 28 (listed at DC-02) | |
| `EV_ET` (const, libtransmission) | libtransmission/src/ev_loop.rs:1464 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `EV_CLOSED` (const, libtransmission) | libtransmission/src/ev_loop.rs:1465 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `event_base_got_exit` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1557 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `event_base_got_break` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1562 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `event_new` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1575 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 33 (listed at DC-02) | |
| `event_base_once` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1607 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 15 (listed at DC-02) | |
| `event_add` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1664 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 37 (listed at DC-02) | |
| `event_del` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1672 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (cannot find function `event_del` in this scope), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 22 (listed at DC-02) | |
| `event_free` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1679 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (cannot find function `event_free` in this scope), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 46 (listed at DC-02) | |
| `event_active` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1685 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 14 (listed at DC-02) | |
| `event_pending` (fn, libtransmission) | libtransmission/src/ev_loop.rs:1692 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `BUG55C_FILE_PIECE_MAP_API_DOC` (const, libtransmission) | libtransmission/src/file_piece_map.rs:725 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sys_file_open_temp` (fn, libtransmission) | libtransmission/src/file_posix.rs:1158 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_ioWrite` (fn, libtransmission) | libtransmission/src/inout.rs:557 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 7 (listed at DC-02) | |
| `new__4` (fn, libtransmission) | libtransmission/src/interned_string.rs:68 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `operator_assign__3` (fn, libtransmission) | libtransmission/src/interned_string.rs:102 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `data` (fn, libtransmission) | libtransmission/src/interned_string.rs:149 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 230 (listed at DC-02) | |
| `size` (fn, libtransmission) | libtransmission/src/interned_string.rs:169 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 265 (listed at DC-02) | |
| `begin` (fn, libtransmission) | libtransmission/src/interned_string.rs:189 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 246 (listed at DC-02) | |
| `end` (fn, libtransmission) | libtransmission/src/interned_string.rs:199 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 355 (listed at DC-02) | |
| `rbegin` (fn, libtransmission) | libtransmission/src/interned_string.rs:209 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `rend` (fn, libtransmission) | libtransmission/src/interned_string.rs:218 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_lt` (fn, libtransmission) | libtransmission/src/interned_string.rs:255 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_gt` (fn, libtransmission) | libtransmission/src/interned_string.rs:265 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_ne` (fn, libtransmission) | libtransmission/src/interned_string.rs:284 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `operator_eq__2` (fn, libtransmission) | libtransmission/src/interned_string.rs:294 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_ne__2` (fn, libtransmission) | libtransmission/src/interned_string.rs:303 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_eq__3` (fn, libtransmission) | libtransmission/src/interned_string.rs:312 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `operator_ne__3` (fn, libtransmission) | libtransmission/src/interned_string.rs:325 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_ne__4` (fn, libtransmission) | libtransmission/src/interned_string.rs:333 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_string_view` (fn, libtransmission) | libtransmission/src/interned_string.rs:342 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `next` (field, libtransmission) | libtransmission/src/log.rs:104 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (field) | 0 (rustc) | test refs: 125 (listed at DC-02) | |
| `tr_logGetQueue` (fn, libtransmission) | libtransmission/src/log.rs:539 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_logFreeQueue` (fn, libtransmission) | libtransmission/src/log.rs:582 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `HasTmGmtoff` (const, libtransmission) | libtransmission/src/log.rs:614 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_logAddMessage` (fn, libtransmission) | libtransmission/src/log.rs:774 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `contains` (fn, libtransmission) | libtransmission/src/lru_cache.rs:54 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 207 (listed at DC-02) | |
| `find__2` (fn, libtransmission) | libtransmission/src/lru_cache.rs:206 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 16 (listed at DC-02) | |
| `probe_a_value` (fn, libtransmission) | libtransmission/src/macro_probe_a.rs:6 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `cancel_checksums` (fn, libtransmission) | libtransmission/src/makemeta.rs:116 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `is_private` (fn, libtransmission) | libtransmission/src/makemeta.rs:252 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `name` (fn, libtransmission) | libtransmission/src/makemeta.rs:262 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 530 (listed at DC-02) | |
| `top` (fn, libtransmission) | libtransmission/src/makemeta.rs:312 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 82 (listed at DC-02) | |
| `operator_le` (fn, libtransmission) | libtransmission/src/net.rs:443 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_gt` (fn, libtransmission) | libtransmission/src/net.rs:452 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `to_compact__4` (fn, libtransmission) | libtransmission/src/net.rs:1017 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `new_move` (fn, libtransmission) | libtransmission/src/open_files.rs:117 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `operator_move_assign` (fn, libtransmission) | libtransmission/src/open_files.rs:128 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `read_u8` (fn, libtransmission) | libtransmission/src/peer_io.rs:2138 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `read_u16` (fn, libtransmission) | libtransmission/src/peer_io.rs:2141 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `display_name` (fn, libtransmission) | libtransmission/src/peer_mgr.rs:1147 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 13 (listed at DC-02) | |
| `operator_lt` (fn, libtransmission) | libtransmission/src/peer_mgr.rs:1179 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_call__2` (fn, libtransmission) | libtransmission/src/peer_mgr.rs:1950 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 24 (listed at DC-02) | |
| `CompareAtomsByUsefulness__Deref` (trait, libtransmission) | libtransmission/src/peer_mgr.rs:1959 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/peer_mgr.rs:1992 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `tr_peerMgrTorrentAvailability` (fn, libtransmission) | libtransmission/src/peer_mgr.rs:4876 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_peerMgrWebseed` (fn, libtransmission) | libtransmission/src/peer_mgr.rs:5019 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `operator_lt` (fn, libtransmission) | libtransmission/src/peer_mgr.rs:5460 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_call` (fn, libtransmission) | libtransmission/src/peer_mgr.rs:5946 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no method named `operator_call` found for struct `evhelpers::EventDele), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 19 (listed at DC-02) | |
| `ComparePeerByLeastActive` (const, libtransmission) | libtransmission/src/peer_mgr.rs:5957 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_call` (fn, libtransmission) | libtransmission/src/peer_mgr.rs:6258 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no method named `operator_call` found for struct `evhelpers::EventDele), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 19 (listed at DC-02) | |
| `decrypt_in_place` (fn, libtransmission) | libtransmission/src/peer_mse.rs:153 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `encrypt_in_place` (fn, libtransmission) | libtransmission/src/peer_mse.rs:184 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `encrypt_skip` (fn, libtransmission) | libtransmission/src/peer_mse.rs:187 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `process_in_place` (fn, libtransmission) | libtransmission/src/peer_mse.rs:230 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `set_peer_id` (fn, libtransmission) | libtransmission/src/peer_msgs.rs:335 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/peer_msgs.rs:918 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `check_request_timeout` (fn, libtransmission) | libtransmission/src/peer_msgs.rs:4660 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `new_move` (fn, libtransmission) | libtransmission/src/peer_socket.rs:62 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `operator_move_assign` (fn, libtransmission) | libtransmission/src/peer_socket.rs:75 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `port` (fn, libtransmission) | libtransmission/src/peer_socket.rs:135 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 615 (listed at DC-02) | |
| `tr_peer_socket__Type` (enum, libtransmission) | libtransmission/src/peer_socket.rs:247 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (enum) | 0 (rustc) | none | |
| `socket_type` (fn, libtransmission) | libtransmission/src/peer_socket.rs:255 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_getDefaultConfigDirToBuf` (fn, libtransmission) | libtransmission/src/platform.rs:343 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_getDefaultDownloadDirToBuf` (fn, libtransmission) | libtransmission/src/platform.rs:395 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `state` (fn, libtransmission) | libtransmission/src/port_forwarding.rs:85 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `state` is not a member of trait `tr_port_forwarding`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 92 (listed at DC-02) | |
| `set_forced_gateway` (fn, libtransmission) | libtransmission/src/port_forwarding_natpmp.rs:171 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `reset_command_wait` (fn, libtransmission) | libtransmission/src/port_forwarding_natpmp.rs:175 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `UPNP_IGD_NONE` (const, libtransmission) | libtransmission/src/port_forwarding_upnp.rs:401 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `UPNP_IGD_VALID_NOT_CONNECTED` (const, libtransmission) | libtransmission/src/port_forwarding_upnp.rs:405 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `UPNP_IGD_INVALID` (const, libtransmission) | libtransmission/src/port_forwarding_upnp.rs:407 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_quark_runtime_len` (fn, libtransmission) | libtransmission/src/quark.rs:3050 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `BUG55C_RESUME_API_DOC` (const, libtransmission) | libtransmission/src/resume.rs:740 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `local_addr` (fn, libtransmission) | libtransmission/src/rpc_conn.rs:102 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 35 (listed at DC-02) | |
| `conn_count` (fn, libtransmission) | libtransmission/src/rpc_conn.rs:327 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 9 (listed at DC-02) | |
| `local_addr` (fn, libtransmission) | libtransmission/src/rpc_conn.rs:332 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 35 (listed at DC-02) | |
| `len` (fn, libtransmission) | libtransmission/src/rpc_conn.rs:730 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1018 (listed at DC-02) | |
| `RequestCanceled` (variant, libtransmission) | libtransmission/src/rpc_http.rs:7257 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (variant) | 0 (rustc) | none | |
| `Timeout` (variant, libtransmission) | libtransmission/src/rpc_http.rs:7264 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (variant) | 0 (rustc) | test refs: 8 (listed at DC-02) | |
| `BufferError` (variant, libtransmission) | libtransmission/src/rpc_http.rs:7267 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (variant) | 0 (rustc) | none | |
| `RequestCancel` (variant, libtransmission) | libtransmission/src/rpc_http.rs:7268 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (variant) | 0 (rustc) | none | |
| `evhttp_uri_parse` (fn, libtransmission) | libtransmission/src/rpc_http.rs:13648 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_rpc_server__Settings__Field` (type, libtransmission) | libtransmission/src/rpc_server.rs:160 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `port` (fn, libtransmission) | libtransmission/src/rpc_server.rs:322 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 615 (listed at DC-02) | |
| `whitelist_c_str` (fn, libtransmission) | libtransmission/src/rpc_server.rs:372 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `username_c_str` (fn, libtransmission) | libtransmission/src/rpc_server.rs:375 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `get_salted_password_c_str` (fn, libtransmission) | libtransmission/src/rpc_server.rs:378 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `whitelist` (fn, libtransmission) | libtransmission/src/rpc_server.rs:386 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `username` (fn, libtransmission) | libtransmission/src/rpc_server.rs:399 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `get_salted_password` (fn, libtransmission) | libtransmission/src/rpc_server.rs:425 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `url` (fn, libtransmission) | libtransmission/src/rpc_server.rs:475 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 139 (listed at DC-02) | |
| `socket_mode` (fn, libtransmission) | libtransmission/src/rpc_server.rs:491 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `MY_REALM` (const, libtransmission) | libtransmission/src/rpc_server.rs:857 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `is_inet_addr` (fn, libtransmission) | libtransmission/src/rpc_server.rs:984 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `has_connection` (fn, libtransmission) | libtransmission/src/rpc_server.rs:1091 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `len` (fn, libtransmission) | libtransmission/src/rpc_server.rs:1154 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1018 (listed at DC-02) | |
| `ServiceUnavailable` (variant, libtransmission) | libtransmission/src/rpc_server.rs:1620 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (variant) | 0 (rustc) | none | |
| `restart_server` (fn, libtransmission) | libtransmission/src/rpc_server.rs:2414 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `set_enabled` (fn, libtransmission) | libtransmission/src/rpc_server.rs:2465 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 21 (listed at DC-02) | |
| `set_port` (fn, libtransmission) | libtransmission/src/rpc_server.rs:2496 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `set_url` (fn, libtransmission) | libtransmission/src/rpc_server.rs:2522 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `get_bind_address` (fn, libtransmission) | libtransmission/src/rpc_server.rs:2600 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/rpc_server.rs:2650 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `add` (fn, libtransmission) | libtransmission/src/serializer.rs:94 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 134 (listed at DC-02) | |
| `new` (fn, libtransmission) | libtransmission/src/serializer.rs:173 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `tr_session__Memory` (type, libtransmission) | libtransmission/src/session.rs:171 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_session__Speed` (type, libtransmission) | libtransmission/src/session.rs:173 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_session__Settings__Field` (type, libtransmission) | libtransmission/src/session.rs:1261 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `torrent_queue` (fn, libtransmission) | libtransmission/src/session.rs:1720 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `torrent_queue__2` (fn, libtransmission) | libtransmission/src/session.rs:1730 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `openFiles` (fn, libtransmission) | libtransmission/src/session.rs:2153 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 31 (listed at DC-02) | |
| `useAnnounceIP__2` (fn, libtransmission) | libtransmission/src/session.rs:2192 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_session__queue_start_callback_t` (type, libtransmission) | libtransmission/src/session.rs:2202 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `setQueueStartCallback` (fn, libtransmission) | libtransmission/src/session.rs:2211 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `setIdleLimitHitCallback` (fn, libtransmission) | libtransmission/src/session.rs:2222 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `setRatioLimitHitCallback` (fn, libtransmission) | libtransmission/src/session.rs:2251 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `setMetadataCallback` (fn, libtransmission) | libtransmission/src/session.rs:2280 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `setTorrentCompletenessCallback` (fn, libtransmission) | libtransmission/src/session.rs:2309 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `add_file_created` (fn, libtransmission) | libtransmission/src/session.rs:2378 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `preallocationMode` (fn, libtransmission) | libtransmission/src/session.rs:2508 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `pub(crate) CStrTemp` (field, libtransmission) | libtransmission/src/session.rs:3380 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (field) | 0 (rustc) | none | |
| `tr_sessionFetch` (fn, libtransmission) | libtransmission/src/session.rs:4229 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 8 (listed at DC-02) | |
| `tr_sessionGetEncryption` (fn, libtransmission) | libtransmission/src/session.rs:4240 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionSetEncryption` (fn, libtransmission) | libtransmission/src/session.rs:4250 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_sessionLock` (fn, libtransmission) | libtransmission/src/session.rs:4411 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `session_c_bytes_or_empty` (fn, libtransmission) | libtransmission/src/session.rs:5671 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionSetDownloadDir` (fn, libtransmission) | libtransmission/src/session.rs:5680 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_sessionGetDownloadDir` (fn, libtransmission) | libtransmission/src/session.rs:5690 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 10 (listed at DC-02) | |
| `tr_sessionIsIncompleteFileNamingEnabled` (fn, libtransmission) | libtransmission/src/session.rs:5744 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionSetIncompleteDir` (fn, libtransmission) | libtransmission/src/session.rs:5756 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_sessionGetIncompleteDir` (fn, libtransmission) | libtransmission/src/session.rs:5766 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `tr_sessionSetIncompleteDirEnabled` (fn, libtransmission) | libtransmission/src/session.rs:5780 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_sessionGetPeerPort` (fn, libtransmission) | libtransmission/src/session.rs:5910 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `tr_sessionSetPeerPortRandom` (fn, libtransmission) | libtransmission/src/session.rs:5924 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetPeerPortRandomOnStart` (fn, libtransmission) | libtransmission/src/session.rs:5948 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetPortForwarding` (fn, libtransmission) | libtransmission/src/session.rs:5958 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionIsRatioLimited` (fn, libtransmission) | libtransmission/src/session.rs:6016 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetRatioLimit` (fn, libtransmission) | libtransmission/src/session.rs:6026 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionIsIdleLimited` (fn, libtransmission) | libtransmission/src/session.rs:6058 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetIdleLimit` (fn, libtransmission) | libtransmission/src/session.rs:6068 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionSetSpeedLimit_KBps` (fn, libtransmission) | libtransmission/src/session.rs:6164 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetSpeedLimit_KBps` (fn, libtransmission) | libtransmission/src/session.rs:6176 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_sessionIsSpeedLimited` (fn, libtransmission) | libtransmission/src/session.rs:6215 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_sessionSetAltSpeedFunc` (fn, libtransmission) | libtransmission/src/session.rs:6401 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `tr_sessionGetPeerLimit` (fn, libtransmission) | libtransmission/src/session.rs:6454 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetPeerLimitPerTorrent` (fn, libtransmission) | libtransmission/src/session.rs:6476 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetPaused` (fn, libtransmission) | libtransmission/src/session.rs:6497 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetAllTorrents` (fn, libtransmission) | libtransmission/src/session.rs:7245 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionIsPexEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7284 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `tr_sessionIsDHTEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7301 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_sessionIsUTPEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7362 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_sessionIsLPDEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7429 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_sessionSetCompleteVerifyEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7473 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `setDefaultTrackers` (fn, libtransmission) | libtransmission/src/session.rs:7487 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionSetDefaultTrackers` (fn, libtransmission) | libtransmission/src/session.rs:7545 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_blocklistIsEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7667 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 9 (listed at DC-02) | |
| `tr_blocklistSetEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7680 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 10 (listed at DC-02) | |
| `tr_blocklistExists` (fn, libtransmission) | libtransmission/src/session.rs:7704 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_blocklistSetURL` (fn, libtransmission) | libtransmission/src/session.rs:7744 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_blocklistGetURL` (fn, libtransmission) | libtransmission/src/session.rs:7754 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `setRpcWhitelist` (fn, libtransmission) | libtransmission/src/session.rs:7766 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `useRpcWhitelist` (fn, libtransmission) | libtransmission/src/session.rs:7778 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `useRpcWhitelist__2` (fn, libtransmission) | libtransmission/src/session.rs:7790 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionSetRPCEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7803 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 10 (listed at DC-02) | |
| `tr_sessionIsRPCEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7815 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_sessionSetRPCPort` (fn, libtransmission) | libtransmission/src/session.rs:7828 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_sessionGetRPCPort` (fn, libtransmission) | libtransmission/src/session.rs:7845 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_sessionSetRPCCallback` (fn, libtransmission) | libtransmission/src/session.rs:7858 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 7 (listed at DC-02) | |
| `tr_sessionSetRPCWhitelist` (fn, libtransmission) | libtransmission/src/session.rs:7873 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_sessionGetRPCWhitelist` (fn, libtransmission) | libtransmission/src/session.rs:7883 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_sessionSetRPCWhitelistEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7894 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetRPCWhitelistEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7904 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionSetRPCPassword` (fn, libtransmission) | libtransmission/src/session.rs:7914 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `tr_sessionGetRPCPassword` (fn, libtransmission) | libtransmission/src/session.rs:7924 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_sessionSetRPCUsername` (fn, libtransmission) | libtransmission/src/session.rs:7935 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_sessionGetRPCUsername` (fn, libtransmission) | libtransmission/src/session.rs:7945 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_sessionSetRPCPasswordEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7956 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionIsRPCPasswordEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7966 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionSetScriptEnabled` (fn, libtransmission) | libtransmission/src/session.rs:7978 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_sessionSetScript` (fn, libtransmission) | libtransmission/src/session.rs:8002 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_sessionGetScript` (fn, libtransmission) | libtransmission/src/session.rs:8015 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_sessionGetQueueSize` (fn, libtransmission) | libtransmission/src/session.rs:8058 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_sessionGetQueueEnabled` (fn, libtransmission) | libtransmission/src/session.rs:8092 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetQueueStalledEnabled` (fn, libtransmission) | libtransmission/src/session.rs:8127 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionGetQueueStalledMinutes` (fn, libtransmission) | libtransmission/src/session.rs:8137 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_sessionSetQueueStartCallback` (fn, libtransmission) | libtransmission/src/session.rs:8367 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_sessionSetRatioLimitHitCallback` (fn, libtransmission) | libtransmission/src/session.rs:8375 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `tr_sessionSetIdleLimitHitCallback` (fn, libtransmission) | libtransmission/src/session.rs:8383 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_sessionSetMetadataCallback` (fn, libtransmission) | libtransmission/src/session.rs:8391 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_sessionSetCompletenessCallback` (fn, libtransmission) | libtransmission/src/session.rs:8399 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 38 (listed at DC-02) | |
| `tr_sessionGetStats` (fn, libtransmission) | libtransmission/src/session.rs:8407 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_sessionGetCumulativeStats` (fn, libtransmission) | libtransmission/src/session.rs:8416 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_sessionClearStats` (fn, libtransmission) | libtransmission/src/session.rs:8424 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/session.rs:8531 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `tr_session_alt_speeds__Settings__Field` (type, libtransmission) | libtransmission/src/session_alt_speeds.rs:132 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `set_scheduler_enabled` (fn, libtransmission) | libtransmission/src/session_alt_speeds.rs:287 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `set_start_minute` (fn, libtransmission) | libtransmission/src/session_alt_speeds.rs:318 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `set_end_minute` (fn, libtransmission) | libtransmission/src/session_alt_speeds.rs:348 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `set_weekdays` (fn, libtransmission) | libtransmission/src/session_alt_speeds.rs:378 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `set_active` (fn, libtransmission) | libtransmission/src/session_alt_speeds.rs:437 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `check_scheduler` (fn, libtransmission) | libtransmission/src/session_alt_speeds.rs:647 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `is_local` (fn, libtransmission) | libtransmission/src/session_id.rs:328 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 18 (listed at DC-02) | |
| `c_str` (fn, libtransmission) | libtransmission/src/session_id.rs:441 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (cannot find function `c_str` in module `shim`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 115 (listed at DC-02) | |
| `owns_lock` (fn, libtransmission) | libtransmission/src/shim/conc.rs:42 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 17 (listed at DC-02) | |
| `try_acquire` (fn, libtransmission) | libtransmission/src/shim/conc.rs:106 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `try_lock` (fn, libtransmission) | libtransmission/src/shim/conc.rs:119 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `lock_raw` (fn, libtransmission) | libtransmission/src/shim/conc.rs:128 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `unlock_raw` (fn, libtransmission) | libtransmission/src/shim/conc.rs:135 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `try_lock_raw` (fn, libtransmission) | libtransmission/src/shim/conc.rs:142 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `CondvarAny` (type, libtransmission) | libtransmission/src/shim/conc.rs:186 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `wait_any` (fn, libtransmission) | libtransmission/src/shim/conc.rs:248 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `wait_any_for` (fn, libtransmission) | libtransmission/src/shim/conc.rs:253 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `try_acquire` (fn, libtransmission) | libtransmission/src/shim/conc.rs:319 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `try_lock` (fn, libtransmission) | libtransmission/src/shim/conc.rs:341 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `SharedMutex` (struct, libtransmission) | libtransmission/src/shim/conc.rs:399 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `SharedGuard` (struct, libtransmission) | libtransmission/src/shim/conc.rs:401 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `ExclusiveGuard` (struct, libtransmission) | libtransmission/src/shim/conc.rs:402 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/shim/conc.rs:405 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `lock_shared` (fn, libtransmission) | libtransmission/src/shim/conc.rs:409 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `lock` (fn, libtransmission) | libtransmission/src/shim/conc.rs:413 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 473 (listed at DC-02) | |
| `try_lock` (fn, libtransmission) | libtransmission/src/shim/conc.rs:416 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `Lockable` (trait, libtransmission) | libtransmission/src/shim/conc.rs:426 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `lock_all` (fn, libtransmission) | libtransmission/src/shim/conc.rs:463 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `packaged_task` (fn, libtransmission) | libtransmission/src/shim/conc.rs:594 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `out` (field, libtransmission) | libtransmission/src/shim/fmt.rs:26 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (field) | 0 (rustc) | test refs: 795 (listed at DC-02) | |
| `Minus` (variant, libtransmission) | libtransmission/src/shim/fmt.rs:417 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (variant) | 0 (rustc) | none | |
| `OutputIt` (trait, libtransmission) | libtransmission/src/shim/iter.rs:14 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `SliceCursor` (struct, libtransmission) | libtransmission/src/shim/iter.rs:21 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/shim/iter.rs:28 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `pos` (fn, libtransmission) | libtransmission/src/shim/iter.rs:33 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 49 (listed at DC-02) | |
| `BackInserter` (struct, libtransmission) | libtransmission/src/shim/iter.rs:47 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `back_inserter` (fn, libtransmission) | libtransmission/src/shim/iter.rs:50 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `copy_n` (fn, libtransmission) | libtransmission/src/shim/iter.rs:68 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `copy` (fn, libtransmission) | libtransmission/src/shim/iter.rs:77 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `transform` (fn, libtransmission) | libtransmission/src/shim/iter.rs:83 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `name` (fn, libtransmission) | libtransmission/src/shim/locale.rs:113 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 530 (listed at DC-02) | |
| `classic` (fn, libtransmission) | libtransmission/src/shim/locale.rs:118 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `from_arc` (fn, libtransmission) | libtransmission/src/shim/ptr.rs:126 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `from_box` (fn, libtransmission) | libtransmission/src/shim/ptr.rs:134 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `into_arc` (fn, libtransmission) | libtransmission/src/shim/ptr.rs:157 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `new` (fn, libtransmission) | libtransmission/src/shim/ptr.rs:214 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `with_deleter` (fn, libtransmission) | libtransmission/src/shim/ptr.rs:219 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `DeleteGuard` (struct, libtransmission) | libtransmission/src/shim/ptr.rs:238 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `expired` (fn, libtransmission) | libtransmission/src/shim/ptr.rs:329 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 12 (listed at DC-02) | |
| `make_shared` (fn, libtransmission) | libtransmission/src/shim/ptr.rs:367 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (cannot find function `make_shared` in this scope), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 4 (listed at DC-02) | |
| `make_shared_cyclic` (fn, libtransmission) | libtransmission/src/shim/ptr.rs:377 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `kParseErrorUnspecificSyntaxError` (variant, libtransmission) | libtransmission/src/shim/rapidjson.rs:891 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (variant) | 0 (rustc) | none | |
| `Peek` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:1356 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `GetType` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:2387 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `HasBOM` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:2391 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `Default` (variant, libtransmission) | libtransmission/src/shim/rapidjson.rs:3277 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (variant) | 0 (rustc) | test refs: 111 (listed at DC-02) | |
| `Parse` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:3839 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `GetErrorOffset` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:3960 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `Int` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:7649 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `Int` is not a member of trait `JsonOut`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 29 (listed at DC-02) | |
| `Uint` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:7650 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `Uint` is not a member of trait `JsonOut`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 30 (listed at DC-02) | |
| `Uint64` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:7652 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `Uint64` is not a member of trait `JsonOut`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 20 (listed at DC-02) | |
| `SetMaxDecimalPlaces` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:7661 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `SetMaxDecimalPlaces` is not a member of trait `JsonOut`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 5 (listed at DC-02) | |
| `GetMaxDecimalPlaces` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:7662 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `GetMaxDecimalPlaces` is not a member of trait `JsonOut`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 1 (listed at DC-02) | |
| `IsComplete` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:7663 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `IsComplete` is not a member of trait `JsonOut`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 31 (listed at DC-02) | |
| `Flush` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:7664 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `Flush` is not a member of trait `JsonOut`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3 (listed at DC-02) | |
| `SetIndent` (fn, libtransmission) | libtransmission/src/shim/rapidjson.rs:8587 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `len` (fn, libtransmission) | libtransmission/src/shim/small.rs:21 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1018 (listed at DC-02) | |
| `clear` (fn, libtransmission) | libtransmission/src/shim/small.rs:27 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 61 (listed at DC-02) | |
| `reserve` (fn, libtransmission) | libtransmission/src/shim/small.rs:30 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 18 (listed at DC-02) | |
| `get` (fn, libtransmission) | libtransmission/src/shim/small.rs:36 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 535 (listed at DC-02) | |
| `get_mut` (fn, libtransmission) | libtransmission/src/shim/small.rs:39 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `get_key_value` (fn, libtransmission) | libtransmission/src/shim/small.rs:42 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `contains_key` (fn, libtransmission) | libtransmission/src/shim/small.rs:46 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `try_emplace` (fn, libtransmission) | libtransmission/src/shim/small.rs:69 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 211 (listed at DC-02) | |
| `remove` (fn, libtransmission) | libtransmission/src/shim/small.rs:80 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 71 (listed at DC-02) | |
| `retain` (fn, libtransmission) | libtransmission/src/shim/small.rs:83 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `iter_mut` (fn, libtransmission) | libtransmission/src/shim/small.rs:89 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 25 (listed at DC-02) | |
| `keys` (fn, libtransmission) | libtransmission/src/shim/small.rs:92 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 22 (listed at DC-02) | |
| `values` (fn, libtransmission) | libtransmission/src/shim/small.rs:95 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 32 (listed at DC-02) | |
| `len` (fn, libtransmission) | libtransmission/src/shim/small.rs:134 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1018 (listed at DC-02) | |
| `is_empty` (fn, libtransmission) | libtransmission/src/shim/small.rs:137 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no method named `is_empty` found for struct `TaskSlab` in the current ), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 144 (listed at DC-02) | |
| `clear` (fn, libtransmission) | libtransmission/src/shim/small.rs:140 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 61 (listed at DC-02) | |
| `remove` (fn, libtransmission) | libtransmission/src/shim/small.rs:158 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 71 (listed at DC-02) | |
| `as_slice` (fn, libtransmission) | libtransmission/src/shim/small.rs:170 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 51 (listed at DC-02) | |
| `is_prefix_of` (fn, libtransmission) | libtransmission/src/shim/strings.rs:289 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `is_prefix_of` is not a member of trait `SvNeedle`), not a candidate yet | 0 (rustc), but deletion broke the build | none | |
| `is_suffix_of` (fn, libtransmission) | libtransmission/src/shim/strings.rs:290 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `is_suffix_of` is not a member of trait `SvNeedle`), not a candidate yet | 0 (rustc), but deletion broke the build | none | |
| `sv_starts_with` (fn, libtransmission) | libtransmission/src/shim/strings.rs:360 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `sv_ends_with` (fn, libtransmission) | libtransmission/src/shim/strings.rs:364 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `try_c_stdout_write` (fn, libtransmission) | libtransmission/src/shim/strings.rs:486 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `try_c_stderr_write` (fn, libtransmission) | libtransmission/src/shim/strings.rs:491 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `file_type_is` (fn, libtransmission) | libtransmission/src/shim/sys.rs:67 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `S_ISREG` (fn, libtransmission) | libtransmission/src/shim/sys.rs:73 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `S_ISDIR` (fn, libtransmission) | libtransmission/src/shim/sys.rs:79 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `ipv6` (fn, libtransmission) | libtransmission/src/shim/sys.rs:89 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `IN6_IS_ADDR_UNSPECIFIED` (fn, libtransmission) | libtransmission/src/shim/sys.rs:95 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `IN6_IS_ADDR_LOOPBACK` (fn, libtransmission) | libtransmission/src/shim/sys.rs:101 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `IN6_IS_ADDR_MULTICAST` (fn, libtransmission) | libtransmission/src/shim/sys.rs:107 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `IN6_IS_ADDR_LINKLOCAL` (fn, libtransmission) | libtransmission/src/shim/sys.rs:113 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `IN6_IS_ADDR_V4MAPPED` (fn, libtransmission) | libtransmission/src/shim/sys.rs:119 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `zero` (fn, libtransmission) | libtransmission/src/shim/time.rs:52 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `zero` found for struct `shim), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 28 (listed at DC-02) | |
| `max` (fn, libtransmission) | libtransmission/src/shim/time.rs:53 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 22 (listed at DC-02) | |
| `min` (fn, libtransmission) | libtransmission/src/shim/time.rs:54 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 34 (listed at DC-02) | |
| `from_time_t` (fn, libtransmission) | libtransmission/src/shim/time.rs:165 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `REPLACEMENT_MARKER` (const, libtransmission) | libtransmission/src/shim/utf8.rs:743 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `from_be_bytes` (fn, libtransmission) | libtransmission/src/shim/wide.rs:52 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 12 (listed at DC-02) | |
| `to_be_bytes` (fn, libtransmission) | libtransmission/src/shim/wide.rs:62 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 73 (listed at DC-02) | |
| `as_u64` (fn, libtransmission) | libtransmission/src/shim/wide.rs:75 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `clear` (fn, libtransmission) | libtransmission/src/stats.rs:358 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 61 (listed at DC-02) | |
| `for_base` (fn, libtransmission) | libtransmission/src/timer_ev.rs:616 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `count_missing_blocks_in_piece` (fn, libtransmission) | libtransmission/src/torrent.rs:781 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `amount_done_bins` (fn, libtransmission) | libtransmission/src/torrent.rs:849 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `set_files_wanted` (fn, libtransmission) | libtransmission/src/torrent.rs:940 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `empty` (fn, libtransmission) | libtransmission/src/torrent.rs:2196 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 107 (listed at DC-02) | |
| `do_idle_work` (fn, libtransmission) | libtransmission/src/torrent.rs:2999 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `on_tracker_response` (fn, libtransmission) | libtransmission/src/torrent.rs:3025 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `on_block_received` (fn, libtransmission) | libtransmission/src/torrent.rs:3032 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_torrentName` (fn, libtransmission) | libtransmission/src/torrent.rs:3429 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 9 (listed at DC-02) | |
| `tr_torrentFindFromMetainfo` (fn, libtransmission) | libtransmission/src/torrent.rs:3459 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_torrentFindFromMagnetLink` (fn, libtransmission) | libtransmission/src/torrent.rs:3474 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `tr_torrentSetMetainfoFromFile` (fn, libtransmission) | libtransmission/src/torrent.rs:3491 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_torrentUseSpeedLimit` (fn, libtransmission) | libtransmission/src/torrent.rs:3673 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentUsesSpeedLimit` (fn, libtransmission) | libtransmission/src/torrent.rs:3686 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentUsesSessionLimits` (fn, libtransmission) | libtransmission/src/torrent.rs:3718 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentSetRatioMode` (fn, libtransmission) | libtransmission/src/torrent.rs:3732 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 7 (listed at DC-02) | |
| `tr_torrentGetRatioMode` (fn, libtransmission) | libtransmission/src/torrent.rs:3743 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_torrentSetRatioLimit` (fn, libtransmission) | libtransmission/src/torrent.rs:3755 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `tr_torrentGetRatioLimit` (fn, libtransmission) | libtransmission/src/torrent.rs:3766 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentGetSeedRatio` (fn, libtransmission) | libtransmission/src/torrent.rs:3778 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_torrentSetIdleMode` (fn, libtransmission) | libtransmission/src/torrent.rs:3801 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_torrentGetIdleMode` (fn, libtransmission) | libtransmission/src/torrent.rs:3812 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentSetIdleLimit` (fn, libtransmission) | libtransmission/src/torrent.rs:3824 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_torrentGetIdleLimit` (fn, libtransmission) | libtransmission/src/torrent.rs:3835 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentGetQueuePosition` (fn, libtransmission) | libtransmission/src/torrent.rs:4108 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_torrentSetLocation` (fn, libtransmission) | libtransmission/src/torrent.rs:5643 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_torrentSetDownloadDir` (fn, libtransmission) | libtransmission/src/torrent.rs:5701 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_torrentGetDownloadDir` (fn, libtransmission) | libtransmission/src/torrent.rs:5727 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentGetCurrentDir` (fn, libtransmission) | libtransmission/src/torrent.rs:5739 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentStat` (fn, libtransmission) | libtransmission/src/torrent.rs:6049 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_torrentFileCount` (fn, libtransmission) | libtransmission/src/torrent.rs:6102 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `tr_torrentWebseed` (fn, libtransmission) | libtransmission/src/torrent.rs:6114 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentWebseedCount` (fn, libtransmission) | libtransmission/src/torrent.rs:6126 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentView` (fn, libtransmission) | libtransmission/src/torrent.rs:6162 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentFilename` (fn, libtransmission) | libtransmission/src/torrent.rs:6204 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_torrentFilenameToBuf` (fn, libtransmission) | libtransmission/src/torrent.rs:6216 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_torrentAvailability` (fn, libtransmission) | libtransmission/src/torrent.rs:6253 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_torrentAmountFinished` (fn, libtransmission) | libtransmission/src/torrent.rs:6270 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `tr_torrentSetFileDLs` (fn, libtransmission) | libtransmission/src/torrent.rs:7003 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 7 (listed at DC-02) | |
| `tr_torrentGetPriority` (fn, libtransmission) | libtransmission/src/torrent.rs:7096 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentGetPeerLimit` (fn, libtransmission) | libtransmission/src/torrent.rs:7142 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_torrentSetTrackerList` (fn, libtransmission) | libtransmission/src/torrent.rs:7429 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 6 (listed at DC-02) | |
| `tr_torrentGetTrackerList` (fn, libtransmission) | libtransmission/src/torrent.rs:7442 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentGetTrackerListToBuf` (fn, libtransmission) | libtransmission/src/torrent.rs:7454 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentGetBytesLeftToAllocate` (fn, libtransmission) | libtransmission/src/torrent.rs:7468 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_torrentFindFile` (fn, libtransmission) | libtransmission/src/torrent.rs:7716 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 10 (listed at DC-02) | |
| `tr_torrentFindFileToBuf` (fn, libtransmission) | libtransmission/src/torrent.rs:7730 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_torrentRenamePath` (fn, libtransmission) | libtransmission/src/torrent.rs:8215 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `tr_torrentSetFilePriorities` (fn, libtransmission) | libtransmission/src/torrent.rs:8241 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_torrentHasMetadata` (fn, libtransmission) | libtransmission/src/torrent.rs:8259 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `torrent_filename` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:78 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `metainfo` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:120 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 119 (listed at DC-02) | |
| `set_incomplete_dir` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:270 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorGetSourceFile` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:761 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorSetFilePriorities` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:774 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorSetFilesWanted` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:782 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorSetDeleteSource` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:790 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorSetPeerLimit` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:830 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorSetDownloadDir` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:838 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorSetIncompleteDir` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:846 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorGetPeerLimit` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:854 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_ctorGetPaused` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:878 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorGetDownloadDir` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:902 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ctorGetMetainfo` (fn, libtransmission) | libtransmission/src/torrent_ctor.rs:927 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `reserve` (fn, libtransmission) | libtransmission/src/torrent_files.rs:138 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 18 (listed at DC-02) | |
| `shrink_to_fit` (fn, libtransmission) | libtransmission/src/torrent_files.rs:148 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `clear` (fn, libtransmission) | libtransmission/src/torrent_files.rs:158 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 61 (listed at DC-02) | |
| `tr_torrent_files__FileFunc` (type, libtransmission) | libtransmission/src/torrent_files.rs:223 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `file_func_t` (type, libtransmission) | libtransmission/src/torrent_files.rs:458 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `BUG55C_TORRENT_FILES_API_DOC` (const, libtransmission) | libtransmission/src/torrent_files.rs:1244 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `use_metainfo_from_file` (fn, libtransmission) | libtransmission/src/torrent_magnet.rs:404 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_torrentGetMagnetLink` (fn, libtransmission) | libtransmission/src/torrent_magnet.rs:878 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_torrentGetMagnetLinkToBuf` (fn, libtransmission) | libtransmission/src/torrent_magnet.rs:889 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `empty` (fn, libtransmission) | libtransmission/src/torrent_metainfo.rs:44 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 107 (listed at DC-02) | |
| `make_filename__2` (fn, libtransmission) | libtransmission/src/torrent_metainfo.rs:403 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `fix_webseed_url` (fn, libtransmission) | libtransmission/src/torrent_metainfo.rs:512 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `get__3` (fn, libtransmission) | libtransmission/src/torrents.rs:79 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `contains` (fn, libtransmission) | libtransmission/src/torrents.rs:100 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 207 (listed at DC-02) | |
| `cbegin` (fn, libtransmission) | libtransmission/src/torrents.rs:112 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `begin` (fn, libtransmission) | libtransmission/src/torrents.rs:120 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 246 (listed at DC-02) | |
| `begin__2` (fn, libtransmission) | libtransmission/src/torrents.rs:128 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `cend` (fn, libtransmission) | libtransmission/src/torrents.rs:137 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `end` (fn, libtransmission) | libtransmission/src/torrents.rs:146 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 355 (listed at DC-02) | |
| `end__2` (fn, libtransmission) | libtransmission/src/torrents.rs:155 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 13 (listed at DC-02) | |
| `empty` (fn, libtransmission) | libtransmission/src/torrents.rs:173 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 107 (listed at DC-02) | |
| `tr_torrents__Key` (trait, libtransmission) | libtransmission/src/torrents.rs:265 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `new__2` (fn, libtransmission) | libtransmission/src/tr_arc4.rs:50 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 515 (listed at DC-02) | |
| `push_back` (fn, libtransmission) | libtransmission/src/tr_buffer.rs:584 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 8 (listed at DC-02) | |
| `add_uint16` (fn, libtransmission) | libtransmission/src/tr_buffer.rs:595 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 8 (listed at DC-02) | |
| `add_uint16_n` (fn, libtransmission) | libtransmission/src/tr_buffer.rs:599 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `add_uint32_n` (fn, libtransmission) | libtransmission/src/tr_buffer.rs:607 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `add_uint64_n` (fn, libtransmission) | libtransmission/src/tr_buffer.rs:615 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `new__2` (fn, libtransmission) | libtransmission/src/tr_buffer.rs:692 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 515 (listed at DC-02) | |
| `tr_getopt_ptr` (fn, libtransmission) | libtransmission/src/tr_getopt.rs:453 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_popcnt__unsigned_T` (type, libtransmission) | libtransmission/src/tr_popcount.rs:55 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `count` (fn, libtransmission) | libtransmission/src/tr_popcount.rs:69 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 227 (listed at DC-02) | |
| `tr_popcnt` (struct, libtransmission) | libtransmission/src/tr_popcount.rs:168 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `new_move` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:90 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `operator_move_assign` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:104 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `begin` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:133 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 246 (listed at DC-02) | |
| `end` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:144 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 355 (listed at DC-02) | |
| `begin__2` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:155 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `end__2` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:166 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 13 (listed at DC-02) | |
| `at` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:178 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 176 (listed at DC-02) | |
| `at__2` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:191 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 8 (listed at DC-02) | |
| `operator_index` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:204 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 9 (listed at DC-02) | |
| `operator_index__2` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:217 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `ends_with` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:300 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 24 (listed at DC-02) | |
| `ends_with__2` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:313 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 7 (listed at DC-02) | |
| `ends_with__3` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:327 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 7 (listed at DC-02) | |
| `starts_with` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:339 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 73 (listed at DC-02) | |
| `starts_with__2` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:350 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 7 (listed at DC-02) | |
| `starts_with__3` (fn, libtransmission) | libtransmission/src/tr_strbuf.rs:362 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 7 (listed at DC-02) | |
| `TR_CONFIG_DIR_NAME` (const, libtransmission) | libtransmission/src/transmission.rs:211 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `TR_DEFAULT_RPC_PORT_STR` (const, libtransmission) | libtransmission/src/transmission.rs:235 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `TR_DEFAULT_PEER_PORT_STR` (const, libtransmission) | libtransmission/src/transmission.rs:241 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `TR_DEFAULT_PEER_SOCKET_TOS_STR` (const, libtransmission) | libtransmission/src/transmission.rs:245 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `TR_DEFAULT_PEER_LIMIT_GLOBAL_STR` (const, libtransmission) | libtransmission/src/transmission.rs:247 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `TR_DEFAULT_PEER_LIMIT_TORRENT_STR` (const, libtransmission) | libtransmission/src/transmission.rs:251 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `TrHttpServerDefaultBasePath` (const, libtransmission) | libtransmission/src/transmission.rs:258 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `TrHttpServerRpcRelativePath` (const, libtransmission) | libtransmission/src/transmission.rs:260 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `TrHttpServerWebRelativePath` (const, libtransmission) | libtransmission/src/transmission.rs:262 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_altSpeedFunc` (type, libtransmission) | libtransmission/src/transmission.rs:820 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_torrent_completeness_func` (type, libtransmission) | libtransmission/src/transmission.rs:1589 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_session_ratio_limit_hit_func` (type, libtransmission) | libtransmission/src/transmission.rs:1592 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_session_idle_limit_hit_func` (type, libtransmission) | libtransmission/src/transmission.rs:1595 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_session_metadata_func` (type, libtransmission) | libtransmission/src/transmission.rs:1614 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_webseed_view` (struct, libtransmission) | libtransmission/src/transmission.rs:2071 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/transmission.rs:2077 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `tr_torrent_view` (struct, libtransmission) | libtransmission/src/transmission.rs:2133 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/transmission.rs:2147 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `tr_strv_to_buf_slice` (fn, libtransmission) | libtransmission/src/utils.rs:914 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_strv_to_buf` (fn, libtransmission) | libtransmission/src/utils.rs:933 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_htonll` (fn, libtransmission) | libtransmission/src/utils.rs:1589 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_ntohll` (fn, libtransmission) | libtransmission/src/utils.rs:1620 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `EventBaseDeleter` (struct, libtransmission) | libtransmission/src/utils_ev.rs:40 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `evbase_unique_ptr` (type, libtransmission) | libtransmission/src/utils_ev.rs:44 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 13 (listed at DC-02) | |
| `EventDeleter` (struct, libtransmission) | libtransmission/src/utils_ev.rs:51 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `event_unique_ptr` (type, libtransmission) | libtransmission/src/utils_ev.rs:55 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `EvFree` (trait, libtransmission) | libtransmission/src/utils_ev.rs:70 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (cannot find trait `EvFree` in this scope), not a candidate yet | 0 (rustc), but deletion broke the build | none | |
| `EvOwned` (struct, libtransmission) | libtransmission/src/utils_ev.rs:98 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/utils_ev.rs:107 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `get` (fn, libtransmission) | libtransmission/src/utils_ev.rs:110 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 535 (listed at DC-02) | |
| `reset` (fn, libtransmission) | libtransmission/src/utils_ev.rs:119 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `clear` (fn, libtransmission) | libtransmission/src/utils_ev.rs:125 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 61 (listed at DC-02) | |
| `free_old` (fn, libtransmission) | libtransmission/src/utils_ev.rs:128 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `free_old` found for struct `), not a candidate yet | 0 (rustc), but deletion broke the build | none | |
| `operator_call` (fn, libtransmission) | libtransmission/src/utils_ev.rs:172 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no method named `operator_call` found for struct `evhelpers::EventDele), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 19 (listed at DC-02) | |
| `operator_call` (fn, libtransmission) | libtransmission/src/utils_ev.rs:188 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no method named `operator_call` found for struct `evhelpers::EventDele), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 19 (listed at DC-02) | |
| `display_name__2` (fn, libtransmission) | libtransmission/src/values.rs:93 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 24 (listed at DC-02) | |
| `Config` (struct, libtransmission) | libtransmission/src/values.rs:149 | rustc dead_code, non-test build, pub->pub(crate); not auto-probed (struct) | 0 (rustc) | none | |
| `Value__Units` (type, libtransmission) | libtransmission/src/values.rs:153 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 13 (listed at DC-02) | |
| `operator_add_assign` (fn, libtransmission) | libtransmission/src/values.rs:303 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_mul_assign` (fn, libtransmission) | libtransmission/src/values.rs:310 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_div_assign` (fn, libtransmission) | libtransmission/src/values.rs:317 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `VectorIndex` (const, libtransmission) | libtransmission/src/variant.rs:77 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `MapIndex` (const, libtransmission) | libtransmission/src/variant.rs:78 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `begin` (fn, libtransmission) | libtransmission/src/variant.rs:117 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 246 (listed at DC-02) | |
| `begin__2` (fn, libtransmission) | libtransmission/src/variant.rs:125 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `cbegin` (fn, libtransmission) | libtransmission/src/variant.rs:137 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `cend` (fn, libtransmission) | libtransmission/src/variant.rs:167 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `operator_index` (fn, libtransmission) | libtransmission/src/variant.rs:329 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 9 (listed at DC-02) | |
| `iter_mut` (fn, libtransmission) | libtransmission/src/variant.rs:459 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 25 (listed at DC-02) | |
| `as_bytes` (fn, libtransmission) | libtransmission/src/variant.rs:777 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 287 (listed at DC-02) | |
| `as_int` (fn, libtransmission) | libtransmission/src/variant.rs:780 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `as_bool` (fn, libtransmission) | libtransmission/src/variant.rs:783 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `as_real` (fn, libtransmission) | libtransmission/src/variant.rs:786 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_variant__VisitorMut` (trait, libtransmission) | libtransmission/src/variant.rs:977 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `visit` (fn, libtransmission) | libtransmission/src/variant.rs:1002 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `end_offset` (fn, libtransmission) | libtransmission/src/variant.rs:1319 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `clone` (fn, libtransmission) | libtransmission/src/variant.rs:1702 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 780 (listed at DC-02) | |
| `tr_variantGetInt` (fn, libtransmission) | libtransmission/src/variant.rs:1851 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_variantGetRaw` (fn, libtransmission) | libtransmission/src/variant.rs:1876 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_variantGetRaw__2` (fn, libtransmission) | libtransmission/src/variant.rs:1898 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_variantGetBool` (fn, libtransmission) | libtransmission/src/variant.rs:1904 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_variantGetReal` (fn, libtransmission) | libtransmission/src/variant.rs:1912 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_variantDictFindBool` (fn, libtransmission) | libtransmission/src/variant.rs:1936 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_variantDictFindReal` (fn, libtransmission) | libtransmission/src/variant.rs:1945 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_variantDictFindRaw` (fn, libtransmission) | libtransmission/src/variant.rs:2000 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_variantDictFindRaw__2` (fn, libtransmission) | libtransmission/src/variant.rs:2009 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_variantListReserve` (fn, libtransmission) | libtransmission/src/variant.rs:2037 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_variantDictReserve` (fn, libtransmission) | libtransmission/src/variant.rs:2063 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 2 (listed at DC-02) | |
| `tr_variantListAdd` (fn, libtransmission) | libtransmission/src/variant.rs:2082 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_variantListAddInt` (fn, libtransmission) | libtransmission/src/variant.rs:2088 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_variantListAddReal` (fn, libtransmission) | libtransmission/src/variant.rs:2096 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_variantListAddBool` (fn, libtransmission) | libtransmission/src/variant.rs:2104 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_variantListAddStrView` (fn, libtransmission) | libtransmission/src/variant.rs:2121 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_variantListAddRaw` (fn, libtransmission) | libtransmission/src/variant.rs:2130 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 3 (listed at DC-02) | |
| `tr_variantListAddDict` (fn, libtransmission) | libtransmission/src/variant.rs:2146 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_variantDictAddKey` (fn, libtransmission) | libtransmission/src/variant.rs:2153 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `tr_variantDictAdd` (fn, libtransmission) | libtransmission/src/variant.rs:2168 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_variantDictAddReal` (fn, libtransmission) | libtransmission/src/variant.rs:2191 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `FmtOutputStream__Ch` (type, libtransmission) | libtransmission/src/variant_json.rs:550 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `operator_lt` (fn, libtransmission) | libtransmission/src/verify.rs:148 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `VCS_REVISION` (const, libtransmission) | libtransmission/src/version.rs:12 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `VCS_REVISION_NUM` (const, libtransmission) | libtransmission/src/version.rs:14 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `VERSION_STRING_INFOPLIST` (const, libtransmission) | libtransmission/src/version.rs:26 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `BUILD_STRING_INFOPLIST` (const, libtransmission) | libtransmission/src/version.rs:29 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `MAJOR_VERSION` (const, libtransmission) | libtransmission/src/version.rs:31 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `MINOR_VERSION` (const, libtransmission) | libtransmission/src/version.rs:33 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `PATCH_VERSION` (const, libtransmission) | libtransmission/src/version.rs:35 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `TR_STABLE_RELEASE` (const, libtransmission) | libtransmission/src/version.rs:44 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `set_generic_rescan_interval` (fn, libtransmission) | libtransmission/src/watchdir.rs:82 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `setTimeoutDuration` (fn, libtransmission) | libtransmission/src/watchdir_base.rs:128 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `retryDuration` (fn, libtransmission) | libtransmission/src/watchdir_base.rs:138 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `new` (fn, libtransmission) | libtransmission/src/web_utils.rs:89 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `tr_addressIsIP` (fn, libtransmission) | libtransmission/src/web_utils.rs:253 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
| `tr_urlIsValidTracker` (fn, libtransmission) | libtransmission/src/web_utils.rs:916 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 1 (listed at DC-02) | |
| `scheme_bytes` (fn, libtransmission) | libtransmission/src/web_utils.rs:956 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `host_bytes` (fn, libtransmission) | libtransmission/src/web_utils.rs:959 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `sitename_bytes` (fn, libtransmission) | libtransmission/src/web_utils.rs:962 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `path_bytes` (fn, libtransmission) | libtransmission/src/web_utils.rs:965 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 11 (listed at DC-02) | |
| `query_bytes` (fn, libtransmission) | libtransmission/src/web_utils.rs:968 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 5 (listed at DC-02) | |
| `fragment_bytes` (fn, libtransmission) | libtransmission/src/web_utils.rs:971 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | test refs: 4 (listed at DC-02) | |
| `base` (fn, libtransmission) | libtransmission/src/webseed.rs:54 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `base` is not a member of trait `tr_webseed__virtual`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 1081 (listed at DC-02) | |
| `base_mut` (fn, libtransmission) | libtransmission/src/webseed.rs:55 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `base_mut` is not a member of trait `tr_webseed__virtual`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3 (listed at DC-02) | |
| `get_view` (fn, libtransmission) | libtransmission/src/webseed.rs:56 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `get_view` is not a member of trait `tr_webseed__virtual`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 1 (listed at DC-02) | |
| `new` (fn, libtransmission) | libtransmission/src/webseed.rs:73 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no associated function or constant named `new` found for struct `tr_to), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 3155 (listed at DC-02) | |
| `is_empty` (fn, libtransmission) | libtransmission/src/webseed.rs:191 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (no method named `is_empty` found for struct `TaskSlab` in the current ), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 144 (listed at DC-02) | |
| `get_view` (fn, libtransmission) | libtransmission/src/webseed.rs:440 | rustc dead_code, non-test build, pub->pub(crate); deletion check FAILED (method `get_view` is not a member of trait `tr_webseed__virtual`), not a candidate yet | 0 (rustc), but deletion broke the build | test refs: 1 (listed at DC-02) | |
| `compareSecondField` (fn, utils) | utils/src/show.rs:363 | rustc dead_code, non-test build, pub->pub(crate); deletion check: confirmed | 0 (rustc) | none | |
