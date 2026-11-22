use crate::*;
//@ upstream: tests/libtransmission/strbuf-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstring>
// [no-equivalent: #include of C++ standard library]
//| #include <iterator>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/tr-strbuf.h>
use crate::tr_strbuf::*;
use crate::tr_strbuf::tr_strbuf;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using StrbufTest = ::libtransmission::test::TransmissionTest;
pub type StrbufTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST_F(StrbufTest, append)
//| {
TEST_F!(StrbufTest, append, |this| {
//|     static auto constexpr Value = "Hello, World!"sv;
    const Value: &[u8] = sv!("Hello, World!");
//|
//|     auto buf = tr_pathbuf{};
    let mut buf = tr_pathbuf::new();
//|
//|     buf.append(Value.substr(0, 5));
    buf.append(&Value[0..5]);
//|     EXPECT_EQ(Value.substr(0, 5), buf.sv());
    EXPECT_EQ!(&Value[0..5], buf.sv());
//|
//|     buf.append(Value.substr(5));
    buf.append(&Value[5..]);
//|     EXPECT_EQ(Value, buf.sv());
    EXPECT_EQ!(Value, buf.sv());
//| }
});
//|
//| TEST_F(StrbufTest, assign)
//| {
TEST_F!(StrbufTest, assign, |this| {
//|     static auto constexpr Value = "Hello, World!"sv;
    const Value: &[u8] = sv!("Hello, World!");
//|
//|     auto buf = tr_pathbuf{};
    let mut buf = tr_pathbuf::new();
//|     buf = Value;
    buf.assign(&[Value]);
//|     EXPECT_EQ(Value, buf.sv());
    EXPECT_EQ!(Value, buf.sv());
//| }
});
//|
//| TEST_F(StrbufTest, cStr)
//| {
TEST_F!(StrbufTest, cStr, |this| {
//|     static char const* const Value = "Hello, World!";
    const Value: &std::ffi::CStr = c"Hello, World!";
//|
//|     auto buf = tr_pathbuf{ Value };
    // [deviation: strbuf_test.001]
    let mut buf = tr_pathbuf::from_parts(&[Value.to_bytes()]);
//|     EXPECT_STREQ(Value, buf.c_str());
    EXPECT_EQ!(Value.to_bytes(), buf.sv());
//|     EXPECT_EQ(strlen(Value), std::size(buf));
    let uv = Value.count_bytes();
    EXPECT_EQ!(uv, buf.size());
//|
//|     buf = tr_pathbuf{ "H", Value + 1 };
    // [deviation: strbuf_test.002]
    buf.operator_move_assign(&mut tr_pathbuf::from_parts(&[c"H".to_bytes(), &Value.to_bytes()[1..]]));
//|     EXPECT_STREQ(Value, buf.c_str());
    EXPECT_EQ!(Value.to_bytes(), buf.sv());
//|     EXPECT_EQ(strlen(Value), std::size(buf));
    EXPECT_EQ!(Value.count_bytes(), buf.size());
//| }
});
//|
//| TEST_F(StrbufTest, clear)
//| {
TEST_F!(StrbufTest, clear, |this| {
//|     static auto constexpr Value = "Hello, World!"sv;
    const Value: &[u8] = sv!("Hello, World!");
//|     auto buf = tr_pathbuf{ Value };
    let mut buf = tr_pathbuf::from_parts(&[Value]);
//|     EXPECT_EQ(Value, buf.sv());
    EXPECT_EQ!(Value, buf.sv());
//|     buf.clear();
    buf.clear();
//|     EXPECT_TRUE(std::empty(buf));
    EXPECT_TRUE!(buf.empty());
//|     EXPECT_EQ(0U, std::size(buf));
    EXPECT_EQ!(0, buf.size());
//|     EXPECT_EQ(""sv, buf.sv());
    EXPECT_EQ!(sv!(""), buf.sv());
//| }
});
//|
//| TEST_F(StrbufTest, constructorDefault)
//| {
TEST_F!(StrbufTest, constructorDefault, |this| {
//|     auto buf = tr_pathbuf{};
    let mut buf = tr_pathbuf::new();
//|     EXPECT_EQ(0U, std::size(buf));
    EXPECT_EQ!(0, buf.size());
//|     EXPECT_TRUE(std::empty(buf));
    EXPECT_TRUE!(buf.empty());
//| }
});
//|
//| TEST_F(StrbufTest, constructorAssign)
//| {
TEST_F!(StrbufTest, constructorAssign, |this| {
//|     static auto constexpr Value = "Hello, World!"sv;
    const Value: &[u8] = sv!("Hello, World!");
//|
//|     auto buf = tr_pathbuf{ Value };
    let mut buf = tr_pathbuf::from_parts(&[Value]);
//|     EXPECT_EQ(Value, buf.sv());
    EXPECT_EQ!(Value, buf.sv());
//|
//|     buf = tr_pathbuf{ Value.substr(7, 5), Value.substr(5, 2), Value.substr(0, 5), Value.substr(12, 1) };
    buf.operator_move_assign(&mut tr_pathbuf::from_parts(&[&Value[7..12], &Value[5..7], &Value[0..5], &Value[12..13]]));
//|     EXPECT_EQ("World, Hello!"sv, buf.sv());
    EXPECT_EQ!(sv!("World, Hello!"), buf.sv());
//|
//|     buf = tr_pathbuf{ "Hello, ", "World!" };
    buf.operator_move_assign(&mut tr_pathbuf::from_parts(&[c"Hello, ".to_bytes(), c"World!".to_bytes()]));
//|     EXPECT_EQ(Value, buf.sv());
    EXPECT_EQ!(Value, buf.sv());
//| }
});
//|
//| TEST_F(StrbufTest, heap)
//| {
TEST_F!(StrbufTest, heap, |this| {
//|     static auto constexpr Value = "Hello, World!"sv;
    const Value: &[u8] = sv!("Hello, World!");
//|
//|     auto buf = tr_strbuf<char, 10>{};
    let mut buf = tr_strbuf::<10>::new();
//|     buf.append(Value.substr(0, 5));
    buf.append(&Value[0..5]);
//|     auto const* const data_stack = std::data(buf);
    let data_stack: *const u8 = buf.data();
//|     buf.append(Value.substr(5));
    buf.append(&Value[5..]);
//|     auto const* const data_heap = std::data(buf);
    let data_heap: *const u8 = buf.data();
//|     EXPECT_EQ(Value, buf.sv());
    EXPECT_EQ!(Value, buf.sv());
//|     EXPECT_NE(data_stack, data_heap);
    EXPECT_NE!(data_stack, data_heap);
//| }
});
//|
//| TEST_F(StrbufTest, indexOperator)
//| {
TEST_F!(StrbufTest, indexOperator, |this| {
//|     static auto constexpr Value1 = "Hello, World!"sv;
    const Value1: &[u8] = sv!("Hello, World!");
//|     static auto constexpr Value2 = "Wello, World!"sv;
    const Value2: &[u8] = sv!("Wello, World!");
//|
//|     // mutable
    // mutable
//|     {
    {
//|         auto buf = tr_pathbuf{ Value1 };
        let mut buf = tr_pathbuf::from_parts(&[Value1]);
//|         buf.at(0) = 'W';
        *buf.at(0) = b'W';
//|         EXPECT_EQ(Value2, buf.sv());
        EXPECT_EQ!(Value2, buf.sv());
//|     }
    }
//|
//|     // const
    // const
//|     {
    {
//|         auto const buf = tr_pathbuf{ Value1 };
        let buf = tr_pathbuf::from_parts(&[Value1]);
//|         EXPECT_EQ(Value1.front(), buf.at(0));
        EXPECT_EQ!(Value1[0], buf.at__2(0));
//|     }
    }
//| }
});
//|
//| TEST_F(StrbufTest, iterators)
//| {
TEST_F!(StrbufTest, iterators, |this| {
//|     static auto constexpr Value = "Hello, World!"sv;
    const Value: &[u8] = sv!("Hello, World!");
//|
//|     // mutable
    // mutable
//|     {
    {
//|         auto buf = tr_pathbuf{ Value };
        let mut buf = tr_pathbuf::from_parts(&[Value]);
//|         auto begin = std::begin(buf);
        let begin = buf.begin();
//|         auto end = std::end(buf);
        let end = buf.end();
//|         EXPECT_EQ(Value.front(), *begin);
        EXPECT_EQ!(Value[0], buf.at__2(begin));
//|         EXPECT_EQ(std::size(Value), static_cast<size_t>(std::distance(begin, end)));
        EXPECT_EQ!(Value.len(), end.wrapping_sub(begin));
//|     }
    }
//|
//|     // const
    // const
//|     {
    {
//|         auto const buf = tr_pathbuf{ Value };
        let buf = tr_pathbuf::from_parts(&[Value]);
//|         auto const begin = std::begin(buf);
        let begin = buf.begin__2();
//|         auto const end = std::end(buf);
        let end = buf.end__2();
//|         EXPECT_EQ(Value.front(), *begin);
        EXPECT_EQ!(Value[0], buf.at__2(begin));
//|         EXPECT_EQ(std::size(Value), static_cast<size_t>(std::distance(begin, end)));
        EXPECT_EQ!(Value.len(), end.wrapping_sub(begin));
//|     }
    }
//| }
});
//|
//| TEST_F(StrbufTest, move)
//| {
TEST_F!(StrbufTest, move, |this| {
//|     static auto constexpr Value = "/hello/world"sv;
    const Value: &[u8] = sv!("/hello/world");
//|
//|     auto generator = []()
//|     {
    let generator = || {
//|         return tr_pathbuf{ Value };
        return tr_pathbuf::from_parts(&[Value]);
//|     };
    };
//|     auto const path = generator();
    let path = generator();
//|     EXPECT_EQ(Value, path.sv());
    EXPECT_EQ!(Value, path.sv());
//|     EXPECT_EQ(Value, path.c_str());
    let uv = path.c_str().to_bytes();
    EXPECT_EQ!(Value, uv);
//| }
});
//|
//| TEST_F(StrbufTest, startsWith)
//| {
TEST_F!(StrbufTest, startsWith, |this| {
//|     auto const buf = tr_pathbuf{ "/hello/world" };
    let buf = tr_pathbuf::from_parts(&[c"/hello/world".to_bytes()]);
//|     EXPECT_TRUE(buf.starts_with('/'));
    EXPECT_TRUE!(buf.starts_with(&b'/'));
//|     EXPECT_TRUE(buf.starts_with("/"));
    EXPECT_TRUE!(buf.starts_with__3(c"/"));
//|     EXPECT_TRUE(buf.starts_with("/"sv));
    EXPECT_TRUE!(buf.starts_with__2(&sv!("/")));
//|     EXPECT_TRUE(buf.starts_with("/hello"));
    EXPECT_TRUE!(buf.starts_with__3(c"/hello"));
//|     EXPECT_TRUE(buf.starts_with("/hello"sv));
    EXPECT_TRUE!(buf.starts_with__2(&sv!("/hello")));
//|     EXPECT_TRUE(buf.starts_with("/hello/world"));
    EXPECT_TRUE!(buf.starts_with__3(c"/hello/world"));
//|     EXPECT_TRUE(buf.starts_with("/hello/world"sv));
    EXPECT_TRUE!(buf.starts_with__2(&sv!("/hello/world")));
//|
//|     EXPECT_FALSE(buf.starts_with('g'));
    EXPECT_FALSE!(buf.starts_with(&b'g'));
//|     EXPECT_FALSE(buf.starts_with("g"));
    EXPECT_FALSE!(buf.starts_with__3(c"g"));
//|     EXPECT_FALSE(buf.starts_with("g"sv));
    EXPECT_FALSE!(buf.starts_with__2(&sv!("g")));
//|     EXPECT_FALSE(buf.starts_with("ghello"));
    EXPECT_FALSE!(buf.starts_with__3(c"ghello"));
//|     EXPECT_FALSE(buf.starts_with("ghello"sv));
    EXPECT_FALSE!(buf.starts_with__2(&sv!("ghello")));
//|     EXPECT_FALSE(buf.starts_with("/hellg"));
    EXPECT_FALSE!(buf.starts_with__3(c"/hellg"));
//|     EXPECT_FALSE(buf.starts_with("/hellg"sv));
    EXPECT_FALSE!(buf.starts_with__2(&sv!("/hellg")));
//|     EXPECT_FALSE(buf.starts_with("/hellg/world"));
    EXPECT_FALSE!(buf.starts_with__3(c"/hellg/world"));
//|     EXPECT_FALSE(buf.starts_with("/hellg/world"sv));
    EXPECT_FALSE!(buf.starts_with__2(&sv!("/hellg/world")));
//| }
});
//|
//| TEST_F(StrbufTest, endsWith)
//| {
TEST_F!(StrbufTest, endsWith, |this| {
//|     auto const buf = tr_pathbuf{ "/hello/world" };
    let buf = tr_pathbuf::from_parts(&[c"/hello/world".to_bytes()]);
//|     EXPECT_TRUE(buf.ends_with('d'));
    EXPECT_TRUE!(buf.ends_with(&b'd'));
//|     EXPECT_TRUE(buf.ends_with("d"));
    EXPECT_TRUE!(buf.ends_with__3(c"d"));
//|     EXPECT_TRUE(buf.ends_with("d"sv));
    EXPECT_TRUE!(buf.ends_with__2(&sv!("d")));
//|     EXPECT_TRUE(buf.ends_with("world"));
    EXPECT_TRUE!(buf.ends_with__3(c"world"));
//|     EXPECT_TRUE(buf.ends_with("world"sv));
    EXPECT_TRUE!(buf.ends_with__2(&sv!("world")));
//|     EXPECT_TRUE(buf.ends_with("/hello/world"));
    EXPECT_TRUE!(buf.ends_with__3(c"/hello/world"));
//|     EXPECT_TRUE(buf.ends_with("/hello/world"sv));
    EXPECT_TRUE!(buf.ends_with__2(&sv!("/hello/world")));
//|
//|     EXPECT_FALSE(buf.ends_with('g'));
    EXPECT_FALSE!(buf.ends_with(&b'g'));
//|     EXPECT_FALSE(buf.ends_with("g"));
    EXPECT_FALSE!(buf.ends_with__3(c"g"));
//|     EXPECT_FALSE(buf.ends_with("g"sv));
    EXPECT_FALSE!(buf.ends_with__2(&sv!("g")));
//|     EXPECT_FALSE(buf.ends_with("gorld"));
    EXPECT_FALSE!(buf.ends_with__3(c"gorld"));
//|     EXPECT_FALSE(buf.ends_with("gorld"sv));
    EXPECT_FALSE!(buf.ends_with__2(&sv!("gorld")));
//|     EXPECT_FALSE(buf.ends_with("worlg"));
    EXPECT_FALSE!(buf.ends_with__3(c"worlg"));
//|     EXPECT_FALSE(buf.ends_with("worlg"sv));
    EXPECT_FALSE!(buf.ends_with__2(&sv!("worlg")));
//|     EXPECT_FALSE(buf.ends_with("/hellg/world"));
    EXPECT_FALSE!(buf.ends_with__3(c"/hellg/world"));
//|     EXPECT_FALSE(buf.ends_with("/hellg/world"sv));
    EXPECT_FALSE!(buf.ends_with__2(&sv!("/hellg/world")));
//| }
});

