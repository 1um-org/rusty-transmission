use crate::*;
//@ upstream: tests/libtransmission/error-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/error.h>
use crate::error::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| #include "gtest/gtest.h"
// [no-equivalent: replaced library googletest]
//|
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST(Error, errorSet)
//| {
TEST!(Error, errorSet, {
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(error.has_value()) << error;
    EXPECT_FALSE!(error.has_value(); error);
//|     error.set(2, "oops"sv);
    error.set__2(2, sv!("oops"));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_TRUE(error.has_value()) << error;
    EXPECT_TRUE!(error.has_value(); error);
//|     EXPECT_EQ(2, error.code());
    EXPECT_EQ!(2, error.code());
//|     EXPECT_EQ("oops"sv, error.message());
    EXPECT_EQ!(sv!("oops"), error.message());
//|
//|     error.prefix_message("error: ");
    error.prefix_message(sv!("error: "));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_TRUE(error.has_value()) << error;
    EXPECT_TRUE!(error.has_value(); error);
//|     EXPECT_EQ(2, error.code());
    EXPECT_EQ!(2, error.code());
//|     EXPECT_EQ("error: oops"sv, error.message());
    EXPECT_EQ!(sv!("error: oops"), error.message());
//|
//|     error = {};
    error = tr_error::new();
//|     EXPECT_FALSE(error) << error;
    EXPECT_FALSE!(error.operator_bool(); error);
//|     EXPECT_FALSE(error.has_value()) << error;
    EXPECT_FALSE!(error.has_value(); error);
//| }
});
