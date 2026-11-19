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
    type TestHandler<'a> = benc::BasicHandler<'a, MaxBencDepth>;
//|
//|     auto stack = transmission::benc::ParserStack<MaxBencDepth>{};
    let mut stack = benc::ParserStack::<MaxBencDepth>::new();
//|     auto handler = TestHandler{};
    let mut handler = TestHandler::new();
//|     auto error = tr_error{};
    let mut error = tr_error::new();
//|     EXPECT_FALSE(transmission::benc::parse(Benc, stack, handler, nullptr, &error));
    EXPECT_FALSE!(benc::parse_with_error(Benc, &mut stack, &mut handler, &mut error).is_ok());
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
    type ContextHandler__BasicHandler<'a> = benc::BasicHandler<'a, MaxBencDepth>;
//|
//|         bool StartArray(Context const& context) override
//|         {
// [deviation: benc_test.002]
impl<'a> ContextHandler<'a> {
    pub fn StartArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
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
impl<'a> ContextHandler<'a> {
    pub fn EndArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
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
impl<'a> ContextHandler<'a> {
    pub fn StartDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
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
impl<'a> ContextHandler<'a> {
    pub fn EndDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> bool {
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
impl<'a> ContextHandler<'a> {
    pub fn Int64(&mut self, value: i64, context: &mut benc::Handler__Context<'a, '_>) -> bool {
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
impl<'a> ContextHandler<'a> {
    pub fn String(&mut self, value: &[u8], context: &mut benc::Handler__Context<'a, '_>) -> bool {
//|             EXPECT_EQ(fmt::format("{:d}:{:s}", std::size(value), value), context.raw());
            EXPECT_EQ!(format!("{}:{}", value.len(), B(value)).into_bytes(), context.raw());
//|             return true;
            return true;
//|         }
    }
}
//|     };
impl<'a> benc::Handler<'a> for ContextHandler<'a> {
    fn Key(&mut self, value: &'a [u8], context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ContextHandler__BasicHandler::Key(&mut self.base, value, context))
    }
    fn StartArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ContextHandler::StartArray(self, context))
    }
    fn EndArray(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ContextHandler::EndArray(self, context))
    }
    fn StartDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ContextHandler::StartDict(self, context))
    }
    fn EndDict(&mut self, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ContextHandler::EndDict(self, context))
    }
    fn Int64(&mut self, value: i64, context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ContextHandler::Int64(self, value, context))
    }
    fn String(&mut self, value: &[u8], context: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
        benc::Cancel::check(ContextHandler::String(self, value, context))
    }
}
pub struct ContextHandler<'a> {
    pub base: benc::BasicHandler<'a, MaxBencDepth>,
}
impl<'a> ContextHandler<'a> {
    pub fn new() -> Self {
        Self { base: benc::BasicHandler::<'a, MaxBencDepth>::new() }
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
    assert!(benc::parse_with_error(Benc, &mut stack, &mut handler, &mut error).is_ok());
//|     EXPECT_FALSE(error);
    EXPECT_FALSE!(error.operator_bool());
//| }
});

// RW-03 (B45): direct tests of the `parse` API (BencError message, errno, offsets, handler cancel).
mod rw03_parse_api {
    use super::*;

    /// Cancels at the Nth integer.
    struct CancelAt(usize);
    impl<'a> benc::Handler<'a> for CancelAt {
        fn Int64(&mut self, _: i64, _: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
            self.0 -= 1;
            benc::Cancel::check(self.0 != 0)
        }
        fn String(&mut self, _: &[u8], _: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
            Ok(())
        }
        fn StartDict(&mut self, _: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
            Ok(())
        }
        fn Key(&mut self, _: &'a [u8], _: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
            Ok(())
        }
        fn EndDict(&mut self, _: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
            Ok(())
        }
        fn StartArray(&mut self, _: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
            Ok(())
        }
        fn EndArray(&mut self, _: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
            Ok(())
        }
    }

