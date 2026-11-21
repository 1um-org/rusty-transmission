//! Tests of the {fmt} library (upstream/third-party/fmt/test) for the paths our shim provides
//! (D-697, D-698; note docs/audit/batches/P02/B92-P02h-fmt-note.md). Original C++ lines are
//! `//|` comments; inputs and expected strings are unchanged. Every test of this file passes on
//! the shim as it was written, unmodified, except those marked `#[ignore]`: they fail on the
//! shim and wait for a BUG number (reason on the attribute).

use super::*;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// `fmt::format(fmt, args...)` with positional arguments.
macro_rules! fm {
    ($f:expr $(, $a:expr)* $(,)?) => {{
        let args: &[(&str, &dyn FmtArg)] = &[$(("", &$a)),*];
        String::from_utf8(fmt_runtime($f.as_bytes(), args)).unwrap()
    }};
}

/// `fmt::format(fmt, fmt::arg(...)...)` with named arguments.
fn fr(f: &str, args: &[(&str, &dyn FmtArg)]) -> String {
    String::from_utf8(fmt_runtime(f.as_bytes(), args)).unwrap()
}

/// The message of the panic (fmt's `format_error`) raised by `f`, or `<no panic>`.
fn throw_msg<R>(f: impl FnOnce() -> R) -> String {
    match catch_unwind(AssertUnwindSafe(f)) {
        Ok(_) => "<no panic>".to_string(),
        Err(e) => e
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
            .unwrap_or_default(),
    }
}

#[test]
fn lib_escape() {
    // format-test.cc:544
    //| TEST(format_test, escape) {
    // format-test.cc:545
    //|   EXPECT_EQ(fmt::format("{{"), "{");
    assert_eq!(fm!("{{"), "{");
    // format-test.cc:546
    //|   EXPECT_EQ(fmt::format("before {{"), "before {");
    assert_eq!(fm!("before {{"), "before {");
    // format-test.cc:547
    //|   EXPECT_EQ(fmt::format("{{ after"), "{ after");
    assert_eq!(fm!("{{ after"), "{ after");
    // format-test.cc:548
    //|   EXPECT_EQ(fmt::format("before {{ after"), "before { after");
    assert_eq!(fm!("before {{ after"), "before { after");
    // format-test.cc:550
    //|   EXPECT_EQ(fmt::format("}}"), "}");
    assert_eq!(fm!("}}"), "}");
    // format-test.cc:551
    //|   EXPECT_EQ(fmt::format("before }}"), "before }");
    assert_eq!(fm!("before }}"), "before }");
    // format-test.cc:552
    //|   EXPECT_EQ(fmt::format("}} after"), "} after");
    assert_eq!(fm!("}} after"), "} after");
    // format-test.cc:553
    //|   EXPECT_EQ(fmt::format("before }} after"), "before } after");
    assert_eq!(fm!("before }} after"), "before } after");
    // format-test.cc:555
    //|   EXPECT_EQ(fmt::format("{{}}"), "{}");
    assert_eq!(fm!("{{}}"), "{}");
    // format-test.cc:556
    //|   EXPECT_EQ(fmt::format("{{{0}}}", 42), "{42}");
    assert_eq!(fm!("{{{0}}}", 42), "{42}");
}

#[test]
fn lib_unmatched_braces_close() {
    // format-test.cc:559
    //| TEST(format_test, unmatched_braces) {
    // format-test.cc:562-563
    //|   EXPECT_THROW_MSG((void)fmt::format(runtime("}")), format_error,
    //|                    "unmatched '}' in format string");
    assert!(throw_msg(|| fm!("}")).contains("unmatched '}' in format string"));
}

#[test]
fn lib_no_args() {
    // format-test.cc:568
    //| TEST(format_test, no_args) { EXPECT_EQ(fmt::format("test"), "test"); }
    assert_eq!(fm!("test"), "test");
}

#[test]
fn lib_args_in_different_positions() {
    // format-test.cc:570
    //| TEST(format_test, args_in_different_positions) {
    // format-test.cc:571
    //|   EXPECT_EQ(fmt::format("{0}", 42), "42");
    assert_eq!(fm!("{0}", 42), "42");
    // format-test.cc:572
    //|   EXPECT_EQ(fmt::format("before {0}", 42), "before 42");
    assert_eq!(fm!("before {0}", 42), "before 42");
    // format-test.cc:573
    //|   EXPECT_EQ(fmt::format("{0} after", 42), "42 after");
    assert_eq!(fm!("{0} after", 42), "42 after");
    // format-test.cc:574
    //|   EXPECT_EQ(fmt::format("before {0} after", 42), "before 42 after");
    assert_eq!(fm!("before {0} after", 42), "before 42 after");
    // format-test.cc:575
    //|   EXPECT_EQ(fmt::format("{0} = {1}", "answer", 42), "answer = 42");
    assert_eq!(fm!("{0} = {1}", "answer", 42), "answer = 42");
    // format-test.cc:576
    //|   EXPECT_EQ(fmt::format("{1} is the {0}", "answer", 42), "42 is the answer");
    assert_eq!(fm!("{1} is the {0}", "answer", 42), "42 is the answer");
    // format-test.cc:577
    //|   EXPECT_EQ(fmt::format("{0}{1}{0}", "abra", "cad"), "abracadabra");
    assert_eq!(fm!("{0}{1}{0}", "abra", "cad"), "abracadabra");
}

#[ignore = "fails on the shim: `{0}` without arguments panics `argument index out of range`, fmt says `argument not found`"]
#[test]
fn lib_arg_errors_index_not_found() {
    // format-test.cc:580
    //| TEST(format_test, arg_errors) {
    // format-test.cc:587-588
    //|   EXPECT_THROW_MSG((void)fmt::format(runtime("{0}")), format_error,
    //|                    "argument not found");
    assert!(throw_msg(|| fm!("{0}")).contains("argument not found"));
}

#[ignore = "fails on the shim: precision counts chars, fmt counts display columns (each cat is 2 wide)"]
#[test]
fn lib_display_width_precision() {
    // format-test.cc:605
    //| TEST(format_test, display_width_precision) {
    // format-test.cc:606
    //|   EXPECT_EQ(fmt::format("{:.5}", "🐱🐱🐱"), "🐱🐱");
    assert_eq!(fm!("{:.5}", "🐱🐱🐱"), "🐱🐱");
}

#[test]
fn lib_named_arg() {
    // format-test.cc:635
    //| TEST(format_test, named_arg) {
    // format-test.cc:636-637
    //|   EXPECT_EQ("1/a/A", fmt::format("{_1}/{a_}/{A_}", fmt::arg("a_", 'a'),
    //|                                  fmt::arg("A_", "A"), fmt::arg("_1", 1)));
    assert_eq!(
        "1/a/A",
        fr("{_1}/{a_}/{A_}", &[("a_", &'a'), ("A_", &"A"), ("_1", &1)])
    );
    // format-test.cc:644
    //|   EXPECT_EQ(fmt::format("{} {two}", 1, fmt::arg("two", 2)), "1 2");
    assert_eq!(fr("{} {two}", &[("", &1), ("two", &2)]), "1 2");
    // format-test.cc:645-651
    //|   EXPECT_EQ("42",
    //|             fmt::format("{c}", fmt::arg("a", 0), fmt::arg("b", 0),
    //|                         fmt::arg("c", 42), fmt::arg("d", 0), fmt::arg("e", 0),
    //|                         fmt::arg("f", 0), fmt::arg("g", 0), fmt::arg("h", 0),
    //|                         fmt::arg("i", 0), fmt::arg("j", 0), fmt::arg("k", 0),
    //|                         fmt::arg("l", 0), fmt::arg("m", 0), fmt::arg("n", 0),
    //|                         fmt::arg("o", 0), fmt::arg("p", 0)));
    let zero = 0;
    assert_eq!(
        "42",
        fr(
            "{c}",
            &[
                ("a", &zero),
                ("b", &zero),
                ("c", &42),
                ("d", &zero),
                ("e", &zero),
                ("f", &zero),
                ("g", &zero),
                ("h", &zero),
                ("i", &zero),
                ("j", &zero),
                ("k", &zero),
                ("l", &zero),
                ("m", &zero),
                ("n", &zero),
                ("o", &zero),
                ("p", &zero)
            ]
        )
    );
    // format-test.cc:652-653
    //|   EXPECT_THROW_MSG((void)fmt::format(runtime("{a}")), format_error,
    //|                    "argument not found");
    assert!(throw_msg(|| fr("{a}", &[])).contains("argument not found"));
    // format-test.cc:654-655
    //|   EXPECT_THROW_MSG((void)fmt::format(runtime("{a}"), 42), format_error,
    //|                    "argument not found");
    assert!(throw_msg(|| fr("{a}", &[("", &42)])).contains("argument not found"));
}

#[test]
fn lib_auto_arg_index() {
    // format-test.cc:664
    //| TEST(format_test, auto_arg_index) {
    // format-test.cc:665
    //|   EXPECT_EQ(fmt::format("{}{}{}", 'a', 'b', 'c'), "abc");
    assert_eq!(fm!("{}{}{}", 'a', 'b', 'c'), "abc");
}

#[ignore = "fails on the shim: `{}` without arguments panics `argument index out of range`, fmt says `argument not found`"]
#[test]
fn lib_auto_arg_index_not_found() {
    // format-test.cc:664
    //| TEST(format_test, auto_arg_index) {
    // format-test.cc:677-678
    //|   EXPECT_THROW_MSG((void)fmt::format(runtime("{}")), format_error,
    //|                    "argument not found");
    assert!(throw_msg(|| fm!("{}")).contains("argument not found"));
}

#[test]
fn lib_empty_specs() {
    // format-test.cc:681
    //| TEST(format_test, empty_specs) { EXPECT_EQ(fmt::format("{0:}", 42), "42"); }
    assert_eq!(fm!("{0:}", 42), "42");
}

