# TT5i-5 notes: session-test.cc part .02 (upstream 288-484)

Output: crates/libtransmission/parts/session_test.cc.02.rs.part (197 `//|` lines, no `//@`).
Check: `line-check --upstream upstream` OK on scaffold(1-287) + this part (484 lines, 1 section). No cargo run.

## Counts (upstream range vs Rust part)
- TEST_F: upstream 9 (getDefaultSettingsIncludesSubmodules, honorsSettings, savesSettings, loadTorrentsThenMagnets, doesNotOwnAConfigDirAnotherSessionHolds, doesNotWriteToAConfigDirAnotherSessionHolds, releasesTheConfigDirWhenItCloses, claimsAConfigDirItHadToCreate, startsOnAConfigDirItCannotLock); Rust 9. With part .01 (3 TEST_F) that gives 12.
- EXPECT_TRUE 6/6, EXPECT_FALSE 10/10, EXPECT_EQ 2/2.
- ASSERT_TRUE 5 upstream -> 8 Rust: +3 from `ASSERT_NE(settings_map, nullptr)` (R4.10: `ASSERT_TRUE!(p.is_some())`). ASSERT_NE 4 -> 1 (the one on `tor`, raw pointer). Total ASSERT 9/9.
- ADD_FAILURE 3/3, GTEST_SKIP 1/1.
- unsafe 13, `// SAFETY:` 13.

## Deviations
- DEV session_test.050 (fmt::format in GTEST_SKIP, session-test.cc:368), own-line tag above the Rust line. Rust line is 140 of this part; the assembled line is unknown until part .01 exists: build-fix to fix (CORRECTION row if it differs).
- No `[deviation: test]` tags. `DISABLED_` tests: none in this range.

## Signatures used (Rust definition)
- tr_sessionGetDefaultSettings() -> tr_variant: session.rs:4589; tr_sessionGetSettings(&tr_session): session.rs:4626; tr_sessionSaveSettings(&tr_session, *const c_char, &tr_variant): session.rs:4688
- tr_sessionInit(&[u8], bool, &tr_variant) -> *mut tr_session: session.rs:4786; tr_sessionClose(*mut, usize): session.rs:6578 (upstream default 15, transmission.h:258; the 1-arg call is written `tr_sessionClose(session, 15)`, R4.12)
- tr_sessionConfigDirIsContended(*const): session.rs:5647; tr_sessionLoadTorrents(*mut, *mut tr_ctor) -> usize: session.rs:6783
- tr_sessionSetPeerPortRandomOnStart: session.rs:5795; tr_sessionUseAltSpeedTime(*mut,bool): session.rs:6144; tr_sessionUsesAltSpeedTime(*const): session.rs:6156; tr_sessionSetRPCEnabled: session.rs:7325; tr_sessionIsRPCEnabled: session.rs:7337
- tr_session::isPortRandom(&self): session.rs:3038; configDirLockStatus(&self) -> tr_config_dir_lock__Status: session.rs:2019; torrents(&mut self) -> &mut tr_torrents: session.rs:1944; torrentDir(&self) -> &Vec<u8>: session.rs:2054
- tr_ctorNew(*mut tr_session) -> *mut tr_ctor: torrent_ctor.rs:699; tr_ctorFree: torrent_ctor.rs:707; tr_ctor::set_paused(&mut self, tr_ctorMode, bool): torrent_ctor.rs:315; TR_FORCE: transmission.rs:1105
- tr_torrents::get(&self, id) -> *mut tr_torrent: torrents.rs:63; tr_torrent::has_metainfo(&self): torrent.rs:690
- tr_file_read(&[u8], &mut Vec<u8>, Option<&mut tr_error>) -> bool: utils.rs:650 (upstream default error = nullptr written `None`)
- tr_sys_path_get_info(&[u8], i32, Option<&mut tr_error>): file_posix.rs:230 (upstream std::string_view overload; `char const*` args via cstr_to_sv)
- tr_sys_dir_create__2<T: HasCStr>(&T, i32, i32, Option<&mut tr_error>) -> bool: file.rs:626 (T const& overload; `tr_sys_dir_create(dir, ...)` with std::string)
- tr_sys_path_copy(*const c_char, *const c_char, Option<&mut tr_error>) -> bool: file_posix.rs:540
- tr_pathbuf = tr_strbuf<u8, 4096>: tr_strbuf.rs:721; `tr_pathbuf::new__2((a, b))` tuple form: tr_strbuf.rs:128; `c_str()` *const u8: tr_strbuf.rs:280
- tr_error::new(): error.rs:28; code(): error.rs:51; message() -> &[u8]: error.rs:61
- tr_config_dir_lock__Status::Unavailable (config_dir_lock.rs; used as in config_dir_lock_test.rs:62)
- depthFirstWalk(*const c_char, &mut dyn FnMut(*const c_char)): test_fixtures.rs:88 (qualifier `libtransmission::test::` dropped)
- SessionTest fields/methods: session_ (pub(crate)), closeSession(&mut self) test_fixtures.rs:1036, quietSettings(&self) test_fixtures.rs:1014, sandboxDir via this.base (SandboxedTest, test_fixtures.rs:383)
- shim: c_str(&[u8]) -> CStrTemp (shim/strings.rs:128), cstr_to_sv, B(&[u8]) (shim/strings.rs:21), bformat! (shim/strings.rs:74), GTEST_SKIP! (shim/gtest.rs:560), ADD_FAILURE! (shim/gtest.rs:545), tr_quark = usize (quark.rs:25)

