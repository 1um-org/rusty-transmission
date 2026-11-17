use crate::*;
use std::ffi::c_char;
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
    buf.append__2(&&Value[0..5]);
//|     EXPECT_EQ(Value.substr(0, 5), buf.sv());
    EXPECT_EQ!(&Value[0..5], buf.sv());
//|
//|     buf.append(Value.substr(5));
    buf.append__2(&&Value[5..]);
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
    buf.operator_assign(&Value);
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
    let mut buf = tr_pathbuf::new__2((Value,));
//|     EXPECT_STREQ(Value, buf.c_str());
    EXPECT_EQ!(Value.to_bytes(), buf.sv());
//|     EXPECT_EQ(strlen(Value), std::size(buf));
    let uv = Value.count_bytes();
    EXPECT_EQ!(uv, buf.size());
//|
//|     buf = tr_pathbuf{ "H", Value + 1 };
    // [deviation: strbuf_test.002]
    buf.operator_move_assign(&mut tr_pathbuf::new__2((c"H", Value.to_bytes()[1..].as_ref() as &[u8])));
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
    let mut buf = tr_pathbuf::new__2((Value,));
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
    let mut buf = tr_pathbuf::new__2((Value,));
//|     EXPECT_EQ(Value, buf.sv());
    EXPECT_EQ!(Value, buf.sv());
//|
//|     buf = tr_pathbuf{ Value.substr(7, 5), Value.substr(5, 2), Value.substr(0, 5), Value.substr(12, 1) };
    buf.operator_move_assign(&mut tr_pathbuf::new__2((&Value[7..12], &Value[5..7], &Value[0..5], &Value[12..13])));
//|     EXPECT_EQ("World, Hello!"sv, buf.sv());
    EXPECT_EQ!(sv!("World, Hello!"), buf.sv());
//|
//|     buf = tr_pathbuf{ "Hello, ", "World!" };
    buf.operator_move_assign(&mut tr_pathbuf::new__2((c"Hello, ", c"World!")));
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
    let mut buf = tr_strbuf::<u8, 10>::new();
//|     buf.append(Value.substr(0, 5));
    buf.append__2(&&Value[0..5]);
//|     auto const* const data_stack = std::data(buf);
    let data_stack: *const u8 = buf.data();
//|     buf.append(Value.substr(5));
    buf.append__2(&&Value[5..]);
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
        let mut buf = tr_pathbuf::new__2((Value1,));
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
        let buf = tr_pathbuf::new__2((Value1,));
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
        let mut buf = tr_pathbuf::new__2((Value,));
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
        let buf = tr_pathbuf::new__2((Value,));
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
        return tr_pathbuf::new__2((Value,));
//|     };
    };
//|     auto const path = generator();
    let path = generator();
//|     EXPECT_EQ(Value, path.sv());
    EXPECT_EQ!(Value, path.sv());
//|     EXPECT_EQ(Value, path.c_str());
    // [deviation: strbuf_test.003]
    // SAFETY: path.c_str() is NUL-terminated and path outlives this use.
    let uv = unsafe { crate::shim::cstr_to_sv(path.c_str() as *const std::ffi::c_char) };
    EXPECT_EQ!(Value, uv);
//| }
});
//|
//| TEST_F(StrbufTest, startsWith)
//| {
TEST_F!(StrbufTest, startsWith, |this| {
//|     auto const buf = tr_pathbuf{ "/hello/world" };
    let buf = tr_pathbuf::new__2((c"/hello/world",));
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
    let buf = tr_pathbuf::new__2((c"/hello/world",));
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
// The slot at size() holds the NUL that ensure_sz keeps there: readable through at/operator[], and
// writable through the mutable accessors without changing size().
TEST!(StrBuf, phase6_nul_slot_at_size, {
    let mut buf = tr_pathbuf::new__2((c"abc",));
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

// The moved-from buffer is an empty Vec with no capacity (UB-tr_strbuf-001): its NUL slot at size() is
// not allocated, and the mutable accessors must not panic there; the const accessors read 0 as upstream does.
TEST!(StrBuf, phase6_moved_from_nul_slot_no_panic, {
    let mut src = tr_pathbuf::new__2((c"abc",));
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
    let mut src = tr_pathbuf::new__2((&b"abc"[..],));
    let dst = tr_pathbuf::new_move(&mut src);
    EXPECT_EQ!(&b"abc"[..], dst.sv());
    EXPECT_EQ!(0usize, src.size());
    // SAFETY: c_str() of a strbuf points at its NUL-terminated storage.
    EXPECT_EQ!(0u8, unsafe { *src.c_str() });

    let mut a = tr_pathbuf::new__2((&b"xyz"[..],));
    let mut b = tr_pathbuf::new();
    b.operator_move_assign(&mut a);
    EXPECT_EQ!(&b"xyz"[..], b.sv());
    EXPECT_EQ!(0usize, a.size());
    // SAFETY: as above.
    EXPECT_EQ!(0u8, unsafe { *a.c_str() });
});