#[test]
fn lib_left_align() {
    // format-test.cc:683
    //| TEST(format_test, left_align) {
    // format-test.cc:684
    //|   EXPECT_EQ(fmt::format("{0:<4}", 42), "42  ");
    assert_eq!(fm!("{0:<4}", 42), "42  ");
    // format-test.cc:687
    //|   EXPECT_EQ(fmt::format("{0:<5}", -42), "-42  ");
    assert_eq!(fm!("{0:<5}", -42), "-42  ");
    // format-test.cc:688
    //|   EXPECT_EQ(fmt::format("{0:<5}", 42u), "42   ");
    assert_eq!(fm!("{0:<5}", 42u32), "42   ");
    // format-test.cc:689
    //|   EXPECT_EQ(fmt::format("{0:<5}", -42l), "-42  ");
    assert_eq!(fm!("{0:<5}", -42i64), "-42  ");
    // format-test.cc:690
    //|   EXPECT_EQ(fmt::format("{0:<5}", 42ul), "42   ");
    assert_eq!(fm!("{0:<5}", 42u64), "42   ");
    // format-test.cc:691
    //|   EXPECT_EQ(fmt::format("{0:<5}", -42ll), "-42  ");
    assert_eq!(fm!("{0:<5}", -42i64), "-42  ");
    // format-test.cc:692
    //|   EXPECT_EQ(fmt::format("{0:<5}", 42ull), "42   ");
    assert_eq!(fm!("{0:<5}", 42u64), "42   ");
    // format-test.cc:693
    //|   EXPECT_EQ(fmt::format("{0:<5}", -42.0), "-42  ");
    assert_eq!(fm!("{0:<5}", -42.0), "-42  ");
    // format-test.cc:694
    //|   EXPECT_EQ(fmt::format("{0:<5}", -42.0l), "-42  ");
    assert_eq!(fm!("{0:<5}", -42.0f64), "-42  ");
    // format-test.cc:695
    //|   EXPECT_EQ(fmt::format("{0:<5}", 'c'), "c    ");
    assert_eq!(fm!("{0:<5}", 'c'), "c    ");
    // format-test.cc:696
    //|   EXPECT_EQ(fmt::format("{0:<5}", "abc"), "abc  ");
    assert_eq!(fm!("{0:<5}", "abc"), "abc  ");
}

#[test]
fn lib_right_align() {
    // format-test.cc:700
    //| TEST(format_test, right_align) {
    // format-test.cc:701
    //|   EXPECT_EQ(fmt::format("{0:>4}", 42), "  42");
    assert_eq!(fm!("{0:>4}", 42), "  42");
    // format-test.cc:704
    //|   EXPECT_EQ(fmt::format("{0:>5}", -42), "  -42");
    assert_eq!(fm!("{0:>5}", -42), "  -42");
    // format-test.cc:705
    //|   EXPECT_EQ(fmt::format("{0:>5}", 42u), "   42");
    assert_eq!(fm!("{0:>5}", 42u32), "   42");
    // format-test.cc:706
    //|   EXPECT_EQ(fmt::format("{0:>5}", -42l), "  -42");
    assert_eq!(fm!("{0:>5}", -42i64), "  -42");
    // format-test.cc:707
    //|   EXPECT_EQ(fmt::format("{0:>5}", 42ul), "   42");
    assert_eq!(fm!("{0:>5}", 42u64), "   42");
    // format-test.cc:708
    //|   EXPECT_EQ(fmt::format("{0:>5}", -42ll), "  -42");
    assert_eq!(fm!("{0:>5}", -42i64), "  -42");
    // format-test.cc:709
    //|   EXPECT_EQ(fmt::format("{0:>5}", 42ull), "   42");
    assert_eq!(fm!("{0:>5}", 42u64), "   42");
    // format-test.cc:710
    //|   EXPECT_EQ(fmt::format("{0:>5}", -42.0), "  -42");
    assert_eq!(fm!("{0:>5}", -42.0), "  -42");
    // format-test.cc:711
    //|   EXPECT_EQ(fmt::format("{0:>5}", -42.0l), "  -42");
    assert_eq!(fm!("{0:>5}", -42.0f64), "  -42");
    // format-test.cc:712
    //|   EXPECT_EQ(fmt::format("{0:>5}", 'c'), "    c");
    assert_eq!(fm!("{0:>5}", 'c'), "    c");
    // format-test.cc:713
    //|   EXPECT_EQ(fmt::format("{0:>5}", "abc"), "  abc");
    assert_eq!(fm!("{0:>5}", "abc"), "  abc");
}

#[test]
fn lib_center_align() {
    // format-test.cc:717
    //| TEST(format_test, center_align) {
    // format-test.cc:718
    //|   EXPECT_EQ(fmt::format("{0:^5}", 42), " 42  ");
    assert_eq!(fm!("{0:^5}", 42), " 42  ");
    // format-test.cc:721
    //|   EXPECT_EQ(fmt::format("{0:^5}", -42), " -42 ");
    assert_eq!(fm!("{0:^5}", -42), " -42 ");
    // format-test.cc:722
    //|   EXPECT_EQ(fmt::format("{0:^5}", 42u), " 42  ");
    assert_eq!(fm!("{0:^5}", 42u32), " 42  ");
    // format-test.cc:723
    //|   EXPECT_EQ(fmt::format("{0:^5}", -42l), " -42 ");
    assert_eq!(fm!("{0:^5}", -42i64), " -42 ");
    // format-test.cc:724
    //|   EXPECT_EQ(fmt::format("{0:^5}", 42ul), " 42  ");
    assert_eq!(fm!("{0:^5}", 42u64), " 42  ");
    // format-test.cc:725
    //|   EXPECT_EQ(fmt::format("{0:^5}", -42ll), " -42 ");
    assert_eq!(fm!("{0:^5}", -42i64), " -42 ");
    // format-test.cc:726
    //|   EXPECT_EQ(fmt::format("{0:^5}", 42ull), " 42  ");
    assert_eq!(fm!("{0:^5}", 42u64), " 42  ");
    // format-test.cc:727
    //|   EXPECT_EQ(fmt::format("{0:^5}", -42.0), " -42 ");
    assert_eq!(fm!("{0:^5}", -42.0), " -42 ");
    // format-test.cc:728
    //|   EXPECT_EQ(fmt::format("{0:^5}", -42.0l), " -42 ");
    assert_eq!(fm!("{0:^5}", -42.0f64), " -42 ");
    // format-test.cc:729
    //|   EXPECT_EQ(fmt::format("{0:^5}", 'c'), "  c  ");
    assert_eq!(fm!("{0:^5}", 'c'), "  c  ");
    // format-test.cc:730
    //|   EXPECT_EQ(fmt::format("{0:^6}", "abc"), " abc  ");
    assert_eq!(fm!("{0:^6}", "abc"), " abc  ");
}

#[test]
fn lib_fill() {
    // format-test.cc:734
    //| TEST(format_test, fill) {
    // format-test.cc:739
    //|   EXPECT_EQ(fmt::format("{0:*>4}", 42), "**42");
    assert_eq!(fm!("{0:*>4}", 42), "**42");
    // format-test.cc:740
    //|   EXPECT_EQ(fmt::format("{0:*>5}", -42), "**-42");
    assert_eq!(fm!("{0:*>5}", -42), "**-42");
    // format-test.cc:741
    //|   EXPECT_EQ(fmt::format("{0:*>5}", 42u), "***42");
    assert_eq!(fm!("{0:*>5}", 42u32), "***42");
    // format-test.cc:742
    //|   EXPECT_EQ(fmt::format("{0:*>5}", -42l), "**-42");
    assert_eq!(fm!("{0:*>5}", -42i64), "**-42");
    // format-test.cc:743
    //|   EXPECT_EQ(fmt::format("{0:*>5}", 42ul), "***42");
    assert_eq!(fm!("{0:*>5}", 42u64), "***42");
    // format-test.cc:744
    //|   EXPECT_EQ(fmt::format("{0:*>5}", -42ll), "**-42");
    assert_eq!(fm!("{0:*>5}", -42i64), "**-42");
    // format-test.cc:745
    //|   EXPECT_EQ(fmt::format("{0:*>5}", 42ull), "***42");
    assert_eq!(fm!("{0:*>5}", 42u64), "***42");
    // format-test.cc:746
    //|   EXPECT_EQ(fmt::format("{0:*>5}", -42.0), "**-42");
    assert_eq!(fm!("{0:*>5}", -42.0), "**-42");
    // format-test.cc:747
    //|   EXPECT_EQ(fmt::format("{0:*>5}", -42.0l), "**-42");
    assert_eq!(fm!("{0:*>5}", -42.0f64), "**-42");
    // format-test.cc:748
    //|   EXPECT_EQ(fmt::format("{0:*<5}", 'c'), "c****");
    assert_eq!(fm!("{0:*<5}", 'c'), "c****");
    // format-test.cc:749
    //|   EXPECT_EQ(fmt::format("{0:*<5}", "abc"), "abc**");
    assert_eq!(fm!("{0:*<5}", "abc"), "abc**");
    // format-test.cc:752
    //|   EXPECT_EQ(fmt::format("{:}=", "foo"), "foo=");
    assert_eq!(fm!("{:}=", "foo"), "foo=");
    // format-test.cc:753-754
    //|   EXPECT_EQ(std::string("\0\0\0*", 4),
    //|             fmt::format(string_view("{:\0>4}", 6), '*'));
    assert_eq!(
        "\0\0\0*",
        String::from_utf8(fmt_runtime(b"{:\0>4}", &[("", &'*')])).unwrap()
    );
    // format-test.cc:755
    //|   EXPECT_EQ(fmt::format("{0:ж>4}", 42), "жж42");
    assert_eq!(fm!("{0:ж>4}", 42), "жж42");
}

