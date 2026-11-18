use crate::*;
//@ upstream: tests/libtransmission/values-test.cc
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <libtransmission/values.h>
use crate::values::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using ValuesTest = ::libtransmission::test::TransmissionTest;
pub type ValuesTest = TransmissionTest;
//| using namespace libtransmission::Values;
// [no-equivalent: using-directive]
//|
//| TEST_F(ValuesTest, baseQuantity)
//| {
TEST_F!(ValuesTest, baseQuantity, |this| {
//|     auto const val = Speed{ 1, Speed::Units::MByps };
    let val = Speed::new__3(1, Value__Units::<SpeedUnits>::MByps);
//|     EXPECT_EQ(1000000UL, val.base_quantity());
    EXPECT_EQ!(1000000, val.base_quantity());
//| }
});
//|
//| TEST_F(ValuesTest, count)
//| {
TEST_F!(ValuesTest, count, |this| {
//|     auto const val = Speed{ 1, Speed::Units::MByps };
    let val = Speed::new__3(1, Value__Units::<SpeedUnits>::MByps);
//|     EXPECT_NEAR(1000U, val.count(Speed::Units::KByps), 0.0001);
    EXPECT_NEAR!(1000.0, val.count(Value__Units::<SpeedUnits>::KByps), 0.0001);
//|     EXPECT_NEAR(1U, val.count(Speed::Units::MByps), 0.0001);
    EXPECT_NEAR!(1.0, val.count(Value__Units::<SpeedUnits>::MByps), 0.0001);
//|     EXPECT_NEAR(0.001, val.count(Speed::Units::GByps), 0.0001);
    EXPECT_NEAR!(0.001, val.count(Value__Units::<SpeedUnits>::GByps), 0.0001);
//| }
});
//|
//| TEST_F(ValuesTest, toString)
//| {
TEST_F!(ValuesTest, toString, |this| {
//|     auto val = Speed{ 1, Speed::Units::MByps };
    let mut val = Speed::new__3(1, Value__Units::<SpeedUnits>::MByps);
//|     EXPECT_EQ("1 MB/s", val.to_string());
    EXPECT_EQ!(sv!("1 MB/s"), val.to_string__2());
//|
//|     val = Speed{ 1, Speed::Units::Byps };
    val = Speed::new__3(1, Value__Units::<SpeedUnits>::Byps);
//|     EXPECT_EQ(1U, val.base_quantity());
    EXPECT_EQ!(1, val.base_quantity());
//|     EXPECT_EQ("1 B/s", val.to_string());
    EXPECT_EQ!(sv!("1 B/s"), val.to_string__2());
//|
//|     val = Speed{ 10, Speed::Units::KByps };
    val = Speed::new__3(10, Value__Units::<SpeedUnits>::KByps);
//|     EXPECT_EQ("10 kB/s", val.to_string());
    EXPECT_EQ!(sv!("10 kB/s"), val.to_string__2());
//|
//|     val = Speed{ 999, Speed::Units::KByps };
    val = Speed::new__3(999, Value__Units::<SpeedUnits>::KByps);
//|     EXPECT_EQ("999 kB/s", val.to_string());
    EXPECT_EQ!(sv!("999 kB/s"), val.to_string__2());
//|
//|     val = Speed{ 99.22222, Speed::Units::KByps };
    val = Speed::new__3(99.22222, Value__Units::<SpeedUnits>::KByps);
//|     EXPECT_EQ("99.22 kB/s", val.to_string());
    EXPECT_EQ!(sv!("99.22 kB/s"), val.to_string__2());
//|
//|     val = Speed{ 999.22222, Speed::Units::KByps };
    val = Speed::new__3(999.22222, Value__Units::<SpeedUnits>::KByps);
//|     EXPECT_EQ("999.2 kB/s", val.to_string());
    EXPECT_EQ!(sv!("999.2 kB/s"), val.to_string__2());
//| }
});
//|
//| TEST_F(ValuesTest, isZero)
//| {
TEST_F!(ValuesTest, isZero, |this| {
//|     auto val = Speed{};
    let mut val = Speed::new();
//|     EXPECT_TRUE(val.is_zero());
    EXPECT_TRUE!(val.is_zero());
//|
//|     val = Speed{ 0, Speed::Units::Byps };
    val = Speed::new__3(0, Value__Units::<SpeedUnits>::Byps);
//|     EXPECT_TRUE(val.is_zero());
    EXPECT_TRUE!(val.is_zero());
//|
//|     val = Speed{ 1, Speed::Units::Byps };
    val = Speed::new__3(1, Value__Units::<SpeedUnits>::Byps);
//|     EXPECT_FALSE(val.is_zero());
    EXPECT_FALSE!(val.is_zero());
//| }
});

