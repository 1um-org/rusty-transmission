use crate::*;
//@ upstream: tests/libtransmission/quark-test.cc
//| // This file Copyright (C) 2013-2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cassert>
// [no-equivalent: #include of C++ standard library]
//| #include <cstddef> // size_t
// [no-equivalent: #include of C++ standard library]
//| #include <string>
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <libtransmission/quark.h>
use crate::quark::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using QuarkTest = ::libtransmission::test::TransmissionTest;
// [deviation: quark_test.001]
pub type QuarkTest = TransmissionTest;
//|
//| TEST_F(QuarkTest, allPredefinedKeysCanBeLookedUp)
//| {
TEST_F!(QuarkTest, allPredefinedKeysCanBeLookedUp, |this| {
//|     for (size_t i = 0; i < TR_N_KEYS; ++i)
//|     {
{ let mut i: usize = 0; while i < TR_N_KEYS as usize {
//|         auto const str = tr_quark_get_string_view(i);
    let str = tr_quark_get_string_view(i);
//|         auto const q = tr_quark_lookup(str);
    let q = tr_quark_lookup(str);
//|         ASSERT_TRUE(q.has_value());
    ASSERT_TRUE!(q.is_some());
//|         assert(q.has_value());
    assert!(q.is_some()); // [gap: std assert() macro from <cassert>]
//|         EXPECT_EQ(i, *q);
    EXPECT_EQ!(i, q.unwrap());
//|     }
    i = i.wrapping_add(1); } }
//| }
});
//|
//| TEST_F(QuarkTest, newQuarkByStringView)
//| {
TEST_F!(QuarkTest, newQuarkByStringView, |this| {
//|     auto constexpr UniqueString = std::string_view{ "this string is not a predefined quark" };
    const UniqueString: &[u8] = b"this string is not a predefined quark";
//|     auto const q = tr_quark_new(UniqueString);
    let q = tr_quark_new(UniqueString);
//|     EXPECT_EQ(UniqueString, tr_quark_get_string_view(q));
    EXPECT_EQ!(UniqueString, tr_quark_get_string_view(q));
//| }
});