#[ignore = "fails on the shim: zero fill is put before the sign (`{0:05}` of -42 gives 00-42, fmt gives -0042)"]
#[test]
fn lib_zero_flag() {
    // format-test.cc:883
    //| TEST(format_test, zero_flag) {
    // format-test.cc:884
    //|   EXPECT_EQ(fmt::format("{0:0}", 42), "42");
    assert_eq!(fm!("{0:0}", 42), "42");
    // format-test.cc:885
    //|   EXPECT_EQ(fmt::format("{0:05}", -42), "-0042");
    assert_eq!(fm!("{0:05}", -42), "-0042");
    // format-test.cc:886
    //|   EXPECT_EQ(fmt::format("{0:05}", 42u), "00042");
    assert_eq!(fm!("{0:05}", 42u32), "00042");
    // format-test.cc:887
    //|   EXPECT_EQ(fmt::format("{0:05}", -42l), "-0042");
    assert_eq!(fm!("{0:05}", -42i64), "-0042");
    // format-test.cc:888
    //|   EXPECT_EQ(fmt::format("{0:05}", 42ul), "00042");
    assert_eq!(fm!("{0:05}", 42u64), "00042");
    // format-test.cc:889
    //|   EXPECT_EQ(fmt::format("{0:05}", -42ll), "-0042");
    assert_eq!(fm!("{0:05}", -42i64), "-0042");
    // format-test.cc:890
    //|   EXPECT_EQ(fmt::format("{0:05}", 42ull), "00042");
    assert_eq!(fm!("{0:05}", 42u64), "00042");
    // format-test.cc:891
    //|   EXPECT_EQ(fmt::format("{0:07}", -42.0), "-000042");
    assert_eq!(fm!("{0:07}", -42.0), "-000042");
    // format-test.cc:892
    //|   EXPECT_EQ(fmt::format("{0:07}", -42.0l), "-000042");
    assert_eq!(fm!("{0:07}", -42.0f64), "-000042");
}

#[ignore = "fails on the shim: with an explicit align the `0` still switches the fill to zero (`{:<05}` of 42 gives 42000, fmt ignores the 0)"]
#[test]
fn lib_zero_flag_and_align() {
    // format-test.cc:904
    //| TEST(format_test, zero_flag_and_align) {
    // format-test.cc:907
    //|   EXPECT_EQ(fmt::format("{:<05}", 42), "42   ");
    assert_eq!(fm!("{:<05}", 42), "42   ");
    // format-test.cc:908
    //|   EXPECT_EQ(fmt::format("{:<05}", -42), "-42  ");
    assert_eq!(fm!("{:<05}", -42), "-42  ");
    // format-test.cc:909
    //|   EXPECT_EQ(fmt::format("{:^05}", 42), " 42  ");
    assert_eq!(fm!("{:^05}", 42), " 42  ");
    // format-test.cc:910
    //|   EXPECT_EQ(fmt::format("{:^05}", -42), " -42 ");
    assert_eq!(fm!("{:^05}", -42), " -42 ");
    // format-test.cc:911
    //|   EXPECT_EQ(fmt::format("{:>05}", 42), "   42");
    assert_eq!(fm!("{:>05}", 42), "   42");
    // format-test.cc:912
    //|   EXPECT_EQ(fmt::format("{:>05}", -42), "  -42");
    assert_eq!(fm!("{:>05}", -42), "  -42");
}

#[test]
fn lib_width() {
    // format-test.cc:915
    //| TEST(format_test, width) {
    // format-test.cc:922
    //|   EXPECT_EQ(fmt::format("{:4}", -42), " -42");
    assert_eq!(fm!("{:4}", -42), " -42");
    // format-test.cc:923
    //|   EXPECT_EQ(fmt::format("{:5}", 42u), "   42");
    assert_eq!(fm!("{:5}", 42u32), "   42");
    // format-test.cc:924
    //|   EXPECT_EQ(fmt::format("{:6}", -42l), "   -42");
    assert_eq!(fm!("{:6}", -42i64), "   -42");
    // format-test.cc:925
    //|   EXPECT_EQ(fmt::format("{:7}", 42ul), "     42");
    assert_eq!(fm!("{:7}", 42u64), "     42");
    // format-test.cc:926
    //|   EXPECT_EQ(fmt::format("{:6}", -42ll), "   -42");
    assert_eq!(fm!("{:6}", -42i64), "   -42");
    // format-test.cc:927
    //|   EXPECT_EQ(fmt::format("{:7}", 42ull), "     42");
    assert_eq!(fm!("{:7}", 42u64), "     42");
    // format-test.cc:928
    //|   EXPECT_EQ(fmt::format("{:8}", -1.23), "   -1.23");
    assert_eq!(fm!("{:8}", -1.23), "   -1.23");
    // format-test.cc:929
    //|   EXPECT_EQ(fmt::format("{:9}", -1.23l), "    -1.23");
    assert_eq!(fm!("{:9}", -1.23f64), "    -1.23");
    // format-test.cc:932
    //|   EXPECT_EQ(fmt::format("{:11}", 'x'), "x          ");
    assert_eq!(fm!("{:11}", 'x'), "x          ");
    // format-test.cc:933
    //|   EXPECT_EQ(fmt::format("{:12}", "str"), "str         ");
    assert_eq!(fm!("{:12}", "str"), "str         ");
}

#[ignore = "fails on the shim: width counts chars, fmt counts display columns (emoji and CJK are 2 wide)"]
#[test]
fn lib_width_display_columns() {
    // format-test.cc:915
    //| TEST(format_test, width) {
    // format-test.cc:934
    //|   EXPECT_EQ(fmt::format("{:*^5}", "🤡"), "*🤡**");
    assert_eq!(fm!("{:*^5}", "🤡"), "*🤡**");
    // format-test.cc:935
    //|   EXPECT_EQ(fmt::format("{:*^6}", "🤡"), "**🤡**");
    assert_eq!(fm!("{:*^6}", "🤡"), "**🤡**");
    // format-test.cc:936
    //|   EXPECT_EQ(fmt::format("{:*^8}", "你好"), "**你好**");
    assert_eq!(fm!("{:*^8}", "你好"), "**你好**");
}

#[test]
fn lib_utf8_precision() {
    // format-test.cc:1205
    //| TEST(format_test, utf8_precision) {
    // format-test.cc:1206
    //|   auto result = fmt::format("{:.4}", "caf\u00e9s");  // cafés
    let result = fm!("{:.4}", "caf\u{e9}s");
    // format-test.cc:1207
    //|   EXPECT_EQ(result, "caf\u00e9");
    assert_eq!(result, "caf\u{e9}");
}

#[test]
fn lib_hash_flag_plain() {
    // format-test.cc:832
    //| TEST(format_test, hash_flag) {
    // format-test.cc:833
    //|   EXPECT_EQ(fmt::format("{0:#}", 42), "42");
    assert_eq!(fm!("{0:#}", 42), "42");
    // format-test.cc:834
    //|   EXPECT_EQ(fmt::format("{0:#}", -42), "-42");
    assert_eq!(fm!("{0:#}", -42), "-42");
    // format-test.cc:844
    //|   EXPECT_EQ(fmt::format("{0:#}", 42u), "42");
    assert_eq!(fm!("{0:#}", 42u32), "42");
    // format-test.cc:848
    //|   EXPECT_EQ(fmt::format("{0:#}", -42l), "-42");
    assert_eq!(fm!("{0:#}", -42i64), "-42");
    // format-test.cc:853
    //|   EXPECT_EQ(fmt::format("{0:#}", 42ul), "42");
    assert_eq!(fm!("{0:#}", 42u64), "42");
    // format-test.cc:857
    //|   EXPECT_EQ(fmt::format("{0:#}", -42ll), "-42");
    assert_eq!(fm!("{0:#}", -42i64), "-42");
    // format-test.cc:862
    //|   EXPECT_EQ(fmt::format("{0:#}", 42ull), "42");
    assert_eq!(fm!("{0:#}", 42u64), "42");
}

#[test]
fn lib_hash_flag_alt_octal() {
    // format-test.cc:832
    //| TEST(format_test, hash_flag) {
    // format-test.cc:841
    //|   EXPECT_EQ(fmt::format("{0:#o}", 0), "0");
    assert_eq!(fmt_alt_octal(0i32, 0), "0");
    // format-test.cc:842
    //|   EXPECT_EQ(fmt::format("{0:#o}", 042), "042");
    assert_eq!(fmt_alt_octal(0o42i32, 0), "042");
    // format-test.cc:843
    //|   EXPECT_EQ(fmt::format("{0:#o}", -042), "-042");
    assert_eq!(fmt_alt_octal(-0o42i32, 0), "-042");
    // format-test.cc:846
    //|   EXPECT_EQ(fmt::format("{0:#o}", 042u), "042");
    assert_eq!(fmt_alt_octal(0o42u32, 0), "042");
    // format-test.cc:851
    //|   EXPECT_EQ(fmt::format("{0:#o}", 042l), "042");
    assert_eq!(fmt_alt_octal(0o42i64, 0), "042");
    // format-test.cc:852
    //|   EXPECT_EQ(fmt::format("{0:#o}", -042l), "-042");
    assert_eq!(fmt_alt_octal(-0o42i64, 0), "-042");
    // format-test.cc:855
    //|   EXPECT_EQ(fmt::format("{0:#o}", 042ul), "042");
    assert_eq!(fmt_alt_octal(0o42u64, 0), "042");
    // format-test.cc:860
    //|   EXPECT_EQ(fmt::format("{0:#o}", 042ll), "042");
    assert_eq!(fmt_alt_octal(0o42i64, 0), "042");
    // format-test.cc:861
    //|   EXPECT_EQ(fmt::format("{0:#o}", -042ll), "-042");
    assert_eq!(fmt_alt_octal(-0o42i64, 0), "-042");
    // format-test.cc:864
    //|   EXPECT_EQ(fmt::format("{0:#o}", 042ull), "042");
    assert_eq!(fmt_alt_octal(0o42u64, 0), "042");
}

#[test]
fn lib_format_bool() {
    // format-test.cc:1298
    //| TEST(format_test, format_bool) {
    // format-test.cc:1299
    //|   EXPECT_EQ(fmt::format("{}", true), "true");
    assert_eq!(fm!("{}", true), "true");
    // format-test.cc:1300
    //|   EXPECT_EQ(fmt::format("{}", false), "false");
    assert_eq!(fm!("{}", false), "false");
    // format-test.cc:1302
    //|   EXPECT_EQ(fmt::format("{:5}", true), "true ");
    assert_eq!(fm!("{:5}", true), "true ");
    // format-test.cc:1303
    //|   EXPECT_EQ(fmt::format("{:s}", true), "true");
    assert_eq!(fm!("{:s}", true), "true");
    // format-test.cc:1304
    //|   EXPECT_EQ(fmt::format("{:s}", false), "false");
    assert_eq!(fm!("{:s}", false), "false");
    // format-test.cc:1305
    //|   EXPECT_EQ(fmt::format("{:6s}", false), "false ");
    assert_eq!(fm!("{:6s}", false), "false ");
}

