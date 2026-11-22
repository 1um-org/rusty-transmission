# RW-01 test changes (unit record, GT)

Every changed line of an existing test or test fixture, line numbers at d88ae31f (strbuf_test.rs: at 439cfad7, the goldens commit). Same assertions; only the call shapes of removed non-test-only APIs change (design §2, §4.3). No test removed, no test-only function removed (MF-2). Generated from `git diff -U0`.
Part 2 lines (files other than strbuf_test.rs): 187.

## crates/libtransmission/src/tests/a44_ub_regress.rs

- a44_ub_regress.rs:63: `tr_sha1_to_string(&h1).operator_string_view(),` -> `tr_sha1_to_string(&h1).sv(),`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- a44_ub_regress.rs:68: `tr_sha256_to_string(&h2).operator_string_view(),` -> `tr_sha256_to_string(&h2).sv(),`. Reason: sv: removed `operator_string_view()` -> `sv()`.

## crates/libtransmission/src/tests/announce_list_test.rs

- announce_list_test.rs:680: `let test_file = tr_pathbuf::new__2((&sandbox, &sv!("transmission-announce-list-test.torrent")));` -> `let test_file = tr_pathbuf::from_parts(&[&sandbox, sv!("transmission-announce-list-test.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.

## crates/libtransmission/src/tests/blocklist_test.rs

- blocklist_test.rs:93: `let path = tr_pathbuf::new__2((unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")));` -> `let path = tr_pathbuf::from_parts(&[unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- blocklist_test.rs:174: `let path = tr_pathbuf::new__2((unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")));` -> `let path = tr_pathbuf::from_parts(&[unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- blocklist_test.rs:233: `let path = tr_pathbuf::new__2((unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")));` -> `let path = tr_pathbuf::from_parts(&[unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- blocklist_test.rs:249: `tr_pathbuf::new__2((&this.base.base.sandboxDir(), sv!("/"), name)).sv().to_vec()` -> `tr_pathbuf::from_parts(&[&this.base.base.sandboxDir(), sv!("/"), name]).sv().to_vec()`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.

## crates/libtransmission/src/tests/bug36_regress.rs

- bug36_regress.rs:178: `let filename = tr_pathbuf::new__2((&link.as_os_str().as_bytes(),));` -> `let filename = tr_pathbuf::from_parts(&[&link.as_os_str().as_bytes()]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.

## crates/libtransmission/src/tests/copy_test.rs

- copy_test.rs:50: `let path1 = tr_pathbuf::new__2((&self.base.sandboxDir(), &b'/', &cs(filename1)));` -> `let path1 = tr_pathbuf::from_parts(&[&self.base.sandboxDir(), b"/", cs(filename1).to_bytes()]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`; `&CStr` part -> `.to_bytes()` (parts are &[u8]).
- copy_test.rs:63: `let path2 = tr_pathbuf::new__2((&self.base.sandboxDir(), &b'/', &cs(filename2)));` -> `let path2 = tr_pathbuf::from_parts(&[&self.base.sandboxDir(), b"/", cs(filename2).to_bytes()]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`; `&CStr` part -> `.to_bytes()` (parts are &[u8]).
- copy_test.rs:69: `EXPECT_TRUE!(tr_sys_path_copy(path1.c_str() as *const c_char, path2.c_str() as *const c_char, Some(&mut error)));` -> `EXPECT_TRUE!(tr_sys_path_copy(path1.c_str().as_ptr(), path2.c_str().as_ptr(), Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).

## crates/libtransmission/src/tests/crypto_test.rs

- crypto_test.rs:212: `EXPECT_EQ!(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"), tr_sha1_to_string(&hash3).operator_string_view());` -> `EXPECT_EQ!(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"), tr_sha1_to_string(&hash3).sv());`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- crypto_test.rs:218: `EXPECT_EQ!(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"), tr_sha1_to_string(&hash4).operator_string_view());` -> `EXPECT_EQ!(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"), tr_sha1_to_string(&hash4).sv());`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- crypto_test.rs:224: `EXPECT_EQ!(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"), tr_sha1_to_string(&hash5).operator_string_view());` -> `EXPECT_EQ!(sv!("a94a8fe5ccb19ba61c4c0873d391e987982fbbd3"), tr_sha1_to_string(&hash5).sv());`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- crypto_test.rs:334: `EXPECT_EQ!(baseline, tr_sha1_to_string(&lc.unwrap()).operator_string_view());` -> `EXPECT_EQ!(baseline, tr_sha1_to_string(&lc.unwrap()).sv());`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- crypto_test.rs:379: `EXPECT_EQ!(baseline, tr_sha256_to_string(&lc.unwrap()).operator_string_view());` -> `EXPECT_EQ!(baseline, tr_sha256_to_string(&lc.unwrap()).sv());`. Reason: sv: removed `operator_string_view()` -> `sv()`.

## crates/libtransmission/src/tests/dht_test.rs

- dht_test.rs:1163: `std::fs::write(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(tr_pathbuf::new__2((this.base.sandboxDir(), b"/dht.bootstrap")).sv()), b"91.121.74.286881` -> `std::fs::write(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(tr_pathbuf::from_parts(&[&this.base.sandboxDir(), b"/dht.bootstrap"]).sv()), b"91.121.74.286881`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; Vec part -> `&Vec` (deref-coerces to &[u8]).
- dht_test.rs:1342: `std::fs::write(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(tr_pathbuf::new__2((this.base.sandboxDir(), b"/dht.bootstrap")).sv()), format!("{} {}\n", B(BootstrapNodeName), BootstrapNodePort.host()).as_bytes()).unwrap();` -> `std::fs::write(<std::ffi::OsStr as std::os::unix::ffi::OsStrExt>::from_bytes(tr_pathbuf::from_parts(&[&this.base.sandboxDir(), b"/dht.bootstrap"]).sv()), format!("{} {}\n", B(BootstrapNodeName), BootstrapNodePort.host()).as_bytes()).unwrap();`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; Vec part -> `&Vec` (deref-coerces to &[u8]).

## crates/libtransmission/src/tests/file_test.rs

- file_test.rs:100: `let mut test_dir = tr_pathbuf::new__2((unsafe { &*self.base.session_ }.configDir(), &b'/', child_name));` -> `let mut test_dir = tr_pathbuf::from_parts(&[unsafe { &*self.base.session_ }.configDir(), b"/", child_name]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- file_test.rs:403: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:405: `let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));` -> `let path2 = tr_pathbuf::from_parts(&[&test_dir, sv!("/b")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:471: `if FileTest::createSymlink(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, false) {` -> `if FileTest::createSymlink(path1.c_str().as_ptr(), path2.c_str().as_ptr(), false) {`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:528: `EXPECT_TRUE!(FileTest::createSymlink(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, true));` -> `EXPECT_TRUE!(FileTest::createSymlink(path1.c_str().as_ptr(), path2.c_str().as_ptr(), true));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:571: `let path = tr_pathbuf::new__2((&test_dir, sv!("/a.txt")));` -> `let path = tr_pathbuf::from_parts(&[&test_dir, sv!("/a.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:582: `let mut fd = tr_sys_file_open(path.operator_auto() as *const c_char, TR_SYS_FILE_READ.0 as i32, 0, None);` -> `let mut fd = tr_sys_file_open(path.c_str().as_ptr(), TR_SYS_FILE_READ.0 as i32, 0, None);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:624: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:626: `let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));` -> `let path2 = tr_pathbuf::from_parts(&[&test_dir, sv!("/b")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:660: `if FileTest::createSymlink(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, false) {` -> `if FileTest::createSymlink(path1.c_str().as_ptr(), path2.c_str().as_ptr(), false) {`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:684: `EXPECT_TRUE!(FileTest::createSymlink(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, true));` -> `EXPECT_TRUE!(FileTest::createSymlink(path1.c_str().as_ptr(), path2.c_str().as_ptr(), true));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:774: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:776: `let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));` -> `let path2 = tr_pathbuf::from_parts(&[&test_dir, sv!("/b")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:778: `let mut path3 = tr_pathbuf::new__2((&path2, sv!("/c")));` -> `let mut path3 = tr_pathbuf::from_parts(&[&path2, sv!("/c")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:857: `if FileTest::createSymlink(path1.operator_auto() as *const c_char, c".".as_ptr() as *const c_char, true) {` -> `if FileTest::createSymlink(path1.c_str().as_ptr(), c".".as_ptr() as *const c_char, true) {`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:860: `EXPECT_TRUE!(tr_sys_path_is_same(path1.operator_auto() as *const c_char, test_dir.c_str() as *const c_char, Some(&mut error)));` -> `EXPECT_TRUE!(tr_sys_path_is_same(path1.c_str().as_ptr(), test_dir.c_str().as_ptr(), Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:864: `EXPECT_TRUE!(tr_sys_path_is_same(test_dir.c_str() as *const c_char, path1.operator_auto() as *const c_char, Some(&mut error)));` -> `EXPECT_TRUE!(tr_sys_path_is_same(test_dir.c_str().as_ptr(), path1.c_str().as_ptr(), Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:880: `FileTest::createSymlink(path2.operator_auto() as *const c_char, c"..".as_ptr() as *const c_char, true);` -> `FileTest::createSymlink(path2.c_str().as_ptr(), c"..".as_ptr() as *const c_char, true);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:895: `FileTest::createSymlink(path2.operator_auto() as *const c_char, c".".as_ptr() as *const c_char, true);` -> `FileTest::createSymlink(path2.c_str().as_ptr(), c".".as_ptr() as *const c_char, true);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:918: `FileTest::createSymlink(path3.operator_auto() as *const c_char, c"..".as_ptr() as *const c_char, true);` -> `FileTest::createSymlink(path3.c_str().as_ptr(), c"..".as_ptr() as *const c_char, true);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:944: `FileTest::createSymlink(path3.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, false);` -> `FileTest::createSymlink(path3.c_str().as_ptr(), path1.c_str().as_ptr(), false);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:958: `FileTest::createSymlink(path1.operator_auto() as *const c_char, c"missing".as_ptr() as *const c_char, false);` -> `FileTest::createSymlink(path1.c_str().as_ptr(), c"missing".as_ptr() as *const c_char, false);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:962: `FileTest::createSymlink(path3.operator_auto() as *const c_char, c"missing".as_ptr() as *const c_char, false);` -> `FileTest::createSymlink(path3.c_str().as_ptr(), c"missing".as_ptr() as *const c_char, false);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:977: `FileTest::createSymlink(path3.c_str() as *const c_char, [sv!(".."), NATIVE_PATH_SEP, sv!("missing"), sv!("\0")].concat().as_ptr() as *const c_char, false);` -> `FileTest::createSymlink(path3.c_str().as_ptr(), [sv!(".."), NATIVE_PATH_SEP, sv!("missing"), sv!("\0")].concat().as_ptr() as *const c_char, false);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1016: `path3.assign((&test_dir, sv!("/c")));` -> `path3.assign(&[&test_dir, sv!("/c")]);`. Reason: assign: tuple -> `assign(&[..])`.
- file_test.rs:1023: `if FileTest::createHardlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char) {` -> `if FileTest::createHardlink(path2.c_str().as_ptr(), path1.c_str().as_ptr()) {`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1032: `FileTest::createHardlink(path3.operator_auto() as *const c_char, path2.operator_auto() as *const c_char);` -> `FileTest::createHardlink(path3.c_str().as_ptr(), path2.c_str().as_ptr());`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1057: `FileTest::createHardlink(path2.operator_auto() as *const c_char, path3.operator_auto() as *const c_char);` -> `FileTest::createHardlink(path2.c_str().as_ptr(), path3.c_str().as_ptr());`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1085: `if FileTest::createSymlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, false) && FileTest::createHardlink(path3.operator_auto() as *const c_char, path1.operator_auto() as *const c_char) {` -> `if FileTest::createSymlink(path2.c_str().as_ptr(), path1.c_str().as_ptr(), false) && FileTest::createHardlink(path3.c_str().as_ptr(), path1.c_str().as_ptr()) {`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1122: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1124: `let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));` -> `let path2 = tr_pathbuf::from_parts(&[&test_dir, sv!("/b")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1131: `if FileTest::createSymlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, false) {` -> `if FileTest::createSymlink(path2.c_str().as_ptr(), path1.c_str().as_ptr(), false) {`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1147: `EXPECT_TRUE!(FileTest::createSymlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, true));` -> `EXPECT_TRUE!(FileTest::createSymlink(path2.c_str().as_ptr(), path1.c_str().as_ptr(), true));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1392: `let mut path = tr_pathbuf::new__2((input,));` -> `let mut path = tr_pathbuf::from_parts(&[input]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1411: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1413: `let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));` -> `let path2 = tr_pathbuf::from_parts(&[&test_dir, sv!("/b")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1415: `let mut path3 = tr_pathbuf::new__2((&path2, sv!("/c")));` -> `let mut path3 = tr_pathbuf::from_parts(&[&path2, sv!("/c")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1502: `path3.assign((&test_dir, sv!("/c")));` -> `path3.assign(&[&test_dir, sv!("/c")]);`. Reason: assign: tuple -> `assign(&[..])`.
- file_test.rs:1506: `if FileTest::createSymlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char, false) {` -> `if FileTest::createSymlink(path2.c_str().as_ptr(), path1.c_str().as_ptr(), false) {`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1543: `if FileTest::createHardlink(path2.operator_auto() as *const c_char, path1.operator_auto() as *const c_char) {` -> `if FileTest::createHardlink(path2.c_str().as_ptr(), path1.c_str().as_ptr()) {`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1590: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1592: `let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));` -> `let path2 = tr_pathbuf::from_parts(&[&test_dir, sv!("/b")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1594: `let path3 = tr_pathbuf::new__2((&path2, sv!("/c")));` -> `let path3 = tr_pathbuf::from_parts(&[&path2, sv!("/c")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1686: `let mut buf = tr_pathbuf::new__2((input,));` -> `let mut buf = tr_pathbuf::from_parts(&[input]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1703: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a.txt")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1705: `let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b.txt")));` -> `let path2 = tr_pathbuf::from_parts(&[&test_dir, sv!("/b.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1713: `EXPECT_FALSE!(tr_sys_path_copy(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, Some(&mut error)));` -> `EXPECT_FALSE!(tr_sys_path_copy(path1.c_str().as_ptr(), path2.c_str().as_ptr(), Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1726: `EXPECT_FALSE!(tr_sys_path_copy(path1.operator_auto() as *const c_char, test_dir.operator_auto() as *const c_char, Some(&mut error)));` -> `EXPECT_FALSE!(tr_sys_path_copy(path1.c_str().as_ptr(), test_dir.c_str().as_ptr(), Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1736: `EXPECT_FALSE!(tr_sys_path_copy(path1.operator_auto() as *const c_char, test_dir.operator_auto() as *const c_char, Some(&mut error)));` -> `EXPECT_FALSE!(tr_sys_path_copy(path1.c_str().as_ptr(), test_dir.c_str().as_ptr(), Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1746: `EXPECT_TRUE!(tr_sys_path_copy(path1.operator_auto() as *const c_char, path2.operator_auto() as *const c_char, Some(&mut error)));` -> `EXPECT_TRUE!(tr_sys_path_copy(path1.c_str().as_ptr(), path2.c_str().as_ptr(), Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1760: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1766: `EXPECT_EQ!(TR_BAD_SYS_FILE, tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_READ.0 as i32, 0o600, Some(&mut error)));` -> `EXPECT_EQ!(TR_BAD_SYS_FILE, tr_sys_file_open(path1.c_str().as_ptr(), TR_SYS_FILE_READ.0 as i32, 0o600, Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1774: `EXPECT_EQ!(TR_BAD_SYS_FILE, tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_WRITE.0 as i32, 0o600, Some(&mut error)));` -> `EXPECT_EQ!(TR_BAD_SYS_FILE, tr_sys_file_open(path1.c_str().as_ptr(), TR_SYS_FILE_WRITE.0 as i32, 0o600, Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1794: `EXPECT_EQ!(TR_BAD_SYS_FILE, tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_WRITE.0 as i32, 0o600, Some(&mut error)));` -> `EXPECT_EQ!(TR_BAD_SYS_FILE, tr_sys_file_open(path1.c_str().as_ptr(), TR_SYS_FILE_WRITE.0 as i32, 0o600, Some(&mut error)));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1805: `let mut fd = tr_sys_file_open(path1.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o640, Some(&mut error));` -> `let mut fd = tr_sys_file_open(path1.c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o640, Some(&mut error));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1815: `EXPECT_TRUE!(FileTest::validatePermissions(path1.operator_auto() as *const c_char, 0o640));` -> `EXPECT_TRUE!(FileTest::validatePermissions(path1.c_str().as_ptr(), 0o640));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1821: `fd = tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_READ.0 as i32, 0o600, Some(&mut error));` -> `fd = tr_sys_file_open(path1.c_str().as_ptr(), TR_SYS_FILE_READ.0 as i32, 0o600, Some(&mut error));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1829: `fd = tr_sys_file_open(path1.operator_auto() as *const c_char, TR_SYS_FILE_WRITE.0 as i32, 0o600, Some(&mut error));` -> `fd = tr_sys_file_open(path1.c_str().as_ptr(), TR_SYS_FILE_WRITE.0 as i32, 0o600, Some(&mut error));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1852: `fd = tr_sys_file_open(path1.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o600, Some(&mut error));` -> `fd = tr_sys_file_open(path1.c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o600, Some(&mut error));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1890: `let path = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:1892: `let mut fd = tr_sys_file_open(path.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);` -> `let mut fd = tr_sys_file_open(path.c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1953: `fd = tr_sys_file_open(path.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);` -> `fd = tr_sys_file_open(path.c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:1974: `let ro_fd = tr_sys_file_open(path.operator_auto() as *const c_char, TR_SYS_FILE_READ.0 as i32, 0, None);` -> `let ro_fd = tr_sys_file_open(path.c_str().as_ptr(), TR_SYS_FILE_READ.0 as i32, 0, None);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:2006: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:2008: `let mut fd = tr_sys_file_open(path1.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);` -> `let mut fd = tr_sys_file_open(path1.c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:2055: `fd = tr_sys_file_open(path1.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);` -> `fd = tr_sys_file_open(path1.c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32), 0o600, None);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:2108: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:2110: `let path2 = tr_pathbuf::new__2((&path1, sv!("/b")));` -> `let path2 = tr_pathbuf::from_parts(&[&path1, sv!("/b")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:2122: `EXPECT_TRUE!(FileTest::validatePermissions(path1.operator_auto() as *const c_char, 0o700));` -> `EXPECT_TRUE!(FileTest::validatePermissions(path1.c_str().as_ptr(), 0o700));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:2166: `EXPECT_TRUE!(FileTest::validatePermissions(path1.operator_auto() as *const c_char, 0o751));` -> `EXPECT_TRUE!(FileTest::validatePermissions(path1.c_str().as_ptr(), 0o751));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:2168: `EXPECT_TRUE!(FileTest::validatePermissions(path2.operator_auto() as *const c_char, 0o751));` -> `EXPECT_TRUE!(FileTest::validatePermissions(path2.c_str().as_ptr(), 0o751));`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- file_test.rs:2196: `let mut path = tr_pathbuf::new__2((&test_dir, sv!("/test-XXXXXX")));` -> `let mut path = tr_pathbuf::from_parts(&[&test_dir, sv!("/test-XXXXXX")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:2200: `path.assign((&tmpl[..],));` -> `path.assign(&[&tmpl[..]]);`. Reason: assign: tuple -> `assign(&[..])`.
- file_test.rs:2208: `path.assign((&test_dir, sv!("/path-does-not-exist/test-XXXXXX")));` -> `path.assign(&[&test_dir, sv!("/path-does-not-exist/test-XXXXXX")]);`. Reason: assign: tuple -> `assign(&[..])`.
- file_test.rs:2224: `let path1 = tr_pathbuf::new__2((&test_dir, sv!("/a")));` -> `let path1 = tr_pathbuf::from_parts(&[&test_dir, sv!("/a")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:2226: `let path2 = tr_pathbuf::new__2((&test_dir, sv!("/b")));` -> `let path2 = tr_pathbuf::from_parts(&[&test_dir, sv!("/b")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- file_test.rs:2275: `let file = tr_pathbuf::new__2((&test_dir, sv!("/foo.fxt")));` -> `let file = tr_pathbuf::from_parts(&[&test_dir, sv!("/foo.fxt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.

## crates/libtransmission/src/tests/makemeta_test.rs

- makemeta_test.rs:95: `let mut filename = tr_pathbuf::new__2((top, &b'/', b"test.XXXXXX"));` -> `let mut filename = tr_pathbuf::from_parts(&[top, b"/", b"test.XXXXXX"]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.

## crates/libtransmission/src/tests/move_test.rs

- move_test.rs:141: `path.assign((cs(incomplete_dir), &b'/', cs(tr_torrentFile(torr(tor), 0).name), tr_torrent_files::PartialFileSuffix));` -> `path.assign(&[cs(incomplete_dir).to_bytes(), b"/", cs(tr_torrentFile(torr(tor), 0).name).to_bytes(), tr_torrent_files::PartialFileSuffix]);`. Reason: assign: tuple -> `assign(&[..])`; byte part `&b'/'` -> `b"/"`; `&CStr` part -> `.to_bytes()` (parts are &[u8]).
- move_test.rs:146: `path.assign((cs(incomplete_dir), &b'/', cs(tr_torrentFile(torr(tor), 1).name)));` -> `path.assign(&[cs(incomplete_dir).to_bytes(), b"/", cs(tr_torrentFile(torr(tor), 1).name).to_bytes()]);`. Reason: assign: tuple -> `assign(&[..])`; byte part `&b'/'` -> `b"/"`; `&CStr` part -> `.to_bytes()` (parts are &[u8]).
- move_test.rs:297: `let expected = tr_pathbuf::new__2((cs(download_dir), &b'/', cs(tr_torrentFile(torr(tor), i).name)));` -> `let expected = tr_pathbuf::from_parts(&[cs(download_dir).to_bytes(), b"/", cs(tr_torrentFile(torr(tor), i).name).to_bytes()]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`; `&CStr` part -> `.to_bytes()` (parts are &[u8]).
- move_test.rs:345: `let target_dir = tr_pathbuf::new__2((this.session().configDir(), sv!("/target")));` -> `let target_dir = tr_pathbuf::from_parts(&[this.session().configDir(), sv!("/target")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- move_test.rs:399: `let expected = tr_pathbuf::new__2((&target_dir, &b'/', cs(tr_torrentFile(torr(tor), i).name)));` -> `let expected = tr_pathbuf::from_parts(&[&target_dir, b"/", cs(tr_torrentFile(torr(tor), i).name).to_bytes()]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`; `&CStr` part -> `.to_bytes()` (parts are &[u8]).

## crates/libtransmission/src/tests/open_files_test.rs

- open_files_test.rs:74: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/test-file.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- open_files_test.rs:113: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/test-file.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- open_files_test.rs:135: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/test-file.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- open_files_test.rs:165: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/test-file.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- open_files_test.rs:193: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/test-file.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- open_files_test.rs:221: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/test-file.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- open_files_test.rs:251: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/test-file.txt")));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/test-file.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- open_files_test.rs:283: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/a.txt")));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/a.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- open_files_test.rs:291: `filename.assign((&this.base.sandboxDir(), sv!("/b.txt")));` -> `filename.assign(&[&this.base.sandboxDir(), sv!("/b.txt")]);`. Reason: assign: tuple -> `assign(&[..])`.
- open_files_test.rs:340: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), &bformat!("/file-{}.txt", i)));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), &bformat!("/file-{}.txt", i)]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- open_files_test.rs:364: `let mut filename = tr_pathbuf::new__2((&this.base.sandboxDir(), &bformat!("/file-{}.txt", i)));` -> `let mut filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), &bformat!("/file-{}.txt", i)]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.

## crates/libtransmission/src/tests/platform_test.rs

- platform_test.rs:138: `let home = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/home/user")));` -> `let home = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/home/user")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- platform_test.rs:192: `let expected = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/transmission/public_html")));` -> `let expected = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/transmission/public_html")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- platform_test.rs:194: `let index_html = tr_pathbuf::new__2((&expected, sv!("/index.html")));` -> `let index_html = tr_pathbuf::from_parts(&[&expected, sv!("/index.html")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.

## crates/libtransmission/src/tests/remove_test.rs

- remove_test.rs:354: `let mut walk = tr_pathbuf::new__2((&cs(parent), &b'/', files.path(i)));` -> `let mut walk = tr_pathbuf::from_parts(&[cs(parent).to_bytes(), b"/", files.path(i)]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`; `&CStr` part -> `.to_bytes()` (parts are &[u8]).
- remove_test.rs:356: `SandboxedTest::createFileWithContents(walk.operator_string_view(), RemoveTest::Content, RemoveTest::Content.len());` -> `SandboxedTest::createFileWithContents(walk.sv(), RemoveTest::Content, RemoveTest::Content.len());`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- remove_test.rs:363: `while !tr_sys_path_is_same(parent, walk.operator_auto() as *const c_char, None) {` -> `while !tr_sys_path_is_same(parent, walk.c_str().as_ptr(), None) {`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- remove_test.rs:488: `let junk_file = tr_pathbuf::new__2((&parent, sv!("/alice_in_wonderland_librivox/"), RemoveTest::JunkBasename));` -> `let junk_file = tr_pathbuf::from_parts(&[&parent, sv!("/alice_in_wonderland_librivox/"), RemoveTest::JunkBasename]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- remove_test.rs:490: `SandboxedTest::createFileWithContents(junk_file.operator_string_view(), RemoveTest::Content, RemoveTest::Content.len());` -> `SandboxedTest::createFileWithContents(junk_file.sv(), RemoveTest::Content, RemoveTest::Content.len());`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- remove_test.rs:526: `let junk_file = tr_pathbuf::new__2((&parent, &b'/', RemoveTest::JunkBasename));` -> `let junk_file = tr_pathbuf::from_parts(&[&parent, b"/", RemoveTest::JunkBasename]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- remove_test.rs:528: `SandboxedTest::createFileWithContents(junk_file.operator_string_view(), RemoveTest::Content, RemoveTest::Content.len());` -> `SandboxedTest::createFileWithContents(junk_file.sv(), RemoveTest::Content, RemoveTest::Content.len());`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- remove_test.rs:536: `let non_junk_file = tr_pathbuf::new__2((&parent, &b'/', RemoveTest::NonJunkBasename));` -> `let non_junk_file = tr_pathbuf::from_parts(&[&parent, b"/", RemoveTest::NonJunkBasename]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- remove_test.rs:538: `SandboxedTest::createFileWithContents(non_junk_file.operator_string_view(), RemoveTest::Content, RemoveTest::Content.len());` -> `SandboxedTest::createFileWithContents(non_junk_file.sv(), RemoveTest::Content, RemoveTest::Content.len());`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- remove_test.rs:572: `let nonjunk_file = tr_pathbuf::new__2((&parent, sv!("/alice_in_wonderland_librivox/"), RemoveTest::NonJunkBasename));` -> `let nonjunk_file = tr_pathbuf::from_parts(&[&parent, sv!("/alice_in_wonderland_librivox/"), RemoveTest::NonJunkBasename]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- remove_test.rs:574: `SandboxedTest::createFileWithContents(nonjunk_file.operator_string_view(), RemoveTest::Content, RemoveTest::Content.len());` -> `SandboxedTest::createFileWithContents(nonjunk_file.sv(), RemoveTest::Content, RemoveTest::Content.len());`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- remove_test.rs:583: `expected_tree = BTreeSet::from([parent.clone(), tr_sys_path_dirname(nonjunk_file.operator_string_view()).to_vec(), nonjunk_file.sv().to_vec()]);` -> `expected_tree = BTreeSet::from([parent.clone(), tr_sys_path_dirname(nonjunk_file.sv()).to_vec(), nonjunk_file.sv().to_vec()]);`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- remove_test.rs:601: `let recycle_bin = tr_pathbuf::new__2((&parent, sv!("/Trash")));` -> `let recycle_bin = tr_pathbuf::from_parts(&[&parent, sv!("/Trash")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- remove_test.rs:624: `tr_sys_path_rename(filename, tr_pathbuf::new__2((&recycle_bin, &b'/', tr_sys_path_basename(c_sv(filename), None))).operator_auto() as *const c_char, None);` -> `tr_sys_path_rename(filename, tr_pathbuf::from_parts(&[&recycle_bin, b"/", tr_sys_path_basename(c_sv(filename), None)]).c_str().as_ptr(), None);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr); byte part `&b'/'` -> `b"/"`.
- remove_test.rs:640: `expected_tree.insert(tr_pathbuf::new__2((&recycle_bin, &b'/', files.path(i))).sv().to_vec());` -> `expected_tree.insert(tr_pathbuf::from_parts(&[&recycle_bin, b"/", files.path(i)]).sv().to_vec());`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- remove_test.rs:646: `expected_tree.insert(tr_pathbuf::new__2((&recycle_bin, sv!("/alice_in_wonderland_librivox"))).sv().to_vec());` -> `expected_tree.insert(tr_pathbuf::from_parts(&[&recycle_bin, sv!("/alice_in_wonderland_librivox")]).sv().to_vec());`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- remove_test.rs:648: `expected_tree.insert(tr_pathbuf::new__2((&recycle_bin, sv!("/alice_in_wonderland_librivox/history"))).sv().to_vec());` -> `expected_tree.insert(tr_pathbuf::from_parts(&[&recycle_bin, sv!("/alice_in_wonderland_librivox/history")]).sv().to_vec());`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- remove_test.rs:650: `expected_tree.insert(tr_pathbuf::new__2((&recycle_bin, sv!("/alice_in_wonderland_librivox/history/files"))).sv().to_vec());` -> `expected_tree.insert(tr_pathbuf::from_parts(&[&recycle_bin, sv!("/alice_in_wonderland_librivox/history/files")]).sv().to_vec());`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.

## crates/libtransmission/src/tests/rename_test.rs

- rename_test.rs:99: `let path = tr_pathbuf::new__2((top, sv!("/hello-world.txt")));` -> `let path = tr_pathbuf::from_parts(&[top, sv!("/hello-world.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- rename_test.rs:111: `let mut path = tr_pathbuf::new__2((top, sv!("/Felidae/Felinae/Acinonyx/Cheetah/Chester")));` -> `let mut path = tr_pathbuf::from_parts(&[top, sv!("/Felidae/Felinae/Acinonyx/Cheetah/Chester")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- rename_test.rs:116: `path.assign((top, sv!("/Felidae/Pantherinae/Panthera/Tiger/Tony")));` -> `path.assign(&[top, sv!("/Felidae/Pantherinae/Panthera/Tiger/Tony")]);`. Reason: assign: tuple -> `assign(&[..])`.
- rename_test.rs:121: `path.assign((top, sv!("/Felidae/Felinae/Felis/catus/Kyphi")));` -> `path.assign(&[top, sv!("/Felidae/Felinae/Felis/catus/Kyphi")]);`. Reason: assign: tuple -> `assign(&[..])`.
- rename_test.rs:126: `path.assign((top, sv!("/Felidae/Felinae/Felis/catus/Saffron")));` -> `path.assign(&[top, sv!("/Felidae/Felinae/Felis/catus/Saffron")]);`. Reason: assign: tuple -> `assign(&[..])`.
- rename_test.rs:345: `let mut tmpstr = tr_pathbuf::new__2((torr(tor).current_dir().sv(), sv!("/hello-world.txt")));` -> `let mut tmpstr = tr_pathbuf::from_parts(&[torr(tor).current_dir().sv(), sv!("/hello-world.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- rename_test.rs:363: `tmpstr.assign((torr(tor).current_dir().sv(), sv!("/foobar")));` -> `tmpstr.assign(&[torr(tor).current_dir().sv(), sv!("/foobar")]);`. Reason: assign: tuple -> `assign(&[..])`.
- rename_test.rs:390: `tmpstr.assign((torr(tor).current_dir().sv(), sv!("/foobar")));` -> `tmpstr.assign(&[torr(tor).current_dir().sv(), sv!("/foobar")]);`. Reason: assign: tuple -> `assign(&[..])`.
- rename_test.rs:888: `let expected = tr_pathbuf::new__2((torr(tor).current_dir().sv(), b'/', strings[i]));` -> `let expected = tr_pathbuf::from_parts(&[torr(tor).current_dir().sv(), b"/", strings[i]]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.

## crates/libtransmission/src/tests/resume_test.rs

- resume_test.rs:382: `let path = tr_pathbuf::new__2((self.base.session().downloadDir(), &b'/', &subpath(i)));` -> `let path = tr_pathbuf::from_parts(&[self.base.session().downloadDir(), b"/", &subpath(i)]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.

## crates/libtransmission/src/tests/session_test.rs

- session_test.rs:753: `if !tr_sys_path_copy(c_str(TorrentFile.as_bytes()).as_ptr(), tr_pathbuf::new__2((unsafe { (*this.session_).torrentDir() }, &sv!("/2e34989b1c60df821b2d046c884d8f4d1858b97a.torrent"))).c_str() as *const std::ffi::c_char, Some(&mut error))` -> `if !tr_sys_path_copy(c_str(TorrentFile.as_bytes()).as_ptr(), tr_pathbuf::from_parts(&[unsafe { (*this.session_).torrentDir() }, sv!("/2e34989b1c60df821b2d046c884d8f4d1858b97a.torrent")]).c_str().as_ptr(), Some(&mut error))`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- session_test.rs:755: `|| !tr_sys_path_copy(c_str(MagnetFile.as_bytes()).as_ptr(), tr_pathbuf::new__2((unsafe { (*this.session_).torrentDir() }, &sv!("/2e34989b1c60df821b2d046c884d8f4d1858b97a.magnet"))).c_str() as *const std::ffi::c_char, Some(&mut error)) {` -> `|| !tr_sys_path_copy(c_str(MagnetFile.as_bytes()).as_ptr(), tr_pathbuf::from_parts(&[unsafe { (*this.session_).torrentDir() }, sv!("/2e34989b1c60df821b2d046c884d8f4d1858b97a.magnet")]).c_str().as_ptr(), Some(&mut error)) {`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).

## crates/libtransmission/src/tests/test_fixtures.rs

- test_fixtures.rs:446: `let mut dir = tr_pathbuf::new__2((path,));` -> `let mut dir = tr_pathbuf::from_parts(&[path]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- test_fixtures.rs:570: `let fd = tr_sys_file_open(tr_pathbuf::new__2((path,)).operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o600, None);` -> `let fd = tr_sys_file_open(tr_pathbuf::from_parts(&[path]).c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o600, None);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- test_fixtures.rs:670: `let download_dir = tr_pathbuf::new__2((&base.sandboxDir(), &b'/', &val));` -> `let download_dir = tr_pathbuf::from_parts(&[&base.sandboxDir(), b"/", &val]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- test_fixtures.rs:682: `let incomplete_dir = tr_pathbuf::new__2((&base.sandboxDir(), &b'/', &val));` -> `let incomplete_dir = tr_pathbuf::from_parts(&[&base.sandboxDir(), b"/", &val]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- test_fixtures.rs:688: `tr_sys_dir_create__2(&tr_pathbuf::new__2((&base.sandboxDir(), b"/blocklists")), TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, None);` -> `tr_sys_dir_create__2(&tr_pathbuf::from_parts(&[&base.sandboxDir(), b"/blocklists"]), TR_SYS_DIR_CREATE_PARENTS.0 as i32, 0o700, None);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- test_fixtures.rs:854: `let filename = tr_pathbuf::new__2((&cs(base), &b'/', subpath, suffix));` -> `let filename = tr_pathbuf::from_parts(&[cs(base).to_bytes(), b"/", subpath, suffix]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`; `&CStr` part -> `.to_bytes()` (parts are &[u8]).
- test_fixtures.rs:857: `let mut dirname = tr_pathbuf::new__2((filename.sv(),));` -> `let mut dirname = tr_pathbuf::from_parts(&[filename.sv()]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- test_fixtures.rs:864: `let fd = tr_sys_file_open(filename.operator_auto() as *const c_char, (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o600, None);` -> `let fd = tr_sys_file_open(filename.c_str().as_ptr(), (TR_SYS_FILE_WRITE.0 as i32) | (TR_SYS_FILE_CREATE.0 as i32) | (TR_SYS_FILE_TRUNCATE.0 as i32), 0o600, None);`. Reason: cstr: raw pointer -> `c_str().as_ptr()` (c_str returns &CStr).
- test_fixtures.rs:945: `let path = tr_pathbuf::new__2((LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), &b'/', filename));` -> `let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", filename]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- test_fixtures.rs:947: `let uv = ctor.set_metainfo_from_file(path.operator_string_view(), None);` -> `let uv = ctor.set_metainfo_from_file(path.sv(), None);`. Reason: sv: removed `operator_string_view()` -> `sv()`.

## crates/libtransmission/src/tests/torrent_files_test.rs

- torrent_files_test.rs:157: `let filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/first_dir/hello.txt")));` -> `let filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/first_dir/hello.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_files_test.rs:167: `let search_path_1 = tr_pathbuf::new__2((&this.base.sandboxDir(),));` -> `let search_path_1 = tr_pathbuf::from_parts(&[&this.base.sandboxDir()]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_files_test.rs:169: `let search_path_2 = tr_pathbuf::new__2((sv!("/tmp"),));` -> `let search_path_2 = tr_pathbuf::from_parts(&[sv!("/tmp")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_files_test.rs:196: `let partial_filename = tr_pathbuf::new__2((&filename, tr_torrent_files::PartialFileSuffix));` -> `let partial_filename = tr_pathbuf::from_parts(&[&filename, tr_torrent_files::PartialFileSuffix]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_files_test.rs:236: `let filename = tr_pathbuf::new__2((&this.base.sandboxDir(), sv!("/first_dir/hello.txt")));` -> `let filename = tr_pathbuf::from_parts(&[&this.base.sandboxDir(), sv!("/first_dir/hello.txt")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_files_test.rs:246: `let search_path_1 = tr_pathbuf::new__2((&this.base.sandboxDir(),));` -> `let search_path_1 = tr_pathbuf::from_parts(&[&this.base.sandboxDir()]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_files_test.rs:248: `let search_path_2 = tr_pathbuf::new__2((sv!("/tmp"),));` -> `let search_path_2 = tr_pathbuf::from_parts(&[sv!("/tmp")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_files_test.rs:267: `let filename = tr_pathbuf::new__2((LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), sv!("/alice_in_wonderland_librivox_archive.torrent")));` -> `let filename = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), sv!("/alice_in_wonderland_librivox_archive.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_files_test.rs:271: `EXPECT_TRUE!(metainfo.parse_torrent_file(filename.operator_string_view(), None, None));` -> `EXPECT_TRUE!(metainfo.parse_torrent_file(filename.sv(), None, None));`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- torrent_files_test.rs:364: `let mut a = tr_pathbuf::new__2((sv!("abc"),));` -> `let mut a = tr_pathbuf::from_parts(&[sv!("abc")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_files_test.rs:367: `let mut b = tr_pathbuf::new__2((sv!(""),));` -> `let mut b = tr_pathbuf::from_parts(&[sv!("")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.

## crates/libtransmission/src/tests/torrent_magnet_test.rs

- torrent_magnet_test.rs:207: `let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/webseed-getright-list.torrent")));` -> `let src_filename = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/webseed-getright-list.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_magnet_test.rs:224: `let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/ubuntu-18.04.6-desktop-amd64.iso.torrent")));` -> `let src_filename = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/ubuntu-18.04.6-desktop-amd64.iso.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.

## crates/libtransmission/src/tests/torrent_metainfo_test.rs

- torrent_metainfo_test.rs:217: `let filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/Android-x86 8.1 r6 iso.torrent")));` -> `let filename = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/Android-x86 8.1 r6 iso.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_metainfo_test.rs:250: `let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/Android-x86 8.1 r6 iso.torrent")));` -> `let src_filename = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/Android-x86 8.1 r6 iso.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_metainfo_test.rs:252: `let tgt_filename = tr_pathbuf::new__2((&sandbox, sv!("save-contents-test.torrent")));` -> `let tgt_filename = tr_pathbuf::from_parts(&[&sandbox, sv!("save-contents-test.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_metainfo_test.rs:308: `let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/gimp-2.10.32-1-arm64.dmg.torrent")));` -> `let src_filename = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/gimp-2.10.32-1-arm64.dmg.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_metainfo_test.rs:320: `let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/debian-11.2.0-amd64-DVD-1.iso.torrent")));` -> `let src_filename = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/debian-11.2.0-amd64-DVD-1.iso.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_metainfo_test.rs:342: `let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/webseed-getright-list.torrent")));` -> `let src_filename = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/webseed-getright-list.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_metainfo_test.rs:360: `let src_filename = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/webseed-getright-string.torrent")));` -> `let src_filename = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), sv!("/webseed-getright-string.torrent")]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`.
- torrent_metainfo_test.rs:415: `let path = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), &b'/', name));` -> `let path = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), b"/", name]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- torrent_metainfo_test.rs:439: `let path = tr_pathbuf::new__2((sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), &b'/', name));` -> `let path = tr_pathbuf::from_parts(&[sv!(LIBTRANSMISSION_TEST_ASSETS_DIR), b"/", name]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- torrent_metainfo_test.rs:588: `String::from_utf8_lossy(tm.base.info_hash_string().operator_string_view()),` -> `String::from_utf8_lossy(tm.base.info_hash_string().sv()),`. Reason: sv: removed `operator_string_view()` -> `sv()`.
- torrent_metainfo_test.rs:589: `String::from_utf8_lossy(tm.base.info_hash2_string().operator_string_view()),` -> `String::from_utf8_lossy(tm.base.info_hash2_string().sv()),`. Reason: sv: removed `operator_string_view()` -> `sv()`.

## crates/libtransmission/src/tests/torrent_queue_test.rs

- torrent_queue_test.rs:143: `let path = tr_pathbuf::new__2((LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), &b'/', name));` -> `let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- torrent_queue_test.rs:215: `let path = tr_pathbuf::new__2((LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), &b'/', name));` -> `let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- torrent_queue_test.rs:294: `let path = tr_pathbuf::new__2((LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), &b'/', name));` -> `let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.

## crates/libtransmission/src/tests/torrents_test.rs

- torrents_test.rs:436: `let path = tr_pathbuf::new__2((LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), &b'/', name));` -> `let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.
- torrents_test.rs:499: `let path = tr_pathbuf::new__2((LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), &b'/', name));` -> `let path = tr_pathbuf::from_parts(&[LIBTRANSMISSION_TEST_ASSETS_DIR.as_bytes(), b"/", name]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.

## crates/libtransmission/src/tests/utils_test.rs

- utils_test.rs:520: `filename.assign((&sandbox, sv!("filename.txt")));` -> `filename.assign(&[&sandbox, sv!("filename.txt")]);`. Reason: assign: tuple -> `assign(&[..])`.
- utils_test.rs:550: `filename.operator_assign(sv!("/this/path/does/not/exist/foo.txt"));` -> `filename.assign(&[sv!("/this/path/does/not/exist/foo.txt")]);`. Reason: assign: removed `operator_assign(x)` -> `assign(&[x])`.

## crates/libtransmission/src/tests/watchdir_test.rs

- watchdir_test.rs:178: `let path = tr_pathbuf::new__2((&dirname, &b'/', &basename));` -> `let path = tr_pathbuf::from_parts(&[&dirname, b"/", &basename]);`. Reason: ctor: removed `new__2((..))` -> `from_parts(&[..])`; byte part `&b'/'` -> `b"/"`.

## crates/libtransmission/src/tests/strbuf_test.rs (part 1, commit 3c132723; vs 439cfad7)

Reasons (worker 99-6 handover): line 2 `use std::ffi::c_char;` removed (unused after :263); 38, 43, 153, 157 append; 58 assign; 72, 95, 128, 180, 193, 212, 229, 253, 272, 313, 354, 370, 383, 390 ctor; 81, 133, 138 ctor inside kept operator_move_assign; 151 type; 261-263 anchor/SAFETY/unsafe -> `path.c_str().to_bytes()` (DEV strbuf_test.003 WITHDRAWN); 351, 367-368 comments (NUL-in-Vec wording, SF-3); 387-388, 395-396 SAFETY/unsafe -> `to_bytes_with_nul()[0]`; golden adapter block (rw01 module: Sb, mk3, app, app_all, byte, asg2, cz, take, mv, mk_sb, app_sb, len) swapped to the new API, golden bodies unchanged; new test `rw01_overwritten_terminator_cstr_empty` added. Hunks:

- strbuf_test.rs:2: `use std::ffi::c_char;` -> `(removed)`
- strbuf_test.rs:38: `buf.append__2(&&Value[0..5]);` -> `buf.append(&Value[0..5]);`
- strbuf_test.rs:43: `buf.append__2(&&Value[5..]);` -> `buf.append(&Value[5..]);`
- strbuf_test.rs:58: `buf.operator_assign(&Value);` -> `buf.assign(&[Value]);`
- strbuf_test.rs:72: `let mut buf = tr_pathbuf::new__2((Value,));` -> `let mut buf = tr_pathbuf::from_parts(&[Value.to_bytes()]);`
- strbuf_test.rs:81: `buf.operator_move_assign(&mut tr_pathbuf::new__2((c"H", Value.to_bytes()[1..].as_ref() as &[u8])));` -> `buf.operator_move_assign(&mut tr_pathbuf::from_parts(&[c"H".to_bytes(), &Value.to_bytes()[1..]]));`
- strbuf_test.rs:95: `let mut buf = tr_pathbuf::new__2((Value,));` -> `let mut buf = tr_pathbuf::from_parts(&[Value]);`
- strbuf_test.rs:128: `let mut buf = tr_pathbuf::new__2((Value,));` -> `let mut buf = tr_pathbuf::from_parts(&[Value]);`
- strbuf_test.rs:133: `buf.operator_move_assign(&mut tr_pathbuf::new__2((&Value[7..12], &Value[5..7], &Value[0..5], &Value[12..13])));` -> `buf.operator_move_assign(&mut tr_pathbuf::from_parts(&[&Value[7..12], &Value[5..7], &Value[0..5], &Value[12..13]]));`
- strbuf_test.rs:138: `buf.operator_move_assign(&mut tr_pathbuf::new__2((c"Hello, ", c"World!")));` -> `buf.operator_move_assign(&mut tr_pathbuf::from_parts(&[c"Hello, ".to_bytes(), c"World!".to_bytes()]));`
- strbuf_test.rs:151: `let mut buf = tr_strbuf::<u8, 10>::new();` -> `let mut buf = tr_strbuf::<10>::new();`
- strbuf_test.rs:153: `buf.append__2(&&Value[0..5]);` -> `buf.append(&Value[0..5]);`
- strbuf_test.rs:157: `buf.append__2(&&Value[5..]);` -> `buf.append(&Value[5..]);`
- strbuf_test.rs:180: `let mut buf = tr_pathbuf::new__2((Value1,));` -> `let mut buf = tr_pathbuf::from_parts(&[Value1]);`
- strbuf_test.rs:193: `let buf = tr_pathbuf::new__2((Value1,));` -> `let buf = tr_pathbuf::from_parts(&[Value1]);`
- strbuf_test.rs:212: `let mut buf = tr_pathbuf::new__2((Value,));` -> `let mut buf = tr_pathbuf::from_parts(&[Value]);`
- strbuf_test.rs:229: `let buf = tr_pathbuf::new__2((Value,));` -> `let buf = tr_pathbuf::from_parts(&[Value]);`
- strbuf_test.rs:253: `return tr_pathbuf::new__2((Value,));` -> `return tr_pathbuf::from_parts(&[Value]);`
- strbuf_test.rs:261: `// [deviation: strbuf_test.003]` -> `let uv = path.c_str().to_bytes();`
- strbuf_test.rs:262: `// SAFETY: path.c_str() is NUL-terminated and path outlives this use.` -> `(removed)`
- strbuf_test.rs:263: `let uv = unsafe { crate::shim::cstr_to_sv(path.c_str() as *const std::ffi::c_char) };` -> `(removed)`
- strbuf_test.rs:272: `let buf = tr_pathbuf::new__2((c"/hello/world",));` -> `let buf = tr_pathbuf::from_parts(&[c"/hello/world".to_bytes()]);`
- strbuf_test.rs:313: `let buf = tr_pathbuf::new__2((c"/hello/world",));` -> `let buf = tr_pathbuf::from_parts(&[c"/hello/world".to_bytes()]);`
- strbuf_test.rs:351: `// The slot at size() holds the NUL that ensure_sz keeps there: readable through at/operator[], and` -> `// The slot at size() holds the NUL stored inside the buffer: readable through at/operator[], and`
- strbuf_test.rs:354: `let mut buf = tr_pathbuf::new__2((c"abc",));` -> `let mut buf = tr_pathbuf::from_parts(&[c"abc".to_bytes()]);`
- strbuf_test.rs:367: `// The moved-from buffer is an empty Vec with no capacity (UB-tr_strbuf-001): its NUL slot at size() is` -> `// The moved-from buffer (UB-tr_strbuf-001) is left empty and NUL-terminated: its NUL slot at size() exists,`
- strbuf_test.rs:368: `// not allocated, and the mutable accessors must not panic there; the const accessors read 0 as upstream does.` -> `// the mutable accessors must not panic there, and the const accessors read 0 as upstream does.`
- strbuf_test.rs:370: `let mut src = tr_pathbuf::new__2((c"abc",));` -> `let mut src = tr_pathbuf::from_parts(&[c"abc".to_bytes()]);`
- strbuf_test.rs:383: `let mut src = tr_pathbuf::new__2((&b"abc"[..],));` -> `let mut src = tr_pathbuf::from_parts(&[&b"abc"[..]]);`
- strbuf_test.rs:387: `// SAFETY: c_str() of a strbuf points at its NUL-terminated storage.` -> `EXPECT_EQ!(0u8, src.at__2(src.size()));` (reads the stored byte at size(); code review SF-1)
- strbuf_test.rs:388: `EXPECT_EQ!(0u8, unsafe { *src.c_str() });` -> `(removed)`
- strbuf_test.rs:390: `let mut a = tr_pathbuf::new__2((&b"xyz"[..],));` -> `let mut a = tr_pathbuf::from_parts(&[&b"xyz"[..]]);`
- strbuf_test.rs:395: `// SAFETY: as above.` -> `EXPECT_EQ!(0u8, a.at__2(a.size()));` (reads the stored byte at size(); code review SF-1)
- strbuf_test.rs:396: `EXPECT_EQ!(0u8, unsafe { *a.c_str() });` -> `(removed)`
- strbuf_test.rs:406: `pub type Sb<const N: usize> = tr_strbuf<u8, N>;` -> `pub type Sb<const N: usize> = tr_strbuf<N>;`
- strbuf_test.rs:408: `Sb::new__2((a, b, c))` -> `Sb::from_parts(&[a, b, c])`
- strbuf_test.rs:411: `b.append__2(&p)` -> `b.append(p)`
- strbuf_test.rs:414: `b.append__4((p, q))` -> `b.append_all(&[p, q])`
- strbuf_test.rs:417: `b.append(&c)` -> `b.append([c])`
- strbuf_test.rs:420: `b.assign((p, q))` -> `b.assign(&[p, q])`
- strbuf_test.rs:424: `// SAFETY: the old c_str() points at the content followed by the NUL that ensure_sz keeps at size(); b outlives the read.` -> `b.c_str().to_bytes_with_nul().to_vec()`
- strbuf_test.rs:425: `unsafe { std::ffi::CStr::from_ptr(b.c_str().cast()) }.to_bytes_with_nul().to_vec()` -> `(removed)`
- strbuf_test.rs:431: `Sb::new_move(b)` -> `std::mem::take(b)`
- strbuf_test.rs:434: `dst.operator_move_assign(src)` -> `*dst = std::mem::take(src)`
- strbuf_test.rs:440: `Sb::new__2((other, tail))` -> `Sb::from_parts(&[other, tail])`
- strbuf_test.rs:443: `b.append__2(other)` -> `b.append(other)`
- strbuf_test.rs:446: `b.sv().len()` -> `b.len()`
- after :663: added 14 line(s) (new code)
- shim/iter.rs:141 (`copy_into_tr_strbuf_grows_past_inline_capacity`): `let mut s: tr_strbuf<u8, 8> = tr_strbuf::new();` -> `let mut s: tr_strbuf<8> = tr_strbuf::new();` (Char parameter removed, DEV tr_strbuf.024; code review SF-2)
- announcer_http.rs:1465 (`uns03_golden::url_of`): `url.append__2(b"stale text");` -> `url.append(b"stale text");` (append API shape, DEV tr_strbuf.024; code review SF-2)