    /// (input, message, tr_error code, errno, stop offset)
    fn check(input: &[u8], message: &str, code: i32, errno: i32, offset: usize) {
        let mut stack = benc::ParserStack::<4>::new();
        let mut handler = benc::BasicHandler::<4>::new();
        let mut error = tr_error::new();
        let e = benc::parse_with_error(input, &mut stack, &mut handler, &mut error).unwrap_err();
        assert_eq!(e.to_string(), message, "{:?}", B(input));
        assert_eq!(e.errno(), errno, "{:?}", B(input));
        assert_eq!(e.offset, offset, "{:?}", B(input));
        assert_eq!(error.message(), message.as_bytes(), "{:?}", B(input));
        assert_eq!(error.code(), code, "{:?}", B(input));
        assert_eq!(super::errno(), errno, "{:?}", B(input));
    }

    #[test]
    fn BencParse_errors_message_errno_offset() {
        check(b"", "no bencoded data to parse", libc::EILSEQ, libc::EILSEQ, 0);
        check(b"li1e", "premature end-of-data reached", libc::EILSEQ, libc::EILSEQ, 4);
        check(b"ix", "Malformed benc? Unable to parse integer", libc::EILSEQ, libc::EILSEQ, 0);
        check(b"li1e3:ab", "Malformed benc? Unable to parse string", libc::EILSEQ, libc::EILSEQ, 4);
        check(b"x", "Malformed benc? invalid bencoded text", libc::EILSEQ, libc::EILSEQ, 0);
        check(b"e", "Cannot pop empty stack", libc::EILSEQ, libc::EILSEQ, 1);
        check(b"d1:ae1:x", "Premature end-of-dict found. Malformed benc?", libc::EILSEQ, libc::EILSEQ, 5);
        check(b"llllle", "Max stack depth reached; unable to continue parsing", libc::E2BIG, libc::EILSEQ, 3);
    }

    #[test]
    fn BencParse_ok_returns_end_offset() {
        let mut stack = benc::ParserStack::<4>::new();
        let mut handler = benc::BasicHandler::<4>::new();
        assert_eq!(benc::parse(b"li1ee", &mut stack, &mut handler), Ok(5));
        assert_eq!(benc::parse(b"i42etrailing", &mut stack, &mut handler), Ok(4));
    }

    #[test]
    fn BencParse_cancel_keeps_handler_error_and_sets_ecanceled() {
        let mut stack = benc::ParserStack::<4>::new();
        let mut error = tr_error::new();
        let e = benc::parse_with_error(b"li1ei2ei3ee", &mut stack, &mut CancelAt(2), &mut error).unwrap_err();
        assert_eq!(e.kind, benc::BencErrorKind::Cancelled);
        assert_eq!(e.errno(), libc::ECANCELED);
        assert_eq!(e.offset, 7);
        assert!(!error.operator_bool());
        assert_eq!(errno(), libc::ECANCELED);
    }

    #[test]
    fn BencParse_context_offsets() {
        struct Spans(Vec<(i64, i64)>);
        impl<'a> benc::Handler<'a> for Spans {
            fn Int64(&mut self, _: i64, c: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
                self.0.push(c.tokenSpan());
                Ok(())
            }
            fn String(&mut self, _: &[u8], c: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
                self.0.push(c.tokenSpan());
                Ok(())
            }
            fn StartDict(&mut self, c: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
                self.0.push(c.tokenSpan());
                Ok(())
            }
            fn Key(&mut self, _: &'a [u8], c: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
                self.0.push(c.tokenSpan());
                Ok(())
            }
            fn EndDict(&mut self, c: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
                self.0.push(c.tokenSpan());
                Ok(())
            }
            fn StartArray(&mut self, _: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
                Ok(())
            }
            fn EndArray(&mut self, _: &mut benc::Handler__Context<'a, '_>) -> Result<(), benc::Cancel> {
                Ok(())
            }
        }
        let mut stack = benc::ParserStack::<4>::new();
        let mut spans = Spans(Vec::new());
        assert_eq!(benc::parse(b"d1:ai42ee", &mut stack, &mut spans), Ok(9));
        // d, key "1:a", int "i42e", e
        assert_eq!(spans.0, vec![(0, 1), (1, 4), (4, 8), (8, 9)]);
    }
}