#[test]
fn lib_format_short() {
    // format-test.cc:1310
    //| TEST(format_test, format_short) {
    // format-test.cc:1311
    //|   short s = 42;
    let s: i16 = 42;
    // format-test.cc:1312
    //|   EXPECT_EQ(fmt::format("{0:d}", s), "42");
    assert_eq!(fm!("{0:d}", s), "42");
    // format-test.cc:1313
    //|   unsigned short us = 42;
    let us: u16 = 42;
    // format-test.cc:1314
    //|   EXPECT_EQ(fmt::format("{0:d}", us), "42");
    assert_eq!(fm!("{0:d}", us), "42");
}

#[test]
fn lib_format_dec() {
    // format-test.cc:1360
    //| TEST(format_test, format_dec) {
    // format-test.cc:1361
    //|   EXPECT_EQ(fmt::format("{0}", 0), "0");
    assert_eq!(fm!("{0}", 0), "0");
    // format-test.cc:1362
    //|   EXPECT_EQ(fmt::format("{0}", 42), "42");
    assert_eq!(fm!("{0}", 42), "42");
    // format-test.cc:1363
    //|   EXPECT_EQ(fmt::format("{:}>", 42), "42>");
    assert_eq!(fm!("{:}>", 42), "42>");
    // format-test.cc:1364
    //|   EXPECT_EQ(fmt::format("{0:d}", 42), "42");
    assert_eq!(fm!("{0:d}", 42), "42");
    // format-test.cc:1365
    //|   EXPECT_EQ(fmt::format("{0}", 42u), "42");
    assert_eq!(fm!("{0}", 42u32), "42");
    // format-test.cc:1366
    //|   EXPECT_EQ(fmt::format("{0}", -42), "-42");
    assert_eq!(fm!("{0}", -42), "-42");
    // format-test.cc:1367
    //|   EXPECT_EQ(fmt::format("{0}", 12345), "12345");
    assert_eq!(fm!("{0}", 12345), "12345");
    // format-test.cc:1368
    //|   EXPECT_EQ(fmt::format("{0}", 67890), "67890");
    assert_eq!(fm!("{0}", 67890), "67890");
    // format-test.cc:1370
    //|   EXPECT_EQ(fmt::format("{0}", static_cast<__int128_t>(0)), "0");
    assert_eq!(fm!("{0}", 0i128), "0");
    // format-test.cc:1371
    //|   EXPECT_EQ(fmt::format("{0}", static_cast<__uint128_t>(0)), "0");
    assert_eq!(fm!("{0}", 0u128), "0");
    // format-test.cc:1372-1373
    //|   EXPECT_EQ("9223372036854775808",
    //|             fmt::format("{0}", static_cast<__int128_t>(INT64_MAX) + 1));
    assert_eq!("9223372036854775808", fm!("{0}", i64::MAX as i128 + 1));
    // format-test.cc:1374-1375
    //|   EXPECT_EQ("-9223372036854775809",
    //|             fmt::format("{0}", static_cast<__int128_t>(INT64_MIN) - 1));
    assert_eq!("-9223372036854775809", fm!("{0}", i64::MIN as i128 - 1));
    // format-test.cc:1376-1377
    //|   EXPECT_EQ("18446744073709551616",
    //|             fmt::format("{0}", static_cast<__int128_t>(UINT64_MAX) + 1));
    assert_eq!("18446744073709551616", fm!("{0}", u64::MAX as i128 + 1));
    // format-test.cc:1378-1379
    //|   EXPECT_EQ("170141183460469231731687303715884105727",
    //|             fmt::format("{0}", int128_max));
    assert_eq!(
        "170141183460469231731687303715884105727",
        fm!("{0}", i128::MAX)
    );
    // format-test.cc:1380-1381
    //|   EXPECT_EQ("-170141183460469231731687303715884105728",
    //|             fmt::format("{0}", int128_min));
    assert_eq!(
        "-170141183460469231731687303715884105728",
        fm!("{0}", i128::MIN)
    );
    // format-test.cc:1382-1383
    //|   EXPECT_EQ("340282366920938463463374607431768211455",
    //|             fmt::format("{0}", uint128_max));
    assert_eq!(
        "340282366920938463463374607431768211455",
        fm!("{0}", u128::MAX)
    );
    // format-test.cc:1387
    //|   safe_sprintf(buffer, "%d", INT_MIN);
    let buffer = i32::MIN.to_string();
    // format-test.cc:1388
    //|   EXPECT_EQ(buffer, fmt::format("{0}", INT_MIN));
    assert_eq!(buffer, fm!("{0}", i32::MIN));
    // format-test.cc:1389
    //|   safe_sprintf(buffer, "%d", INT_MAX);
    let buffer = i32::MAX.to_string();
    // format-test.cc:1390
    //|   EXPECT_EQ(buffer, fmt::format("{0}", INT_MAX));
    assert_eq!(buffer, fm!("{0}", i32::MAX));
    // format-test.cc:1391
    //|   safe_sprintf(buffer, "%u", UINT_MAX);
    let buffer = u32::MAX.to_string();
    // format-test.cc:1392
    //|   EXPECT_EQ(buffer, fmt::format("{0}", UINT_MAX));
    assert_eq!(buffer, fm!("{0}", u32::MAX));
    // format-test.cc:1393
    //|   safe_sprintf(buffer, "%ld", 0 - static_cast<unsigned long>(LONG_MIN));
    let buffer = i64::MIN.to_string();
    // format-test.cc:1394
    //|   EXPECT_EQ(buffer, fmt::format("{0}", LONG_MIN));
    assert_eq!(buffer, fm!("{0}", i64::MIN));
    // format-test.cc:1395
    //|   safe_sprintf(buffer, "%ld", LONG_MAX);
    let buffer = i64::MAX.to_string();
    // format-test.cc:1396
    //|   EXPECT_EQ(buffer, fmt::format("{0}", LONG_MAX));
    assert_eq!(buffer, fm!("{0}", i64::MAX));
    // format-test.cc:1397
    //|   safe_sprintf(buffer, "%lu", ULONG_MAX);
    let buffer = u64::MAX.to_string();
    // format-test.cc:1398
    //|   EXPECT_EQ(buffer, fmt::format("{0}", ULONG_MAX));
    assert_eq!(buffer, fm!("{0}", u64::MAX));
}

#[test]
fn lib_format_int_locale() {
    // format-test.cc:1480
    //| TEST(format_test, format_int_locale) {
    // format-test.cc:1481
    //|   EXPECT_EQ(fmt::format("{:L}", 1234), "1234");
    assert_eq!(fmt_locale_int(1234i32), "1234");
}

#[test]
fn lib_format_float_fixed() {
    // format-test.cc:1484
    //| TEST(format_test, format_float) {
    // format-test.cc:1486
    //|   EXPECT_EQ(fmt::format("{0:f}", 392.5f), "392.500000");
    assert_eq!(fmt_fixed(392.5f32 as f64, 6), "392.500000");
}

#[test]
fn lib_format_double() {
    // format-test.cc:1489
    //| TEST(format_test, format_double) {
    // format-test.cc:1490
    //|   EXPECT_EQ(fmt::format("{}", 0.0), "0");
    assert_eq!(fmt_float(0.0), "0");
    // format-test.cc:1492
    //|   EXPECT_EQ(fmt::format("{:}", 0.0), "0");
    assert_eq!(fmt_float(0.0), "0");
    // format-test.cc:1493
    //|   EXPECT_EQ(fmt::format("{:f}", 0.0), "0.000000");
    assert_eq!(fmt_fixed(0.0, 6), "0.000000");
    // format-test.cc:1495
    //|   EXPECT_EQ(fmt::format("{:}", 392.65), "392.65");
    assert_eq!(fmt_float(392.65), "392.65");
    // format-test.cc:1499
    //|   EXPECT_EQ(fmt::format("{:f}", 392.65), "392.650000");
    assert_eq!(fmt_fixed(392.65, 6), "392.650000");
    // format-test.cc:1500
    //|   EXPECT_EQ(fmt::format("{:F}", 392.65), "392.650000");
    assert_eq!(fmt_fixed(392.65, 6), "392.650000");
    // format-test.cc:1550-1551
    //|   EXPECT_EQ(fmt::format("{:f}", 9223372036854775807.0),
    //|             "9223372036854775808.000000");
    assert_eq!(
        fmt_fixed(9223372036854775807.0, 6),
        "9223372036854775808.000000"
    );
}

#[test]
fn lib_precision_rounding() {
    // format-test.cc:1554
    //| TEST(format_test, precision_rounding) {
    // format-test.cc:1555
    //|   EXPECT_EQ(fmt::format("{:.0f}", 0.0), "0");
    assert_eq!(fmt_fixed(0.0, 0), "0");
    // format-test.cc:1556
    //|   EXPECT_EQ(fmt::format("{:.0f}", 0.01), "0");
    assert_eq!(fmt_fixed(0.01, 0), "0");
    // format-test.cc:1557
    //|   EXPECT_EQ(fmt::format("{:.0f}", 0.1), "0");
    assert_eq!(fmt_fixed(0.1, 0), "0");
    // format-test.cc:1558
    //|   EXPECT_EQ(fmt::format("{:.3f}", 0.00049), "0.000");
    assert_eq!(fmt_fixed(0.00049, 3), "0.000");
    // format-test.cc:1559
    //|   EXPECT_EQ(fmt::format("{:.3f}", 0.0005), "0.001");
    assert_eq!(fmt_fixed(0.0005, 3), "0.001");
    // format-test.cc:1560
    //|   EXPECT_EQ(fmt::format("{:.3f}", 0.00149), "0.001");
    assert_eq!(fmt_fixed(0.00149, 3), "0.001");
    // format-test.cc:1561
    //|   EXPECT_EQ(fmt::format("{:.3f}", 0.0015), "0.002");
    assert_eq!(fmt_fixed(0.0015, 3), "0.002");
    // format-test.cc:1562
    //|   EXPECT_EQ(fmt::format("{:.3f}", 0.9999), "1.000");
    assert_eq!(fmt_fixed(0.9999, 3), "1.000");
    // format-test.cc:1566-1567
    //|   EXPECT_EQ("225.51575035152063720",
    //|             fmt::format("{:.17f}", 225.51575035152064));
    assert_eq!("225.51575035152063720", fmt_fixed(225.51575035152064, 17));
    // format-test.cc:1568
    //|   EXPECT_EQ(fmt::format("{:.1f}", -761519619559038.2), "-761519619559038.2");
    assert_eq!(fmt_fixed(-761519619559038.2, 1), "-761519619559038.2");
    // format-test.cc:1569-1570
    //|   EXPECT_EQ("1.9156918820264798e-56",
    //|             fmt::format("{}", 1.9156918820264798e-56));
    assert_eq!("1.9156918820264798e-56", fmt_float(1.9156918820264798e-56));
    // format-test.cc:1571
    //|   EXPECT_EQ(fmt::format("{:.4f}", 7.2809479766055470e-15), "0.0000");
    assert_eq!(fmt_fixed(7.2809479766055470e-15, 4), "0.0000");
}