// ---- Rust-only section: Phase 6 U3 test, not translated from upstream.
// The slot at size() holds the NUL stored inside the buffer: readable through at/operator[], and
// writable through the mutable accessors without changing size().
TEST!(StrBuf, phase6_nul_slot_at_size, {
    let mut buf = tr_pathbuf::from_parts(&[c"abc".to_bytes()]);
    EXPECT_EQ!(3usize, buf.size());
    EXPECT_EQ!(0u8, buf.at__2(3));
    EXPECT_EQ!(0u8, buf.operator_index__2(3));
    EXPECT_EQ!(0u8, *buf.at(3));
    EXPECT_EQ!(0u8, *buf.operator_index(3));
    EXPECT_EQ!(3usize, buf.size());
    EXPECT_TRUE!(buf.starts_with(&b'a'));
    EXPECT_TRUE!(buf.ends_with(&b'c'));
    EXPECT_FALSE!(buf.ends_with(&b'a'));
    EXPECT_EQ!(b"abc".to_vec(), buf.sv().to_vec());
});

// The moved-from buffer (UB-tr_strbuf-001) is left empty and NUL-terminated: its NUL slot at size() exists,
// the mutable accessors must not panic there, and the const accessors read 0 as upstream does.
TEST!(StrBuf, phase6_moved_from_nul_slot_no_panic, {
    let mut src = tr_pathbuf::from_parts(&[c"abc".to_bytes()]);
    let dst = tr_pathbuf::new_move(&mut src);
    EXPECT_EQ!(3usize, dst.size());
    EXPECT_EQ!(0usize, src.size());
    EXPECT_EQ!(0u8, src.at__2(0));
    EXPECT_EQ!(0u8, src.operator_index__2(0));
    EXPECT_EQ!(0u8, *src.at(0));
    EXPECT_EQ!(0u8, *src.operator_index(0));
    EXPECT_EQ!(0usize, src.size());
});

