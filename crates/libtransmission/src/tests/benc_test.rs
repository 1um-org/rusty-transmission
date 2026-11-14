use crate::*;
//@ upstream: tests/libtransmission/benc-test.cc
//| // This file Copyright (C) 2022 Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #include <cstdint> // int64_t
// [no-equivalent: #include of C++ standard library]
//| #include <string_view>
// [no-equivalent: #include of C++ standard library]
//|
//| #include <fmt/format.h>
// [no-equivalent: replaced library fmt]
//|
//| #include <libtransmission/benc.h>
use crate::benc::*;
use crate::benc::benc;
// [deviation: benc_test.003]
use crate::shim::*;
//| #include <libtransmission/error.h>
use crate::error::*;
//|
//| #include "test-fixtures.h"
use super::test_fixtures::*;
//|
//| using BencTest = ::libtransmission::test::TransmissionTest;
pub type BencTest = TransmissionTest;
//| using namespace std::literals;
// [no-equivalent: using-directive]
//|
//| TEST_F(BencTest, MalformedBenc)
//| {
TEST_F!(BencTest, MalformedBenc, |this| {
//|     // malformed benc seen in the wild. "119" length is incorrect.
//|     auto constexpr Benc =
//|         "d14:failure reason119:The tracker was unable to process your request. It may be down, overloaded, under attack or it just does not like you.12:min intervali1800e8:intervali1800e5:peers0:ee\n"sv;
    const Benc: &[u8] = sv!("d14:failure reason119:The tracker was unable to process your request. It may be down, overloaded, under attack or it just does not like you.12:min intervali1800e8:intervali1800e5:peers0:ee\n");
//|     auto constexpr MaxBencDepth = 8;
    const MaxBencDepth: usize = 8;
//|     using TestHandler = transmission::benc::BasicHandler<MaxBencDepth>;
    type TestHandler = benc::BasicHandler<MaxBencDepth>;
//|
//|     auto stack = transmission::benc::ParserStack<MaxBencDepth>{};
    let mut stack = benc::ParserStack::<MaxBencDepth>::new();
//|     auto handler = TestHandler{};
    let mut handler = TestHandler::new();
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_FALSE(transmission::benc::parse(Benc, stack, handler, nullptr, &error));
    EXPECT_FALSE!(benc::parse(Benc, &mut stack, &mut handler, None, Some(&mut error)));
//|     EXPECT_TRUE(error);
    EXPECT_TRUE!(error.operator_bool());
//|     EXPECT_NE(""sv, error.message());
    EXPECT_NE!(sv!(""), error.message());
//| }
});
//|
//| TEST_F(BencTest, ContextTokenIsCorrect)
//| {
TEST_F!(BencTest, ContextTokenIsCorrect, |this| {
//|     // clang-format off
//|     auto constexpr Benc =
//|         "d"
//|             "8:complete" "i3e"
//|             "10:downloaded" "i2e"
//|             "10:incomplete" "i0e"
//|             "8:interval" "i1803e"
//|             "12:min interval" "i1800e"
//|             "5:peers" "0:"
//|         "e"sv;
//|     // clang-format on
    const Benc: &[u8] = sv!("d8:completei3e10:downloadedi2e10:incompletei0e8:intervali1803e12:min intervali1800e5:peers0:e");
//|
//|     auto constexpr MaxBencDepth = 32;
    const MaxBencDepth: usize = 32;
//|     struct ContextHandler final : public transmission::benc::BasicHandler<MaxBencDepth>
//|     {
//|         using BasicHandler = transmission::benc::BasicHandler<MaxBencDepth>;
    type ContextHandler__BasicHandler = benc::BasicHandler<MaxBencDepth>;
//|
//|         bool StartArray(Context const& context) override
//|         {
// [deviation: benc_test.002]
impl ContextHandler {
    pub fn StartArray(&mut self, context: &benc::Handler__Context) -> bool {
//|             BasicHandler::StartArray(context);
            ContextHandler__BasicHandler::StartArray(&mut self.base, context);
//|             EXPECT_EQ("l"sv, context.raw());
            EXPECT_EQ!(sv!("l"), context.raw());
//|             return true;
            return true;
//|         }
    }
}
//|
//|         bool EndArray(Context const& context) override
//|         {
impl ContextHandler {
    pub fn EndArray(&mut self, context: &benc::Handler__Context) -> bool {
//|             BasicHandler::EndArray(context);
            ContextHandler__BasicHandler::EndArray(&mut self.base, context);
//|             EXPECT_EQ("e"sv, context.raw());
            EXPECT_EQ!(sv!("e"), context.raw());
//|             return true;
            return true;
//|         }
    }
}
//|
//|         bool StartDict(Context const& context) override
//|         {
impl ContextHandler {
    pub fn StartDict(&mut self, context: &benc::Handler__Context) -> bool {
//|             BasicHandler::StartDict(context);
            ContextHandler__BasicHandler::StartDict(&mut self.base, context);
//|             EXPECT_EQ("d"sv, context.raw());
            EXPECT_EQ!(sv!("d"), context.raw());
//|             return true;
            return true;
//|         }
    }
}
//|
//|         bool EndDict(Context const& context) override
//|         {
impl ContextHandler {
    pub fn EndDict(&mut self, context: &benc::Handler__Context) -> bool {
//|             BasicHandler::EndDict(context);
            ContextHandler__BasicHandler::EndDict(&mut self.base, context);
//|             EXPECT_EQ("e"sv, context.raw());
            EXPECT_EQ!(sv!("e"), context.raw());
//|             return true;
            return true;
//|         }
    }
}
//|
//|         bool Int64(int64_t value, Context const& context) override
//|         {
impl ContextHandler {
    pub fn Int64(&mut self, value: i64, context: &benc::Handler__Context) -> bool {
//|             EXPECT_EQ(fmt::format("i{:d}e", value), context.raw());
            EXPECT_EQ!(format!("i{}e", value).into_bytes(), context.raw());
//|             return true;
            return true;
//|         }
    }
}
//|
//|         bool String(std::string_view value, Context const& context) override
//|         {
impl ContextHandler {
    pub fn String(&mut self, value: &[u8], context: &benc::Handler__Context) -> bool {
//|             EXPECT_EQ(fmt::format("{:d}:{:s}", std::size(value), value), context.raw());
            EXPECT_EQ!(format!("{}:{}", value.len(), B(value)).into_bytes(), context.raw());
//|             return true;
            return true;
//|         }
    }
}
//|     };
// [deviation: benc_test.001]
impl benc::Handler__virtual for ContextHandler {
    fn base(&self) -> &benc::Handler {
        self.base.base()
    }
    fn base_mut(&mut self) -> &mut benc::Handler {
        self.base.base_mut()
    }
    fn Key(&mut self, value: &[u8], context: &benc::Handler__Context) -> bool {
        ContextHandler__BasicHandler::Key(&mut self.base, value, context)
    }
    fn StartArray(&mut self, context: &benc::Handler__Context) -> bool {
        ContextHandler::StartArray(self, context)
    }
    fn EndArray(&mut self, context: &benc::Handler__Context) -> bool {
        ContextHandler::EndArray(self, context)
    }
    fn StartDict(&mut self, context: &benc::Handler__Context) -> bool {
        ContextHandler::StartDict(self, context)
    }
    fn EndDict(&mut self, context: &benc::Handler__Context) -> bool {
        ContextHandler::EndDict(self, context)
    }
    fn Int64(&mut self, value: i64, context: &benc::Handler__Context) -> bool {
        ContextHandler::Int64(self, value, context)
    }
    fn String(&mut self, value: &[u8], context: &benc::Handler__Context) -> bool {
        ContextHandler::String(self, value, context)
    }
}
pub struct ContextHandler {
    pub base: benc::BasicHandler<MaxBencDepth>,
}
impl ContextHandler {
    pub fn new() -> Self {
        Self { base: benc::BasicHandler::<MaxBencDepth>::new() }
    }
}
//|
//|     auto stack = transmission::benc::ParserStack<MaxBencDepth>{};
    let mut stack = benc::ParserStack::<MaxBencDepth>::new();
//|     auto handler = ContextHandler{};
    let mut handler = ContextHandler::new();
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     transmission::benc::parse(Benc, stack, handler, nullptr, &error);
    benc::parse(Benc, &mut stack, &mut handler, None, Some(&mut error));
//|     EXPECT_FALSE(error);
    EXPECT_FALSE!(error.operator_bool());
//| }
});