#[test]
fn lib_prettify_float() {
    // format-test.cc:1574
    //| TEST(format_test, prettify_float) {
    // format-test.cc:1575
    //|   EXPECT_EQ(fmt::format("{}", 1e-4), "0.0001");
    assert_eq!(fmt_float(1e-4), "0.0001");
    // format-test.cc:1576
    //|   EXPECT_EQ(fmt::format("{}", 1e-5), "1e-05");
    assert_eq!(fmt_float(1e-5), "1e-05");
    // format-test.cc:1577
    //|   EXPECT_EQ(fmt::format("{}", 1e15), "1000000000000000");
    assert_eq!(fmt_float(1e15), "1000000000000000");
    // format-test.cc:1578
    //|   EXPECT_EQ(fmt::format("{}", 1e16), "1e+16");
    assert_eq!(fmt_float(1e16), "1e+16");
    // format-test.cc:1579
    //|   EXPECT_EQ(fmt::format("{}", 9.999e-5), "9.999e-05");
    assert_eq!(fmt_float(9.999e-5), "9.999e-05");
    // format-test.cc:1580
    //|   EXPECT_EQ(fmt::format("{}", 1e10), "10000000000");
    assert_eq!(fmt_float(1e10), "10000000000");
    // format-test.cc:1581
    //|   EXPECT_EQ(fmt::format("{}", 1e11), "100000000000");
    assert_eq!(fmt_float(1e11), "100000000000");
    // format-test.cc:1582
    //|   EXPECT_EQ(fmt::format("{}", 1234e7), "12340000000");
    assert_eq!(fmt_float(1234e7), "12340000000");
    // format-test.cc:1583
    //|   EXPECT_EQ(fmt::format("{}", 1234e-2), "12.34");
    assert_eq!(fmt_float(1234e-2), "12.34");
    // format-test.cc:1584
    //|   EXPECT_EQ(fmt::format("{}", 1234e-6), "0.001234");
    assert_eq!(fmt_float(1234e-6), "0.001234");
}

#[test]
fn lib_format_nan_plain() {
    // format-test.cc:1589
    //| TEST(format_test, format_nan) {
    // format-test.cc:1590
    //|   double nan = std::numeric_limits<double>::quiet_NaN();
    let nan = f64::NAN;
    // format-test.cc:1591
    //|   EXPECT_EQ(fmt::format("{}", nan), "nan");
    assert_eq!(fmt_float(nan), "nan");
    // format-test.cc:1598
    //|     EXPECT_EQ(fmt::format("{}", -nan), "-nan");
    assert_eq!(fmt_float(-nan), "-nan");
}

#[ignore = "fails on the shim: fmt_runtime prints a NaN argument with Rust Display (NaN), not nan"]
#[test]
fn lib_format_nan_width() {
    // format-test.cc:1589
    //| TEST(format_test, format_nan) {
    // format-test.cc:1590
    //|   double nan = std::numeric_limits<double>::quiet_NaN();
    let nan = f64::NAN;
    // format-test.cc:1605
    //|   EXPECT_EQ(fmt::format("{:<7}", nan), "nan    ");
    assert_eq!(fm!("{:<7}", nan), "nan    ");
    // format-test.cc:1606
    //|   EXPECT_EQ(fmt::format("{:^7}", nan), "  nan  ");
    assert_eq!(fm!("{:^7}", nan), "  nan  ");
    // format-test.cc:1607
    //|   EXPECT_EQ(fmt::format("{:>7}", nan), "    nan");
    assert_eq!(fm!("{:>7}", nan), "    nan");
}

#[test]
fn lib_format_infinity_plain() {
    // format-test.cc:1610
    //| TEST(format_test, format_infinity) {
    // format-test.cc:1611
    //|   double inf = std::numeric_limits<double>::infinity();
    let inf = f64::INFINITY;
    // format-test.cc:1612
    //|   EXPECT_EQ(fmt::format("{}", inf), "inf");
    assert_eq!(fmt_float(inf), "inf");
    // format-test.cc:1614
    //|   EXPECT_EQ(fmt::format("{}", -inf), "-inf");
    assert_eq!(fmt_float(-inf), "-inf");
}

#[test]
fn lib_format_infinity_width() {
    // format-test.cc:1610
    //| TEST(format_test, format_infinity) {
    // format-test.cc:1611
    //|   double inf = std::numeric_limits<double>::infinity();
    let inf = f64::INFINITY;
    // format-test.cc:1622
    //|   EXPECT_EQ(fmt::format("{:<7}", inf), "inf    ");
    assert_eq!(fm!("{:<7}", inf), "inf    ");
    // format-test.cc:1623
    //|   EXPECT_EQ(fmt::format("{:^7}", inf), "  inf  ");
    assert_eq!(fm!("{:^7}", inf), "  inf  ");
    // format-test.cc:1624
    //|   EXPECT_EQ(fmt::format("{:>7}", inf), "    inf");
    assert_eq!(fm!("{:>7}", inf), "    inf");
}

#[test]
fn lib_format_char() {
    // format-test.cc:1651
    //| TEST(format_test, format_char) {
    // format-test.cc:1654
    //|   EXPECT_EQ(fmt::format("{0}", 'a'), "a");
    assert_eq!(fm!("{0}", 'a'), "a");
    // format-test.cc:1655
    //|   EXPECT_EQ(fmt::format("{0:c}", 'z'), "z");
    assert_eq!(fm!("{0:c}", 'z'), "z");
    // format-test.cc:1665
    //|   EXPECT_EQ(fmt::format("{}", '\n'), "\n");
    assert_eq!(fm!("{}", '\n'), "\n");
}

#[test]
fn lib_format_unsigned_char() {
    // format-test.cc:1675
    //| TEST(format_test, format_unsigned_char) {
    // format-test.cc:1676
    //|   EXPECT_EQ(fmt::format("{}", static_cast<unsigned char>(42)), "42");
    assert_eq!(fm!("{}", 42u8), "42");
    // format-test.cc:1677
    //|   EXPECT_EQ(fmt::format("{}", static_cast<uint8_t>(42)), "42");
    assert_eq!(fm!("{}", 42u8), "42");
}

#[test]
fn lib_format_cstring() {
    // format-test.cc:1680
    //| TEST(format_test, format_cstring) {
    // format-test.cc:1682
    //|   EXPECT_EQ(fmt::format("{0}", "test"), "test");
    assert_eq!(fm!("{0}", "test"), "test");
    // format-test.cc:1683
    //|   EXPECT_EQ(fmt::format("{0:s}", "test"), "test");
    assert_eq!(fm!("{0:s}", "test"), "test");
    // format-test.cc:1684
    //|   char nonconst[] = "nonconst";
    let nonconst = String::from("nonconst");
    // format-test.cc:1685
    //|   EXPECT_EQ(fmt::format("{0}", nonconst), "nonconst");
    assert_eq!(fm!("{0}", nonconst), "nonconst");
}

#[test]
fn lib_format_string() {
    // format-test.cc:1738
    //| TEST(format_test, format_string) {
    // format-test.cc:1739
    //|   EXPECT_EQ(fmt::format("{0}", std::string("test")), "test");
    assert_eq!(fm!("{0}", String::from("test")), "test");
}