// UB-tr_strbuf-001: a moved-from buffer must stay a valid, empty, NUL-terminated C string.
TEST_F!(StrbufTest, movedFromStaysNulTerminated, |this| {
    let mut src = tr_pathbuf::from_parts(&[&b"abc"[..]]);
    let dst = tr_pathbuf::new_move(&mut src);
    EXPECT_EQ!(&b"abc"[..], dst.sv());
    EXPECT_EQ!(0usize, src.size());
    EXPECT_EQ!(0u8, src.c_str().to_bytes_with_nul()[0]);

    let mut a = tr_pathbuf::from_parts(&[&b"xyz"[..]]);
    let mut b = tr_pathbuf::new();
    b.operator_move_assign(&mut a);
    EXPECT_EQ!(&b"xyz"[..], b.sv());
    EXPECT_EQ!(0usize, a.size());
    EXPECT_EQ!(0u8, a.c_str().to_bytes_with_nul()[0]);
});

// ---- Rust-only section: RW-01 golden (written on the old API, d88ae31f; COORD 99, B99).
// G1-G9 and G6b of docs/audit/batches/B99/RW-01-design.md §4.2. They pin the observable behaviour of
// tr_strbuf (bytes, size, the C view up to the first NUL, the inline-capacity heap switch, popdir, move,
// clone) before the RW-01 rewrite. The adapter module below is the only golden code that changes when
// tr_strbuf.rs is rewritten; the test bodies stay byte-identical.
mod rw01 {
    use crate::tr_strbuf::tr_strbuf;
    pub type Sb<const N: usize> = tr_strbuf<N>;
    pub fn mk3<const N: usize>(a: &[u8], b: &[u8], c: &[u8]) -> Sb<N> {
        Sb::from_parts(&[a, b, c])
    }
    pub fn app<const N: usize>(b: &mut Sb<N>, p: &[u8]) {
        b.append(p)
    }
    pub fn app_all<const N: usize>(b: &mut Sb<N>, p: &[u8], q: &[u8]) {
        b.append_all(&[p, q])
    }
    pub fn byte<const N: usize>(b: &mut Sb<N>, c: u8) {
        b.append([c])
    }
    pub fn asg2<const N: usize>(b: &mut Sb<N>, p: &[u8], q: &[u8]) {
        b.assign(&[p, q])
    }
    /// The bytes a C reader of c_str() sees: up to and including the first NUL.
    pub fn cz<const N: usize>(b: &Sb<N>) -> Vec<u8> {
        b.c_str().to_bytes_with_nul().to_vec()
    }
    pub fn nul_at<const N: usize>(b: &Sb<N>, i: usize) -> u8 {
        b.at__2(i)
    }
    pub fn take<const N: usize>(b: &mut Sb<N>) -> Sb<N> {
        std::mem::take(b)
    }
    pub fn mv<const N: usize>(dst: &mut Sb<N>, src: &mut Sb<N>) {
        *dst = std::mem::take(src)
    }
    pub fn ptr<const N: usize>(b: &mut Sb<N>) -> *const u8 {
        b.data()
    }
    pub fn mk_sb<const N: usize, const M: usize>(other: &Sb<M>, tail: &[u8]) -> Sb<N> {
        Sb::from_parts(&[other, tail])
    }
    pub fn app_sb<const N: usize, const M: usize>(b: &mut Sb<N>, other: &Sb<M>) {
        b.append(other)
    }
    pub fn len<const N: usize>(b: &Sb<N>) -> usize {
        b.len()
    }
}
use self::rw01::{app, app_all, app_sb, asg2, byte, cz, len, mk3, mk_sb, mv, nul_at, ptr, take, Sb};

