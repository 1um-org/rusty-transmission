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
    // [deviation: values_test.001]
    EXPECT_NEAR!(1000.0, val.count(Value__Units::<SpeedUnits>::KByps), 0.0001);
//|     EXPECT_NEAR(1U, val.count(Speed::Units::MByps), 0.0001);
    // [deviation: values_test.002]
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