#[test]
fn lib_format_to_n() {
    // format-test.cc:2217
    //| TEST(format_test, format_to_n) {
    // format-test.cc:2218
    //|   char buffer[4];
    let mut buffer = [0u8; 4];
    // `buffer` is only accessed through `base` (derived once) from here on, which keeps every
    // access valid under Stacked/Tree Borrows.
    let base = buffer.as_mut_ptr();
    // SAFETY: `base` points to the 4 initialized bytes of `buffer`, which outlives `view`.
    let view = || unsafe { *(base as *const [u8; 4]) };
    // format-test.cc:2219
    //|   buffer[3] = 'x';
    unsafe { base.add(3).write(b'x') };
    // format-test.cc:2220
    //|   auto result = fmt::format_to_n(buffer, 3, "{}", 12345);
    // SAFETY (all format_to_n calls): `base` is valid for the `n` writable bytes (n <= 4).
    let mut result = unsafe { format_to_n(base, 3, format_args!("{}", 12345)) };
    // format-test.cc:2221
    //|   EXPECT_EQ(5u, result.size);
    assert_eq!(5usize, result.size);
    // format-test.cc:2222
    //|   EXPECT_EQ(buffer + 3, result.out);
    assert_eq!(base.wrapping_add(3), result.out);
    // format-test.cc:2223
    //|   EXPECT_EQ("123x", fmt::string_view(buffer, 4));
    assert_eq!(b"123x", &view());
    // format-test.cc:2225
    //|   result = fmt::format_to_n(buffer, 3, "{:s}", "foobar");
    result = unsafe { format_to_n(base, 3, format_args!("{}", "foobar")) };
    // format-test.cc:2226
    //|   EXPECT_EQ(6u, result.size);
    assert_eq!(6usize, result.size);
    // format-test.cc:2227
    //|   EXPECT_EQ(buffer + 3, result.out);
    assert_eq!(base.wrapping_add(3), result.out);
    // format-test.cc:2228
    //|   EXPECT_EQ("foox", fmt::string_view(buffer, 4));
    assert_eq!(b"foox", &view());
    // format-test.cc:2230
    //|   buffer[0] = 'x';
    unsafe { base.add(0).write(b'x') };
    // format-test.cc:2231
    //|   buffer[1] = 'x';
    unsafe { base.add(1).write(b'x') };
    // format-test.cc:2232
    //|   buffer[2] = 'x';
    unsafe { base.add(2).write(b'x') };
    // format-test.cc:2233
    //|   result = fmt::format_to_n(buffer, 3, "{}", 'A');
    result = unsafe { format_to_n(base, 3, format_args!("{}", 'A')) };
    // format-test.cc:2234
    //|   EXPECT_EQ(1u, result.size);
    assert_eq!(1usize, result.size);
    // format-test.cc:2235
    //|   EXPECT_EQ(buffer + 1, result.out);
    assert_eq!(base.wrapping_add(1), result.out);
    // format-test.cc:2236
    //|   EXPECT_EQ("Axxx", fmt::string_view(buffer, 4));
    assert_eq!(b"Axxx", &view());
    // format-test.cc:2238
    //|   result = fmt::format_to_n(buffer, 3, "{}{} ", 'B', 'C');
    result = unsafe { format_to_n(base, 3, format_args!("{}{} ", 'B', 'C')) };
    // format-test.cc:2239
    //|   EXPECT_EQ(3u, result.size);
    assert_eq!(3usize, result.size);
    // format-test.cc:2240
    //|   EXPECT_EQ(buffer + 3, result.out);
    assert_eq!(base.wrapping_add(3), result.out);
    // format-test.cc:2241
    //|   EXPECT_EQ("BC x", fmt::string_view(buffer, 4));
    assert_eq!(b"BC x", &view());
    // format-test.cc:2243
    //|   result = fmt::format_to_n(buffer, 4, "{}", "ABCDE");
    result = unsafe { format_to_n(base, 4, format_args!("{}", "ABCDE")) };
    // format-test.cc:2244
    //|   EXPECT_EQ(5u, result.size);
    assert_eq!(5usize, result.size);
    // format-test.cc:2245
    //|   EXPECT_EQ("ABCD", fmt::string_view(buffer, 4));
    assert_eq!(b"ABCD", &view());
    // format-test.cc:2247
    //|   buffer[3] = 'x';
    unsafe { base.add(3).write(b'x') };
    // format-test.cc:2248
    //|   result = fmt::format_to_n(buffer, 3, "{}", std::string(1000, '*'));
    result = unsafe { format_to_n(base, 3, format_args!("{}", "*".repeat(1000))) };
    // format-test.cc:2249
    //|   EXPECT_EQ(1000u, result.size);
    assert_eq!(1000usize, result.size);
    // format-test.cc:2250
    //|   EXPECT_EQ("***x", fmt::string_view(buffer, 4));
    assert_eq!(b"***x", &view());
}

#[test]
fn lib_chrono_test_tm_test_time() {
    // chrono-test.cc:256
    //| template <typename Time> void test_time(Time time) {
    // chrono-test.cc:260
    //|   EXPECT_EQ(fmt::format("{:%%}", time), "%");
    // fmt::gmtime(290088000) is fmt_strftime_gmt(.., 290088000): the tm is built inside.
    const T: i64 = 290088000;
    assert_eq!(fmt_strftime_gmt("%%", T), b"%");
    // chrono-test.cc:261
    //|   EXPECT_EQ(fmt::format("{:%n}", time), "\n");
    assert_eq!(fmt_strftime_gmt("%n", T), b"\n");
    // chrono-test.cc:262
    //|   EXPECT_EQ(fmt::format("{:%t}", time), "\t");
    assert_eq!(fmt_strftime_gmt("%t", T), b"\t");
    // chrono-test.cc:263
    //|   EXPECT_EQ(fmt::format("{:%Y}", time), "1979");
    assert_eq!(fmt_strftime_gmt("%Y", T), b"1979");
    // chrono-test.cc:264
    //|   EXPECT_EQ(fmt::format("{:%EY}", time), "1979");
    assert_eq!(fmt_strftime_gmt("%EY", T), b"1979");
    // chrono-test.cc:265
    //|   EXPECT_EQ(fmt::format("{:%y}", time), "79");
    assert_eq!(fmt_strftime_gmt("%y", T), b"79");
    // chrono-test.cc:266
    //|   EXPECT_EQ(fmt::format("{:%Oy}", time), "79");
    assert_eq!(fmt_strftime_gmt("%Oy", T), b"79");
    // chrono-test.cc:267
    //|   EXPECT_EQ(fmt::format("{:%Ey}", time), "79");
    assert_eq!(fmt_strftime_gmt("%Ey", T), b"79");
    // chrono-test.cc:268
    //|   EXPECT_EQ(fmt::format("{:%C}", time), "19");
    assert_eq!(fmt_strftime_gmt("%C", T), b"19");
    // chrono-test.cc:269
    //|   EXPECT_EQ(fmt::format("{:%EC}", time), "19");
    assert_eq!(fmt_strftime_gmt("%EC", T), b"19");
    // chrono-test.cc:270
    //|   EXPECT_EQ(fmt::format("{:%G}", time), "1979");
    assert_eq!(fmt_strftime_gmt("%G", T), b"1979");
    // chrono-test.cc:271
    //|   EXPECT_EQ(fmt::format("{:%g}", time), "79");
    assert_eq!(fmt_strftime_gmt("%g", T), b"79");
    // chrono-test.cc:272
    //|   EXPECT_EQ(fmt::format("{:%b}", time), "Mar");
    assert_eq!(fmt_strftime_gmt("%b", T), b"Mar");
    // chrono-test.cc:273
    //|   EXPECT_EQ(fmt::format("{:%h}", time), "Mar");
    assert_eq!(fmt_strftime_gmt("%h", T), b"Mar");
    // chrono-test.cc:274
    //|   EXPECT_EQ(fmt::format("{:%B}", time), "March");
    assert_eq!(fmt_strftime_gmt("%B", T), b"March");
    // chrono-test.cc:275
    //|   EXPECT_EQ(fmt::format("{:%m}", time), "03");
    assert_eq!(fmt_strftime_gmt("%m", T), b"03");
    // chrono-test.cc:276
    //|   EXPECT_EQ(fmt::format("{:%Om}", time), "03");
    assert_eq!(fmt_strftime_gmt("%Om", T), b"03");
    // chrono-test.cc:277
    //|   EXPECT_EQ(fmt::format("{:%U}", time), "10");
    assert_eq!(fmt_strftime_gmt("%U", T), b"10");
    // chrono-test.cc:278
    //|   EXPECT_EQ(fmt::format("{:%OU}", time), "10");
    assert_eq!(fmt_strftime_gmt("%OU", T), b"10");
    // chrono-test.cc:279
    //|   EXPECT_EQ(fmt::format("{:%W}", time), "11");
    assert_eq!(fmt_strftime_gmt("%W", T), b"11");
    // chrono-test.cc:280
    //|   EXPECT_EQ(fmt::format("{:%OW}", time), "11");
    assert_eq!(fmt_strftime_gmt("%OW", T), b"11");
    // chrono-test.cc:281
    //|   EXPECT_EQ(fmt::format("{:%V}", time), "11");
    assert_eq!(fmt_strftime_gmt("%V", T), b"11");
    // chrono-test.cc:282
    //|   EXPECT_EQ(fmt::format("{:%OV}", time), "11");
    assert_eq!(fmt_strftime_gmt("%OV", T), b"11");
    // chrono-test.cc:283
    //|   EXPECT_EQ(fmt::format("{:%j}", time), "071");
    assert_eq!(fmt_strftime_gmt("%j", T), b"071");
    // chrono-test.cc:284
    //|   EXPECT_EQ(fmt::format("{:%d}", time), "12");
    assert_eq!(fmt_strftime_gmt("%d", T), b"12");
    // chrono-test.cc:285
    //|   EXPECT_EQ(fmt::format("{:%Od}", time), "12");
    assert_eq!(fmt_strftime_gmt("%Od", T), b"12");
    // chrono-test.cc:286
    //|   EXPECT_EQ(fmt::format("{:%e}", time), "12");
    assert_eq!(fmt_strftime_gmt("%e", T), b"12");
    // chrono-test.cc:287
    //|   EXPECT_EQ(fmt::format("{:%Oe}", time), "12");
    assert_eq!(fmt_strftime_gmt("%Oe", T), b"12");
    // chrono-test.cc:288
    //|   EXPECT_EQ(fmt::format("{:%a}", time), "Mon");
    assert_eq!(fmt_strftime_gmt("%a", T), b"Mon");
    // chrono-test.cc:289
    //|   EXPECT_EQ(fmt::format("{:%A}", time), "Monday");
    assert_eq!(fmt_strftime_gmt("%A", T), b"Monday");
    // chrono-test.cc:290
    //|   EXPECT_EQ(fmt::format("{:%w}", time), "1");
    assert_eq!(fmt_strftime_gmt("%w", T), b"1");
    // chrono-test.cc:291
    //|   EXPECT_EQ(fmt::format("{:%Ow}", time), "1");
    assert_eq!(fmt_strftime_gmt("%Ow", T), b"1");
    // chrono-test.cc:292
    //|   EXPECT_EQ(fmt::format("{:%u}", time), "1");
    assert_eq!(fmt_strftime_gmt("%u", T), b"1");
    // chrono-test.cc:293
    //|   EXPECT_EQ(fmt::format("{:%Ou}", time), "1");
    assert_eq!(fmt_strftime_gmt("%Ou", T), b"1");
    // chrono-test.cc:294
    //|   EXPECT_EQ(fmt::format("{:%H}", time), "12");
    assert_eq!(fmt_strftime_gmt("%H", T), b"12");
    // chrono-test.cc:295
    //|   EXPECT_EQ(fmt::format("{:%OH}", time), "12");
    assert_eq!(fmt_strftime_gmt("%OH", T), b"12");
    // chrono-test.cc:296
    //|   EXPECT_EQ(fmt::format("{:%I}", time), "12");
    assert_eq!(fmt_strftime_gmt("%I", T), b"12");
    // chrono-test.cc:297
    //|   EXPECT_EQ(fmt::format("{:%OI}", time), "12");
    assert_eq!(fmt_strftime_gmt("%OI", T), b"12");
    // chrono-test.cc:298
    //|   EXPECT_EQ(fmt::format("{:%M}", time), "00");
    assert_eq!(fmt_strftime_gmt("%M", T), b"00");
    // chrono-test.cc:299
    //|   EXPECT_EQ(fmt::format("{:%OM}", time), "00");
    assert_eq!(fmt_strftime_gmt("%OM", T), b"00");
    // chrono-test.cc:300
    //|   EXPECT_EQ(fmt::format("{:%S}", time), "00");
    assert_eq!(fmt_strftime_gmt("%S", T), b"00");
    // chrono-test.cc:301
    //|   EXPECT_EQ(fmt::format("{:%OS}", time), "00");
    assert_eq!(fmt_strftime_gmt("%OS", T), b"00");
    // chrono-test.cc:302
    //|   EXPECT_EQ(fmt::format("{:%x}", time), "03/12/79");
    assert_eq!(fmt_strftime_gmt("%x", T), b"03/12/79");
    // chrono-test.cc:303
    //|   EXPECT_EQ(fmt::format("{:%Ex}", time), "03/12/79");
    assert_eq!(fmt_strftime_gmt("%Ex", T), b"03/12/79");
    // chrono-test.cc:304
    //|   EXPECT_EQ(fmt::format("{:%X}", time), "12:00:00");
    assert_eq!(fmt_strftime_gmt("%X", T), b"12:00:00");
    // chrono-test.cc:305
    //|   EXPECT_EQ(fmt::format("{:%EX}", time), "12:00:00");
    assert_eq!(fmt_strftime_gmt("%EX", T), b"12:00:00");
    // chrono-test.cc:306
    //|   EXPECT_EQ(fmt::format("{:%D}", time), "03/12/79");
    assert_eq!(fmt_strftime_gmt("%D", T), b"03/12/79");
    // chrono-test.cc:307
    //|   EXPECT_EQ(fmt::format("{:%F}", time), "1979-03-12");
    assert_eq!(fmt_strftime_gmt("%F", T), b"1979-03-12");
    // chrono-test.cc:308
    //|   EXPECT_EQ(fmt::format("{:%R}", time), "12:00");
    assert_eq!(fmt_strftime_gmt("%R", T), b"12:00");
    // chrono-test.cc:309
    //|   EXPECT_EQ(fmt::format("{:%T}", time), "12:00:00");
    assert_eq!(fmt_strftime_gmt("%T", T), b"12:00:00");
    // chrono-test.cc:310
    //|   EXPECT_EQ(fmt::format("{:%p}", time), "PM");
    assert_eq!(fmt_strftime_gmt("%p", T), b"PM");
    // chrono-test.cc:311
    //|   EXPECT_EQ(fmt::format("{:%c}", time), "Mon Mar 12 12:00:00 1979");
    assert_eq!(fmt_strftime_gmt("%c", T), b"Mon Mar 12 12:00:00 1979");
    // chrono-test.cc:312
    //|   EXPECT_EQ(fmt::format("{:%Ec}", time), "Mon Mar 12 12:00:00 1979");
    assert_eq!(fmt_strftime_gmt("%Ec", T), b"Mon Mar 12 12:00:00 1979");
    // chrono-test.cc:313
    //|   EXPECT_EQ(fmt::format("{:%r}", time), "12:00:00 PM");
    assert_eq!(fmt_strftime_gmt("%r", T), b"12:00:00 PM");
    // chrono-test.cc:315
    //|   EXPECT_EQ(fmt::format("{:%Y-%m-%d %H:%M:%S}", time), "1979-03-12 12:00:00");
    assert_eq!(
        fmt_strftime_gmt("%Y-%m-%d %H:%M:%S", T),
        b"1979-03-12 12:00:00"
    );
}