fn rw01_z(content: &[u8]) -> Vec<u8> {
    let mut z = content.to_vec();
    z.push(0);
    z
}

// G1
TEST!(StrBuf, rw01_cstr_tracks_every_append, {
    let mut b = Sb::<8>::new();
    let mut want: Vec<u8> = Vec::new();
    EXPECT_EQ!(rw01_z(&want), cz(&b));
    for i in 0..20u8 {
        byte(&mut b, b'a' + i);
        want.push(b'a' + i);
        EXPECT_EQ!(want.len(), b.size());
        EXPECT_EQ!(&want[..], b.sv());
        EXPECT_EQ!(rw01_z(&want), cz(&b));
    }
    for part in [&b"0123"[..], &b"456789ABCDEF"[..], &b"xyz"[..]] {
        app(&mut b, part);
        want.extend_from_slice(part);
        EXPECT_EQ!(want.len(), b.size());
        EXPECT_EQ!(&want[..], b.sv());
        EXPECT_EQ!(rw01_z(&want), cz(&b));
    }
    EXPECT_EQ!(39usize, b.size());
    EXPECT_EQ!(&b"abcdefghijklmnopqrst0123456789ABCDEFxyz"[..], b.sv());
});

// G2
TEST!(StrBuf, rw01_clear_resize_assign_keep_nul, {
    let mut b: Sb<4096> = mk3(b"ab", b"/", b"cd");
    EXPECT_EQ!(b"ab/cd\0".to_vec(), cz(&b));
    b.resize(2);
    EXPECT_EQ!(&b"ab"[..], b.sv());
    EXPECT_EQ!(b"ab\0".to_vec(), cz(&b));
    EXPECT_EQ!(0u8, nul_at(&b, 2));
    b.resize(5);
    EXPECT_EQ!(5usize, b.size());
    EXPECT_EQ!(&b"ab\0\0\0"[..], b.sv());
    EXPECT_EQ!(b"ab\0".to_vec(), cz(&b));
    EXPECT_EQ!(0u8, nul_at(&b, 5));
    b.clear();
    EXPECT_EQ!(0usize, b.size());
    EXPECT_TRUE!(b.empty());
    EXPECT_EQ!(&b""[..], b.sv());
    EXPECT_EQ!(b"\0".to_vec(), cz(&b));
    EXPECT_EQ!(0u8, nul_at(&b, 0));
    app(&mut b, b"junk");
    asg2(&mut b, b"x", b"yz");
    EXPECT_EQ!(&b"xyz"[..], b.sv());
    EXPECT_EQ!(b"xyz\0".to_vec(), cz(&b));
    EXPECT_EQ!(0u8, nul_at(&b, 3));
});

