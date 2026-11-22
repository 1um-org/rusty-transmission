use crate::*;
//@ upstream: tests/libtransmission/blocklist-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstddef>
// [no-equivalent: #include of C++ standard library]
use std::ffi::c_void;
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/transmission.h>
use crate::transmission::*;
//|
//| #include <libtransmission/net.h>
use crate::net::*;
//| #include <libtransmission/session.h> // tr_session.addressIsBlocked()
use crate::session::*;
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//| #include "test-fixtures.h"
use super::test_fixtures::*;
use crate::shim::gtest::*;
//|
//| namespace libtransmission::test
// [no-equivalent: namespace flattened]
//| {
// [no-equivalent: namespace flattened]
//|
//| class BlocklistTest : public SessionTest
//| {
//| protected:
// [no-equivalent: access specifier]
//|     static char constexpr const* const Contents1 =
//|         "10.5.6.7/8\n"
//|         "Austin Law Firm:216.16.1.144-216.16.1.151\n"
//|         "Sargent Controls and Aerospace:216.19.18.0-216.19.18.255\n"
//|         "Corel Corporation:216.21.157.192-216.21.157.223\n"
//|         "Fox Speed Channel:216.79.131.192-216.79.131.223\n"
//|         "IPv6 example:2001:db8::-2001:db8:ffff:ffff:ffff:ffff:ffff:ffff\n";
impl BlocklistTest {
    const Contents1: &std::ffi::CStr = c"10.5.6.7/8\nAustin Law Firm:216.16.1.144-216.16.1.151\nSargent Controls and Aerospace:216.19.18.0-216.19.18.255\nCorel Corporation:216.21.157.192-216.21.157.223\nFox Speed Channel:216.79.131.192-216.79.131.223\nIPv6 example:2001:db8::-2001:db8:ffff:ffff:ffff:ffff:ffff:ffff\n";
//|
//|     static char constexpr const* const Contents2 =
//|         "10.5.6.7/8\n"
//|         "Austin Law Firm:216.16.1.144-216.16.1.151\n"
//|         "Sargent Controls and Aerospace:216.19.18.0-216.19.18.255\n"
//|         "Corel Corporation:216.21.157.192-216.21.157.223\n"
//|         "Fox Speed Channel:216.79.131.192-216.79.131.223\n"
//|         "IPv6 example:2001:db8::-2001:db8:ffff:ffff:ffff:ffff:ffff:ffff\n"
//|         "Evilcorp:216.88.88.0-216.88.88.255\n";
    const Contents2: &std::ffi::CStr = c"10.5.6.7/8\nAustin Law Firm:216.16.1.144-216.16.1.151\nSargent Controls and Aerospace:216.19.18.0-216.19.18.255\nCorel Corporation:216.21.157.192-216.21.157.223\nFox Speed Channel:216.79.131.192-216.79.131.223\nIPv6 example:2001:db8::-2001:db8:ffff:ffff:ffff:ffff:ffff:ffff\nEvilcorp:216.88.88.0-216.88.88.255\n";
//|
//|     bool addressIsBlocked(char const* address_str)
//|     {
    fn addressIsBlocked(&mut self, address_str: &[u8]) -> bool {
//|         auto const addr = tr_address::from_string(address_str);
        let addr = tr_address::from_string(address_str);
//|         return !addr || session_->blocklist().contains(*addr);
        // SAFETY: session_ is the live session created in SetUp(); blocklist() is used through a place and not held past this expression
        return addr.is_none() || unsafe { (*self.base.session_).blocklist().contains(addr.as_ref().unwrap()) };
//|     }
    }
//| };
}
pub struct BlocklistTest {
    pub base: SessionTest,
}
impl Fixture for BlocklistTest {
    fn __new() -> Self {
        BlocklistTest { base: SessionTest::__new() }
    }
    fn SetUpTestSuite() { SessionTest::SetUpTestSuite() }
    fn SetUp(&mut self) { self.base.SetUp() }
    fn TearDown(&mut self) { self.base.TearDown() }
}
//|
//| TEST_F(BlocklistTest, parsing)
//| {
TEST_F!(BlocklistTest, parsing, |this| {
//|     EXPECT_EQ(0U, tr_blocklistGetRuleCount(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(0, tr_blocklistGetRuleCount(unsafe { &*this.base.session_ }));
//|
//|     // init the blocklist
//|     auto const path = tr_pathbuf{ session_->configDir(), "/blocklists/level1"sv };
    // SAFETY: session_ is the live session created in SetUp(); configDir() returns a reference into it that is used only in this statement
    let path = tr_pathbuf::from_parts(&[unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")]);
//|     createFileWithContents(path, Contents1);
    SandboxedTest::createFileWithContents__3(path.sv(), BlocklistTest::Contents1.as_ptr() as *const c_void);
//|     tr_sessionReloadBlocklists(session_);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionReloadBlocklists(this.base.session_) };
//|     EXPECT_TRUE(tr_blocklistExists(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_TRUE!(unsafe { tr_blocklistExists(&*this.base.session_) });
//|     EXPECT_EQ(size_t{ 6 }, tr_blocklistGetRuleCount(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(6, tr_blocklistGetRuleCount(unsafe { &*this.base.session_ }));
//|
//|     // enable the blocklist
//|     EXPECT_FALSE(tr_blocklistIsEnabled(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_FALSE!(unsafe { tr_blocklistIsEnabled(&*this.base.session_) });
//|     tr_blocklistSetEnabled(session_, true);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_blocklistSetEnabled(this.base.session_, true) };
//|     EXPECT_TRUE(tr_blocklistIsEnabled(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_TRUE!(unsafe { tr_blocklistIsEnabled(&*this.base.session_) });
//|
//|     // test blocked addresses
//|     EXPECT_FALSE(addressIsBlocked("0.0.0.1"));
    EXPECT_FALSE!(this.addressIsBlocked(b"0.0.0.1"));
//|     EXPECT_TRUE(addressIsBlocked("10.1.2.3"));
    EXPECT_TRUE!(this.addressIsBlocked(b"10.1.2.3"));
//|     EXPECT_FALSE(addressIsBlocked("216.16.1.143"));
    EXPECT_FALSE!(this.addressIsBlocked(b"216.16.1.143"));
//|     EXPECT_TRUE(addressIsBlocked("216.16.1.144"));
    EXPECT_TRUE!(this.addressIsBlocked(b"216.16.1.144"));
//|     EXPECT_TRUE(addressIsBlocked("216.16.1.145"));
    EXPECT_TRUE!(this.addressIsBlocked(b"216.16.1.145"));
//|     EXPECT_TRUE(addressIsBlocked("216.16.1.146"));
    EXPECT_TRUE!(this.addressIsBlocked(b"216.16.1.146"));
//|     EXPECT_TRUE(addressIsBlocked("216.16.1.147"));
    EXPECT_TRUE!(this.addressIsBlocked(b"216.16.1.147"));
//|     EXPECT_TRUE(addressIsBlocked("216.16.1.148"));
    EXPECT_TRUE!(this.addressIsBlocked(b"216.16.1.148"));
//|     EXPECT_TRUE(addressIsBlocked("216.16.1.149"));
    EXPECT_TRUE!(this.addressIsBlocked(b"216.16.1.149"));
//|     EXPECT_TRUE(addressIsBlocked("216.16.1.150"));
    EXPECT_TRUE!(this.addressIsBlocked(b"216.16.1.150"));
//|     EXPECT_TRUE(addressIsBlocked("216.16.1.151"));
    EXPECT_TRUE!(this.addressIsBlocked(b"216.16.1.151"));
//|     EXPECT_FALSE(addressIsBlocked("216.16.1.152"));
    EXPECT_FALSE!(this.addressIsBlocked(b"216.16.1.152"));
//|     EXPECT_FALSE(addressIsBlocked("216.16.1.153"));
    EXPECT_FALSE!(this.addressIsBlocked(b"216.16.1.153"));
//|     EXPECT_FALSE(addressIsBlocked("217.0.0.1"));
    EXPECT_FALSE!(this.addressIsBlocked(b"217.0.0.1"));
//|     EXPECT_FALSE(addressIsBlocked("255.0.0.1"));
    EXPECT_FALSE!(this.addressIsBlocked(b"255.0.0.1"));
//|     // IPv6
//|     EXPECT_TRUE(addressIsBlocked("2001:db8:dead:beef:dead:beef:dead:beef"));
    EXPECT_TRUE!(this.addressIsBlocked(b"2001:db8:dead:beef:dead:beef:dead:beef"));
//|     EXPECT_TRUE(addressIsBlocked("2001:db8:ffff:ffff:ffff:ffff:ffff:fffe"));
    EXPECT_TRUE!(this.addressIsBlocked(b"2001:db8:ffff:ffff:ffff:ffff:ffff:fffe"));
//|     EXPECT_FALSE(addressIsBlocked("fe80:1:1:1:1:1:1:1337"));
    EXPECT_FALSE!(this.addressIsBlocked(b"fe80:1:1:1:1:1:1:1337"));
//|     EXPECT_FALSE(addressIsBlocked("2a05:d012:8b5:6501:b6d2:c4fb:b11:5181"));
    EXPECT_FALSE!(this.addressIsBlocked(b"2a05:d012:8b5:6501:b6d2:c4fb:b11:5181"));
//|     EXPECT_FALSE(addressIsBlocked("1::1"));
    EXPECT_FALSE!(this.addressIsBlocked(b"1::1"));
//|     EXPECT_FALSE(addressIsBlocked("ffff::ffff"));
    EXPECT_FALSE!(this.addressIsBlocked(b"ffff::ffff"));
//| }
});
//|
//| /***
//| ****
//| ***/
//|
//| TEST_F(BlocklistTest, updating)
//| {
TEST_F!(BlocklistTest, updating, |this| {
//|     // init the session
//|     auto const path = tr_pathbuf{ session_->configDir(), "/blocklists/level1"sv };
    // SAFETY: session_ is the live session created in SetUp(); configDir() returns a reference into it that is used only in this statement
    let path = tr_pathbuf::from_parts(&[unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")]);
//|
//|     // no blocklist to start with...
//|     EXPECT_EQ(0U, tr_blocklistGetRuleCount(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(0, tr_blocklistGetRuleCount(unsafe { &*this.base.session_ }));
//|
//|     // test that updated source files will get loaded
//|     createFileWithContents(path, Contents1);
    SandboxedTest::createFileWithContents__3(path.sv(), BlocklistTest::Contents1.as_ptr() as *const c_void);
//|     tr_sessionReloadBlocklists(session_);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionReloadBlocklists(this.base.session_) };
//|     EXPECT_EQ(6U, tr_blocklistGetRuleCount(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(6, tr_blocklistGetRuleCount(unsafe { &*this.base.session_ }));
//|
//|     // test that updated source files will get loaded
//|     createFileWithContents(path, Contents2);
    SandboxedTest::createFileWithContents__3(path.sv(), BlocklistTest::Contents2.as_ptr() as *const c_void);
//|     tr_sessionReloadBlocklists(session_);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionReloadBlocklists(this.base.session_) };
//|     EXPECT_EQ(7U, tr_blocklistGetRuleCount(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(7, tr_blocklistGetRuleCount(unsafe { &*this.base.session_ }));
//|
//|     // test that updated source files will get loaded
//|     createFileWithContents(path, Contents1);
    SandboxedTest::createFileWithContents__3(path.sv(), BlocklistTest::Contents1.as_ptr() as *const c_void);
//|     tr_sessionReloadBlocklists(session_);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionReloadBlocklists(this.base.session_) };
//|     EXPECT_EQ(6U, tr_blocklistGetRuleCount(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(6, tr_blocklistGetRuleCount(unsafe { &*this.base.session_ }));
//|
//|     // ensure that new files, if bad, get skipped
//|     createFileWithContents(path, "# nothing useful\n");
    SandboxedTest::createFileWithContents__3(path.sv(), c"# nothing useful\n".as_ptr() as *const c_void);
//|     tr_sessionReloadBlocklists(session_);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionReloadBlocklists(this.base.session_) };
//|     EXPECT_EQ(6U, tr_blocklistGetRuleCount(session_));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(6, tr_blocklistGetRuleCount(unsafe { &*this.base.session_ }));
//|
//|     // cleanup
//| }
});
//|
//| } // namespace libtransmission::test
// [no-equivalent: namespace flattened]

// [p6-fix: UB-blocklist-001] Phase 6 regression test (not translated from upstream): a CIDR line with a /32 prefix
// is a valid single-address range; before the fix parseCidrLine() asserted pflen < 32 and panicked the importer.
// A prefix above 32 is not a valid CIDR mask and the line is ignored.
TEST_F!(BlocklistTest, p6CidrPrefix32IsASingleAddress, |this| {
    // SAFETY: session_ is the live session created in SetUp(); configDir() returns a reference into it that is used only in this statement
    let path = tr_pathbuf::from_parts(&[unsafe { (*this.base.session_).configDir() }, sv!("/blocklists/level1")]);
    SandboxedTest::createFileWithContents__3(path.sv(), c"1.2.3.4/32\n5.6.7.8/33\n".as_ptr() as *const c_void);
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_sessionReloadBlocklists(this.base.session_) };
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    EXPECT_EQ!(1, tr_blocklistGetRuleCount(unsafe { &*this.base.session_ }));
    // SAFETY: the session and other pointer arguments are live for the call (BUG-55a, SESSION-B2)
    unsafe { tr_blocklistSetEnabled(this.base.session_, true) };
    EXPECT_TRUE!(this.addressIsBlocked(b"1.2.3.4"));
    EXPECT_FALSE!(this.addressIsBlocked(b"1.2.3.3"));
    EXPECT_FALSE!(this.addressIsBlocked(b"1.2.3.5"));
    EXPECT_FALSE!(this.addressIsBlocked(b"5.6.7.8"));
});

// ---- Rust-only section: BUG-41 regression tests, not translated from upstream.
fn bug41_path(this: &BlocklistTest, name: &[u8]) -> Vec<u8> {
    tr_pathbuf::from_parts(&[&this.base.base.sandboxDir(), sv!("/"), name]).sv().to_vec()
}

fn bug41_os(path: &[u8]) -> &std::ffi::OsStr {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::OsStr::from_bytes(path)
}

// NW-B5: a `.bin` that holds no rules is read once; before the fix every contains() re-opened and re-read it (the
// empty rule list doubled as the "not loaded" flag), so a rule written after the first lookup was picked up.
TEST_F!(BlocklistTest, bug41BinFileIsLoadedOnce, |this| {
    let ext1 = bug41_path(this, b"bug41-one.txt");
    let ext2 = bug41_path(this, b"bug41-two.txt");
    let bin1 = bug41_path(this, b"bug41-one.bin");
    let bin2 = bug41_path(this, b"bug41-two.bin");
    std::fs::write(bug41_os(&ext1), b"1.2.3.4/32\n").unwrap();
    std::fs::write(bug41_os(&ext2), b"1.2.3.4/32\n5.6.7.8/32\n").unwrap();
    ASSERT_TRUE!(crate::blocklist::Blocklists__Blocklist::saveNew(&ext1, &bin1, true).is_some());
    ASSERT_TRUE!(crate::blocklist::Blocklists__Blocklist::saveNew(&ext2, &bin2, true).is_some());
    let one = std::fs::read(bug41_os(&bin1)).unwrap();
    let two = std::fs::read(bug41_os(&bin2)).unwrap();
    let record_len = two.len() - one.len();
    // a valid file with the format prefix and zero records
    let bin = bug41_path(this, b"bug41-empty.bin");
    std::fs::write(bug41_os(&bin), &one[..one.len() - record_len]).unwrap();
    let blocklist = crate::blocklist::Blocklists__Blocklist::new__2(&bin, true);
    let addr = tr_address::from_string(b"1.2.3.4").unwrap();
    EXPECT_FALSE!(blocklist.contains(&addr));
    EXPECT_EQ!(0, blocklist.size());
    // the file is not read again: a rule written now is not seen by this blocklist
    std::fs::write(bug41_os(&bin), &one).unwrap();
    EXPECT_FALSE!(blocklist.contains(&addr));
    EXPECT_EQ!(0, blocklist.size());
});

// UB-blocklist-002: a bin file name shorter than ".bin" made saveNew() slice out of range and panic.
TEST_F!(BlocklistTest, bug41SaveNewRejectsBinFileWithoutSuffix, |this| {
    let ext = bug41_path(this, b"bug41-short.txt");
    std::fs::write(bug41_os(&ext), b"1.2.3.4/32\n").unwrap();
    EXPECT_TRUE!(crate::blocklist::Blocklists__Blocklist::saveNew(&ext, b"ab", true).is_none());
});

// NW-B6: a read error in a blocklist source file is reported as an error (parseFile() logs it and keeps the rules read
// so far); before the fix read_until(..).unwrap_or(0) turned it into a silent end of file.
TEST!(BlocklistTest, bug41ReadErrorIsNotEndOfFile, {
    struct FailAfter<'a>(&'a [u8]);
    impl std::io::Read for FailAfter<'_> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            if self.0.is_empty() {
                return Err(std::io::Error::other("injected read error"));
            }
            let n = buf.len().min(self.0.len());
            buf[..n].copy_from_slice(&self.0[..n]);
            self.0 = &self.0[n..];
            Ok(n)
        }
    }
    let mut reader = std::io::BufReader::new(FailAfter(b"1.2.3.4/32\n"));
    let mut line = Vec::new();
    EXPECT_TRUE!(crate::blocklist::read_blocklist_line(&mut reader, &mut line).unwrap());
    EXPECT_EQ!(sv!("1.2.3.4/32"), &line[..]);
    EXPECT_TRUE!(crate::blocklist::read_blocklist_line(&mut reader, &mut line).is_err());
    // a clean end of input is Ok(false)
    let mut eof = std::io::BufReader::new(&b""[..]);
    EXPECT_FALSE!(crate::blocklist::read_blocklist_line(&mut eof, &mut line).unwrap());
});
