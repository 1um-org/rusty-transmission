use crate::*;
//@ upstream: tests/libtransmission/bitfield-test.cc
//| // This file Copyright (C) 2010-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <algorithm>
// [no-equivalent: #include of C++ standard library]
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint> // uint8_t
// [no-equivalent: #include of C++ standard library]
//| #include <limits>
// [no-equivalent: #include of C++ standard library]
//| #include <vector>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/crypto-utils.h>
use crate::crypto_utils::*;
//| #include <libtransmission/bitfield.h>
use crate::bitfield::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//|
//| TEST(Bitfield, count)
//| {
TEST!(Bitfield, count, {
//|     auto constexpr IterCount = size_t{ 10000U };
    const IterCount: usize = 10000;
//|
//|     for (size_t i = 0; i < IterCount; ++i)
//|     {
    { let mut i: usize = 0; while i < IterCount {
//|         // generate a random bitfield
//|         auto const bit_count = 100U + tr_rand_int(1000U);
        let bit_count: u32 = 100u32.wrapping_add(tr_rand_int::<u32>(1000));
//|         auto bf = tr_bitfield{ bit_count };
        let mut bf = tr_bitfield::new(bit_count as usize);
//|         for (size_t idx = 0U; idx < bit_count; ++idx)
//|         {
        { let mut idx: usize = 0; while idx < (bit_count as usize) {
//|             bf.set(idx, tr_rand_int(2U) != 0U);
            bf.set(idx, tr_rand_int::<u32>(2) != 0);
//|         }
            idx = idx.wrapping_add(1); } }
//|
//|         // pick arbitrary endpoints in the 1st and 2nd half of the bitfield
//|         auto const midpt = bit_count / 2U;
        let midpt: u32 = bit_count / 2;
//|         auto const begin = tr_rand_int(midpt);
        let begin: u32 = tr_rand_int::<u32>(midpt);
//|         auto const end = midpt + tr_rand_int(midpt);
        let end: u32 = midpt.wrapping_add(tr_rand_int::<u32>(midpt));
//|
//|         // test the bitfield
//|         unsigned long count1 = {};
        let mut count1: u64 = 0;
//|         for (auto j = begin; j < end; ++j)
//|         {
        { let mut j: u32 = begin; while j < end {
//|             if (bf.test(j))
//|             {
            if bf.test(j as usize) {
//|                 ++count1;
                count1 = count1.wrapping_add(1);
//|             }
            }
//|         }
            j = j.wrapping_add(1); } }
//|
//|         auto const count2 = bf.count(begin, end);
        let count2: usize = bf.count__2(begin as usize, end as usize);
//|         EXPECT_EQ(count1, count2);
        EXPECT_EQ!(count1, count2 as u64);
//|     }
        i = i.wrapping_add(1); } }
//|
//|     auto bf = tr_bitfield{ 0 };
    let mut bf = tr_bitfield::new(0);
//|     EXPECT_EQ(0U, bf.count(0, 0));
    EXPECT_EQ!(0, bf.count__2(0, 0));
//|     EXPECT_EQ(0U, bf.count(0, 1));
    EXPECT_EQ!(0, bf.count__2(0, 1));
//|
//|     bf = tr_bitfield{ 100 };
    bf = tr_bitfield::new(100);
//|     EXPECT_EQ(0U, bf.count(0, 0));
    EXPECT_EQ!(0, bf.count__2(0, 0));
//|     EXPECT_EQ(0U, bf.count(0, 100));
    EXPECT_EQ!(0, bf.count__2(0, 100));
//|     bf.set_has_all();
    bf.set_has_all();
//|     EXPECT_EQ(0U, bf.count(0, 0));
    EXPECT_EQ!(0, bf.count__2(0, 0));
//|     EXPECT_EQ(1U, bf.count(0, 1));
    EXPECT_EQ!(1, bf.count__2(0, 1));
//|     EXPECT_EQ(100U, bf.count(0, 100));
    EXPECT_EQ!(100, bf.count__2(0, 100));
//| }
});
//|
//| TEST(Bitfield, ctorFromFlagArray)
//| {
TEST!(Bitfield, ctorFromFlagArray, {
//|     auto constexpr Tests = std::array<std::array<bool, 10>, 3>{ {
//|         { false, true, false, true, false, false, true, false, false, true }, // mixed
//|         { true, true, true, true, true, true, true, true, true, true }, // have all
//|         { false, false, false, false, false, false, false, false, false, false }, // have none
//|     } };
    const Tests: [[bool; 10]; 3] = [
        [false, true, false, true, false, false, true, false, false, true],
        [true, true, true, true, true, true, true, true, true, true],
        [false, false, false, false, false, false, false, false, false, false],
    ];
//|
//|     for (auto const& flags : Tests)
//|     {
    for flags in Tests.iter() {
//|         size_t const true_count = std::count(std::begin(flags), std::end(flags), true);
        let true_count: usize = flags.iter().filter(|&&f| f == true).count();
//|         size_t const n = std::size(flags);
        let n: usize = flags.len();
//|         bool const have_all = true_count == n;
        let have_all: bool = true_count == n;
//|         bool const have_none = true_count == 0;
        let have_none: bool = true_count == 0;
//|
//|         auto bf = tr_bitfield(n);
        let mut bf = tr_bitfield::new(n);
//|         bf.set_from_bools(std::data(flags), std::size(flags));
        bf.set_from_bool_slice(flags);
//|
//|         EXPECT_EQ(n, bf.size());
        EXPECT_EQ!(n, bf.size());
//|         EXPECT_EQ(have_all, bf.has_all());
        EXPECT_EQ!(have_all, bf.has_all());
//|         EXPECT_EQ(have_none, bf.has_none());
        EXPECT_EQ!(have_none, bf.has_none());
//|         EXPECT_EQ(true_count, bf.count());
        EXPECT_EQ!(true_count, bf.count());
//|
//|         for (size_t i = 0; i < std::size(flags); ++i)
//|         {
        { let mut i: usize = 0; while i < flags.len() {
//|             EXPECT_EQ(flags[i], bf.test(i));
            EXPECT_EQ!(flags[i], bf.test(i));
//|         }
            i = i.wrapping_add(1); } }
//|     }
    }
//| }
});
//|
//| TEST(Bitfield, setRaw)
//| {
TEST!(Bitfield, setRaw, {
//|     auto constexpr TestByte = uint8_t{ 10 };
    const TestByte: u8 = 10;
//|     auto constexpr TestByteTrueBits = 2;
    const TestByteTrueBits: i32 = 2;
//|
//|     auto raw = std::vector<uint8_t>(100, TestByte);
    let mut raw: Vec<u8> = vec![TestByte; 100];
//|
//|     auto bf = tr_bitfield(std::size(raw) * 8);
    let mut bf = tr_bitfield::new(raw.len().wrapping_mul(8));
//|     bf.set_raw(std::data(raw), std::size(raw));
    bf.set_raw_slice(&raw);
//|     EXPECT_EQ(TestByteTrueBits * std::size(raw), bf.count());
    EXPECT_EQ!((TestByteTrueBits as usize).wrapping_mul(raw.len()), bf.count());
//|
//|     // The first byte of the bitfield corresponds to indices 0 - 7
//|     // from high bit to low bit, respectively. The next one 8-15, etc.
//|     // Spare bits at the end are set to zero.
//|     auto test = uint8_t{};
    let mut test: u8 = 0;
//|     for (int i = 0; i < 8; ++i)
//|     {
    { let mut i: i32 = 0; while i < 8 {
//|         if (bf.test(i))
//|         {
        if bf.test(i as usize) {
//|             test |= (1 << (7 - i));
            test = ((test as i32) | (1i32 << (7 - i))) as u8;
//|         }
        }
//|     }
        i += 1; } }
//|     EXPECT_EQ(TestByte, test);
    EXPECT_EQ!(TestByte, test);
//|     EXPECT_EQ(raw, bf.raw());
    EXPECT_EQ!(raw, bf.raw());
//|
//|     // check that has-all bitfield gets all-true
//|     bf = tr_bitfield(std::size(raw) * 8);
    bf = tr_bitfield::new(raw.len().wrapping_mul(8));
//|     bf.set_has_all();
    bf.set_has_all();
//|     raw = bf.raw();
    raw = bf.raw();
//|     EXPECT_EQ(std::size(bf) / 8, std::size(raw));
    EXPECT_EQ!(bf.size() / 8, raw.len());
//|     EXPECT_EQ(std::numeric_limits<unsigned char>::max(), raw[0]);
    EXPECT_EQ!(u8::MAX, raw[0]);
//|
//|     // check that the spare bits t the end are zero
//|     bf = tr_bitfield{ 1 };
    bf = tr_bitfield::new(1);
//|     uint8_t const by = std::numeric_limits<uint8_t>::max();
    let by: u8 = u8::MAX;
//|     bf.set_raw(&by, 1);
    bf.set_raw_slice(std::slice::from_ref(&by));
//|     EXPECT_TRUE(bf.has_all());
    EXPECT_TRUE!(bf.has_all());
//|     EXPECT_FALSE(bf.has_none());
    EXPECT_FALSE!(bf.has_none());
//|     EXPECT_EQ(1U, bf.count());
    EXPECT_EQ!(1, bf.count());
//|     raw = bf.raw();
    raw = bf.raw();
//|     EXPECT_EQ(1U, std::size(raw));
    EXPECT_EQ!(1, raw.len());
//|     EXPECT_EQ(1 << 7, raw[0]);
    EXPECT_EQ!(1i32 << 7, raw[0] as i32);
//| }
});
//|
//| TEST(Bitfield, bitfields)
//| {
TEST!(Bitfield, bitfields, {
//|     unsigned int const bitcount = 500;
    let bitcount: u32 = 500;
//|     tr_bitfield field(bitcount);
    let mut field = tr_bitfield::new(bitcount as usize);
//|
//|     // test tr_bitfield::set()
//|     for (unsigned int i = 0; i < bitcount; i++)
//|     {
    { let mut i: u32 = 0; while i < bitcount {
//|         if (i % 7 == 0)
//|         {
        if i % 7 == 0 {
//|             field.set(i);
            field.set(i as usize, true);
//|         }
        }
//|     }
        i = i.wrapping_add(1); } }
//|
//|     for (unsigned int i = 0; i < bitcount; i++)
//|     {
    { let mut i: u32 = 0; while i < bitcount {
//|         EXPECT_EQ(field.test(i), (i % 7 == 0));
        EXPECT_EQ!(field.test(i as usize), (i % 7 == 0));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     /* test tr_bitfield::setSpan */
//|     field.set_span(0, bitcount);
    field.set_span(0, bitcount as usize, true);
//|
//|     for (unsigned int i = 0; i < bitcount; i++)
//|     {
    { let mut i: u32 = 0; while i < bitcount {
//|         EXPECT_TRUE(field.test(i));
        EXPECT_TRUE!(field.test(i as usize));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     /* test tr_bitfield::clearBit */
//|     for (unsigned int i = 0; i < bitcount; i++)
//|     {
    { let mut i: u32 = 0; while i < bitcount {
//|         if (i % 7 != 0)
//|         {
        if i % 7 != 0 {
//|             field.unset(i);
            field.unset(i as usize);
//|         }
        }
//|     }
        i = i.wrapping_add(1); } }
//|
//|     for (unsigned int i = 0; i < bitcount; i++)
//|     {
    { let mut i: u32 = 0; while i < bitcount {
//|         EXPECT_EQ(field.test(i), (i % 7 == 0));
        EXPECT_EQ!(field.test(i as usize), (i % 7 == 0));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     /* test tr_bitfield::clearBitRange in the middle of a boundary */
//|     field.set_span(0, 64);
    field.set_span(0, 64, true);
//|     field.unset_span(4, 21);
    field.unset_span(4, 21);
//|
//|     for (unsigned int i = 0; i < 64; i++)
//|     {
    { let mut i: u32 = 0; while i < 64 {
//|         EXPECT_EQ(field.test(i), (i < 4 || i >= 21));
        EXPECT_EQ!(field.test(i as usize), (i < 4 || i >= 21));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     /* test tr_bitfield::clearBitRange on the boundaries */
//|     field.set_span(0, 64);
    field.set_span(0, 64, true);
//|     field.unset_span(8, 24);
    field.unset_span(8, 24);
//|
//|     for (unsigned int i = 0; i < 64; i++)
//|     {
    { let mut i: u32 = 0; while i < 64 {
//|         EXPECT_EQ(field.test(i), (i < 8 || i >= 24));
        EXPECT_EQ!(field.test(i as usize), (i < 8 || i >= 24));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     /* test tr_bitfield::clearBitRange when begin & end is on the same word */
//|     field.set_span(0, 64);
    field.set_span(0, 64, true);
//|     field.unset_span(4, 5);
    field.unset_span(4, 5);
//|
//|     for (unsigned int i = 0; i < 64; i++)
//|     {
    { let mut i: u32 = 0; while i < 64 {
//|         EXPECT_EQ(field.test(i), (i < 4 || i >= 5));
        EXPECT_EQ!(field.test(i as usize), (i < 4 || i >= 5));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     /* test tr_bitfield::setSpan */
//|     field.unset_span(0, 64);
    field.unset_span(0, 64);
//|     field.set_span(4, 21);
    field.set_span(4, 21, true);
//|
//|     for (unsigned int i = 0; i < 64; i++)
//|     {
    { let mut i: u32 = 0; while i < 64 {
//|         EXPECT_EQ(field.test(i), (4 <= i && i < 21));
        EXPECT_EQ!(field.test(i as usize), (4 <= i && i < 21));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     /* test tr_bitfield::setSpan on the boundaries */
//|     field.unset_span(0, 64);
    field.unset_span(0, 64);
//|     field.set_span(8, 24);
    field.set_span(8, 24, true);
//|
//|     for (unsigned int i = 0; i < 64; i++)
//|     {
    { let mut i: u32 = 0; while i < 64 {
//|         EXPECT_EQ(field.test(i), (8 <= i && i < 24));
        EXPECT_EQ!(field.test(i as usize), (8 <= i && i < 24));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     /* test tr_bitfield::setSpan when begin & end is on the same word */
//|     field.unset_span(0, 64);
    field.unset_span(0, 64);
//|     field.set_span(4, 5);
    field.set_span(4, 5, true);
//|
//|     for (unsigned int i = 0; i < 64; i++)
//|     {
    { let mut i: u32 = 0; while i < 64 {
//|         EXPECT_EQ(field.test(i), (4 <= i && i < 5));
        EXPECT_EQ!(field.test(i as usize), (4 <= i && i < 5));
//|     }
        i = i.wrapping_add(1); } }
//|
//|     /* test tr_bitfield::setSpan when end runs beyond the end of the bitfield */
//|     field.set_has_none();
    field.set_has_none();
//|     field.set_span(100, 1000);
    field.set_span(100, 1000, true);
//|     EXPECT_FALSE(field.has_none());
    EXPECT_FALSE!(field.has_none());
//|     EXPECT_FALSE(field.has_all());
    EXPECT_FALSE!(field.has_all());
//|     EXPECT_EQ(std::size(field) - 100, field.count());
    EXPECT_EQ!(field.size().wrapping_sub(100), field.count());
//|
//|     /* test tr_bitfield::unsetSpan when it changes nothing */
//|     field.set_has_none();
    field.set_has_none();
//|     field.unset_span(0, 100);
    field.unset_span(0, 100);
//|     EXPECT_TRUE(field.has_none());
    EXPECT_TRUE!(field.has_none());
//|     EXPECT_FALSE(field.has_all());
    EXPECT_FALSE!(field.has_all());
//|     EXPECT_EQ(0U, field.count());
    EXPECT_EQ!(0, field.count());
//|
//|     /* test tr_bitfield::setSpan when it changes nothing */
//|     field.set_has_all();
    field.set_has_all();
//|     field.set_span(0, 100);
    field.set_span(0, 100, true);
//|     EXPECT_FALSE(field.has_none());
    EXPECT_FALSE!(field.has_none());
//|     EXPECT_TRUE(field.has_all());
    EXPECT_TRUE!(field.has_all());
//|     EXPECT_EQ(std::size(field), field.count());
    EXPECT_EQ!(field.size(), field.count());
//|
//|     /* test tr_bitfield::setSpan with an invalid span doesn't crash */
//|     field.set_has_all();
    field.set_has_all();
//|     field.set_span(0, 0);
    field.set_span(0, 0, true);
//|     EXPECT_TRUE(field.has_all());
    EXPECT_TRUE!(field.has_all());
//| }
});
//|
//| TEST(Bitfield, hasAllNone)
//| {
TEST!(Bitfield, hasAllNone, {
//|     {
    {
//|         tr_bitfield field(3);
        let mut field = tr_bitfield::new(3);
//|
//|         EXPECT_TRUE(!field.has_all());
        EXPECT_TRUE!(!field.has_all());
//|         EXPECT_TRUE(field.has_none());
        EXPECT_TRUE!(field.has_none());
//|
//|         field.set(0);
        field.set(0, true);
//|         EXPECT_TRUE(!field.has_all());
        EXPECT_TRUE!(!field.has_all());
//|         EXPECT_TRUE(!field.has_none());
        EXPECT_TRUE!(!field.has_none());
//|
//|         field.unset(0);
        field.unset(0);
//|         field.set(1);
        field.set(1, true);
//|         EXPECT_TRUE(!field.has_all());
        EXPECT_TRUE!(!field.has_all());
//|         EXPECT_TRUE(!field.has_none());
        EXPECT_TRUE!(!field.has_none());
//|
//|         field.unset(1);
        field.unset(1);
//|         field.set(2);
        field.set(2, true);
//|         EXPECT_TRUE(!field.has_all());
        EXPECT_TRUE!(!field.has_all());
//|         EXPECT_TRUE(!field.has_none());
        EXPECT_TRUE!(!field.has_none());
//|
//|         field.set(0);
        field.set(0, true);
//|         field.set(1);
        field.set(1, true);
//|         EXPECT_TRUE(field.has_all());
        EXPECT_TRUE!(field.has_all());
//|         EXPECT_TRUE(!field.has_none());
        EXPECT_TRUE!(!field.has_none());
//|
//|         field.set_has_none();
        field.set_has_none();
//|         EXPECT_TRUE(!field.has_all());
        EXPECT_TRUE!(!field.has_all());
//|         EXPECT_TRUE(field.has_none());
        EXPECT_TRUE!(field.has_none());
//|
//|         field.set_has_all();
        field.set_has_all();
//|         EXPECT_TRUE(field.has_all());
        EXPECT_TRUE!(field.has_all());
//|         EXPECT_TRUE(!field.has_none());
        EXPECT_TRUE!(!field.has_none());
//|     }
    }
//|
//|     {
    {
//|         tr_bitfield field(0);
        let mut field = tr_bitfield::new(0);
//|
//|         EXPECT_TRUE(!field.has_all());
        EXPECT_TRUE!(!field.has_all());
//|         EXPECT_TRUE(!field.has_none());
        EXPECT_TRUE!(!field.has_none());
//|
//|         field.set_has_none();
        field.set_has_none();
//|         EXPECT_TRUE(!field.has_all());
        EXPECT_TRUE!(!field.has_all());
//|         EXPECT_TRUE(field.has_none());
        EXPECT_TRUE!(field.has_none());
//|
//|         field.set_has_all();
        field.set_has_all();
//|         EXPECT_TRUE(field.has_all());
        EXPECT_TRUE!(field.has_all());
//|         EXPECT_TRUE(!field.has_none());
        EXPECT_TRUE!(!field.has_none());
//|     }
    }
//| }
});
//|
//| TEST(Bitfield, percent)
//| {
TEST!(Bitfield, percent, {
//|     auto field = tr_bitfield{ 100 };
    let mut field = tr_bitfield::new(100);
//|     field.set_has_all();
    field.set_has_all();
//|     EXPECT_NEAR(1.0F, field.percent(), 0.01);
    EXPECT_NEAR!(1.0f32 as f64, field.percent() as f64, 0.01f64);
//|
//|     field.set_has_none();
    field.set_has_none();
//|     EXPECT_NEAR(0.0F, field.percent(), 0.01);
    EXPECT_NEAR!(0.0f32 as f64, field.percent() as f64, 0.01f64);
//|
//|     field.set_span(0, std::size(field) / 2U);
    field.set_span(0, field.size() / 2, true);
//|     EXPECT_NEAR(0.5F, field.percent(), 0.01);
    EXPECT_NEAR!(0.5f32 as f64, field.percent() as f64, 0.01f64);
//|
//|     field.set_has_none();
    field.set_has_none();
//|     field.set_span(0, std::size(field) / 4U);
    field.set_span(0, field.size() / 4, true);
//|     EXPECT_NEAR(0.25F, field.percent(), 0.01);
    EXPECT_NEAR!(0.25f32 as f64, field.percent() as f64, 0.01f64);
//| }
});
//|
//| TEST(Bitfield, bitwiseOr)
//| {
TEST!(Bitfield, bitwiseOr, {
//|     auto a = tr_bitfield{ 100 };
    let mut a = tr_bitfield::new(100);
//|     auto b = tr_bitfield{ 100 };
    let mut b = tr_bitfield::new(100);
//|
//|     a.set_has_all();
    a.set_has_all();
//|     b.set_has_none();
    b.set_has_none();
//|     a |= b;
    a.operator_bitor_assign(&b);
//|     EXPECT_TRUE(a.has_all());
    EXPECT_TRUE!(a.has_all());
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_all();
    b.set_has_all();
//|     a |= b;
    a.operator_bitor_assign(&b);
//|     EXPECT_TRUE(a.has_all());
    EXPECT_TRUE!(a.has_all());
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_none();
    b.set_has_none();
//|     a |= b;
    a.operator_bitor_assign(&b);
//|     EXPECT_TRUE(a.has_none());
    EXPECT_TRUE!(a.has_none());
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_none();
    b.set_has_none();
//|     a.set_span(0, std::size(a) / 2U);
    a.set_span(0, a.size() / 2, true);
//|     b.set_span(std::size(a) / 2U, std::size(a));
    b.set_span(a.size() / 2, a.size(), true);
//|     EXPECT_EQ(0.5, a.percent());
    EXPECT_EQ!(0.5, a.percent());
//|     EXPECT_EQ(0.5, b.percent());
    EXPECT_EQ!(0.5, b.percent());
//|     a |= b;
    a.operator_bitor_assign(&b);
//|     EXPECT_EQ(1.0, a.percent());
    EXPECT_EQ!(1.0, a.percent());
//|     EXPECT_TRUE(a.has_all());
    EXPECT_TRUE!(a.has_all());
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_none();
    b.set_has_none();
//|     for (size_t i = 0; i < std::size(a); ++i)
//|     {
    { let mut i: usize = 0; while i < a.size() {
//|         if ((i % 2U) != 0U)
//|         {
        if (i % 2) != 0 {
//|             a.set(i);
            a.set(i, true);
//|         }
        }
//|         else
//|         {
        else {
//|             b.set(i);
            b.set(i, true);
//|         }
        }
//|     }
        i = i.wrapping_add(1); } }
//|     EXPECT_NEAR(0.5F, a.percent(), 0.01);
    EXPECT_NEAR!(0.5f32 as f64, a.percent() as f64, 0.01f64);
//|     EXPECT_NEAR(0.5F, b.percent(), 0.01);
    EXPECT_NEAR!(0.5f32 as f64, b.percent() as f64, 0.01f64);
//|     a |= b;
    a.operator_bitor_assign(&b);
//|     EXPECT_TRUE(a.has_all());
    EXPECT_TRUE!(a.has_all());
//| }
});
//|
//| TEST(Bitfield, bitwiseAnd)
//| {
TEST!(Bitfield, bitwiseAnd, {
//|     auto a = tr_bitfield{ 100 };
    let mut a = tr_bitfield::new(100);
//|     auto b = tr_bitfield{ 100 };
    let mut b = tr_bitfield::new(100);
//|
//|     a.set_has_all();
    a.set_has_all();
//|     b.set_has_none();
    b.set_has_none();
//|     a &= b;
    a.operator_bitand_assign(&b);
//|     EXPECT_TRUE(a.has_none());
    EXPECT_TRUE!(a.has_none());
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_all();
    b.set_has_all();
//|     a &= b;
    a.operator_bitand_assign(&b);
//|     EXPECT_TRUE(a.has_none());
    EXPECT_TRUE!(a.has_none());
//|
//|     a.set_has_all();
    a.set_has_all();
//|     b.set_has_all();
    b.set_has_all();
//|     a &= b;
    a.operator_bitand_assign(&b);
//|     EXPECT_TRUE(a.has_all());
    EXPECT_TRUE!(a.has_all());
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_none();
    b.set_has_none();
//|     a.set_span(0, std::size(a) / 2U);
    a.set_span(0, a.size() / 2, true);
//|     b.set_span(std::size(a) / 2U, std::size(a));
    b.set_span(a.size() / 2, a.size(), true);
//|     EXPECT_EQ(0.5, a.percent());
    EXPECT_EQ!(0.5, a.percent());
//|     EXPECT_EQ(0.5, b.percent());
    EXPECT_EQ!(0.5, b.percent());
//|     a &= b;
    a.operator_bitand_assign(&b);
//|     EXPECT_TRUE(a.has_none());
    EXPECT_TRUE!(a.has_none());
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_none();
    b.set_has_none();
//|     for (size_t i = 0; i < std::size(a); ++i)
//|     {
    { let mut i: usize = 0; while i < a.size() {
//|         if ((i % 2U) != 0U)
//|         {
        if (i % 2) != 0 {
//|             a.set(i);
            a.set(i, true);
//|         }
        }
//|         else
//|         {
        else {
//|             b.set(i);
            b.set(i, true);
//|         }
        }
//|     }
        i = i.wrapping_add(1); } }
//|     a &= b;
    a.operator_bitand_assign(&b);
//|     EXPECT_TRUE(a.has_none());
    EXPECT_TRUE!(a.has_none());
//|
//|     a.set_has_none();
    a.set_has_none();
//|     a.set_span(0U, std::size(a) / 10U);
    a.set_span(0, a.size() / 10, true);
//|     b.set_has_none();
    b.set_has_none();
//|     b.set_span(0U, std::size(a) / 20U);
    b.set_span(0, a.size() / 20, true);
//|     a &= b;
    a.operator_bitand_assign(&b);
//|     EXPECT_NEAR(0.05F, a.percent(), 0.01);
    EXPECT_NEAR!(0.05f32 as f64, a.percent() as f64, 0.01f64);
//|
//|     a.set_has_none();
    a.set_has_none();
//|     a.set_span(0U, std::size(a) / 10U);
    a.set_span(0, a.size() / 10, true);
//|     b.set_has_none();
    b.set_has_none();
//|     b.set_span(0U, std::size(a) / 20U);
    b.set_span(0, a.size() / 20, true);
//|     b &= a;
    b.operator_bitand_assign(&a);
//|     EXPECT_NEAR(0.1F, a.percent(), 0.01);
    EXPECT_NEAR!(0.1f32 as f64, a.percent() as f64, 0.01f64);
    // [no-equivalent: BUG-49 (A12-B17) upstream never checks the result of `b &= a`; 5% of the bits are set in both]
    EXPECT_NEAR!(0.05f64, b.percent() as f64, 0.01f64);
//| }
});
//|
//| TEST(Bitfield, intersects)
//| {
TEST!(Bitfield, intersects, {
//|     auto a = tr_bitfield{ 100 };
    let mut a = tr_bitfield::new(100);
//|     auto b = tr_bitfield{ 100 };
    let mut b = tr_bitfield::new(100);
//|
//|     a.set_has_all();
    a.set_has_all();
//|     b.set_has_none();
    b.set_has_none();
//|     EXPECT_FALSE(a.intersects(b));
    EXPECT_FALSE!(a.intersects(&b));
//|     EXPECT_FALSE(b.intersects(a));
    EXPECT_FALSE!(b.intersects(&a));
//|
//|     a.set_has_all();
    a.set_has_all();
//|     b.set_has_all();
    b.set_has_all();
//|     EXPECT_TRUE(a.intersects(b));
    EXPECT_TRUE!(a.intersects(&b));
//|     EXPECT_TRUE(b.intersects(a));
    EXPECT_TRUE!(b.intersects(&a));
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_none();
    b.set_has_none();
//|     EXPECT_FALSE(a.intersects(b));
    EXPECT_FALSE!(a.intersects(&b));
//|     EXPECT_FALSE(b.intersects(a));
    EXPECT_FALSE!(b.intersects(&a));
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_none();
    b.set_has_none();
//|     a.set_span(0, std::size(a) / 2U);
    a.set_span(0, a.size() / 2, true);
//|     b.set_span(std::size(a) / 2U, std::size(a));
    b.set_span(a.size() / 2, a.size(), true);
//|     EXPECT_EQ(0.5, a.percent());
    EXPECT_EQ!(0.5, a.percent());
//|     EXPECT_EQ(0.5, b.percent());
    EXPECT_EQ!(0.5, b.percent());
//|     EXPECT_FALSE(a.intersects(b));
    EXPECT_FALSE!(a.intersects(&b));
//|     EXPECT_FALSE(b.intersects(a));
    EXPECT_FALSE!(b.intersects(&a));
//|
//|     a.set_has_none();
    a.set_has_none();
//|     b.set_has_none();
    b.set_has_none();
//|     for (size_t i = 0; i < std::size(a); ++i)
//|     {
    { let mut i: usize = 0; while i < a.size() {
//|         if ((i % 2U) != 0U)
//|         {
        if (i % 2) != 0 {
//|             a.set(i);
            a.set(i, true);
//|         }
        }
//|         else
//|         {
        else {
//|             b.set(i);
            b.set(i, true);
//|         }
        }
//|     }
        i = i.wrapping_add(1); } }
//|     EXPECT_FALSE(a.intersects(b));
    EXPECT_FALSE!(a.intersects(&b));
//|     EXPECT_FALSE(b.intersects(a));
    EXPECT_FALSE!(b.intersects(&a));
//|
//|     a.set_has_none();
    a.set_has_none();
//|     a.set_span(0U, std::size(a) / 10U);
    a.set_span(0, a.size() / 10, true);
//|     b.set_has_none();
    b.set_has_none();
//|     b.set_span(0U, std::size(a) / 20U);
    b.set_span(0, a.size() / 20, true);
//|     EXPECT_TRUE(a.intersects(b));
    EXPECT_TRUE!(a.intersects(&b));
//|     EXPECT_TRUE(b.intersects(a));
    EXPECT_TRUE!(b.intersects(&a));
//|
//|     a.set_has_none();
    a.set_has_none();
//|     a.set_span(0U, std::size(a) / 10U);
    a.set_span(0, a.size() / 10, true);
//|     b.set_has_none();
    b.set_has_none();
//|     b.set_span(0U, std::size(a) / 20U);
    b.set_span(0, a.size() / 20, true);
//|     EXPECT_TRUE(a.intersects(b));
    EXPECT_TRUE!(a.intersects(&b));
//|     EXPECT_TRUE(b.intersects(a));
    EXPECT_TRUE!(b.intersects(&a));
//| }
});

// BUG-05 regression tests (A12-B12, A12-B13, A12-B14, A07-B6 bitfield half)
TEST!(Bitfield, invariantsBug05, {
    // a zero-bit bitfield from an empty BITFIELD must not claim all/seed
    let empty: [u8; 0] = [];
    let mut zero = tr_bitfield::new(0);
    zero.set_raw_slice(&empty);
    EXPECT_FALSE!(zero.has_all());
    EXPECT_TRUE!(zero.has_none());

    // empty and reversed ranges count as 0
    let flags = [true, false, true, false, true, true, false, false];
    let mut bf = tr_bitfield::new(flags.len());
    bf.set_from_bool_slice(&flags);
    EXPECT_EQ!(0, bf.count__2(5, 5));
    EXPECT_EQ!(0, bf.count__2(7, 3));

    // set past bit_count is ignored
    let mut bf = tr_bitfield::new(8);
    bf.set(9, true);
    EXPECT_EQ!(0, bf.count());
    bf.set_span(6, 20, true);
    EXPECT_EQ!(2, bf.count());
    EXPECT_TRUE!(bf.count() <= bf.size());

    // set_raw truncates an over-long buffer to the bytes needed
    let raw: [u8; 3] = [0xff, 0xff, 0xff];
    let mut bf = tr_bitfield::new(16);
    bf.set_raw_slice(&raw);
    EXPECT_EQ!(16, bf.count());
    EXPECT_TRUE!(bf.has_all());

    // zero-bit bitfield: an over-long buffer is truncated to 0 bytes
    let one: [u8; 1] = [0xff];
    let mut zero = tr_bitfield::new(0);
    zero.set_raw_slice(&one);
    EXPECT_EQ!(0, zero.count());
    EXPECT_TRUE!(zero.count() <= zero.size());
});

// BUG-49 (A12-B1): the slice forms are the safe API, the raw-pointer forms delegate to them
TEST!(Bitfield, sliceApiBug49, {
    let mut bf = tr_bitfield::new(10);
    bf.set_raw_slice(&[0xff, 0xff, 0xff]);
    EXPECT_EQ!(10usize, bf.count());
    let mut bf2 = tr_bitfield::new(10);
    // SAFETY: `bf_bytes_ptr()` points to the 3 bytes of the fixture array (moved unsafe: the callee became `unsafe fn`, RS-18)
    unsafe { bf2.set_raw(bf_bytes_ptr(), 3) };
    EXPECT_EQ!(10usize, bf2.count());
    let mut bf3 = tr_bitfield::new(0);
    bf3.set_from_bool_slice(&[true, false, true, true]);
    EXPECT_EQ!(3usize, bf3.count());
    EXPECT_TRUE!(bf3.test(0));
    EXPECT_FALSE!(bf3.test(1));
    EXPECT_TRUE!(bf3.test(3));
});

// A63-BF: set_from_bool_slice must keep the invariants (debug TR_ASSERT tripped in difftest-peer bitfield mode)
TEST!(Bitfield, setFromBoolsKeepsInvariantsA63BF, {
    // more flags than bits: the excess is ignored
    let mut bf = tr_bitfield::new(1);
    let many = [true; 23];
    bf.set_from_bool_slice(&many);
    EXPECT_TRUE!(bf.is_valid());
    EXPECT_EQ!(1usize, bf.count());
    EXPECT_TRUE!(bf.has_all());

    // rebuilding a has_all bitfield from flags must give the flags' count
    let mut bf = tr_bitfield::new(8);
    bf.set_has_all();
    bf.set_from_bool_slice(&[true, false, true, false, false, false, false, false]);
    EXPECT_TRUE!(bf.is_valid());
    EXPECT_EQ!(2usize, bf.count());
    EXPECT_FALSE!(bf.has_all());
    EXPECT_TRUE!(bf.test(0));
    EXPECT_FALSE!(bf.test(1));
    EXPECT_TRUE!(bf.test(2));
    EXPECT_FALSE!(bf.test(7));
});
fn bf_bytes_ptr() -> *const u8 {
    static BYTES: [u8; 3] = [0xff, 0xff, 0xff];
    BYTES.as_ptr()
}

// A63-BF2: set/unset past bit_count_ (any index on a zero-size bitfield) never move true_count_ out of [0, bit_count_]
TEST!(Bitfield, setUnsetOutOfRangeKeepsCountsA63BF2, {
    let mut bf = tr_bitfield::new(0);
    bf.set_has_all();
    bf.unset(5);
    EXPECT_EQ!(0usize, bf.count());
    EXPECT_TRUE!(bf.is_valid());

    // a zero-size bitfield still grows on set(n, true) (upstream; magnet torrent Haves before the metainfo)
    let mut bf = tr_bitfield::new(0);
    bf.set(3, true);
    EXPECT_EQ!(1usize, bf.count());
    EXPECT_TRUE!(bf.test(3));

    let mut bf = tr_bitfield::new(4);
    bf.set_has_all();
    bf.unset(9);
    EXPECT_EQ!(4usize, bf.count());
    bf.set(9, true);
    EXPECT_EQ!(4usize, bf.count());
    EXPECT_TRUE!(bf.is_valid());
    // in-range behaviour unchanged
    bf.unset(1);
    EXPECT_EQ!(3usize, bf.count());
    EXPECT_FALSE!(bf.test(1));
});

// A63-BF3: magnet-like zero-size bitfield: Haves before the metainfo grow it; a duplicate Have changes nothing
TEST!(Bitfield, zeroSizeGrowthDuplicateHaveA63BF3, {
    let mut bf = tr_bitfield::new(0);
    bf.set(7, true);
    bf.set(7, true);
    EXPECT_TRUE!(bf.test(7));
    EXPECT_EQ!(1usize, bf.count());
});