// G3
TEST!(StrBuf, rw01_move_leaves_empty_terminated_source, {
    let mut src: Sb<4096> = mk3(b"a", b"b", b"c");
    let dst = take(&mut src);
    EXPECT_EQ!(&b"abc"[..], dst.sv());
    EXPECT_EQ!(b"abc\0".to_vec(), cz(&dst));
    EXPECT_EQ!(0usize, src.size());
    EXPECT_EQ!(b"\0".to_vec(), cz(&src));
    EXPECT_EQ!(0u8, nul_at(&src, 0));
    app(&mut src, b"q");
    EXPECT_EQ!(b"q\0".to_vec(), cz(&src));

    let mut src2: Sb<4096> = mk3(b"x", b"y", b"z");
    let mut dst2: Sb<4096> = mk3(b"old", b"", b"");
    mv(&mut dst2, &mut src2);
    EXPECT_EQ!(&b"xyz"[..], dst2.sv());
    EXPECT_EQ!(b"xyz\0".to_vec(), cz(&dst2));
    EXPECT_EQ!(0usize, src2.size());
    EXPECT_EQ!(b"\0".to_vec(), cz(&src2));
    EXPECT_EQ!(0u8, nul_at(&src2, 0));
    app(&mut src2, b"q");
    EXPECT_EQ!(b"q\0".to_vec(), cz(&src2));
});