// ---- Rust-only section: Phase 6 U3 test, not translated from upstream.
// Every formatting branch of to_string (integral, <100, <1000, and the unit step) truncated to any buflen
// gives the prefix of the full text, is NUL-terminated inside the buffer, and writes nothing past buflen.
TEST_F!(ValuesTest, phase6_to_string_small_buffers, |this| {
    macro_rules! check_prefixes {
        ($val:expr) => {{
            let val = $val;
            let mut full = [0u8; 64];
            let full_len = val.to_string_into(&mut full).len();
            for buflen in 1..=full_len + 2 {
                let mut buf = [0xAAu8; 64];
                let out = val.to_string_into(&mut buf[..buflen]).to_vec();
                EXPECT_EQ!(std::cmp::min(full_len, buflen - 1), out.len());
                EXPECT_EQ!(full[..out.len()].to_vec(), out);
                if out.len() < buflen {
                    EXPECT_EQ!(0u8, buf[out.len()]);
                }
                EXPECT_TRUE!(buf[buflen..].iter().all(|&c| c == 0xAA));
            }
        }};
    }
    check_prefixes!(Memory::new__2(2048, MemoryUnits::Bytes));
    check_prefixes!(Memory::new__2(1536, MemoryUnits::Bytes));
    check_prefixes!(Memory::new__2(157_184, MemoryUnits::Bytes));
    check_prefixes!(Speed::new__2(999_999_999, SpeedUnits::Byps));
    check_prefixes!(Speed::new__2(1, SpeedUnits::Byps));
});

// ---- Rust-only section: RW-02 tests (distinct unit types, std::ops, Ord, the precision table).
TEST_F!(ValuesTest, rw02_ops_and_ord, |this| {
    let a = Speed::new__2(3, SpeedUnits::KByps);
    let b = Speed::new__2(2, SpeedUnits::KByps);
    EXPECT_EQ!(5000, (a + b).base_quantity());
    EXPECT_EQ!(6000, (a * 2).base_quantity());
    EXPECT_EQ!(1500, (a / 2).base_quantity());
    let mut c = a;
    c += b;
    c *= 2;
    c /= 5;
    EXPECT_EQ!(2000, c.base_quantity());
    EXPECT_TRUE!(b < a);
    EXPECT_TRUE!(a >= a);
    EXPECT_TRUE!(a != b);
    EXPECT_EQ!(std::cmp::Ordering::Less, b.cmp(&a));
    EXPECT_EQ!(a, Speed::new__3(3.0, SpeedUnits::KByps));
});

TEST_F!(ValuesTest, rw02_distinct_bases, |this| {
    // Memory is base 1024 and Storage / Speed base 1000, as separate unit types
    EXPECT_EQ!(1024, Memory::new__2(1, MemoryUnits::KBytes).base_quantity());
    EXPECT_EQ!(1000, Storage::new__2(1, StorageUnits::KBytes).base_quantity());
    EXPECT_EQ!(sv!("1 KiB"), Memory::new__2(1, MemoryUnits::KBytes).to_string__2());
    EXPECT_EQ!(sv!("1 kB"), Storage::new__2(1, StorageUnits::KBytes).to_string__2());
});

TEST_F!(ValuesTest, rw02_precision_table, |this| {
    let t = |n: u64| Storage::new__2(n, StorageUnits::Bytes).to_string();
    EXPECT_EQ!("0 B".to_string(), t(0));
    EXPECT_EQ!("999 B".to_string(), t(999));
    EXPECT_EQ!("1 kB".to_string(), t(1000));
    EXPECT_EQ!("1.50 kB".to_string(), t(1500));
    EXPECT_EQ!("15.50 kB".to_string(), t(15_500));
    EXPECT_EQ!("155.5 kB".to_string(), t(155_500));
    EXPECT_EQ!("999.9 kB".to_string(), t(999_940));
    EXPECT_EQ!("1.00 MB".to_string(), t(999_960));
    EXPECT_EQ!("1500 TB".to_string(), Storage::new__2(1500, StorageUnits::TBytes).to_string());
    EXPECT_EQ!("1.50 kB".to_string(), format!("{}", Storage::new__2(1500, StorageUnits::Bytes)));
});