#[ignore = "BUG-87 pending: `{` panics `unmatched '{' in format string` and `{0{}` panics `argument not found: 0{` (the field `0{` is read up to the first `}` and looked up as a name); fmt says `invalid format string` for both"]
#[test]
fn lib_unmatched_braces_open() {
    // format-test.cc:559
    //| TEST(format_test, unmatched_braces) {
    // format-test.cc:560-561
    //|   EXPECT_THROW_MSG((void)fmt::format(runtime("{")), format_error,
    //|                    "invalid format string");
    assert!(throw_msg(|| fm!("{")).contains("invalid format string"));
    // format-test.cc:564-565
    //|   EXPECT_THROW_MSG((void)fmt::format(runtime("{0{}")), format_error,
    //|                    "invalid format string");
    assert!(throw_msg(|| fm!("{0{}")).contains("invalid format string"));
}

#[ignore = "BUG-87 pending: type letters o/x are ignored: `{0:<4o}` of 0o42 gives `34  `, fmt `42  `"]
#[test]
fn lib_align_radix_types() {
    // format-test.cc:683
    //| TEST(format_test, left_align) {
    // format-test.cc:685
    //|   EXPECT_EQ(fmt::format("{0:<4o}", 042), "42  ");
    assert_eq!(fm!("{0:<4o}", 0o42), "42  ");
    // format-test.cc:686
    //|   EXPECT_EQ(fmt::format("{0:<4x}", 0x42), "42  ");
    assert_eq!(fm!("{0:<4x}", 0x42), "42  ");
    // format-test.cc:702
    //|   EXPECT_EQ(fmt::format("{0:>4o}", 042), "  42");
    assert_eq!(fm!("{0:>4o}", 0o42), "  42");
    // format-test.cc:703
    //|   EXPECT_EQ(fmt::format("{0:>4x}", 0x42), "  42");
    assert_eq!(fm!("{0:>4x}", 0x42), "  42");
    // format-test.cc:719
    //|   EXPECT_EQ(fmt::format("{0:^5o}", 042), " 42  ");
    assert_eq!(fm!("{0:^5o}", 0o42), " 42  ");
    // format-test.cc:720
    //|   EXPECT_EQ(fmt::format("{0:^5x}", 0x42), " 42  ");
    assert_eq!(fm!("{0:^5x}", 0x42), " 42  ");
}

#[ignore = "BUG-87 pending: `{:d}` of true gives `true`, fmt `1`; `{:c}` of false is not rejected (fmt: invalid format specifier)"]
#[test]
fn lib_format_bool_type_letters() {
    // format-test.cc:1298
    //| TEST(format_test, format_bool) {
    // format-test.cc:1301
    //|   EXPECT_EQ(fmt::format("{:d}", true), "1");
    assert_eq!(fm!("{:d}", true), "1");
    // format-test.cc:1306-1307
    //|   EXPECT_THROW_MSG((void)fmt::format(runtime("{:c}"), false), format_error,
    //|                    "invalid format specifier");
    assert!(throw_msg(|| fm!("{:c}", false)).contains("invalid format specifier"));
}

#[test]
fn lib_format_double_runtime_plain() {
    // format-test.cc:1484
    //| TEST(format_test, format_float) {
    // format-test.cc:1485
    //|   EXPECT_EQ(fmt::format("{}", 0.0f), "0");
    assert_eq!(fm!("{}", 0.0f32), "0");
    // format-test.cc:1489
    //| TEST(format_test, format_double) {
    // format-test.cc:1490
    //|   EXPECT_EQ(fmt::format("{}", 0.0), "0");
    assert_eq!(fm!("{}", 0.0), "0");
    // format-test.cc:1492
    //|   EXPECT_EQ(fmt::format("{:}", 0.0), "0");
    assert_eq!(fm!("{:}", 0.0), "0");
    // format-test.cc:1495
    //|   EXPECT_EQ(fmt::format("{:}", 392.65), "392.65");
    assert_eq!(fm!("{:}", 392.65), "392.65");
}

#[ignore = "BUG-87 pending: f64 goes through Rust Display: `{}` of 1.9156918820264798e-56 gives 0.000...019156918820264798, fmt 1.9156918820264798e-56"]
#[test]
fn lib_format_double_runtime_exponent() {
    // format-test.cc:1554
    //| TEST(format_test, precision_rounding) {
    // format-test.cc:1569-1570
    //|   EXPECT_EQ("1.9156918820264798e-56",
    //|             fmt::format("{}", 1.9156918820264798e-56));
    assert_eq!("1.9156918820264798e-56", fm!("{}", 1.9156918820264798e-56));
}

#[ignore = "BUG-87 pending: type letter f is ignored: `{0:f}` of 392.5f32 gives `392.5`, fmt `392.500000`"]
#[test]
fn lib_format_double_runtime_fixed() {
    // format-test.cc:1484
    //| TEST(format_test, format_float) {
    // format-test.cc:1486
    //|   EXPECT_EQ(fmt::format("{0:f}", 392.5f), "392.500000");
    assert_eq!(fm!("{0:f}", 392.5f32), "392.500000");
    // format-test.cc:1489
    //| TEST(format_test, format_double) {
    // format-test.cc:1493
    //|   EXPECT_EQ(fmt::format("{:f}", 0.0), "0.000000");
    assert_eq!(fm!("{:f}", 0.0), "0.000000");
    // format-test.cc:1499
    //|   EXPECT_EQ(fmt::format("{:f}", 392.65), "392.650000");
    assert_eq!(fm!("{:f}", 392.65), "392.650000");
    // format-test.cc:1500
    //|   EXPECT_EQ(fmt::format("{:F}", 392.65), "392.650000");
    assert_eq!(fm!("{:F}", 392.65), "392.650000");
}

#[test]
fn lib_prettify_float_runtime() {
    // format-test.cc:1574
    //| TEST(format_test, prettify_float) {
    // format-test.cc:1575
    //|   EXPECT_EQ(fmt::format("{}", 1e-4), "0.0001");
    assert_eq!(fm!("{}", 1e-4), "0.0001");
    // format-test.cc:1577
    //|   EXPECT_EQ(fmt::format("{}", 1e15), "1000000000000000");
    assert_eq!(fm!("{}", 1e15), "1000000000000000");
    // format-test.cc:1580
    //|   EXPECT_EQ(fmt::format("{}", 1e10), "10000000000");
    assert_eq!(fm!("{}", 1e10), "10000000000");
    // format-test.cc:1581
    //|   EXPECT_EQ(fmt::format("{}", 1e11), "100000000000");
    assert_eq!(fm!("{}", 1e11), "100000000000");
    // format-test.cc:1582
    //|   EXPECT_EQ(fmt::format("{}", 1234e7), "12340000000");
    assert_eq!(fm!("{}", 1234e7), "12340000000");
    // format-test.cc:1583
    //|   EXPECT_EQ(fmt::format("{}", 1234e-2), "12.34");
    assert_eq!(fm!("{}", 1234e-2), "12.34");
    // format-test.cc:1584
    //|   EXPECT_EQ(fmt::format("{}", 1234e-6), "0.001234");
    assert_eq!(fm!("{}", 1234e-6), "0.001234");
}