// G4: the inline capacity N holds size() + 1 bytes (content and NUL); one more byte moves the content to the heap.
TEST!(StrBuf, rw01_heap_switch_when_size_plus_nul_exceeds_n, {
    let mut b = Sb::<8>::new();
    byte(&mut b, b'1');
    let p1 = ptr(&mut b);
    for c in b'2'..=b'7' {
        byte(&mut b, c);
        EXPECT_EQ!(p1, ptr(&mut b); format!("moved at size {}", b.size()));
    }
    EXPECT_EQ!(7usize, b.size());
    byte(&mut b, b'8');
    EXPECT_NE!(p1, ptr(&mut b));
    EXPECT_EQ!(&b"12345678"[..], b.sv());
    EXPECT_EQ!(b"12345678\0".to_vec(), cz(&b));
});

// G5
TEST!(StrBuf, rw01_popdir_table, {
    for input in [&b"/a/b/c"[..], &b"/a/b/"[..], &b"/a"[..], &b"/"[..], &b"a/b"[..], &b"a"[..], &b""[..], &b"//x"[..]] {
        let want = crate::file::tr_sys_path_dirname(input).to_vec();
        let mut b: Sb<4096> = mk3(input, b"", b"");
        let changed = b.popdir();
        EXPECT_EQ!(&want[..], b.sv(); format!("input {:?}", String::from_utf8_lossy(input)));
        EXPECT_EQ!(want != input, changed; format!("input {:?}", String::from_utf8_lossy(input)));
        EXPECT_EQ!(rw01_z(&want), cz(&b));
    }
    let mut b: Sb<4096> = mk3(b"/a/b/c", b"", b"");
    EXPECT_TRUE!(b.popdir());
    EXPECT_EQ!(&b"/a/b"[..], b.sv());
    EXPECT_EQ!(b"/a/b\0".to_vec(), cz(&b));
    let mut b: Sb<4096> = mk3(b"/a", b"", b"");
    EXPECT_TRUE!(b.popdir());
    EXPECT_EQ!(&b"/"[..], b.sv());
    EXPECT_EQ!(b"/\0".to_vec(), cz(&b));
    let mut b: Sb<4096> = mk3(b"/", b"", b"");
    EXPECT_FALSE!(b.popdir());
    EXPECT_EQ!(&b"/"[..], b.sv());
    EXPECT_EQ!(b"/\0".to_vec(), cz(&b));
});

