use crate::*;
//@ upstream: tests/libtransmission/buffer-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstddef> // std::byte
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint16_t, uint32_t, uint64_t
// [no-equivalent: #include of C++ standard library]
//| #include <memory>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/tr-buffer.h>
use crate::tr_buffer::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using BufferTest = ::libtransmission::test::TransmissionTest;
pub type BufferTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//| using Buffer = libtransmission::StackBuffer<1024, std::byte>;
pub type Buffer = StackBuffer<1024, u8>;
//|
//| TEST_F(BufferTest, startsWithInSingleSegment)
//| {
TEST_F!(BufferTest, startsWithInSingleSegment, |this| {
//|     auto constexpr Hello = "Hello, "sv;
    let Hello: &[u8] = sv!("Hello, ");
//|     auto constexpr World = "World"sv;
    let World: &[u8] = sv!("World");
//|     auto constexpr Bang = "!"sv;
    let Bang: &[u8] = sv!("!");
//|
//|     auto buf = Buffer{};
    let mut buf = Buffer::new();
//|     buf.add(Hello);
    buf.add__2(&Hello);
//|     EXPECT_TRUE(buf.starts_with(Hello));
    EXPECT_TRUE!(buf.starts_with(Hello));
//|
//|     buf.add(World);
    buf.add__2(&World);
//|     EXPECT_TRUE(buf.starts_with(Hello));
    EXPECT_TRUE!(buf.starts_with(Hello));
//|     EXPECT_TRUE(buf.starts_with("Hello, Worl"sv));
    EXPECT_TRUE!(buf.starts_with(sv!("Hello, Worl")));
//|     EXPECT_TRUE(buf.starts_with("Hello, World"sv));
    EXPECT_TRUE!(buf.starts_with(sv!("Hello, World")));
//|     EXPECT_FALSE(buf.starts_with("Hello, World!"sv));
    EXPECT_FALSE!(buf.starts_with(sv!("Hello, World!")));
//|     EXPECT_FALSE(buf.starts_with("Hello!"sv));
    EXPECT_FALSE!(buf.starts_with(sv!("Hello!")));
//|
//|     buf.add(Bang);
    buf.add__2(&Bang);
//|     EXPECT_FALSE(buf.starts_with("Hello!"));
    EXPECT_FALSE!(buf.starts_with(b"Hello!"));
//|     EXPECT_TRUE(buf.starts_with(Hello));
    EXPECT_TRUE!(buf.starts_with(Hello));
//|     EXPECT_TRUE(buf.starts_with("Hello, Worl"sv));
    EXPECT_TRUE!(buf.starts_with(sv!("Hello, Worl")));
//|     EXPECT_TRUE(buf.starts_with("Hello, World"sv));
    EXPECT_TRUE!(buf.starts_with(sv!("Hello, World")));
//|     EXPECT_TRUE(buf.starts_with("Hello, World!"sv));
    EXPECT_TRUE!(buf.starts_with(sv!("Hello, World!")));
//| }
});
//| TEST_F(BufferTest, startsWithInMultiSegment)
//| {
TEST_F!(BufferTest, startsWithInMultiSegment, |this| {
//|     auto constexpr Hello = "Hello, "sv;
    let Hello: &[u8] = sv!("Hello, ");
//|     auto constexpr World = "World"sv;
    let World: &[u8] = sv!("World");
//|     auto constexpr Bang = "!"sv;
    let Bang: &[u8] = sv!("!");
//|
//|     auto buf = std::make_unique<Buffer>();
    let mut buf: Option<Box<Buffer>> = Some(Box::new(Buffer::new()));
//|     buf->add(Buffer{ Hello });
    buf.as_mut().unwrap().add__2(&Buffer::new__2(&Hello)); // [gap: ContiguousContainer argument is a StackBuffer temporary; shim has no container-to-slice bridge yet]
//|     EXPECT_TRUE(buf->starts_with(Hello));
    EXPECT_TRUE!(buf.as_ref().unwrap().starts_with(Hello));
//|
//|     buf->add(Buffer{ World });
    buf.as_mut().unwrap().add__2(&Buffer::new__2(&World)); // [gap: ContiguousContainer argument is a StackBuffer temporary; shim has no container-to-slice bridge yet]
//|     EXPECT_TRUE(buf->starts_with(Hello));
    EXPECT_TRUE!(buf.as_ref().unwrap().starts_with(Hello));
//|     EXPECT_TRUE(buf->starts_with("Hello, Worl"sv));
    EXPECT_TRUE!(buf.as_ref().unwrap().starts_with(sv!("Hello, Worl")));
//|     EXPECT_TRUE(buf->starts_with("Hello, World"sv));
    EXPECT_TRUE!(buf.as_ref().unwrap().starts_with(sv!("Hello, World")));
//|     EXPECT_FALSE(buf->starts_with("Hello, World!"sv));
    EXPECT_FALSE!(buf.as_ref().unwrap().starts_with(sv!("Hello, World!")));
//|     EXPECT_FALSE(buf->starts_with("Hello!"sv));
    EXPECT_FALSE!(buf.as_ref().unwrap().starts_with(sv!("Hello!")));
//|
//|     buf->add(Buffer{ Bang });
    buf.as_mut().unwrap().add__2(&Buffer::new__2(&Bang)); // [gap: ContiguousContainer argument is a StackBuffer temporary; shim has no container-to-slice bridge yet]
//|     EXPECT_FALSE(buf->starts_with("Hello!"));
    EXPECT_FALSE!(buf.as_ref().unwrap().starts_with(b"Hello!"));
//|     EXPECT_TRUE(buf->starts_with(Hello));
    EXPECT_TRUE!(buf.as_ref().unwrap().starts_with(Hello));
//|     EXPECT_TRUE(buf->starts_with("Hello, Worl"sv));
    EXPECT_TRUE!(buf.as_ref().unwrap().starts_with(sv!("Hello, Worl")));
//|     EXPECT_TRUE(buf->starts_with("Hello, World"sv));
    EXPECT_TRUE!(buf.as_ref().unwrap().starts_with(sv!("Hello, World")));
//|     EXPECT_TRUE(buf->starts_with("Hello, World!"sv));
    EXPECT_TRUE!(buf.as_ref().unwrap().starts_with(sv!("Hello, World!")));
//| }
});
//|
//| TEST_F(BufferTest, Numbers)
//| {
TEST_F!(BufferTest, Numbers, |this| {
//|     for (auto i = 0; i < 100; ++i)
//|     {
    { let mut i: i32 = 0; while i < 100 {
//|         auto const expected_u8 = tr_rand_obj<uint8_t>();
        let expected_u8: u8 = tr_rand_obj::<u8>();
//|         auto const expected_u16 = tr_rand_obj<uint16_t>();
        let expected_u16: u16 = tr_rand_obj::<u16>();
//|         auto const expected_u32 = tr_rand_obj<uint32_t>();
        let expected_u32: u32 = tr_rand_obj::<u32>();
//|         auto const expected_u64 = tr_rand_obj<uint64_t>();
        let expected_u64: u64 = tr_rand_obj::<u64>();
//|
//|         auto buf = Buffer{};
        let mut buf = Buffer::new();
//|
//|         buf.add_uint8(expected_u8);
        buf.add_uint8(expected_u8);
//|         buf.add_uint16(expected_u16);
        buf.add_uint16(expected_u16);
//|         buf.add_uint32(expected_u32);
        buf.add_uint32(expected_u32);
//|         buf.add_uint64(expected_u64);
        buf.add_uint64(expected_u64);
//|
//|         EXPECT_EQ(expected_u8, buf.to_uint8());
        EXPECT_EQ!(expected_u8, buf.to_uint8());
//|         EXPECT_EQ(expected_u16, buf.to_uint16());
        EXPECT_EQ!(expected_u16, buf.to_uint16());
//|         EXPECT_EQ(expected_u32, buf.to_uint32());
        EXPECT_EQ!(expected_u32, buf.to_uint32());
//|         EXPECT_EQ(expected_u64, buf.to_uint64());
        EXPECT_EQ!(expected_u64, buf.to_uint64());
//|
//|         buf.add_uint64(expected_u64);
        buf.add_uint64(expected_u64);
//|         buf.add_uint32(expected_u32);
        buf.add_uint32(expected_u32);
//|         buf.add_uint16(expected_u16);
        buf.add_uint16(expected_u16);
//|         buf.add_uint8(expected_u8);
        buf.add_uint8(expected_u8);
//|
//|         EXPECT_EQ(expected_u64, buf.to_uint64());
        EXPECT_EQ!(expected_u64, buf.to_uint64());
//|         EXPECT_EQ(expected_u32, buf.to_uint32());
        EXPECT_EQ!(expected_u32, buf.to_uint32());
//|         EXPECT_EQ(expected_u16, buf.to_uint16());
        EXPECT_EQ!(expected_u16, buf.to_uint16());
//|         EXPECT_EQ(expected_u8, buf.to_uint8());
        EXPECT_EQ!(expected_u8, buf.to_uint8());
//|     }
        i = i.wrapping_add(1); } }
//| }
});