#[ignore = "BUG-87 pending: f64 goes through Rust Display: `{}` of 1e-5 gives 0.00001, fmt 1e-05 (1e16 gives 10000000000000000, fmt 1e+16)"]
#[test]
fn lib_prettify_float_runtime_exponent() {
    // format-test.cc:1574
    //| TEST(format_test, prettify_float) {
    // format-test.cc:1576
    //|   EXPECT_EQ(fmt::format("{}", 1e-5), "1e-05");
    assert_eq!(fm!("{}", 1e-5), "1e-05");
    // format-test.cc:1578
    //|   EXPECT_EQ(fmt::format("{}", 1e16), "1e+16");
    assert_eq!(fm!("{}", 1e16), "1e+16");
    // format-test.cc:1579
    //|   EXPECT_EQ(fmt::format("{}", 9.999e-5), "9.999e-05");
    assert_eq!(fm!("{}", 9.999e-5), "9.999e-05");
}

#[test]
fn lib_format_nan_infinity_runtime() {
    // format-test.cc:1610
    //| TEST(format_test, format_infinity) {
    // format-test.cc:1612
    //|   EXPECT_EQ(fmt::format("{}", inf), "inf");
    assert_eq!(fm!("{}", f64::INFINITY), "inf");
    // format-test.cc:1614
    //|   EXPECT_EQ(fmt::format("{}", -inf), "-inf");
    assert_eq!(fm!("{}", -f64::INFINITY), "-inf");
}

#[ignore = "BUG-87 pending: NaN goes through Rust Display: `{}` of NaN gives `NaN`, fmt `nan`"]
#[test]
fn lib_format_nan_runtime() {
    // format-test.cc:1589
    //| TEST(format_test, format_nan) {
    // format-test.cc:1591
    //|   EXPECT_EQ(fmt::format("{}", nan), "nan");
    assert_eq!(fm!("{}", f64::NAN), "nan");
    // format-test.cc:1598
    //|     EXPECT_EQ(fmt::format("{}", -nan), "-nan");
    assert_eq!(fm!("{}", -f64::NAN), "-nan");
}

#[test]
fn lib_exponent_range() {
    // format-test.cc:1026
    //| TEST(format_test, exponent_range) {
    // format-test.cc:1027
    //|   for (int e = -1074; e <= 1023; ++e) (void)fmt::format("{}", std::ldexp(1, e));
    // ldexp(1, e) built from its bits (e >= -1022 normal, below that subnormal).
    for e in -1074i32..=1023 {
        let x = if e >= -1022 {
            f64::from_bits(((e + 1023) as u64) << 52)
        } else {
            f64::from_bits(1u64 << (e + 1074))
        };
        let _ = fmt_float(x);
        let _ = fm!("{}", x);
    }
}

#[test]
fn lib_format_string_view() {
    // format-test.cc:1748
    //| TEST(format_test, format_string_view) {
    // format-test.cc:1749
    //|   EXPECT_EQ(fmt::format("{}", string_view("test")), "test");
    assert_eq!(fm!("{}", "test"), "test");
    // format-test.cc:1751
    //|   EXPECT_EQ(fmt::format("{}", string_view()), "");
    assert_eq!(fm!("{}", ""), "");
}

#[test]
fn lib_format_std_string_view() {
    // format-test.cc:1766
    //| TEST(format_test, format_std_string_view) {
    // format-test.cc:1767
    //|   EXPECT_EQ(fmt::format("{}", std::string_view("test")), "test");
    assert_eq!(fm!("{}", "test"), "test");
}

#[test]
fn lib_non_null_terminated_format_string() {
    // format-test.cc:2117
    //| TEST(format_test, non_null_terminated_format_string) {
    // format-test.cc:2118
    //|   EXPECT_EQ(fmt::format(string_view("{}foo", 2), 42), "42");
    assert_eq!(
        String::from_utf8(fmt_runtime(&b"{}foo"[..2], &[("", &42)])).unwrap(),
        "42"
    );
}

#[test]
fn lib_chrono_sys_time_z() {
    // chrono-test.cc:318
    //| TEST(chrono_test, sys_time) {
    // chrono-test.cc:322
    //|   EXPECT_EQ(fmt::format("{:%z}", time), "+0000");
    assert_eq!(fmt_strftime_gmt("%z", 290088000), b"+0000");
}

#[ignore = "BUG-87 pending: `%Ez` gives `+0000` (libc strftime), fmt `+00:00`"]
#[test]
fn lib_chrono_sys_time_ez_oz() {
    // chrono-test.cc:318
    //| TEST(chrono_test, sys_time) {
    // chrono-test.cc:323
    //|   EXPECT_EQ(fmt::format("{:%Ez}", time), "+00:00");
    assert_eq!(fmt_strftime_gmt("%Ez", 290088000), b"+00:00");
    // chrono-test.cc:324
    //|   EXPECT_EQ(fmt::format("{:%Oz}", time), "+00:00");
    assert_eq!(fmt_strftime_gmt("%Oz", 290088000), b"+00:00");
}

#[ignore = "BUG-87 pending: `%Z` of gmtime gives `GMT` (libc strftime), fmt `UTC`"]
#[test]
fn lib_chrono_sys_time_zone_name() {
    // chrono-test.cc:318
    //| TEST(chrono_test, sys_time) {
    // chrono-test.cc:325
    //|   EXPECT_EQ(fmt::format("{:%Z}", time), "UTC");
    assert_eq!(fmt_strftime_gmt("%Z", 290088000), b"UTC");
}

#[test]
fn lib_chrono_format_tm() {
    // chrono-test.cc:88
    //| TEST(chrono_test, format_tm) {
    // chrono-test.cc:96-97
    //|   EXPECT_EQ(fmt::format("The date is {:%Y-%m-%d %H:%M:%S}.", tm),
    //|             "The date is 2016-04-25 11:22:33.");
    // tm 2016-04-25 11:22:33 as time_t through fmt_strftime_gmt (the tm is built inside).
    const T: i64 = 1461583353;
    assert_eq!(
        fmt_strftime_gmt("The date is %Y-%m-%d %H:%M:%S.", T),
        b"The date is 2016-04-25 11:22:33."
    );
    // chrono-test.cc:98
    //|   EXPECT_EQ(fmt::format("{:%Y}", tm), "2016");
    assert_eq!(fmt_strftime_gmt("%Y", T), b"2016");
    // chrono-test.cc:99
    //|   EXPECT_EQ(fmt::format("{:%C}", tm), "20");
    assert_eq!(fmt_strftime_gmt("%C", T), b"20");
    // chrono-test.cc:100
    //|   EXPECT_EQ(fmt::format("{:%C%y}", tm), fmt::format("{:%Y}", tm));
    assert_eq!(fmt_strftime_gmt("%C%y", T), fmt_strftime_gmt("%Y", T));
    // chrono-test.cc:101
    //|   EXPECT_EQ(fmt::format("{:%e}", tm), "25");
    assert_eq!(fmt_strftime_gmt("%e", T), b"25");
    // chrono-test.cc:102
    //|   EXPECT_EQ(fmt::format("{:%D}", tm), "04/25/16");
    assert_eq!(fmt_strftime_gmt("%D", T), b"04/25/16");
    // chrono-test.cc:103
    //|   EXPECT_EQ(fmt::format("{:%F}", tm), "2016-04-25");
    assert_eq!(fmt_strftime_gmt("%F", T), b"2016-04-25");
    // chrono-test.cc:104
    //|   EXPECT_EQ(fmt::format("{:%T}", tm), "11:22:33");
    assert_eq!(fmt_strftime_gmt("%T", T), b"11:22:33");
}

#[test]
fn lib_chrono_tm_align_first() {
    // chrono-test.cc:439
    //| TEST(chrono_test, tm_align) {
    // chrono-test.cc:441
    //|   EXPECT_EQ(fmt::format("{:%F %T}", t), "1975-12-29 12:14:16");
    // make_tm(1975, 12, 29, 12, 14, 16) as time_t.
    assert_eq!(fmt_strftime_gmt("%F %T", 189087256), b"1975-12-29 12:14:16");
}

#[test]
fn lib_chrono_glibc_extensions_tm() {
    // chrono-test.cc:893
    //| TEST(chrono_test, glibc_extensions) {
    // chrono-test.cc:917
    //|     EXPECT_EQ(fmt::format("{:%I,%H,%M,%S}", tm), "01,01,02,03");
    // make_tm(1970, 1, 1, 1, 2, 3) as time_t.
    const T: i64 = 3723;
    assert_eq!(fmt_strftime_gmt("%I,%H,%M,%S", T), b"01,01,02,03");
    // chrono-test.cc:918
    //|     EXPECT_EQ(fmt::format("{:%_I,%_H,%_M,%_S}", tm), " 1, 1, 2, 3");
    assert_eq!(fmt_strftime_gmt("%_I,%_H,%_M,%_S", T), b" 1, 1, 2, 3");
    // chrono-test.cc:919
    //|     EXPECT_EQ(fmt::format("{:%-I,%-H,%-M,%-S}", tm), "1,1,2,3");
    assert_eq!(fmt_strftime_gmt("%-I,%-H,%-M,%-S", T), b"1,1,2,3");
    // chrono-test.cc:921
    //|     EXPECT_EQ(fmt::format("{:%OI,%OH,%OM,%OS}", tm), "01,01,02,03");
    assert_eq!(fmt_strftime_gmt("%OI,%OH,%OM,%OS", T), b"01,01,02,03");
    // chrono-test.cc:922
    //|     EXPECT_EQ(fmt::format("{:%_OI,%_OH,%_OM,%_OS}", tm), " 1, 1, 2, 3");
    assert_eq!(fmt_strftime_gmt("%_OI,%_OH,%_OM,%_OS", T), b" 1, 1, 2, 3");
    // chrono-test.cc:923
    //|     EXPECT_EQ(fmt::format("{:%-OI,%-OH,%-OM,%-OS}", tm), "1,1,2,3");
    assert_eq!(fmt_strftime_gmt("%-OI,%-OH,%-OM,%-OS", T), b"1,1,2,3");
}