// G6
TEST!(StrBuf, rw01_ctor_and_append_all_order, {
    let mut b: Sb<4096> = mk3(b"/dir", b"/", b"name");
    app_all(&mut b, b".part", b"");
    EXPECT_EQ!(&b"/dir/name.part"[..], b.sv());
    EXPECT_EQ!(b"/dir/name.part\0".to_vec(), cz(&b));
    app_all(&mut b, b"1", b"2");
    EXPECT_EQ!(&b"/dir/name.part12"[..], b.sv());

    let big: Vec<u8> = (0..5000u32).map(|i| b'a' + (i % 26) as u8).collect();
    let mut p: Sb<4096> = mk3(b"", b"", b"");
    app(&mut p, &big);
    EXPECT_EQ!(5000usize, p.size());
    EXPECT_EQ!(&big[..], p.sv());
    EXPECT_EQ!(rw01_z(&big), cz(&p));
    let q: Sb<4096> = mk3(&big[..10], &big[10..4999], &big[4999..]);
    EXPECT_EQ!(&big[..], q.sv());
    EXPECT_EQ!(rw01_z(&big), cz(&q));

    let e: Sb<4096> = mk3(b"", b"", b"");
    EXPECT_TRUE!(e.empty());
    EXPECT_EQ!(b"\0".to_vec(), cz(&e));
});