## Translation choices (for review)
- `static auto constexpr X = LIBTRANSMISSION_TEST_ASSETS_DIR "/..."` -> `let X = format!("{}/...", LIBTRANSMISSION_TEST_ASSETS_DIR);` (§9.6, same as torrents_test part).
- std::map<std::string, std::string> -> std::collections::BTreeMap<Vec<u8>, Vec<u8>> (fully qualified; no use line needed). find/end -> get_key_value/is_none, it->second -> it.unwrap().1 (strings-containers.md:53); count(k)==0 -> contains_key(k) as usize == 0 (:57); try_emplace -> match m.entry (:55); std::data/size(contents) -> contents.clone().
- std::vector<char> -> Vec::<u8>::new(). Initializer-list range-for -> `.iter().copied()`.
- `a + "/x"` (std::string) -> `[a, b"/x".to_vec()].concat()` (R4.15).
- `[&out]` lambda passed inline to depthFirstWalk -> closure head written on the call's `{` line (`depthFirstWalk(c_str(dir).as_ptr(), &mut |path: *const std::ffi::c_char| {`), the call's closing `});` after `//| });`.
- Anonymous namespace (95-96, 124) tagged `[no-equivalent: anonymous namespace; items are private]`; items are module-level, no pub. Flattened `namespace libtransmission::test` close (197) tagged `namespace flattened`.
- C types written as `std::ffi::c_char` (not `use`) so this part does not depend on part .01 use lines.
- Unused TEST_F param: `|_this|` only for getDefaultSettingsIncludesSubmodules (D-127 (c)).

## For the build-fix (reconcile with part .01)
1. Part .01 must not define `configDirIsContended`, `snapshotDir` (anonymous-namespace functions defined here) or the `TEST_F` names above.
2. Names used from part .01's header: `depthFirstWalk` is referenced bare (needs the test_fixtures import part .01 writes, `use super::test_fixtures::*;`); no other part .01 name is required.
3. DEV session_test.050 line 140 is part-relative; set to the assembled line.
4. Not compiled: possible compile issues to check in build-fix: `tr_pathbuf::new__2((torrent_dir, &sv!(..)))` element types; `c_str(..).as_ptr()` temporaries in `if` conditions; `B(path)` with `&Vec<u8>`; `tr_sessionSaveSettings(unsafe { &*session }, ...)`.