// G6b: a strbuf as a part and as an append argument (daemon.rs:360 pattern).
TEST!(StrBuf, rw01_strbuf_part_and_append_strbuf, {
    let other: Sb<64> = mk3(b"/base", b"/", b"file");
    let b: Sb<4096> = mk_sb(&other, b".added");
    EXPECT_EQ!(&b"/base/file.added"[..], b.sv());
    EXPECT_EQ!(b"/base/file.added\0".to_vec(), cz(&b));
    let mut c: Sb<16> = mk3(b"x", b"", b"");
    app_sb(&mut c, &other);
    EXPECT_EQ!(&b"x/base/file"[..], c.sv());
    EXPECT_EQ!(b"x/base/file\0".to_vec(), cz(&c));
    app_sb(&mut c, &other);
    EXPECT_EQ!(&b"x/base/file/base/file"[..], c.sv());
    EXPECT_EQ!(b"x/base/file/base/file\0".to_vec(), cz(&c));
    let empty: Sb<64> = mk3(b"", b"", b"");
    let d: Sb<4096> = mk_sb(&empty, b"");
    EXPECT_TRUE!(d.empty());
    EXPECT_EQ!(b"\0".to_vec(), cz(&d));
});

// G7
TEST!(StrBuf, rw01_interior_nul_cstr_is_prefix, {
    let b: Sb<4096> = mk3(b"ab", b"\0", b"cd");
    EXPECT_EQ!(5usize, b.size());
    EXPECT_EQ!(&b"ab\0cd"[..], b.sv());
    EXPECT_EQ!(b"ab\0".to_vec(), cz(&b));
});

// G8
TEST!(StrBuf, rw01_clone_eq_display, {
    let mut a: Sb<4096> = mk3(b"a", b"/", b"b");
    let c = a.clone();
    EXPECT_EQ!(a.sv(), c.sv());
    EXPECT_EQ!(b"a/b\0".to_vec(), cz(&c));
    EXPECT_EQ!(cz(&a), cz(&c));
    EXPECT_TRUE!(a == c);
    EXPECT_EQ!("a/b".to_string(), format!("{}", a));
    EXPECT_EQ!("a/b".to_string(), format!("{}", c));
    app(&mut a, b"x");
    EXPECT_EQ!(&b"a/b"[..], c.sv());
    EXPECT_EQ!(b"a/b\0".to_vec(), cz(&c));
    EXPECT_FALSE!(a == c);
    EXPECT_EQ!("a/bx".to_string(), format!("{}", a));

    let s: Sb<8> = mk3(b"0123456789", b"", b"");
    let t = s.clone();
    EXPECT_EQ!(&b"0123456789"[..], t.sv());
    EXPECT_EQ!(b"0123456789\0".to_vec(), cz(&t));
    let e: Sb<8> = mk3(b"", b"", b"");
    let f = e.clone();
    EXPECT_TRUE!(f.empty());
    EXPECT_EQ!(b"\0".to_vec(), cz(&f));
});

// G9: the generic HasCStr/AsRef views equal sv() (no NUL), and the length equals size().
TEST!(StrBuf, rw01_hascstr_matches_sv, {
    let big: Vec<u8> = (0..5000u32).map(|i| b'a' + (i % 26) as u8).collect();
    let cases: Vec<Sb<8>> = vec![
        mk3(b"", b"", b""),
        mk3(b"ab", b"", b""),
        mk3(b"ab", b"\0", b"cd"),
        mk3(b"0123456789", b"abcdef", b""),
        mk3(&big, b"", b""),
    ];
    for b in &cases {
        let t = crate::shim::HasCStr::c_str(b);
        EXPECT_EQ!(b.sv(), t.to_bytes());
        EXPECT_EQ!(b.sv(), AsRef::<[u8]>::as_ref(b));
        EXPECT_EQ!(b.size(), len(b));
    }
});

// RW-01, new code only (DEV tr_strbuf.023): a terminator overwritten through the NUL slot leaves no C string
// in the buffer; c_str() reads "" instead of past the buffer (on the old code this read was out of bounds,
// so this is not a golden).
TEST!(StrBuf, rw01_overwritten_terminator_cstr_empty, {
    let mut b: Sb<8> = mk3(b"abc", b"", b"");
    let n = b.size();
    *b.at(n) = b'x';
    EXPECT_EQ!(c"", b.c_str());
    EXPECT_EQ!(&b"abc"[..], b.sv());
    EXPECT_EQ!(3usize, b.size());
    *b.at(n) = 0;
    EXPECT_EQ!(c"abc", b.c_str());
});
