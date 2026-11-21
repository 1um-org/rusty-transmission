//! The fast_float library's own tests, migrated to Rust for the one API path our callers use:
//! `fast_float::from_chars(first, last, double&)` with the default options (`chars_format::general`),
//! i.e. `super::from_chars_f64` (callers: `utils.rs` `tr_num_parse` for `f64`, `tests/b67_sh_golden.rs`).
//! PORT-02h (D-698, D-697): the shim is an own design, so the tests are reused unmodified: same inputs, same
//! expected values, same expected error codes; the original C++ lines stand above as `//|` comments with
//! `file:line` of `upstream/third-party/fast_float/tests/`. Not migrated, with the reason, in
//! docs/audit/batches/P02/B92-P02h-fast_float-note.md.
#![allow(
    clippy::excessive_precision,
    clippy::approx_constant,
    clippy::unreadable_literal,
    clippy::float_cmp,
    clippy::needless_range_loop
)]

use super::*;

/// The test harness helper `append_zeros` of basictest.cpp:637..641.
//| std::string append_zeros(std::string str, size_t number_of_zeros) {
//|   std::string answer(str);
//|   for(size_t i = 0; i < number_of_zeros; i++) { answer += "0"; }
//|   return answer;
//| }
fn append_zeros(s: &str, number_of_zeros: usize) -> String {
    let mut answer = String::from(s);
    for _ in 0..number_of_zeros {
        answer.push('0');
    }
    answer
}

/// `check_basic_test_result` + `basic_test` (runtime, `char` input) of basictest.cpp:698..702.
//|   FASTFLOAT_CHECK_EQ(result.ec, expected_ec);
//|   FASTFLOAT_CHECK_EQ(result.ptr, str.data() + str.size());
//|   FASTFLOAT_CHECK_EQ(copysign(1, actual), copysign(1, expected));
//|   FASTFLOAT_CHECK_EQ(isnan(actual), isnan(expected));
//|   FASTFLOAT_CHECK_EQ(actual, expected);
fn verify(s: impl AsRef<str>, expected: f64, expected_ec: Errc) {
    let s = s.as_ref();
    let short = &s[..s.len().min(80)];
    let result = from_chars_f64(s.as_bytes());
    let actual = result.value;
    assert_eq!(result.ec, expected_ec, "str={short}");
    assert_eq!(result.ptr, s.len(), "str={short}");
    assert_eq!(
        actual.is_sign_negative(),
        expected.is_sign_negative(),
        "str={short}"
    );
    assert_eq!(actual.is_nan(), expected.is_nan(), "str={short}");
    if !expected.is_nan() {
        assert_eq!(actual, expected, "str={short}");
    }
}

/// `strtod` of the C library, the oracle of string_test.cpp / powersoffive_hardround.cpp. Only used on strings
/// without a decimal point, so the process locale cannot change the result.
fn strtod_c(s: &str) -> f64 {
    let c = std::ffi::CString::new(s).unwrap();
    // SAFETY: `c` is a valid NUL-terminated string; the end pointer may be null.
    unsafe { libc::strtod(c.as_ptr(), std::ptr::null_mut()) }
}

// ---------------------------------------------------------------- basictest.cpp

//| TEST_CASE("parse_zero") {
//|   //
//|   // If this function fails, we may be left in a non-standard rounding state.
//|   //
//|   const char * zero = "0";
//|   uint64_t float64_parsed;
//|   double f = 0;
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   CHECK(float64_parsed == 0);
//|
//|   fesetround(FE_UPWARD);
//|   auto r1 = fast_float::from_chars(zero, zero + 1, f);
//|   CHECK(r1.ec == std::errc());
//|   std::cout << "FE_UPWARD parsed zero as " << iHexAndDec(f) << std::endl;
//|   CHECK(f == 0);
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   std::cout << "double as uint64_t is " << float64_parsed << std::endl;
//|   CHECK(float64_parsed == 0);
//|
//|   fesetround(FE_TOWARDZERO);
//|   auto r2 = fast_float::from_chars(zero, zero + 1, f);
//|   CHECK(r2.ec == std::errc());
//|   std::cout << "FE_TOWARDZERO parsed zero as " << iHexAndDec(f) << std::endl;
//|   CHECK(f == 0);
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   std::cout << "double as uint64_t is " << float64_parsed << std::endl;
//|   CHECK(float64_parsed == 0);
//|
//|   fesetround(FE_DOWNWARD);
//|   auto r3 = fast_float::from_chars(zero, zero + 1, f);
//|   CHECK(r3.ec == std::errc());
//|   std::cout << "FE_DOWNWARD parsed zero as " << iHexAndDec(f) << std::endl;
//|   CHECK(f == 0);
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   std::cout << "double as uint64_t is " << float64_parsed << std::endl;
//|   CHECK(float64_parsed == 0);
//|
//|   fesetround(FE_TONEAREST);
//|   auto r4 = fast_float::from_chars(zero, zero + 1, f);
//|   CHECK(r4.ec == std::errc());
//|   std::cout << "FE_TONEAREST parsed zero as " << iHexAndDec(f) << std::endl;
//|   CHECK(f == 0);
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   std::cout << "double as uint64_t is " << float64_parsed << std::endl;
//|   CHECK(float64_parsed == 0);
//| }
// basictest.cpp:155..200 (the FE_TONEAREST step only: Rust has no fesetround, see the note)
#[test]
fn ff_basictest_parse_zero() {
    let zero = "0";
    let f = 0.0f64;
    assert_eq!(f.to_bits(), 0);
    let r4 = from_chars_f64(zero.as_bytes());
    assert!(r4.ec == Errc::Ok);
    let f = r4.value;
    assert!(f == 0.0);
    assert_eq!(f.to_bits(), 0);
}

//| TEST_CASE("parse_negative_zero") {
//|   //
//|   // If this function fails, we may be left in a non-standard rounding state.
//|   //
//|   const char * negative_zero = "-0";
//|   uint64_t float64_parsed;
//|   double f = -0.;
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   CHECK(float64_parsed == 0x8000'0000'0000'0000);
//|
//|   fesetround(FE_UPWARD);
//|   auto r1 = fast_float::from_chars(negative_zero, negative_zero + 2, f);
//|   CHECK(r1.ec == std::errc());
//|   std::cout << "FE_UPWARD parsed negative zero as " << iHexAndDec(f) << std::endl;
//|   CHECK(f == 0);
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   std::cout << "double as uint64_t is " << float64_parsed << std::endl;
//|   CHECK(float64_parsed == 0x8000'0000'0000'0000);
//|
//|   fesetround(FE_TOWARDZERO);
//|   auto r2 = fast_float::from_chars(negative_zero, negative_zero + 2, f);
//|   CHECK(r2.ec == std::errc());
//|   std::cout << "FE_TOWARDZERO parsed negative zero as " << iHexAndDec(f) << std::endl;
//|   CHECK(f == 0);
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   std::cout << "double as uint64_t is " << float64_parsed << std::endl;
//|   CHECK(float64_parsed == 0x8000'0000'0000'0000);
//|
//|   fesetround(FE_DOWNWARD);
//|   auto r3 = fast_float::from_chars(negative_zero, negative_zero + 2, f);
//|   CHECK(r3.ec == std::errc());
//|   std::cout << "FE_DOWNWARD parsed negative zero as " << iHexAndDec(f) << std::endl;
//|   CHECK(f == 0);
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   std::cout << "double as uint64_t is " << float64_parsed << std::endl;
//|   CHECK(float64_parsed == 0x8000'0000'0000'0000);
//|
//|   fesetround(FE_TONEAREST);
//|   auto r4 = fast_float::from_chars(negative_zero, negative_zero + 2, f);
//|   CHECK(r4.ec == std::errc());
//|   std::cout << "FE_TONEAREST parsed negative zero as " << iHexAndDec(f) << std::endl;
//|   CHECK(f == 0);
//|   ::memcpy(&float64_parsed, &f, sizeof(f));
//|   std::cout << "double as uint64_t is " << float64_parsed << std::endl;
//|   CHECK(float64_parsed == 0x8000'0000'0000'0000);
//| }
// basictest.cpp:202..247 (the FE_TONEAREST step only)
#[test]
fn ff_basictest_parse_negative_zero() {
    let negative_zero = "-0";
    let f = -0.0f64;
    assert_eq!(f.to_bits(), 0x8000_0000_0000_0000);
    let r4 = from_chars_f64(negative_zero.as_bytes());
    assert!(r4.ec == Errc::Ok);
    let f = r4.value;
    assert!(f == 0.0);
    assert_eq!(f.to_bits(), 0x8000_0000_0000_0000);
}

//| TEST_CASE("issue8") {
//|   const char* s =
//|       "3."
//|       "141592653589793238462643383279502884197169399375105820974944592307816406"
//|       "286208998628034825342117067982148086513282306647093844609550582231725359"
//|       "408128481117450284102701938521105559644622948954930381964428810975665933"
//|       "446128475648233786783165271201909145648566923460348610454326648213393607"
//|       "260249141273724587006606315588174881520920962829254091715364367892590360"
//|       "011330530548820466521384146951941511609433057270365759591953092186117381"
//|       "932611793105118548074462379962749567351885752724891227938183011949129833"
//|       "673362440656643086021394946395224737190702179860943702770539217176293176"
//|       "752384674818467669405132000568127145263560827785771342757789609173637178"
//|       "721468440901224953430146549585371050792279689258923542019956112129021960"
//|       "864034418159813629774771309960518707211349999998372978";
//|   for (int i = 0; i < 16; i++) {
//|     // Parse all but the last i chars. We should still get 3.141ish.
//|     double d = 0.0;
//|     auto answer = fast_float::from_chars(s, s + strlen(s) - i, d);
//|     CHECK_MESSAGE(answer.ec == std::errc(), "i=" << i);
//|     CHECK_MESSAGE(d == 0x1.921fb54442d18p+1, "i=" << i << "\n"
//|                   << std::string(s, strlen(s) - size_t(i)) << "\n"
//|                   << std::hexfloat << d << "\n"
//|                   << std::defaultfloat << "\n");
//|   }
//| }
// basictest.cpp:378..402
#[test]
fn ff_basictest_issue8() {
    let s = concat!(
        "3.",
        "141592653589793238462643383279502884197169399375105820974944592307816406",
        "286208998628034825342117067982148086513282306647093844609550582231725359",
        "408128481117450284102701938521105559644622948954930381964428810975665933",
        "446128475648233786783165271201909145648566923460348610454326648213393607",
        "260249141273724587006606315588174881520920962829254091715364367892590360",
        "011330530548820466521384146951941511609433057270365759591953092186117381",
        "932611793105118548074462379962749567351885752724891227938183011949129833",
        "673362440656643086021394946395224737190702179860943702770539217176293176",
        "752384674818467669405132000568127145263560827785771342757789609173637178",
        "721468440901224953430146549585371050792279689258923542019956112129021960",
        "864034418159813629774771309960518707211349999998372978"
    );
    for i in 0..16 {
        // Parse all but the last i chars. We should still get 3.141ish.
        let answer = from_chars_f64(&s.as_bytes()[..s.len() - i]);
        assert!(answer.ec == Errc::Ok, "i={i}");
        // 0x1.921fb54442d18p+1
        assert!(answer.value == f64::from_bits(0x400921fb54442d18), "i={i}");
    }
}

//| TEST_CASE("check_behavior") {
//|   const std::string input =  "abc";
//|   double result;
//|   auto answer = fast_float::from_chars(input.data(), input.data()+input.size(), result);
//|   CHECK_MESSAGE(answer.ec != std::errc(), "expected parse failure");
//|   CHECK_MESSAGE(answer.ptr == input.data(), "If there is no pattern match, we should have ptr equals first");
//| }
// basictest.cpp:404..410
#[test]
fn ff_basictest_check_behavior() {
    let input = "abc";
    let answer = from_chars_f64(input.as_bytes());
    assert!(answer.ec != Errc::Ok, "expected parse failure");
    assert!(
        answer.ptr == 0,
        "If there is no pattern match, we should have ptr equals first"
    );
}

//| TEST_CASE("issue19") {
//|   const std::string input =   "234532.3426362,7869234.9823,324562.645";
//|   double result;
//|   auto answer = fast_float::from_chars(input.data(), input.data()+input.size(), result);
//|   CHECK_MESSAGE(answer.ec == std::errc(), "We want to parse up to 234532.3426362\n");
//|   CHECK_MESSAGE(answer.ptr == input.data() + 14,
//|                 "Parsed the number " << result
//|                 << " and stopped at the wrong character: after " << (answer.ptr - input.data()) << " characters");
//|   CHECK_MESSAGE(result == 234532.3426362, "We want to parse234532.3426362\n");
//|   CHECK_MESSAGE(answer.ptr[0] == ',', "We want to parse up to the comma\n");
//|
//|   answer = fast_float::from_chars(answer.ptr + 1, input.data()+input.size(), result);
//|   CHECK_MESSAGE(answer.ec == std::errc(), "We want to parse 7869234.9823\n");
//|   CHECK_MESSAGE(answer.ptr == input.data() + 27,
//|                 "Parsed the number " << result
//|                 << " and stopped at the wrong character " << (answer.ptr - input.data()));
//|   CHECK_MESSAGE(answer.ptr[0] == ',', "We want to parse up to the comma\n");
//|   CHECK_MESSAGE(result == 7869234.9823, "We want to parse up 7869234.9823\n");
//|
//|   answer = fast_float::from_chars(answer.ptr + 1, input.data()+input.size(), result);
//|   CHECK_MESSAGE(answer.ec == std::errc(), "We want to parse 324562.645\n");
//|   CHECK_MESSAGE(answer.ptr == input.data() + 38,
//|                 "Parsed the number " << result
//|                 << " and stopped at the wrong character " << (answer.ptr - input.data()));
//|   CHECK_MESSAGE(result == 324562.645, "We want to parse up 7869234.9823\n");
//| }
// basictest.cpp:448..473 (`answer.ptr` is an offset into the slice given: `base + answer.ptr`)
#[test]
fn ff_basictest_issue19_many() {
    let input = "234532.3426362,7869234.9823,324562.645";
    let b = input.as_bytes();
    let answer = from_chars_f64(b);
    assert!(
        answer.ec == Errc::Ok,
        "We want to parse up to 234532.3426362"
    );
    assert!(answer.ptr == 14);
    assert!(answer.value == 234532.3426362);
    assert!(b[answer.ptr] == b',', "We want to parse up to the comma");

    let base = answer.ptr + 1;
    let answer = from_chars_f64(&b[base..]);
    assert!(answer.ec == Errc::Ok, "We want to parse 7869234.9823");
    assert!(base + answer.ptr == 27);
    assert!(
        b[base + answer.ptr] == b',',
        "We want to parse up to the comma"
    );
    assert!(
        answer.value == 7869234.9823,
        "We want to parse up 7869234.9823"
    );

    let base = base + answer.ptr + 1;
    let answer = from_chars_f64(&b[base..]);
    assert!(answer.ec == Errc::Ok, "We want to parse 324562.645");
    assert!(base + answer.ptr == 38);
    assert!(answer.value == 324562.645);
}

//| TEST_CASE("issue19") {
//|   const std::string input =  "3.14e";
//|   double result;
//|   auto answer = fast_float::from_chars(input.data(), input.data()+input.size(), result);
//|   CHECK_MESSAGE(answer.ec == std::errc(), "We want to parse up to 3.14\n");
//|   CHECK_MESSAGE(answer.ptr == input.data() + 4,
//|                 "Parsed the number " << result
//|                 << " and stopped at the wrong character: after " << (answer.ptr - input.data()) << " characters");
//| }
// basictest.cpp:475..483
#[test]
fn ff_basictest_issue19_exponent() {
    let input = "3.14e";
    let answer = from_chars_f64(input.as_bytes());
    assert!(answer.ec == Errc::Ok, "We want to parse up to 3.14");
    assert!(answer.ptr == 4);
}

//| static const double testing_power_of_ten[] = {
//|       1e-323, 1e-322, 1e-321, 1e-320, 1e-319, 1e-318, 1e-317, 1e-316, 1e-315,
//|       1e-314, 1e-313, 1e-312, 1e-311, 1e-310, 1e-309, 1e-308,
//|
//|       1e-307, 1e-306, 1e-305, 1e-304, 1e-303, 1e-302, 1e-301, 1e-300, 1e-299,
//|       1e-298, 1e-297, 1e-296, 1e-295, 1e-294, 1e-293, 1e-292, 1e-291, 1e-290,
//|       1e-289, 1e-288, 1e-287, 1e-286, 1e-285, 1e-284, 1e-283, 1e-282, 1e-281,
//|       1e-280, 1e-279, 1e-278, 1e-277, 1e-276, 1e-275, 1e-274, 1e-273, 1e-272,
//|       1e-271, 1e-270, 1e-269, 1e-268, 1e-267, 1e-266, 1e-265, 1e-264, 1e-263,
//|       1e-262, 1e-261, 1e-260, 1e-259, 1e-258, 1e-257, 1e-256, 1e-255, 1e-254,
//|       1e-253, 1e-252, 1e-251, 1e-250, 1e-249, 1e-248, 1e-247, 1e-246, 1e-245,
//|       1e-244, 1e-243, 1e-242, 1e-241, 1e-240, 1e-239, 1e-238, 1e-237, 1e-236,
//|       1e-235, 1e-234, 1e-233, 1e-232, 1e-231, 1e-230, 1e-229, 1e-228, 1e-227,
//|       1e-226, 1e-225, 1e-224, 1e-223, 1e-222, 1e-221, 1e-220, 1e-219, 1e-218,
//|       1e-217, 1e-216, 1e-215, 1e-214, 1e-213, 1e-212, 1e-211, 1e-210, 1e-209,
//|       1e-208, 1e-207, 1e-206, 1e-205, 1e-204, 1e-203, 1e-202, 1e-201, 1e-200,
//|       1e-199, 1e-198, 1e-197, 1e-196, 1e-195, 1e-194, 1e-193, 1e-192, 1e-191,
//|       1e-190, 1e-189, 1e-188, 1e-187, 1e-186, 1e-185, 1e-184, 1e-183, 1e-182,
//|       1e-181, 1e-180, 1e-179, 1e-178, 1e-177, 1e-176, 1e-175, 1e-174, 1e-173,
//|       1e-172, 1e-171, 1e-170, 1e-169, 1e-168, 1e-167, 1e-166, 1e-165, 1e-164,
//|       1e-163, 1e-162, 1e-161, 1e-160, 1e-159, 1e-158, 1e-157, 1e-156, 1e-155,
//|       1e-154, 1e-153, 1e-152, 1e-151, 1e-150, 1e-149, 1e-148, 1e-147, 1e-146,
//|       1e-145, 1e-144, 1e-143, 1e-142, 1e-141, 1e-140, 1e-139, 1e-138, 1e-137,
//|       1e-136, 1e-135, 1e-134, 1e-133, 1e-132, 1e-131, 1e-130, 1e-129, 1e-128,
//|       1e-127, 1e-126, 1e-125, 1e-124, 1e-123, 1e-122, 1e-121, 1e-120, 1e-119,
//|       1e-118, 1e-117, 1e-116, 1e-115, 1e-114, 1e-113, 1e-112, 1e-111, 1e-110,
//|       1e-109, 1e-108, 1e-107, 1e-106, 1e-105, 1e-104, 1e-103, 1e-102, 1e-101,
//|       1e-100, 1e-99,  1e-98,  1e-97,  1e-96,  1e-95,  1e-94,  1e-93,  1e-92,
//|       1e-91,  1e-90,  1e-89,  1e-88,  1e-87,  1e-86,  1e-85,  1e-84,  1e-83,
//|       1e-82,  1e-81,  1e-80,  1e-79,  1e-78,  1e-77,  1e-76,  1e-75,  1e-74,
//|       1e-73,  1e-72,  1e-71,  1e-70,  1e-69,  1e-68,  1e-67,  1e-66,  1e-65,
//|       1e-64,  1e-63,  1e-62,  1e-61,  1e-60,  1e-59,  1e-58,  1e-57,  1e-56,
//|       1e-55,  1e-54,  1e-53,  1e-52,  1e-51,  1e-50,  1e-49,  1e-48,  1e-47,
//|       1e-46,  1e-45,  1e-44,  1e-43,  1e-42,  1e-41,  1e-40,  1e-39,  1e-38,
//|       1e-37,  1e-36,  1e-35,  1e-34,  1e-33,  1e-32,  1e-31,  1e-30,  1e-29,
//|       1e-28,  1e-27,  1e-26,  1e-25,  1e-24,  1e-23,  1e-22,  1e-21,  1e-20,
//|       1e-19,  1e-18,  1e-17,  1e-16,  1e-15,  1e-14,  1e-13,  1e-12,  1e-11,
//|       1e-10,  1e-9,   1e-8,   1e-7,   1e-6,   1e-5,   1e-4,   1e-3,   1e-2,
//|       1e-1,   1e0,    1e1,    1e2,    1e3,    1e4,    1e5,    1e6,    1e7,
//|       1e8,    1e9,    1e10,   1e11,   1e12,   1e13,   1e14,   1e15,   1e16,
//|       1e17,   1e18,   1e19,   1e20,   1e21,   1e22,   1e23,   1e24,   1e25,
//|       1e26,   1e27,   1e28,   1e29,   1e30,   1e31,   1e32,   1e33,   1e34,
//|       1e35,   1e36,   1e37,   1e38,   1e39,   1e40,   1e41,   1e42,   1e43,
//|       1e44,   1e45,   1e46,   1e47,   1e48,   1e49,   1e50,   1e51,   1e52,
//|       1e53,   1e54,   1e55,   1e56,   1e57,   1e58,   1e59,   1e60,   1e61,
//|       1e62,   1e63,   1e64,   1e65,   1e66,   1e67,   1e68,   1e69,   1e70,
//|       1e71,   1e72,   1e73,   1e74,   1e75,   1e76,   1e77,   1e78,   1e79,
//|       1e80,   1e81,   1e82,   1e83,   1e84,   1e85,   1e86,   1e87,   1e88,
//|       1e89,   1e90,   1e91,   1e92,   1e93,   1e94,   1e95,   1e96,   1e97,
//|       1e98,   1e99,   1e100,  1e101,  1e102,  1e103,  1e104,  1e105,  1e106,
//|       1e107,  1e108,  1e109,  1e110,  1e111,  1e112,  1e113,  1e114,  1e115,
//|       1e116,  1e117,  1e118,  1e119,  1e120,  1e121,  1e122,  1e123,  1e124,
//|       1e125,  1e126,  1e127,  1e128,  1e129,  1e130,  1e131,  1e132,  1e133,
//|       1e134,  1e135,  1e136,  1e137,  1e138,  1e139,  1e140,  1e141,  1e142,
//|       1e143,  1e144,  1e145,  1e146,  1e147,  1e148,  1e149,  1e150,  1e151,
//|       1e152,  1e153,  1e154,  1e155,  1e156,  1e157,  1e158,  1e159,  1e160,
//|       1e161,  1e162,  1e163,  1e164,  1e165,  1e166,  1e167,  1e168,  1e169,
//|       1e170,  1e171,  1e172,  1e173,  1e174,  1e175,  1e176,  1e177,  1e178,
//|       1e179,  1e180,  1e181,  1e182,  1e183,  1e184,  1e185,  1e186,  1e187,
//|       1e188,  1e189,  1e190,  1e191,  1e192,  1e193,  1e194,  1e195,  1e196,
//|       1e197,  1e198,  1e199,  1e200,  1e201,  1e202,  1e203,  1e204,  1e205,
//|       1e206,  1e207,  1e208,  1e209,  1e210,  1e211,  1e212,  1e213,  1e214,
//|       1e215,  1e216,  1e217,  1e218,  1e219,  1e220,  1e221,  1e222,  1e223,
//|       1e224,  1e225,  1e226,  1e227,  1e228,  1e229,  1e230,  1e231,  1e232,
//|       1e233,  1e234,  1e235,  1e236,  1e237,  1e238,  1e239,  1e240,  1e241,
//|       1e242,  1e243,  1e244,  1e245,  1e246,  1e247,  1e248,  1e249,  1e250,
//|       1e251,  1e252,  1e253,  1e254,  1e255,  1e256,  1e257,  1e258,  1e259,
//|       1e260,  1e261,  1e262,  1e263,  1e264,  1e265,  1e266,  1e267,  1e268,
//|       1e269,  1e270,  1e271,  1e272,  1e273,  1e274,  1e275,  1e276,  1e277,
//|       1e278,  1e279,  1e280,  1e281,  1e282,  1e283,  1e284,  1e285,  1e286,
//|       1e287,  1e288,  1e289,  1e290,  1e291,  1e292,  1e293,  1e294,  1e295,
//|       1e296,  1e297,  1e298,  1e299,  1e300,  1e301,  1e302,  1e303,  1e304,
//|       1e305,  1e306,  1e307,  1e308};
//|
//|
// basictest.cpp:513..587
const TESTING_POWER_OF_TEN: [f64; 632] = [
    1e-323, 1e-322, 1e-321, 1e-320, 1e-319, 1e-318, 1e-317, 1e-316, 1e-315, 1e-314, 1e-313, 1e-312,
    1e-311, 1e-310, 1e-309, 1e-308, 1e-307, 1e-306, 1e-305, 1e-304, 1e-303, 1e-302, 1e-301, 1e-300,
    1e-299, 1e-298, 1e-297, 1e-296, 1e-295, 1e-294, 1e-293, 1e-292, 1e-291, 1e-290, 1e-289, 1e-288,
    1e-287, 1e-286, 1e-285, 1e-284, 1e-283, 1e-282, 1e-281, 1e-280, 1e-279, 1e-278, 1e-277, 1e-276,
    1e-275, 1e-274, 1e-273, 1e-272, 1e-271, 1e-270, 1e-269, 1e-268, 1e-267, 1e-266, 1e-265, 1e-264,
    1e-263, 1e-262, 1e-261, 1e-260, 1e-259, 1e-258, 1e-257, 1e-256, 1e-255, 1e-254, 1e-253, 1e-252,
    1e-251, 1e-250, 1e-249, 1e-248, 1e-247, 1e-246, 1e-245, 1e-244, 1e-243, 1e-242, 1e-241, 1e-240,
    1e-239, 1e-238, 1e-237, 1e-236, 1e-235, 1e-234, 1e-233, 1e-232, 1e-231, 1e-230, 1e-229, 1e-228,
    1e-227, 1e-226, 1e-225, 1e-224, 1e-223, 1e-222, 1e-221, 1e-220, 1e-219, 1e-218, 1e-217, 1e-216,
    1e-215, 1e-214, 1e-213, 1e-212, 1e-211, 1e-210, 1e-209, 1e-208, 1e-207, 1e-206, 1e-205, 1e-204,
    1e-203, 1e-202, 1e-201, 1e-200, 1e-199, 1e-198, 1e-197, 1e-196, 1e-195, 1e-194, 1e-193, 1e-192,
    1e-191, 1e-190, 1e-189, 1e-188, 1e-187, 1e-186, 1e-185, 1e-184, 1e-183, 1e-182, 1e-181, 1e-180,
    1e-179, 1e-178, 1e-177, 1e-176, 1e-175, 1e-174, 1e-173, 1e-172, 1e-171, 1e-170, 1e-169, 1e-168,
    1e-167, 1e-166, 1e-165, 1e-164, 1e-163, 1e-162, 1e-161, 1e-160, 1e-159, 1e-158, 1e-157, 1e-156,
    1e-155, 1e-154, 1e-153, 1e-152, 1e-151, 1e-150, 1e-149, 1e-148, 1e-147, 1e-146, 1e-145, 1e-144,
    1e-143, 1e-142, 1e-141, 1e-140, 1e-139, 1e-138, 1e-137, 1e-136, 1e-135, 1e-134, 1e-133, 1e-132,
    1e-131, 1e-130, 1e-129, 1e-128, 1e-127, 1e-126, 1e-125, 1e-124, 1e-123, 1e-122, 1e-121, 1e-120,
    1e-119, 1e-118, 1e-117, 1e-116, 1e-115, 1e-114, 1e-113, 1e-112, 1e-111, 1e-110, 1e-109, 1e-108,
    1e-107, 1e-106, 1e-105, 1e-104, 1e-103, 1e-102, 1e-101, 1e-100, 1e-99, 1e-98, 1e-97, 1e-96,
    1e-95, 1e-94, 1e-93, 1e-92, 1e-91, 1e-90, 1e-89, 1e-88, 1e-87, 1e-86, 1e-85, 1e-84, 1e-83,
    1e-82, 1e-81, 1e-80, 1e-79, 1e-78, 1e-77, 1e-76, 1e-75, 1e-74, 1e-73, 1e-72, 1e-71, 1e-70,
    1e-69, 1e-68, 1e-67, 1e-66, 1e-65, 1e-64, 1e-63, 1e-62, 1e-61, 1e-60, 1e-59, 1e-58, 1e-57,
    1e-56, 1e-55, 1e-54, 1e-53, 1e-52, 1e-51, 1e-50, 1e-49, 1e-48, 1e-47, 1e-46, 1e-45, 1e-44,
    1e-43, 1e-42, 1e-41, 1e-40, 1e-39, 1e-38, 1e-37, 1e-36, 1e-35, 1e-34, 1e-33, 1e-32, 1e-31,
    1e-30, 1e-29, 1e-28, 1e-27, 1e-26, 1e-25, 1e-24, 1e-23, 1e-22, 1e-21, 1e-20, 1e-19, 1e-18,
    1e-17, 1e-16, 1e-15, 1e-14, 1e-13, 1e-12, 1e-11, 1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-5, 1e-4,
    1e-3, 1e-2, 1e-1, 1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13,
    1e14, 1e15, 1e16, 1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28, 1e29,
    1e30, 1e31, 1e32, 1e33, 1e34, 1e35, 1e36, 1e37, 1e38, 1e39, 1e40, 1e41, 1e42, 1e43, 1e44, 1e45,
    1e46, 1e47, 1e48, 1e49, 1e50, 1e51, 1e52, 1e53, 1e54, 1e55, 1e56, 1e57, 1e58, 1e59, 1e60, 1e61,
    1e62, 1e63, 1e64, 1e65, 1e66, 1e67, 1e68, 1e69, 1e70, 1e71, 1e72, 1e73, 1e74, 1e75, 1e76, 1e77,
    1e78, 1e79, 1e80, 1e81, 1e82, 1e83, 1e84, 1e85, 1e86, 1e87, 1e88, 1e89, 1e90, 1e91, 1e92, 1e93,
    1e94, 1e95, 1e96, 1e97, 1e98, 1e99, 1e100, 1e101, 1e102, 1e103, 1e104, 1e105, 1e106, 1e107,
    1e108, 1e109, 1e110, 1e111, 1e112, 1e113, 1e114, 1e115, 1e116, 1e117, 1e118, 1e119, 1e120,
    1e121, 1e122, 1e123, 1e124, 1e125, 1e126, 1e127, 1e128, 1e129, 1e130, 1e131, 1e132, 1e133,
    1e134, 1e135, 1e136, 1e137, 1e138, 1e139, 1e140, 1e141, 1e142, 1e143, 1e144, 1e145, 1e146,
    1e147, 1e148, 1e149, 1e150, 1e151, 1e152, 1e153, 1e154, 1e155, 1e156, 1e157, 1e158, 1e159,
    1e160, 1e161, 1e162, 1e163, 1e164, 1e165, 1e166, 1e167, 1e168, 1e169, 1e170, 1e171, 1e172,
    1e173, 1e174, 1e175, 1e176, 1e177, 1e178, 1e179, 1e180, 1e181, 1e182, 1e183, 1e184, 1e185,
    1e186, 1e187, 1e188, 1e189, 1e190, 1e191, 1e192, 1e193, 1e194, 1e195, 1e196, 1e197, 1e198,
    1e199, 1e200, 1e201, 1e202, 1e203, 1e204, 1e205, 1e206, 1e207, 1e208, 1e209, 1e210, 1e211,
    1e212, 1e213, 1e214, 1e215, 1e216, 1e217, 1e218, 1e219, 1e220, 1e221, 1e222, 1e223, 1e224,
    1e225, 1e226, 1e227, 1e228, 1e229, 1e230, 1e231, 1e232, 1e233, 1e234, 1e235, 1e236, 1e237,
    1e238, 1e239, 1e240, 1e241, 1e242, 1e243, 1e244, 1e245, 1e246, 1e247, 1e248, 1e249, 1e250,
    1e251, 1e252, 1e253, 1e254, 1e255, 1e256, 1e257, 1e258, 1e259, 1e260, 1e261, 1e262, 1e263,
    1e264, 1e265, 1e266, 1e267, 1e268, 1e269, 1e270, 1e271, 1e272, 1e273, 1e274, 1e275, 1e276,
    1e277, 1e278, 1e279, 1e280, 1e281, 1e282, 1e283, 1e284, 1e285, 1e286, 1e287, 1e288, 1e289,
    1e290, 1e291, 1e292, 1e293, 1e294, 1e295, 1e296, 1e297, 1e298, 1e299, 1e300, 1e301, 1e302,
    1e303, 1e304, 1e305, 1e306, 1e307, 1e308,
];

//| TEST_CASE("powers_of_ten") {
//|     char buf[1024];
//|     WARN_MESSAGE(1e-308 == std::pow(10, -308), "On your system, the pow function is busted. Sorry about that.");
//|     bool is_pow_correct{1e-308 == std::pow(10,-308)};
//|     // large negative values should be zero.
//|     int start_point = is_pow_correct ? -1000 : -307;
//|     for (int i = start_point; i <= 308; ++i) {
//|       INFO("i=" << i);
//|       size_t n = size_t(snprintf(buf, sizeof(buf), "1e%d", i));
//|       REQUIRE(n < sizeof(buf)); // if false, fails the test and exits
//|       double actual;
//|       auto result = fast_float::from_chars(buf, buf + 1000, actual);
//|       double expected = ((i >= -323) ? testing_power_of_ten[i + 323] : std::pow(10, i));
//|       auto expected_ec = (i < -323 || i > 308) ? std::errc::result_out_of_range : std::errc();
//|       CHECK_MESSAGE(result.ec == expected_ec, " I could not parse " << buf);
//|       CHECK_MESSAGE(actual == expected, "String '" << buf << "'parsed to " << actual);
//|     }
//| }
// basictest.cpp:588..605 (`buf` is zero-filled, so `buf + 1000` ends in NUL bytes as the C string does)
#[test]
fn ff_basictest_powers_of_ten() {
    let is_pow_correct = 1e-308 == 10f64.powf(-308.0);
    // large negative values should be zero.
    let start_point: i32 = if is_pow_correct { -1000 } else { -307 };
    for i in start_point..=308 {
        let mut buf = [0u8; 1024];
        let text = format!("1e{i}");
        assert!(text.len() < buf.len());
        buf[..text.len()].copy_from_slice(text.as_bytes());
        let result = from_chars_f64(&buf[..1000]);
        let actual = result.value;
        let expected = if i >= -323 {
            TESTING_POWER_OF_TEN[(i + 323) as usize]
        } else {
            10f64.powf(i as f64)
        };
        let expected_ec = if !(-323..=308).contains(&i) {
            Errc::ResultOutOfRange
        } else {
            Errc::Ok
        };
        assert!(result.ec == expected_ec, " I could not parse {text}");
        assert!(actual == expected, "String '{text}' parsed to {actual}");
    }
}

//| TEST_CASE("64bit.inf") {
// basictest.cpp:811..827
#[test]
fn ff_basictest_64bit_inf() {
    //| basictest.cpp:812:   verify("INF", std::numeric_limits<double>::infinity());
    verify("INF", f64::INFINITY, Errc::Ok);
    //| basictest.cpp:813:   verify("-INF", -std::numeric_limits<double>::infinity());
    verify("-INF", f64::NEG_INFINITY, Errc::Ok);
    //| basictest.cpp:814:   verify("INFINITY", std::numeric_limits<double>::infinity());
    verify("INFINITY", f64::INFINITY, Errc::Ok);
    //| basictest.cpp:815:   verify("-INFINITY", -std::numeric_limits<double>::infinity());
    verify("-INFINITY", f64::NEG_INFINITY, Errc::Ok);
    //| basictest.cpp:816:   verify("infinity", std::numeric_limits<double>::infinity());
    verify("infinity", f64::INFINITY, Errc::Ok);
    //| basictest.cpp:817:   verify("-infinity", -std::numeric_limits<double>::infinity());
    verify("-infinity", f64::NEG_INFINITY, Errc::Ok);
    //| basictest.cpp:818:   verify("inf", std::numeric_limits<double>::infinity());
    verify("inf", f64::INFINITY, Errc::Ok);
    //| basictest.cpp:819:   verify("-inf", -std::numeric_limits<double>::infinity());
    verify("-inf", f64::NEG_INFINITY, Errc::Ok);
    //| basictest.cpp:820:   verify("1234456789012345678901234567890e9999999999999999999999999999", std::numeric_limits<double>::infinity(), std::errc::result_out_of_range);
    verify(
        "1234456789012345678901234567890e9999999999999999999999999999",
        f64::INFINITY,
        Errc::ResultOutOfRange,
    );
    //| basictest.cpp:821:   verify("-2139879401095466344511101915470454744.9813888656856943E+272", -std::numeric_limits<double>::infinity(), std::errc::result_out_of_range);
    verify(
        "-2139879401095466344511101915470454744.9813888656856943E+272",
        f64::NEG_INFINITY,
        Errc::ResultOutOfRange,
    );
    //| basictest.cpp:822:   verify("1.8e308", std::numeric_limits<double>::infinity(), std::errc::result_out_of_range);
    verify("1.8e308", f64::INFINITY, Errc::ResultOutOfRange);
    //| basictest.cpp:823:   verify("1.832312213213213232132132143451234453123412321321312e308", std::numeric_limits<double>::infinity(), std::errc::result_out_of_range);
    verify(
        "1.832312213213213232132132143451234453123412321321312e308",
        f64::INFINITY,
        Errc::ResultOutOfRange,
    );
    //| basictest.cpp:824:   verify("2e30000000000000000", std::numeric_limits<double>::infinity(), std::errc::result_out_of_range);
    verify("2e30000000000000000", f64::INFINITY, Errc::ResultOutOfRange);
    //| basictest.cpp:825:   verify("2e3000", std::numeric_limits<double>::infinity(), std::errc::result_out_of_range);
    verify("2e3000", f64::INFINITY, Errc::ResultOutOfRange);
    //| basictest.cpp:826:   verify("1.9e308", std::numeric_limits<double>::infinity(), std::errc::result_out_of_range);
    verify("1.9e308", f64::INFINITY, Errc::ResultOutOfRange);
}
//| }

//| TEST_CASE("64bit.general") {
// basictest.cpp:829..891
#[test]
fn ff_basictest_64bit_general() {
    //| basictest.cpp:830:   verify("0.95000000000000000000",0.95);
    verify("0.95000000000000000000", 0.95, Errc::Ok);
    //| basictest.cpp:831:   verify("22250738585072012e-324",0x1p-1022); /* limit between normal and subnormal*/
    verify(
        "22250738585072012e-324",
        f64::from_bits(0x0010000000000000),
        Errc::Ok,
    );
    //| basictest.cpp:832:   verify("-22250738585072012e-324",-0x1p-1022); /* limit between normal and subnormal*/
    verify(
        "-22250738585072012e-324",
        f64::from_bits(0x8010000000000000),
        Errc::Ok,
    );
    //| basictest.cpp:833:   verify("-1e-999", -0.0, std::errc::result_out_of_range);
    verify("-1e-999", -0.0, Errc::ResultOutOfRange);
    //| basictest.cpp:834:   verify("-2.2222222222223e-322",-0x1.68p-1069);
    verify(
        "-2.2222222222223e-322",
        f64::from_bits(0x800000000000002d),
        Errc::Ok,
    );
    //| basictest.cpp:835:   verify("9007199254740993.0", 0x1p+53);
    verify(
        "9007199254740993.0",
        f64::from_bits(0x4340000000000000),
        Errc::Ok,
    );
    //| basictest.cpp:836:   verify("860228122.6654514319E+90", 0x1.92bb20990715fp+328);
    verify(
        "860228122.6654514319E+90",
        f64::from_bits(0x54792bb20990715f),
        Errc::Ok,
    );
    //| basictest.cpp:837:   verify_runtime(append_zeros("9007199254740993.0",1000), 0x1p+53);
    verify(
        append_zeros("9007199254740993.0", 1000),
        f64::from_bits(0x4340000000000000),
        Errc::Ok,
    );
    //| basictest.cpp:838:   verify("10000000000000000000", 0x1.158e460913dp+63);
    verify(
        "10000000000000000000",
        f64::from_bits(0x43e158e460913d00),
        Errc::Ok,
    );
    //| basictest.cpp:839:   verify("10000000000000000000000000000001000000000000", 0x1.cb2d6f618c879p+142);
    verify(
        "10000000000000000000000000000001000000000000",
        f64::from_bits(0x48dcb2d6f618c879),
        Errc::Ok,
    );
    //| basictest.cpp:840:   verify("10000000000000000000000000000000000000000001", 0x1.cb2d6f618c879p+142);
    verify(
        "10000000000000000000000000000000000000000001",
        f64::from_bits(0x48dcb2d6f618c879),
        Errc::Ok,
    );
    //| basictest.cpp:841:   verify("1.1920928955078125e-07", 1.1920928955078125e-07);
    verify("1.1920928955078125e-07", 1.1920928955078125e-07, Errc::Ok);
    //| basictest.cpp:842:   verify("9355950000000000000.00000000000000000000000000000000001844674407370955161600000184467440737095516161844674407370955161407370955161618446744073709551616000184467440737095516166000001844674407370955161618446744073709551614073709551616184467440737095516160001844674407370955161601844674407370955674451616184467440737095516140737095516161844674407370955161600018446744073709551616018446744073709551611616000184467440737095001844674407370955161600184467440737095516160018446744073709551168164467440737095516160001844073709551616018446744073709551616184467440737095516160001844674407536910751601611616000184467440737095001844674407370955161600184467440737095516160018446744073709551616184467440737095516160001844955161618446744073709551616000184467440753691075160018446744073709",0x1.03ae05e8fca1cp+63);
    verify("9355950000000000000.00000000000000000000000000000000001844674407370955161600000184467440737095516161844674407370955161407370955161618446744073709551616000184467440737095516166000001844674407370955161618446744073709551614073709551616184467440737095516160001844674407370955161601844674407370955674451616184467440737095516140737095516161844674407370955161600018446744073709551616018446744073709551611616000184467440737095001844674407370955161600184467440737095516160018446744073709551168164467440737095516160001844073709551616018446744073709551616184467440737095516160001844674407536910751601611616000184467440737095001844674407370955161600184467440737095516160018446744073709551616184467440737095516160001844955161618446744073709551616000184467440753691075160018446744073709", f64::from_bits(0x43e03ae05e8fca1c), Errc::Ok);
    //| basictest.cpp:843:   verify("-0",-0.0);
    verify("-0", -0.0, Errc::Ok);
    //| basictest.cpp:844:   verify("2.22507385850720212418870147920222032907240528279439037814303133837435107319244194686754406432563881851382188218502438069999947733013005649884107791928741341929297200970481951993067993290969042784064731682041565926728632933630474670123316852983422152744517260835859654566319282835244787787799894310779783833699159288594555213714181128458251145584319223079897504395086859412457230891738946169368372321191373658977977723286698840356390251044443035457396733706583981055420456693824658413747607155981176573877626747665912387199931904006317334709003012790188175203447190250028061277777916798391090578584006464715943810511489154282775041174682194133952466682503431306181587829379004205392375072083366693241580002758391118854188641513168478436313080237596295773983001708984375e-308", 0x1.0000000000002p-1022);
    verify("2.22507385850720212418870147920222032907240528279439037814303133837435107319244194686754406432563881851382188218502438069999947733013005649884107791928741341929297200970481951993067993290969042784064731682041565926728632933630474670123316852983422152744517260835859654566319282835244787787799894310779783833699159288594555213714181128458251145584319223079897504395086859412457230891738946169368372321191373658977977723286698840356390251044443035457396733706583981055420456693824658413747607155981176573877626747665912387199931904006317334709003012790188175203447190250028061277777916798391090578584006464715943810511489154282775041174682194133952466682503431306181587829379004205392375072083366693241580002758391118854188641513168478436313080237596295773983001708984375e-308", f64::from_bits(0x0010000000000002), Errc::Ok);
    //| basictest.cpp:845:   verify("1.0000000000000006661338147750939242541790008544921875",1.0000000000000007);
    verify(
        "1.0000000000000006661338147750939242541790008544921875",
        1.0000000000000007,
        Errc::Ok,
    );
    //| basictest.cpp:846:   verify("1090544144181609348835077142190",0x1.b8779f2474dfbp+99);
    verify(
        "1090544144181609348835077142190",
        f64::from_bits(0x462b8779f2474dfb),
        Errc::Ok,
    );
    //| basictest.cpp:847:   verify("2.2250738585072013e-308", 2.2250738585072013e-308);
    verify("2.2250738585072013e-308", 2.2250738585072013e-308, Errc::Ok);
    //| basictest.cpp:848:   verify("-92666518056446206563E3", -92666518056446206563E3);
    verify("-92666518056446206563E3", -92666518056446206563E3, Errc::Ok);
    //| basictest.cpp:849:   verify("-92666518056446206563E3", -92666518056446206563E3);
    verify("-92666518056446206563E3", -92666518056446206563E3, Errc::Ok);
    //| basictest.cpp:850:   verify("-42823146028335318693e-128",-42823146028335318693e-128);
    verify(
        "-42823146028335318693e-128",
        -42823146028335318693e-128,
        Errc::Ok,
    );
    //| basictest.cpp:851:   verify("90054602635948575728E72",90054602635948575728E72);
    verify("90054602635948575728E72", 90054602635948575728E72, Errc::Ok);
    //| basictest.cpp:852:   verify("1.00000000000000188558920870223463870174566020691753515394643550663070558368373221972569761144603605635692374830246134201063722058e-309", 1.00000000000000188558920870223463870174566020691753515394643550663070558368373221972569761144603605635692374830246134201063722058e-309);
    verify("1.00000000000000188558920870223463870174566020691753515394643550663070558368373221972569761144603605635692374830246134201063722058e-309", 1.00000000000000188558920870223463870174566020691753515394643550663070558368373221972569761144603605635692374830246134201063722058e-309, Errc::Ok);
    //| basictest.cpp:853:   verify("0e9999999999999999999999999999", 0.0);
    verify("0e9999999999999999999999999999", 0.0, Errc::Ok);
    //| basictest.cpp:854:   verify("-2402844368454405395.2", -2402844368454405395.2);
    verify("-2402844368454405395.2", -2402844368454405395.2, Errc::Ok);
    //| basictest.cpp:855:   verify("2402844368454405395.2", 2402844368454405395.2);
    verify("2402844368454405395.2", 2402844368454405395.2, Errc::Ok);
    //| basictest.cpp:856:   verify("7.0420557077594588669468784357561207962098443483187940792729600000e+59", 7.0420557077594588669468784357561207962098443483187940792729600000e+59);
    verify(
        "7.0420557077594588669468784357561207962098443483187940792729600000e+59",
        7.0420557077594588669468784357561207962098443483187940792729600000e+59,
        Errc::Ok,
    );
    //| basictest.cpp:857:   verify("7.0420557077594588669468784357561207962098443483187940792729600000e+59", 7.0420557077594588669468784357561207962098443483187940792729600000e+59);
    verify(
        "7.0420557077594588669468784357561207962098443483187940792729600000e+59",
        7.0420557077594588669468784357561207962098443483187940792729600000e+59,
        Errc::Ok,
    );
    //| basictest.cpp:858:   verify("-1.7339253062092163730578609458683877051596800000000000000000000000e+42", -1.7339253062092163730578609458683877051596800000000000000000000000e+42);
    verify(
        "-1.7339253062092163730578609458683877051596800000000000000000000000e+42",
        -1.7339253062092163730578609458683877051596800000000000000000000000e+42,
        Errc::Ok,
    );
    //| basictest.cpp:859:   verify("-2.0972622234386619214559824785284023792871122537545728000000000000e+52", -2.0972622234386619214559824785284023792871122537545728000000000000e+52);
    verify(
        "-2.0972622234386619214559824785284023792871122537545728000000000000e+52",
        -2.0972622234386619214559824785284023792871122537545728000000000000e+52,
        Errc::Ok,
    );
    //| basictest.cpp:860:   verify("-1.0001803374372191849407179462120053338028379051879898808320000000e+57", -1.0001803374372191849407179462120053338028379051879898808320000000e+57);
    verify(
        "-1.0001803374372191849407179462120053338028379051879898808320000000e+57",
        -1.0001803374372191849407179462120053338028379051879898808320000000e+57,
        Errc::Ok,
    );
    //| basictest.cpp:861:   verify("-1.8607245283054342363818436991534856973992070520151142825984000000e+58", -1.8607245283054342363818436991534856973992070520151142825984000000e+58);
    verify(
        "-1.8607245283054342363818436991534856973992070520151142825984000000e+58",
        -1.8607245283054342363818436991534856973992070520151142825984000000e+58,
        Errc::Ok,
    );
    //| basictest.cpp:862:   verify("-1.9189205311132686907264385602245237137907390376574976000000000000e+52", -1.9189205311132686907264385602245237137907390376574976000000000000e+52);
    verify(
        "-1.9189205311132686907264385602245237137907390376574976000000000000e+52",
        -1.9189205311132686907264385602245237137907390376574976000000000000e+52,
        Errc::Ok,
    );
    //| basictest.cpp:863:   verify("-2.8184483231688951563253238886553506793085187889855201280000000000e+54", -2.8184483231688951563253238886553506793085187889855201280000000000e+54);
    verify(
        "-2.8184483231688951563253238886553506793085187889855201280000000000e+54",
        -2.8184483231688951563253238886553506793085187889855201280000000000e+54,
        Errc::Ok,
    );
    //| basictest.cpp:864:   verify("-1.7664960224650106892054063261344555646357024359107788800000000000e+53", -1.7664960224650106892054063261344555646357024359107788800000000000e+53);
    verify(
        "-1.7664960224650106892054063261344555646357024359107788800000000000e+53",
        -1.7664960224650106892054063261344555646357024359107788800000000000e+53,
        Errc::Ok,
    );
    //| basictest.cpp:865:   verify("-2.1470977154320536489471030463761883783915110400000000000000000000e+45", -2.1470977154320536489471030463761883783915110400000000000000000000e+45);
    verify(
        "-2.1470977154320536489471030463761883783915110400000000000000000000e+45",
        -2.1470977154320536489471030463761883783915110400000000000000000000e+45,
        Errc::Ok,
    );
    //| basictest.cpp:866:   verify("-4.4900312744003159009338275160799498340862630046359789166919680000e+61", -4.4900312744003159009338275160799498340862630046359789166919680000e+61);
    verify(
        "-4.4900312744003159009338275160799498340862630046359789166919680000e+61",
        -4.4900312744003159009338275160799498340862630046359789166919680000e+61,
        Errc::Ok,
    );
    //| basictest.cpp:867:   verify("1", 1.0);
    verify("1", 1.0, Errc::Ok);
    //| basictest.cpp:868:   verify("1.797693134862315700000000000000001e308", 1.7976931348623157e308);
    verify(
        "1.797693134862315700000000000000001e308",
        1.7976931348623157e308,
        Errc::Ok,
    );
    //| basictest.cpp:869:   verify("3e-324", 0x0.0000000000001p-1022);
    verify("3e-324", f64::from_bits(0x0000000000000001), Errc::Ok);
    //| basictest.cpp:870:   verify("1.00000006e+09", 0x1.dcd651ep+29);
    verify(
        "1.00000006e+09",
        f64::from_bits(0x41cdcd651e000000),
        Errc::Ok,
    );
    //| basictest.cpp:871:   verify("4.9406564584124653e-324", 0x0.0000000000001p-1022);
    verify(
        "4.9406564584124653e-324",
        f64::from_bits(0x0000000000000001),
        Errc::Ok,
    );
    //| basictest.cpp:872:   verify("4.9406564584124654e-324", 0x0.0000000000001p-1022);
    verify(
        "4.9406564584124654e-324",
        f64::from_bits(0x0000000000000001),
        Errc::Ok,
    );
    //| basictest.cpp:873:   verify("2.2250738585072009e-308", 0x0.fffffffffffffp-1022);
    verify(
        "2.2250738585072009e-308",
        f64::from_bits(0x000fffffffffffff),
        Errc::Ok,
    );
    //| basictest.cpp:874:   verify("2.2250738585072014e-308", 0x1p-1022);
    verify(
        "2.2250738585072014e-308",
        f64::from_bits(0x0010000000000000),
        Errc::Ok,
    );
    //| basictest.cpp:875:   verify("1.7976931348623157e308", 0x1.fffffffffffffp+1023);
    verify(
        "1.7976931348623157e308",
        f64::from_bits(0x7fefffffffffffff),
        Errc::Ok,
    );
    //| basictest.cpp:876:   verify("1.7976931348623158e308", 0x1.fffffffffffffp+1023);
    verify(
        "1.7976931348623158e308",
        f64::from_bits(0x7fefffffffffffff),
        Errc::Ok,
    );
    //| basictest.cpp:877:   verify("4503599627370496.5", 4503599627370496.5);
    verify("4503599627370496.5", 4503599627370496.5, Errc::Ok);
    //| basictest.cpp:878:   verify("4503599627475352.5", 4503599627475352.5);
    verify("4503599627475352.5", 4503599627475352.5, Errc::Ok);
    //| basictest.cpp:879:   verify("4503599627475353.5", 4503599627475353.5);
    verify("4503599627475353.5", 4503599627475353.5, Errc::Ok);
    //| basictest.cpp:880:   verify("2251799813685248.25", 2251799813685248.25);
    verify("2251799813685248.25", 2251799813685248.25, Errc::Ok);
    //| basictest.cpp:881:   verify("1125899906842624.125", 1125899906842624.125);
    verify("1125899906842624.125", 1125899906842624.125, Errc::Ok);
    //| basictest.cpp:882:   verify("1125899906842901.875", 1125899906842901.875);
    verify("1125899906842901.875", 1125899906842901.875, Errc::Ok);
    //| basictest.cpp:883:   verify("2251799813685803.75", 2251799813685803.75);
    verify("2251799813685803.75", 2251799813685803.75, Errc::Ok);
    //| basictest.cpp:884:   verify("4503599627370497.5", 4503599627370497.5);
    verify("4503599627370497.5", 4503599627370497.5, Errc::Ok);
    //| basictest.cpp:885:   verify("45035996.273704995", 45035996.273704995);
    verify("45035996.273704995", 45035996.273704995, Errc::Ok);
    //| basictest.cpp:886:   verify("45035996.273704985", 45035996.273704985);
    verify("45035996.273704985", 45035996.273704985, Errc::Ok);
    //| basictest.cpp:887:   verify("0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000044501477170144022721148195934182639518696390927032912960468522194496444440421538910330590478162701758282983178260792422137401728773891892910553144148156412434867599762821265346585071045737627442980259622449029037796981144446145705102663115100318287949527959668236039986479250965780342141637013812613333119898765515451440315261253813266652951306000184917766328660755595837392240989947807556594098101021612198814605258742579179000071675999344145086087205681577915435923018910334964869420614052182892431445797605163650903606514140377217442262561590244668525767372446430075513332450079650686719491377688478005309963967709758965844137894433796621993967316936280457084866613206797017728916080020698679408551343728867675409720757232455434770912461317493580281734466552734375", 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000044501477170144022721148195934182639518696390927032912960468522194496444440421538910330590478162701758282983178260792422137401728773891892910553144148156412434867599762821265346585071045737627442980259622449029037796981144446145705102663115100318287949527959668236039986479250965780342141637013812613333119898765515451440315261253813266652951306000184917766328660755595837392240989947807556594098101021612198814605258742579179000071675999344145086087205681577915435923018910334964869420614052182892431445797605163650903606514140377217442262561590244668525767372446430075513332450079650686719491377688478005309963967709758965844137894433796621993967316936280457084866613206797017728916080020698679408551343728867675409720757232455434770912461317493580281734466552734375);
    verify("0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000044501477170144022721148195934182639518696390927032912960468522194496444440421538910330590478162701758282983178260792422137401728773891892910553144148156412434867599762821265346585071045737627442980259622449029037796981144446145705102663115100318287949527959668236039986479250965780342141637013812613333119898765515451440315261253813266652951306000184917766328660755595837392240989947807556594098101021612198814605258742579179000071675999344145086087205681577915435923018910334964869420614052182892431445797605163650903606514140377217442262561590244668525767372446430075513332450079650686719491377688478005309963967709758965844137894433796621993967316936280457084866613206797017728916080020698679408551343728867675409720757232455434770912461317493580281734466552734375", 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000044501477170144022721148195934182639518696390927032912960468522194496444440421538910330590478162701758282983178260792422137401728773891892910553144148156412434867599762821265346585071045737627442980259622449029037796981144446145705102663115100318287949527959668236039986479250965780342141637013812613333119898765515451440315261253813266652951306000184917766328660755595837392240989947807556594098101021612198814605258742579179000071675999344145086087205681577915435923018910334964869420614052182892431445797605163650903606514140377217442262561590244668525767372446430075513332450079650686719491377688478005309963967709758965844137894433796621993967316936280457084866613206797017728916080020698679408551343728867675409720757232455434770912461317493580281734466552734375, Errc::Ok);
    //| basictest.cpp:888:   verify("0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072008890245868760858598876504231122409594654935248025624400092282356951787758888037591552642309780950434312085877387158357291821993020294379224223559819827501242041788969571311791082261043971979604000454897391938079198936081525613113376149842043271751033627391549782731594143828136275113838604094249464942286316695429105080201815926642134996606517803095075913058719846423906068637102005108723282784678843631944515866135041223479014792369585208321597621066375401613736583044193603714778355306682834535634005074073040135602968046375918583163124224521599262546494300836851861719422417646455137135420132217031370496583210154654068035397417906022589503023501937519773030945763173210852507299305089761582519159720757232455434770912461317493580281734466552734375", 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072008890245868760858598876504231122409594654935248025624400092282356951787758888037591552642309780950434312085877387158357291821993020294379224223559819827501242041788969571311791082261043971979604000454897391938079198936081525613113376149842043271751033627391549782731594143828136275113838604094249464942286316695429105080201815926642134996606517803095075913058719846423906068637102005108723282784678843631944515866135041223479014792369585208321597621066375401613736583044193603714778355306682834535634005074073040135602968046375918583163124224521599262546494300836851861719422417646455137135420132217031370496583210154654068035397417906022589503023501937519773030945763173210852507299305089761582519159720757232455434770912461317493580281734466552734375);
    verify("0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072008890245868760858598876504231122409594654935248025624400092282356951787758888037591552642309780950434312085877387158357291821993020294379224223559819827501242041788969571311791082261043971979604000454897391938079198936081525613113376149842043271751033627391549782731594143828136275113838604094249464942286316695429105080201815926642134996606517803095075913058719846423906068637102005108723282784678843631944515866135041223479014792369585208321597621066375401613736583044193603714778355306682834535634005074073040135602968046375918583163124224521599262546494300836851861719422417646455137135420132217031370496583210154654068035397417906022589503023501937519773030945763173210852507299305089761582519159720757232455434770912461317493580281734466552734375", 0.000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000022250738585072008890245868760858598876504231122409594654935248025624400092282356951787758888037591552642309780950434312085877387158357291821993020294379224223559819827501242041788969571311791082261043971979604000454897391938079198936081525613113376149842043271751033627391549782731594143828136275113838604094249464942286316695429105080201815926642134996606517803095075913058719846423906068637102005108723282784678843631944515866135041223479014792369585208321597621066375401613736583044193603714778355306682834535634005074073040135602968046375918583163124224521599262546494300836851861719422417646455137135420132217031370496583210154654068035397417906022589503023501937519773030945763173210852507299305089761582519159720757232455434770912461317493580281734466552734375, Errc::Ok);
    //| basictest.cpp:889:   verify("1438456663141390273526118207642235581183227845246331231162636653790368152091394196930365828634687637948157940776599182791387527135353034738357134110310609455693900824193549772792016543182680519740580354365467985440183598701312257624545562331397018329928613196125590274187720073914818062530830316533158098624984118889298281371812288789537310599037529113415438738954894752124724983067241108764488346454376699018673078404751121414804937224240805993123816932326223683090770561597570457793932985826162604255884529134126396282202126526253389383421806727954588525596114379801269094096329805054803089299736996870951258573010877404407451953846698609198213926882692078557033228265259305481198526059813164469187586693257335779522020407645498684263339921905227556616698129967412891282231685504660671277927198290009824680186319750978665734576683784255802269708917361719466043175201158849097881370477111850171579869056016061666173029059588433776015644439705050377554277696143928278093453792803846252715966016733222646442382892123940052441346822429721593884378212558701004356924243030059517489346646577724622498919752597382095222500311124181823512251071356181769376577651390028297796156208815375089159128394945710515861334486267101797497111125909272505194792870889617179758703442608016143343262159998149700606597792535574457560429226974273443630323818747730771316763398572110874959981923732463076884528677392654150010269822239401993427482376513231389212353583573566376915572650916866553612366187378959554983566712767093372906030188976220169058025354973622211666504549316958271880975697143546564469806791358707318873075708383345004090151974068325838177531266954177406661392229801349994695941509935655355652985723782153570084089560139142231.738475042362596875449154552392299548947138162081694168675340677843807613129780449323363759027012972466987370921816813162658754726545121090545507240267000456594786540949605260722461937870630634874991729398208026467698131898691830012167897399682179601734569071423681e-733", std::numeric_limits<double>::infinity(), std::errc::result_out_of_range);
    verify("1438456663141390273526118207642235581183227845246331231162636653790368152091394196930365828634687637948157940776599182791387527135353034738357134110310609455693900824193549772792016543182680519740580354365467985440183598701312257624545562331397018329928613196125590274187720073914818062530830316533158098624984118889298281371812288789537310599037529113415438738954894752124724983067241108764488346454376699018673078404751121414804937224240805993123816932326223683090770561597570457793932985826162604255884529134126396282202126526253389383421806727954588525596114379801269094096329805054803089299736996870951258573010877404407451953846698609198213926882692078557033228265259305481198526059813164469187586693257335779522020407645498684263339921905227556616698129967412891282231685504660671277927198290009824680186319750978665734576683784255802269708917361719466043175201158849097881370477111850171579869056016061666173029059588433776015644439705050377554277696143928278093453792803846252715966016733222646442382892123940052441346822429721593884378212558701004356924243030059517489346646577724622498919752597382095222500311124181823512251071356181769376577651390028297796156208815375089159128394945710515861334486267101797497111125909272505194792870889617179758703442608016143343262159998149700606597792535574457560429226974273443630323818747730771316763398572110874959981923732463076884528677392654150010269822239401993427482376513231389212353583573566376915572650916866553612366187378959554983566712767093372906030188976220169058025354973622211666504549316958271880975697143546564469806791358707318873075708383345004090151974068325838177531266954177406661392229801349994695941509935655355652985723782153570084089560139142231.738475042362596875449154552392299548947138162081694168675340677843807613129780449323363759027012972466987370921816813162658754726545121090545507240267000456594786540949605260722461937870630634874991729398208026467698131898691830012167897399682179601734569071423681e-733", f64::INFINITY, Errc::ResultOutOfRange);
    //| basictest.cpp:890:   verify("-2240084132271013504.131248280843119943687942846658579428", -0x1.f1660a65b00bfp+60);
    verify(
        "-2240084132271013504.131248280843119943687942846658579428",
        f64::from_bits(0xc3bf1660a65b00bf),
        Errc::Ok,
    );
}
//| }

// ---------------------------------------------------------------- example_test.cpp

//| bool many() {
//|   const std::string input =   "234532.3426362,7869234.9823,324562.645";
//|   double result;
//|   auto answer = fast_float::from_chars(input.data(), input.data()+input.size(), result);
//|   if(answer.ec != std::errc()) { return false; }
//|   if(result != 234532.3426362) { return false; }
//|   if(answer.ptr[0] != ',') { return false; }
//|   answer = fast_float::from_chars(answer.ptr + 1, input.data()+input.size(), result);
//|   if(answer.ec != std::errc()) { return false; }
//|   if(result != 7869234.9823) { return false; }
//|   if(answer.ptr[0] != ',') { return false; }
//|   answer = fast_float::from_chars(answer.ptr + 1, input.data()+input.size(), result);
//|   if(answer.ec != std::errc()) { return false; }
//|   if(result != 324562.645) { return false; }
//|   return true;
//| }
// example_test.cpp:8..23
fn example_many() -> bool {
    let input = "234532.3426362,7869234.9823,324562.645";
    let b = input.as_bytes();
    let answer = from_chars_f64(b);
    if answer.ec != Errc::Ok {
        return false;
    }
    if answer.value != 234532.3426362 {
        return false;
    }
    if b[answer.ptr] != b',' {
        return false;
    }
    let base = answer.ptr + 1;
    let answer = from_chars_f64(&b[base..]);
    if answer.ec != Errc::Ok {
        return false;
    }
    if answer.value != 7869234.9823 {
        return false;
    }
    if b[base + answer.ptr] != b',' {
        return false;
    }
    let base = base + answer.ptr + 1;
    let answer = from_chars_f64(&b[base..]);
    if answer.ec != Errc::Ok {
        return false;
    }
    if answer.value != 324562.645 {
        return false;
    }
    true
}

//| void many_loop() {
//|   const std::string input =   "234532.3426362,7869234.9823,324562.645";
//|   double result;
//|   const char* pointer = input.data();
//|   const char* end_pointer = input.data() + input.size();
//|
//|   while(pointer < end_pointer) {
//|     auto answer = fast_float::from_chars(pointer, end_pointer, result);
//|     if(answer.ec != std::errc()) {
//|         std::cerr << "error while parsing" << std::endl;
//|         break;
//|     }
//|     std::cout << "parsed: " << result << std::endl;
//|     pointer = answer.ptr;
//|     if ((answer.ptr < end_pointer) && (*pointer == ',')) {
//|       pointer++;
//|     }
//|   }
//| }
// example_test.cpp:26..44 (the original only prints; the Rust version returns what it parsed so main can assert)
fn example_many_loop() -> Vec<f64> {
    let input = "234532.3426362,7869234.9823,324562.645";
    let b = input.as_bytes();
    let mut parsed = Vec::new();
    let mut pointer = 0usize;
    let end_pointer = b.len();
    while pointer < end_pointer {
        let answer = from_chars_f64(&b[pointer..end_pointer]);
        if answer.ec != Errc::Ok {
            break; // "error while parsing"
        }
        parsed.push(answer.value);
        pointer += answer.ptr;
        if pointer < end_pointer && b[pointer] == b',' {
            pointer += 1;
        }
    }
    parsed
}

//| int main() {
//|     const std::string input =  "3.1416 xyz ";
//|     double result;
//|     auto answer = fast_float::from_chars(input.data(), input.data()+input.size(), result);
//|     if((answer.ec != std::errc()) || ((result != 3.1416))) { std::cerr << "parsing failure\n"; return EXIT_FAILURE; }
//|     std::cout << "parsed the number " << result << std::endl;
//|
//|     if(!many()) {
//|         printf("Bug\n");
//|         return EXIT_FAILURE;
//|     }
//|     many_loop();
//| #if FASTFLOAT_IS_CONSTEXPR
//|     if constexpr(constexptest() != 3.1415) {
//|       return EXIT_FAILURE;
//|     }
//| #endif
//|     return EXIT_SUCCESS;
//| }
// example_test.cpp:62..80 (the constexpr step, lines 74..78, is not migrated; the `many_loop()` call has no check in the original; here it must end with the 3 numbers)
#[test]
fn ff_example_test_main() {
    let input = "3.1416 xyz ";
    let answer = from_chars_f64(input.as_bytes());
    assert!(
        answer.ec == Errc::Ok && answer.value == 3.1416,
        "parsing failure"
    );
    assert!(example_many(), "Bug");
    assert_eq!(
        example_many_loop(),
        vec![234532.3426362, 7869234.9823, 324562.645]
    );
}

// ---------------------------------------------------------------- long_test.cpp

//| template <typename T>
//| bool test() {
//|   std::string input = "0.156250000000000000000000000000000000000000  3.14159265358979323846264338327950288419716939937510 2.71828182845904523536028747135266249775724709369995";
//|   std::vector<T> answers = {T(0.15625), T(3.141592653589793), T(2.718281828459045)};
//|   const char * begin = input.data();
//|   const char * end = input.data() + input.size();
//|   for(size_t i = 0; i < answers.size(); i++) {
//|     T result_value;
//|     while((begin < end) && (std::isspace(*begin))) { begin++; }
//|     auto result = fast_float::from_chars(begin, end,
//|                                       result_value);
//|     if (result.ec != std::errc() && result.ec != std::errc::result_out_of_range) {
//|       printf("parsing %.*s\n", int(end - begin), begin);
//|       std::cerr << " I could not parse " << std::endl;
//|       return false;
//|     }
//|     if(result_value != answers[i]) {
//|       printf("parsing %.*s\n", int(end - begin), begin);
//|       std::cerr << " Mismatch " << std::endl;
//|       std::cerr << " Expected " << answers[i] << std::endl;
//|       std::cerr << " Got      " << result_value << std::endl;
//|
//|       return false;
//|
//|     }
//|     begin = result.ptr;
//|   }
//|   if(begin != end) {
//|       std::cerr << " bad ending " << std::endl;
//|       return false;
//|   }
//|   return true;
//| }
// long_test.cpp:14..46, T = double (`Assert(test<double>())`, long_test.cpp:54)
#[test]
fn ff_long_test_double() {
    let input = "0.156250000000000000000000000000000000000000  3.14159265358979323846264338327950288419716939937510 2.71828182845904523536028747135266249775724709369995";
    let answers: Vec<f64> = vec![0.15625, 3.141592653589793, 2.718281828459045];
    let b = input.as_bytes();
    let mut begin = 0usize;
    let end = b.len();
    for answer in answers.iter() {
        while begin < end && b[begin].is_ascii_whitespace() {
            begin += 1;
        }
        let result = from_chars_f64(&b[begin..end]);
        assert!(
            result.ec == Errc::Ok || result.ec == Errc::ResultOutOfRange,
            "I could not parse"
        );
        assert!(result.value == *answer, "Mismatch");
        begin += result.ptr;
    }
    assert!(begin == end, "bad ending");
}

// ---------------------------------------------------------------- string_test.cpp

//| template <typename T>
//| bool test() {
//|   std::string input = "0.1 1e1000 100000 3.14159265359  -1e-500 001    1e01  1e0000001  -inf";
//|   std::vector<T> answers = {T(0.1), std::numeric_limits<T>::infinity(), 100000, T(3.14159265359),  -0.0, 1,    10,  10, -std::numeric_limits<T>::infinity()};
//|   std::vector<std::errc> expected_ec = {std::errc(), std::errc::result_out_of_range, std::errc(), std::errc(), std::errc::result_out_of_range, std::errc(), std::errc(), std::errc(), std::errc()};
//|   const char * begin = input.data();
//|   const char * end = input.data() + input.size();
//|   for(size_t i = 0; i < answers.size(); i++) {
//|     T result_value;
//|     while((begin < end) && (std::isspace(*begin))) { begin++; }
//|     auto result = fast_float::from_chars(begin, end,
//|                                       result_value);
//|     if (result.ec != expected_ec[i]) {
//|       printf("parsing %.*s\n", int(end - begin), begin);
//|       std::cerr << " I could not parse " << std::endl;
//|       return false;
//|     }
//|     if(result_value != answers[i]) {
//|       printf("parsing %.*s\n", int(end - begin), begin);
//|       std::cerr << " Mismatch " << std::endl;
//|       return false;
//|
//|     }
//|     begin = result.ptr;
//|   }
//|   if(begin != end) {
//|       std::cerr << " bad ending " << std::endl;
//|       return false;
//|   }
//|   return true;
//| }
// string_test.cpp:61..91, T = double (`Assert(test<double>())`, string_test.cpp:276)
#[test]
fn ff_string_test_double() {
    let input = "0.1 1e1000 100000 3.14159265359  -1e-500 001    1e01  1e0000001  -inf";
    let answers: Vec<f64> = vec![
        0.1,
        f64::INFINITY,
        100000.0,
        3.14159265359,
        -0.0,
        1.0,
        10.0,
        10.0,
        f64::NEG_INFINITY,
    ];
    let expected_ec = [
        Errc::Ok,
        Errc::ResultOutOfRange,
        Errc::Ok,
        Errc::Ok,
        Errc::ResultOutOfRange,
        Errc::Ok,
        Errc::Ok,
        Errc::Ok,
        Errc::Ok,
    ];
    let b = input.as_bytes();
    let mut begin = 0usize;
    let end = b.len();
    for i in 0..answers.len() {
        while begin < end && b[begin].is_ascii_whitespace() {
            begin += 1;
        }
        let result = from_chars_f64(&b[begin..end]);
        assert!(result.ec == expected_ec[i], "I could not parse (i={i})");
        assert!(result.value == answers[i], "Mismatch (i={i})");
        begin += result.ptr;
    }
    assert!(begin == end, "bad ending");
}

//| template <typename T>
//| bool partow_test() {
//|   // credit: https://github.com/ArashPartow/strtk/blob/master/strtk_tokenizer_cmp.cpp#L568
//|   // MIT license
// string_test.cpp:134..235: the `strint_list[]` literal (923 strings) is `PARTOW_LIST` below, equal string by string
//|   for(const std::string& st : strint_list) {
//|     T expected_value;
//|     strtod_from_string(st, expected_value);
//|     T result_value;
//|     auto result = fast_float::from_chars(st.data(), st.data() + st.size(),
//|                                       result_value);
//|     if (result.ec != std::errc() && result.ec != std::errc::result_out_of_range) {
//|       printf("parsing %.*s\n", int(st.size()), st.data());
//|       std::cerr << " I could not parse " << std::endl;
//|       return false;
//|     }
//|     if(result.ptr != st.data() + st.size()) {
//|       printf("parsing %.*s\n", int(st.size()), st.data());
//|       std::cerr << " Did not get to the end " << std::endl;
//|       return false;
//|     }
//|     if(result_value != expected_value) {
//|       printf("parsing %.*s\n", int(st.size()), st.data());
//|       std::cerr << "expected value : " << to_string(expected_value) << std::endl;
//|       std::cerr << "result   value : " << to_string(result_value) << std::endl;
//|       std::cerr << " Mismatch " << std::endl;
//|       return false;
//|     }
//|
//|   }
//|   return true;
//|
//| }
// string_test.cpp:130..263, T = double (`Assert(partow_test<double>())`, string_test.cpp:275);
// `strtod_from_string` is the C `strtod` (`strtod_l` with the C locale in the original)
const PARTOW_LIST: [&str; 923] = [
    "9007199254740993",
    "9007199254740994",
    "9007199254740995",
    "0",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "917049",
    "4931205",
    "6768064",
    "6884243",
    "5647132",
    "7371203",
    "-8629878",
    "4941840",
    "4543268",
    "1075600",
    "290",
    "823",
    "111",
    "715",
    "-866",
    "367",
    "666",
    "-706",
    "850",
    "-161",
    "9922547",
    "6960207",
    "1883152",
    "2300759",
    "-279294",
    "4187292",
    "3699841",
    "8386395",
    "-1441129",
    "-887892",
    "-635422",
    "9742573",
    "2326186",
    "-5903851",
    "5648486",
    "3057647",
    "2980079",
    "2957468",
    "7929158",
    "1925615",
    "879",
    "130",
    "292",
    "705",
    "817",
    "446",
    "576",
    "750",
    "523",
    "-527",
    "4365041",
    "5624958",
    "8990205",
    "2652177",
    "3993588",
    "-298316",
    "2901599",
    "3887387",
    "-5202979",
    "1196268",
    "5968501",
    "7619928",
    "3565643",
    "1885272",
    "-749485",
    "2961381",
    "2982579",
    "2387454",
    "4250081",
    "5958205",
    "00000",
    "00001",
    "00002",
    "00003",
    "00004",
    "00005",
    "00006",
    "00007",
    "00008",
    "00009",
    "4907034",
    "2592882",
    "3269234",
    "549815",
    "6256292",
    "9721039",
    "-595225",
    "5587491",
    "4596297",
    "-3885009",
    "673",
    "-899",
    "174",
    "354",
    "870",
    "147",
    "898",
    "-510",
    "369",
    "859",
    "6518423",
    "5149762",
    "8834164",
    "-8085586",
    "3233120",
    "8166948",
    "4172345",
    "6735549",
    "-934295",
    "9481935",
    "-430406",
    "6932717",
    "4087292",
    "4047263",
    "3236400",
    "-3863050",
    "4312079",
    "6956261",
    "5689446",
    "3871332",
    "535",
    "691",
    "326",
    "-409",
    "704",
    "-568",
    "301",
    "951",
    "121",
    "384",
    "4969414",
    "9378599",
    "7971781",
    "5380630",
    "5001363",
    "1715827",
    "6044615",
    "9118925",
    "9956168",
    "-8865496",
    "5962464",
    "7408980",
    "6646513",
    "-634564",
    "4188330",
    "9805948",
    "5625691",
    "7641113",
    "-4212929",
    "7802447",
    "0",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "2174248",
    "7449361",
    "9896659",
    "-25961",
    "1706598",
    "2412368",
    "-4617035",
    "6314554",
    "2225957",
    "7521434",
    "-9530566",
    "3914164",
    "2394759",
    "7157744",
    "9919392",
    "6406949",
    "-744004",
    "9899789",
    "8380325",
    "-1416284",
    "3402833",
    "2150043",
    "5191009",
    "8979538",
    "9565778",
    "3750211",
    "7304823",
    "2829359",
    "6544236",
    "-615740",
    "363",
    "-627",
    "129",
    "656",
    "135",
    "113",
    "381",
    "646",
    "198",
    "38",
    "8060564",
    "-176752",
    "1184717",
    "-666343",
    "-1273292",
    "-485827",
    "6241066",
    "6579411",
    "8093119",
    "7481306",
    "-4924485",
    "7467889",
    "9813178",
    "7927100",
    "3614859",
    "7293354",
    "9232973",
    "4323115",
    "1133911",
    "9511638",
    "4443188",
    "2289448",
    "5639726",
    "9073898",
    "8540394",
    "5389992",
    "1397726",
    "-589230",
    "1017086",
    "1852330",
    "-840",
    "267",
    "201",
    "533",
    "-675",
    "494",
    "315",
    "706",
    "-920",
    "784",
    "9097353",
    "6002251",
    "-308780",
    "-3830169",
    "4340467",
    "2235284",
    "3314444",
    "1085967",
    "4152107",
    "5431117",
    "-0000",
    "-0001",
    "-0002",
    "-0003",
    "-0004",
    "-0005",
    "-0006",
    "-0007",
    "-0008",
    "-0009",
    "-444999",
    "2136400",
    "6925907",
    "6990614",
    "3588271",
    "8422028",
    "-4034772",
    "5804039",
    "-6740545",
    "9381873",
    "-924923",
    "1652367",
    "2302616",
    "6776663",
    "2567821",
    "-248935",
    "2587688",
    "7076742",
    "-6461467",
    "1562896",
    "-768116",
    "2338768",
    "9887307",
    "9992184",
    "2045182",
    "2797589",
    "9784597",
    "9696554",
    "5113329",
    "1067216",
    "-76247763",
    "58169007",
    "29408062",
    "85342511",
    "42092201",
    "-95817703",
    "-1912517",
    "-26275135",
    "54656606",
    "-58188878",
    "473",
    "74",
    "374",
    "-64",
    "266",
    "715",
    "937",
    "-249",
    "249",
    "780",
    "3907360",
    "-23063423",
    "59062754",
    "83711047",
    "-95221044",
    "34894840",
    "-38562139",
    "-82018330",
    "14226223",
    "-10799717",
    "8529722",
    "88961903",
    "25608618",
    "-39988247",
    "33228241",
    "38598533",
    "21161480",
    "-33723784",
    "8873948",
    "96505557",
    "-47385048",
    "-79413272",
    "-85904404",
    "87791158",
    "49194195",
    "13051222",
    "57773302",
    "31904423",
    "3142966",
    "27846156",
    "7420011",
    "-72376922",
    "-68873971",
    "23765361",
    "4040725",
    "-22359806",
    "85777219",
    "10099223",
    "-90364256",
    "-40158172",
    "-7948696",
    "-64344821",
    "34404238",
    "84037448",
    "-85084788",
    "-42078409",
    "-56550310",
    "96898389",
    "-595829",
    "-73166703",
    "-0",
    "-1",
    "-2",
    "-3",
    "-4",
    "-5",
    "-6",
    "-7",
    "-8",
    "-9",
    "2147483647",
    "31",
    "2147483610",
    "33",
    "2147483573",
    "37",
    "2147483536",
    "-82838342",
    "64441808",
    "43641062",
    "-64419642",
    "-44421934",
    "75232413",
    "-75773725",
    "-89139509",
    "12812089",
    "-97633526",
    "36090916",
    "-57706234",
    "17804655",
    "4189936",
    "-4100124",
    "38803710",
    "-39735126",
    "-62397437",
    "75801648",
    "51302332",
    "73433906",
    "13015224",
    "-12624818",
    "91360377",
    "11576319",
    "-54467535",
    "8892431",
    "36319780",
    "38832042",
    "50172572",
    "-317",
    "109",
    "-888",
    "302",
    "-463",
    "716",
    "916",
    "665",
    "826",
    "513",
    "42423473",
    "41078812",
    "40445652",
    "-76722281",
    "95092224",
    "12075234",
    "-4045888",
    "-74396490",
    "-57304222",
    "-21726885",
    "92038121",
    "-31899682",
    "21589254",
    "-30260046",
    "56000244",
    "69686659",
    "93327838",
    "96882881",
    "-91419389",
    "77529147",
    "43288506",
    "1192435",
    "-74095920",
    "76756590",
    "-31184683",
    "-35716724",
    "9451980",
    "-63168350",
    "62864002",
    "26283194",
    "37188395",
    "29151634",
    "99343471",
    "-69450330",
    "-55680090",
    "-64957599",
    "47577948",
    "47107924",
    "2490477",
    "48633003",
    "-82740809",
    "-24122215",
    "67301713",
    "-63649610",
    "75499016",
    "82746620",
    "17052193",
    "4602244",
    "-32721165",
    "20837836",
    "674",
    "467",
    "706",
    "889",
    "172",
    "282",
    "-795",
    "188",
    "87",
    "153",
    "64501793",
    "53146328",
    "5152287",
    "-9674493",
    "68105580",
    "57245637",
    "39740229",
    "-74071854",
    "86777268",
    "86484437",
    "-86962508",
    "12644427",
    "-62944073",
    "59539680",
    "43340539",
    "30661534",
    "20143968",
    "-68183731",
    "-48250926",
    "42669063",
    "000",
    "001",
    "002",
    "003",
    "004",
    "005",
    "006",
    "007",
    "008",
    "009",
    "2147483499",
    "71",
    "2147483462",
    "73",
    "2147483425",
    "77",
    "2147483388",
    "87736852",
    "-4444906",
    "-48094147",
    "54774735",
    "54571890",
    "-22473078",
    "95053418",
    "393654",
    "-33229960",
    "32276798",
    "-48361110",
    "44295939",
    "-79813406",
    "11630865",
    "38544571",
    "70972830",
    "-9821748",
    "-60965384",
    "-13096675",
    "-24569041",
    "708",
    "-467",
    "-794",
    "610",
    "929",
    "766",
    "152",
    "482",
    "397",
    "-191",
    "97233152",
    "51028396",
    "-13796948",
    "95437272",
    "71352512",
    "-83233730",
    "-68517318",
    "61832742",
    "-42667174",
    "-18002395",
    "-92239407",
    "12701336",
    "-63830875",
    "41514172",
    "-5726049",
    "18668677",
    "69555144",
    "-13737009",
    "-22626233",
    "-55078143",
    "00",
    "11",
    "22",
    "33",
    "44",
    "-00",
    "-11",
    "-22",
    "-33",
    "-44",
    "000",
    "111",
    "222",
    "333",
    "444",
    "-000",
    "-111",
    "-222",
    "-333",
    "-444",
    "0000",
    "1111",
    "2222",
    "3333",
    "4444",
    "-0000",
    "-1111",
    "-2222",
    "-3333",
    "-4444",
    "00000",
    "11111",
    "22222",
    "33333",
    "44444",
    "-00000",
    "-11111",
    "-22222",
    "-33333",
    "-44444",
    "000000",
    "111111",
    "222222",
    "333333",
    "444444",
    "-000000",
    "-111111",
    "-222222",
    "-333333",
    "-444444",
    "0000000",
    "1111111",
    "2222222",
    "3333333",
    "4444444",
    "-0000000",
    "-1111111",
    "-2222222",
    "-3333333",
    "-4444444",
    "00000000",
    "11111111",
    "22222222",
    "33333333",
    "44444444",
    "-00000000",
    "-11111111",
    "-22222222",
    "-33333333",
    "-44444444",
    "000000000",
    "111111111",
    "222222222",
    "333333333",
    "444444444",
    "-000000000",
    "-111111111",
    "-222222222",
    "-333333333",
    "-444444444",
    "2147483351",
    "51",
    "2147483314",
    "53",
    "-2147483648",
    "57",
    "-2147483611",
    "55",
    "66",
    "77",
    "88",
    "99",
    "-55",
    "-66",
    "-77",
    "-88",
    "-99",
    "555",
    "666",
    "777",
    "888",
    "999",
    "-555",
    "-666",
    "-777",
    "-888",
    "-999",
    "5555",
    "6666",
    "7777",
    "8888",
    "9999",
    "-5555",
    "-6666",
    "-7777",
    "-8888",
    "-9999",
    "55555",
    "66666",
    "77777",
    "88888",
    "99999",
    "-55555",
    "-66666",
    "-77777",
    "-88888",
    "-99999",
    "555555",
    "666666",
    "777777",
    "888888",
    "999999",
    "-555555",
    "-666666",
    "-777777",
    "-888888",
    "-999999",
    "5555555",
    "6666666",
    "7777777",
    "8888888",
    "9999999",
    "-5555555",
    "-6666666",
    "-7777777",
    "-8888888",
    "-9999999",
    "55555555",
    "66666666",
    "77777777",
    "88888888",
    "99999999",
    "-55555555",
    "-66666666",
    "-77777777",
    "-88888888",
    "-99999999",
    "555555555",
    "666666666",
    "777777777",
    "888888888",
    "999999999",
    "-555555555",
    "-666666666",
    "-777777777",
    "-888888888",
    "-999999999",
    "-2147483574",
    "91",
    "-2147483537",
    "93",
    "-2147483500",
    "97",
    "-2147483463",
    "0000000011",
    "0000000022",
    "0000000033",
    "0000000044",
    "-000000011",
    "-000000022",
    "-000000033",
    "-000000044",
    "-000000088",
    "0000000111",
    "0000000222",
    "0000000333",
    "0000000444",
    "-000000111",
    "-000000222",
    "-000000333",
    "-000000444",
    "-000000888",
    "0000001111",
    "0000002222",
    "0000003333",
    "0000004444",
    "-000001111",
    "-000002222",
    "-000003333",
    "-000004444",
    "-000008888",
    "0000011111",
    "0000022222",
    "0000033333",
    "0000044444",
    "-000011111",
    "-000022222",
    "-000033333",
    "-000044444",
    "-000088888",
    "0000111111",
    "0000222222",
    "0000333333",
    "0000444444",
    "-000111111",
    "-000222222",
    "-000333333",
    "-000444444",
    "-000888888",
    "0001111111",
    "0002222222",
    "0003333333",
    "0004444444",
    "-001111111",
    "-002222222",
    "-003333333",
    "-004444444",
    "-008888888",
    "0011111111",
    "0022222222",
    "0033333333",
    "0044444444",
    "-011111111",
    "-022222222",
    "-033333333",
    "-044444444",
    "-088888888",
    "0111111111",
    "0222222222",
    "0333333333",
    "0444444444",
    "-111111111",
    "-222222222",
    "-333333333",
    "-444444444",
    "-888888888",
    "0000000055",
    "0000000066",
    "0000000077",
    "0000000088",
    "0000000099",
    "-000000055",
    "-000000066",
    "-000000077",
    "-000000099",
    "0000000555",
    "0000000666",
    "0000000777",
    "0000000888",
    "0000000999",
    "-000000555",
    "-000000666",
    "-000000777",
    "-000000999",
    "0000005555",
    "0000006666",
    "0000007777",
    "0000008888",
    "0000009999",
    "-000005555",
    "-000006666",
    "-000007777",
    "-000009999",
    "0000055555",
    "0000066666",
    "0000077777",
    "0000088888",
    "0000099999",
    "-000055555",
    "-000066666",
    "-000077777",
    "-000099999",
    "0000555555",
    "0000666666",
    "0000777777",
    "0000888888",
    "0000999999",
    "-000555555",
    "-000666666",
    "-000777777",
    "-000999999",
    "0005555555",
    "0006666666",
    "0007777777",
    "0008888888",
    "0009999999",
    "-005555555",
    "-006666666",
    "-007777777",
    "-009999999",
    "0055555555",
    "0066666666",
    "0077777777",
    "0088888888",
    "0099999999",
    "-055555555",
    "-066666666",
    "-077777777",
    "-099999999",
    "0555555555",
    "0666666666",
    "0777777777",
    "0888888888",
    "0999999999",
    "-555555555",
    "-666666666",
    "-777777777",
    "-999999999",
    "-2147483426",
    "101",
    "-2147483389",
    "103",
    "-2147483352",
    "105",
    "-2147483315",
    "0000001234567890",
    "0000001234567890",
    "-0000001234567890",
    "000001234567890",
    "000001234567890",
    "-000001234567890",
    "00001234567890",
    "00001234567890",
    "-00001234567890",
    "0001234567890",
    "0001234567890",
    "-0001234567890",
    "001234567890",
    "001234567890",
    "-001234567890",
    "01234567890",
    "01234567890",
    "-01234567890",
    "1234567890",
    "1234567890",
    "-1234567890",
];

#[test]
fn ff_string_test_partow_double() {
    for st in PARTOW_LIST.iter() {
        let expected_value = strtod_c(st);
        let result = from_chars_f64(st.as_bytes());
        assert!(
            result.ec == Errc::Ok || result.ec == Errc::ResultOutOfRange,
            "I could not parse {st}"
        );
        assert!(result.ptr == st.len(), "Did not get to the end {st}");
        assert!(
            result.value == expected_value,
            "Mismatch {st}: {} vs {}",
            result.value,
            expected_value
        );
    }
}

// ---------------------------------------------------------------- fixedwidthtest.cpp

//| #if __STDCPP_FLOAT64_T__
//|   // Test cases for std::float64_t
//|   const std::vector<std::float64_t> float64_test_expected{1.23e4, -5.67e-8, 1.7976931348623157e+308, -1.7976931348623157e+308};
//|   const std::vector<std::string_view> float64_test{"1.23e4", "-5.67e-8", "1.7976931348623157e+308", "-1.7976931348623157e+308"};
//|   std::cout << "runing float64 test" << std::endl;
//|   for (std::size_t i = 0; i < float64_test.size(); ++i) {
//|     const auto& f = float64_test[i];
//|     std::float64_t result;
//|     auto answer = fast_float::from_chars(f.data(), f.data() + f.size(), result);
//|
//|     if (answer.ec != std::errc()) {
//|       std::cerr << "Failed to parse: \"" << f << "\"" << std::endl;
//|       return EXIT_FAILURE;
//|     }
//|     if(result != float64_test_expected[i]) {
//|       std::cerr << "Test failed for input: \"" << f << "\" expected " << float64_test_expected[i] << " got " << result << std::endl;
//|       return EXIT_FAILURE;
//|     }
//|   }
//| #else
//|   std::cout << "No std::float64_t type available." << std::endl;
//| #endif
// fixedwidthtest.cpp:34..55 (`std::float64_t` is `double`; the `float32_t` block is not migrated)
#[test]
fn ff_fixedwidthtest_float64() {
    let float64_test_expected: Vec<f64> = vec![
        1.23e4,
        -5.67e-8,
        1.7976931348623157e+308,
        -1.7976931348623157e+308,
    ];
    let float64_test = [
        "1.23e4",
        "-5.67e-8",
        "1.7976931348623157e+308",
        "-1.7976931348623157e+308",
    ];
    for i in 0..float64_test.len() {
        let f = float64_test[i];
        let answer = from_chars_f64(f.as_bytes());
        assert!(answer.ec == Errc::Ok, "Failed to parse: \"{f}\"");
        assert!(
            answer.value == float64_test_expected[i],
            "Test failed for input: \"{f}\""
        );
    }
}

// ---------------------------------------------------------------- random tests (bounded)

/// `RandomEngine` of random_string.cpp:43..87 (wyhash64), also in short_random_string.cpp.
//| class RandomEngine {
//| public:
//|   RandomEngine() = delete;
//|   RandomEngine(uint64_t new_seed) : wyhash64_x_(new_seed) {};
//|   uint64_t next() {
//|     // Adapted from https://github.com/wangyi-fudan/wyhash/blob/master/wyhash.h
//|     // Inspired from
//|     // https://github.com/lemire/testingRNG/blob/master/source/wyhash.h
//|     wyhash64_x_ += UINT64_C(0x60bee2bee120fc15);
//|      fast_float::value128 tmp =  fast_float::full_multiplication(wyhash64_x_,  UINT64_C(0xa3b195354a39b70d));
//|     uint64_t m1 = (tmp.high) ^ tmp.low;
//|     tmp = fast_float::full_multiplication(m1,  UINT64_C(0x1b03738712fad5c9));
//|     uint64_t m2 = (tmp.high) ^ tmp.low;
//|     return m2;
//|   }
//|   bool next_bool() { return (next() & 1) == 1; }
//|   int next_int() { return static_cast<int>(next()); }
//|   char next_char() { return static_cast<char>(next()); }
//|   double next_double() { return static_cast<double>(next()); }
//|
//|   int next_ranged_int(int min, int max) { // min and max are included
//|     // Adapted from
//|     // https://lemire.me/blog/2019/06/06/nearly-divisionless-random-integer-generation-on-various-systems/
//|     /*  if (min == max) {
//|          return min;
//|     }*/
//|     uint64_t s = uint64_t(max - min + 1);
//|     uint64_t x = next();
//|     fast_float::value128 m =  fast_float::full_multiplication(x, s);
//|     uint64_t l = m.low;
//|     if (l < s) {
//|       uint64_t t = -s % s;
//|       while (l < t) {
//|         x = next();
//|         m = fast_float::full_multiplication(x, s);
//|         l = m.low;
//|       }
//|     }
//|     return int(m.high) + min;
//|   }
//|   int next_digit() { return next_ranged_int(0, 9); }
//|
//| private:
//|   uint64_t wyhash64_x_;
//| };
struct RandomEngine {
    wyhash64_x: u64,
}

impl RandomEngine {
    fn new(seed: u64) -> Self {
        Self { wyhash64_x: seed }
    }
    fn next(&mut self) -> u64 {
        self.wyhash64_x = self.wyhash64_x.wrapping_add(0x60bee2bee120fc15);
        let tmp = (self.wyhash64_x as u128) * 0xa3b195354a39b70d_u128;
        let m1 = ((tmp >> 64) as u64) ^ (tmp as u64);
        let tmp = (m1 as u128) * 0x1b03738712fad5c9_u128;
        ((tmp >> 64) as u64) ^ (tmp as u64)
    }
    fn next_bool(&mut self) -> bool {
        (self.next() & 1) == 1
    }
    //|   int next_ranged_int(int min, int max) { // min and max are included
    //|     // Adapted from
    //|     // https://lemire.me/blog/2019/06/06/nearly-divisionless-random-integer-generation-on-various-systems/
    //|     /*  if (min == max) {
    //|          return min;
    //|     }*/
    //|     uint64_t s = uint64_t(max - min + 1);
    //|     uint64_t x = next();
    //|     fast_float::value128 m =  fast_float::full_multiplication(x, s);
    //|     uint64_t l = m.low;
    //|     if (l < s) {
    //|       uint64_t t = -s % s;
    //|       while (l < t) {
    //|         x = next();
    //|         m = fast_float::full_multiplication(x, s);
    //|         l = m.low;
    //|       }
    //|     }
    //|     return int(m.high) + min;
    //|   }
    fn next_ranged_int(&mut self, min: i32, max: i32) -> i32 {
        let s = (max - min + 1) as u64;
        let x = self.next();
        let mut m = (x as u128) * (s as u128);
        let mut l = m as u64;
        if l < s {
            let t = s.wrapping_neg() % s;
            while l < t {
                let x = self.next();
                m = (x as u128) * (s as u128);
                l = m as u64;
            }
        }
        ((m >> 64) as u64) as i32 + min
    }
    fn next_digit(&mut self) -> i32 {
        self.next_ranged_int(0, 9)
    }
}

/// `build_random_string` of random_string.cpp:89..131 (short_random_string.cpp:89..127); `short` is short_random_string.cpp, which differs only in
/// `number_of_digits = rand.next_ranged_int(1, 19);` and has no very-long-string branch.
//| size_t build_random_string(RandomEngine &rand, char *buffer) {
//|   size_t pos{0};
//|   if (rand.next_bool()) {
//|     buffer[pos++] = '-';
//|   }
//|   int number_of_digits = rand.next_ranged_int(1, 100);
//|   if(number_of_digits == 100) {
//|     // With low probability, we want to allow very long strings just to stress the system.
//|     number_of_digits = rand.next_ranged_int(1, 2000);
//|   }
//|   int location_of_decimal_separator = rand.next_ranged_int(1, number_of_digits);
//|   for (size_t i = 0; i < size_t(number_of_digits); i++) {
//|     if (i == size_t(location_of_decimal_separator)) {
//|       buffer[pos++] = '.';
//|     }
//|     buffer[pos] = char(rand.next_digit() + '0');
//|     // We can have a leading zero only if location_of_decimal_separator = 1.
//|     while(i == 0 && 1 != size_t(location_of_decimal_separator) && buffer[pos] == '0') {
//|       buffer[pos] = char(rand.next_digit() + '0');
//|     }
//|     pos++;
//|   }
//|   if (rand.next_bool()) {
//|     if (rand.next_bool()) {
//|       buffer[pos++] = 'e';
//|     } else {
//|       buffer[pos++] = 'E';
//|     }
//|     if (rand.next_bool()) {
//|       buffer[pos++] = '-';
//|     } else {
//|       if (rand.next_bool()) {
//|         buffer[pos++] = '+';
//|       }
//|     }
//|     number_of_digits = rand.next_ranged_int(1, 3);
//|     for (size_t i = 0; i < size_t(number_of_digits); i++) {
//|       buffer[pos++] = char(rand.next_digit() + '0');
//|     }
//|   }
//|   buffer[pos] = '\0'; // null termination
//|   return pos;
//| }
fn build_random_string(rand: &mut RandomEngine, short: bool) -> Vec<u8> {
    let mut buffer: Vec<u8> = Vec::new();
    if rand.next_bool() {
        buffer.push(b'-');
    }
    let mut number_of_digits;
    if short {
        //| short_random_string.cpp:94:   int number_of_digits = rand.next_ranged_int(1, 19);
        number_of_digits = rand.next_ranged_int(1, 19);
    } else {
        number_of_digits = rand.next_ranged_int(1, 100);
        if number_of_digits == 100 {
            // With low probability, we want to allow very long strings just to stress the system.
            number_of_digits = rand.next_ranged_int(1, 2000);
        }
    }
    let location_of_decimal_separator = rand.next_ranged_int(1, number_of_digits);
    for i in 0..number_of_digits as usize {
        if i == location_of_decimal_separator as usize {
            buffer.push(b'.');
        }
        let mut digit = (rand.next_digit() as u8) + b'0';
        // We can have a leading zero only if location_of_decimal_separator = 1.
        while i == 0 && 1 != location_of_decimal_separator as usize && digit == b'0' {
            digit = (rand.next_digit() as u8) + b'0';
        }
        buffer.push(digit);
    }
    if rand.next_bool() {
        if rand.next_bool() {
            buffer.push(b'e');
        } else {
            buffer.push(b'E');
        }
        if rand.next_bool() {
            buffer.push(b'-');
        } else if rand.next_bool() {
            buffer.push(b'+');
        }
        number_of_digits = rand.next_ranged_int(1, 3);
        for _ in 0..number_of_digits {
            buffer.push((rand.next_digit() as u8) + b'0');
        }
    }
    buffer
}

//| bool tester(uint64_t seed, size_t volume) {
//|   char buffer[4096]; // large buffer (can't overflow)
//|   RandomEngine rand(seed);
//|   for (size_t i = 0; i < volume; i++) {
//|     if((i%100000) == 0) { std::cout << "."; std::cout.flush(); }
//|     size_t length = build_random_string(rand, buffer);
//|     std::pair<double, bool> expected_double = strtod_from_string(buffer);
//|     if (expected_double.second) {
//|       double result_value;
//|       auto result =
//|           fast_float::from_chars(buffer, buffer + length, result_value);
//|       if (result.ec != std::errc() && result.ec != std::errc::result_out_of_range) {
//|         printf("parsing %.*s\n", int(length), buffer);
//|         std::cerr << " I could not parse " << std::endl;
//|         return false;
//|       }
//|       if (result.ptr != buffer + length) {
//|         printf("parsing %.*s\n", int(length), buffer);
//|         std::cerr << " Did not get to the end " << std::endl;
//|         return false;
//|       }
//|       if (result_value != expected_double.first) {
//|         printf("parsing %.*s\n", int(length), buffer);
//|         std::cerr << std::hexfloat << result_value << std::endl;
//|         std::cerr << std::hexfloat << expected_double.first << std::endl;
//|         std::cerr << " Mismatch " << std::endl;
//|         return false;
//|       }
//|     }
//|     std::pair<float, bool> expected_float = strtof_from_string(buffer);
//|     if (expected_float.second) {
//|       float result_value;
//|       auto result =
//|           fast_float::from_chars(buffer, buffer + length, result_value);
//|       if (result.ec != std::errc() && result.ec != std::errc::result_out_of_range) {
//|         printf("parsing %.*s\n", int(length), buffer);
//|         std::cerr << " I could not parse " << std::endl;
//|         return false;
//|       }
//|       if (result.ptr != buffer + length) {
//|         printf("parsing %.*s\n", int(length), buffer);
//|         std::cerr << " Did not get to the end " << std::endl;
//|         return false;
//|       }
//|       if (result_value != expected_float.first) {
//|         printf("parsing %.*s\n", int(length), buffer);
//|         std::cerr << std::hexfloat << result_value << std::endl;
//|         std::cerr << std::hexfloat << expected_float.first << std::endl;
//|         std::cerr << " Mismatch " << std::endl;
//|         return false;
//|       }
//|     }
//|   }
//|   return true;
//| }
//|
//| int main() {
//|
//| #if defined(__CYGWIN__) || defined(__MINGW32__) || defined(__MINGW64__)  || defined(sun) || defined(__sun)
//|   std::cout << "Warning: msys/cygwin or solaris detected." << std::endl;
//|   return EXIT_SUCCESS;
//| #else
//|   if (tester(1234344, 100000000)) {
//|     std::cout << "All tests ok." << std::endl;
//|     return EXIT_SUCCESS;
//|   }
//|   std::cout << "Failure." << std::endl;
//|   return EXIT_FAILURE;
//|
//| #endif
//| }
// short_random_string.cpp:171..225 is the same function as random_string.cpp:175..229 except the progress line (179 there, 175 here)
// random_string.cpp:175..245 and short_random_string.cpp:171..239, double part. Bounded: the original runs
// 100,000,000 strings per test; here `RANDOM_VOLUME` strings with the same seed. The oracle is the C library
// `strtod` evaluated in the "C" locale, as `strtod_l(st, &pr, c_locale)` of the original.
const RANDOM_VOLUME: usize = 300_000;

//| std::pair<double, bool> strtod_from_string(char *st) {
//|   double d;
//|   char *pr;
//| #if defined(__CYGWIN__) || defined(__MINGW32__) || defined(__MINGW64__)  || defined(sun) || defined(__sun)
//|     d = cygwin_strtod_l(st, &pr);
//| #elif defined(_WIN32)
//|   static _locale_t c_locale = _create_locale(LC_ALL, "C");
//|   d = _strtod_l(st, &pr, c_locale);
//| #else
//|   static locale_t c_locale = newlocale(LC_ALL_MASK, "C", NULL);
//|   d = strtod_l(st, &pr, c_locale);
//| #endif
//|   if (st == pr) {
//|     std::cerr << "strtod_l could not parse '" << st << std::endl;
//|     return std::make_pair(0, false);
//|   }
//|   return std::make_pair(d, true);
//| }
// random_string.cpp:133..150. `strtod_l` is replaced by `strtod` under a thread-local "C" locale (`uselocale`), which
// is the same C locale, does not touch the process locale that other tests set, and is restored on drop.
struct CLocaleGuard {
    loc: libc::locale_t,
    old: libc::locale_t,
}

impl CLocaleGuard {
    fn new() -> Self {
        // SAFETY: "C" is a valid NUL-terminated locale name; a null base creates a new locale object.
        let loc = unsafe {
            libc::newlocale(
                libc::LC_ALL_MASK,
                b"C\0".as_ptr().cast::<libc::c_char>(),
                std::ptr::null_mut(),
            )
        };
        assert!(!loc.is_null(), "newlocale(C) failed");
        // SAFETY: `loc` is a valid locale object; `uselocale` only changes the calling thread.
        let old = unsafe { libc::uselocale(loc) };
        Self { loc, old }
    }
}

impl Drop for CLocaleGuard {
    fn drop(&mut self) {
        // SAFETY: `old` is what `uselocale` returned for this thread; `loc` is ours and no longer in use.
        unsafe {
            libc::uselocale(self.old);
            libc::freelocale(self.loc);
        }
    }
}

/// `strtod_from_string`: the value and the number of bytes consumed (`pr - st`); only valid while a
/// `CLocaleGuard` is alive on this thread.
fn strtod_from_string(st: &[u8]) -> (f64, usize) {
    let c = std::ffi::CString::new(st).unwrap();
    let mut pr: *mut libc::c_char = std::ptr::null_mut();
    // SAFETY: `c` is a valid NUL-terminated string and `pr` a valid end-pointer slot.
    let d = unsafe { libc::strtod(c.as_ptr(), &mut pr) };
    (d, pr as usize - c.as_ptr() as usize)
}

fn random_string_tester(seed: u64, volume: usize, short: bool) {
    let _c_locale = CLocaleGuard::new();
    let mut rand = RandomEngine::new(seed);
    for _ in 0..volume {
        let buffer = build_random_string(&mut rand, short);
        let text = std::str::from_utf8(&buffer).unwrap();
        let (expected, consumed) = strtod_from_string(&buffer);
        assert_eq!(consumed, buffer.len(), "strtod could not parse {text}");
        let result = from_chars_f64(&buffer);
        assert!(
            result.ec == Errc::Ok || result.ec == Errc::ResultOutOfRange,
            "parsing {text}: I could not parse"
        );
        assert!(
            result.ptr == buffer.len(),
            "parsing {text}: Did not get to the end"
        );
        assert!(result.value == expected, "parsing {text}: Mismatch");
    }
}

#[test]
fn ff_random_string_double() {
    random_string_tester(1234344, RANDOM_VOLUME, false);
}

#[test]
fn ff_short_random_string_double() {
    random_string_tester(1234344, RANDOM_VOLUME, true);
}

//| template <typename T> char *to_string(T d, char *buffer) {
//|   auto written = std::snprintf(buffer, 64, "%.*e",
//|                                std::numeric_limits<T>::max_digits10 - 1, d);
//|   return buffer + written;
//| }
//|
//|
//| static fast_float::value128 g_lehmer64_state;
//|
//| /**
//|  * D. H. Lehmer, Mathematical methods in large-scale computing units.
//|  * Proceedings of a Second Symposium on Large Scale Digital Calculating
//|  * Machinery;
//|  * Annals of the Computation Laboratory, Harvard Univ. 26 (1951), pp. 141-146.
//|  *
//|  * P L'Ecuyer,  Tables of linear congruential generators of different sizes and
//|  * good lattice structure. Mathematics of Computation of the American
//|  * Mathematical
//|  * Society 68.225 (1999): 249-260.
//|  */
//|
//| static inline void lehmer64_seed(uint64_t seed) {
//|   g_lehmer64_state.high = 0;
//|   g_lehmer64_state.low = seed;
//| }
//|
//| static inline uint64_t lehmer64() {
//|   fast_float::value128 v = fast_float::full_multiplication(g_lehmer64_state.low,UINT64_C(0xda942042e4dd58b5));
//|   v.high += g_lehmer64_state.high * UINT64_C(0xda942042e4dd58b5);
//|   g_lehmer64_state = v;
//|   return v.high;
//| }
//|
//| size_t errors;
//|
//| void random_values(size_t N) {
//|   char buffer[64];
//|   lehmer64_seed(N);
//|   for (size_t t = 0; t < N; t++) {
//|     if ((t % 1048576) == 0) {
//|       std::cout << ".";
//|       std::cout.flush();
//|     }
//|     uint64_t word = lehmer64();
//|     double v;
//|     memcpy(&v, &word, sizeof(v));
//|     // if (!std::isnormal(v))
//|     {
//|       const char *string_end = to_string(v, buffer);
//|       double result_value;
//|       auto result = fast_float::from_chars(buffer, string_end, result_value);
//|       // Starting with version 4.0 for fast_float, we return result_out_of_range if the
//|       // value is either too small (too close to zero) or too large (effectively infinity).
//|       // So std::errc::result_out_of_range is normal for well-formed input strings.
//|       if (result.ec != std::errc() && result.ec != std::errc::result_out_of_range) {
//|         std::cerr << "parsing error ? " << buffer << std::endl;
//|         errors++;
//|         if (errors > 10) {
//|           abort();
//|         }
//|         continue;
//|       }
//|       if (std::isnan(v)) {
//|         if (!std::isnan(result_value)) {
//|           std::cerr << "not nan" << buffer << std::endl;
//|           errors++;
//|           if (errors > 10) {
//|             abort();
//|           }
//|         }
//|       } else if(copysign(1,result_value) != copysign(1,v)) {
//|         std::cerr << buffer << std::endl;
//|         std::cerr << "I got " << std::hexfloat << result_value << " but I was expecting " << v
//|               << std::endl;
//|         abort();
//|       } else if (result_value != v) {
//|         std::cerr << "no match ? " << buffer << std::endl;
//|         std::cout << "started with " << std::hexfloat << v << std::endl;
//|         std::cout << "got back " << std::hexfloat << result_value << std::endl;
//|         std::cout << std::dec;
//|         errors++;
//|         if (errors > 10) {
//|           abort();
//|         }
//|       }
//|     }
//|   }
//|   std::cout << std::endl;
//| }
//|
//| int main() {
//|   errors = 0;
//|   size_t N = size_t(1) << (sizeof(size_t) * 4); // shift: 32 for 64bit, 16 for 32bit
//|   random_values(N);
//|   if (errors == 0) {
//|     std::cout << std::endl;
//|     std::cout << "all ok" << std::endl;
//|     return EXIT_SUCCESS;
//|   }
//|   std::cerr << std::endl;
//|   std::cerr << "errors were encountered" << std::endl;
//|   return EXIT_FAILURE;
//| }
// random64.cpp:11..113 (above) and long_random64.cpp, the same loop. Bounded: N = 2^20 instead of 2^32 (the seed is N).
// The decimal text is Rust's `{:.*e}` (C `%.*e` writes the exponent as e-05, Rust as e-5).
const RANDOM64_N: u64 = 1 << 20;

/// `random_values(N)`; `digits` is the precision of `to_string` (`%.*e`).
fn random_values(n: u64, digits: usize) {
    const MUL: u64 = 0xda942042e4dd58b5;
    let mut state: u128 = n as u128; // lehmer64_seed(N): high = 0, low = seed
    let mut errors = 0usize;
    for _ in 0..n {
        let low = state as u64;
        let high = (state >> 64) as u64;
        let v128 = (low as u128) * (MUL as u128);
        let vh = ((v128 >> 64) as u64).wrapping_add(high.wrapping_mul(MUL));
        state = ((vh as u128) << 64) | (v128 as u64 as u128);
        let word = vh;
        let v = f64::from_bits(word);
        let text = format!("{:.*e}", digits, v);
        let result = from_chars_f64(text.as_bytes());
        // Starting with version 4.0 for fast_float, result_out_of_range is normal for well-formed input.
        if result.ec != Errc::Ok && result.ec != Errc::ResultOutOfRange {
            errors += 1;
            continue;
        }
        if v.is_nan() {
            if !result.value.is_nan() {
                errors += 1;
            }
        } else if result.value.is_sign_negative() != v.is_sign_negative() {
            panic!("{text}: got {:?} but expecting {:?}", result.value, v);
        } else if result.value != v {
            errors += 1;
        }
    }
    assert_eq!(errors, 0);
}

#[test]
fn ff_random64_roundtrip() {
    random_values(RANDOM64_N, 16); // max_digits10 - 1
}

// long_random64.cpp:10..14, the only differences to random64.cpp besides `buffer[128]` (45) and the quoted
// "no match" message (84): `to_string` writes 64 digits after the point.
//| template <typename T> char *to_string(T d, char *buffer) {
//|   auto written = std::snprintf(buffer, 128, "%.*e",
//|                                64, d);
//|   return buffer + written;
//| }
#[test]
fn ff_long_random64_roundtrip() {
    random_values(RANDOM64_N, 64);
}

// ---------------------------------------------------------------- exhaustive32_64.cpp, long_exhaustive32_64.cpp
// Both are double-path tests: every `float` bit pattern is widened to `double` and parsed from its `%.16e`
// (exhaustive32_64) or `%.64e` (long_exhaustive32_64) text. Bounded: EXHAUSTIVE_N = 2^20 of the 2^32 patterns,
// `w = i * EXHAUSTIVE_STRIDE mod 2^32` (odd stride, so all distinct), same checks.
const EXHAUSTIVE_N: u64 = 1 << 20;
const EXHAUSTIVE_STRIDE: u64 = 4097;

//| template <typename T> char *to_string(T d, char *buffer) {
//|   auto written = std::snprintf(buffer, 64, "%.*e",
//|                                std::numeric_limits<T>::max_digits10 - 1, d);
//|   return buffer + written;
//| }
//|
//|
//| bool basic_test_64bit(std::string vals, double val) {
//|   double result_value;
//|   auto result = fast_float::from_chars(vals.data(), vals.data() + vals.size(),
//|                                       result_value);
//|   if (result.ec != std::errc() && result.ec != std::errc::result_out_of_range) {
//|     std::cerr << " I could not parse " << vals << std::endl;
//|     return false;
//|   }
//|   if (std::isnan(val)) {
//|     if (!std::isnan(result_value)) {
//|       std::cerr << vals << std::endl;
//|       std::cerr << "not nan" << result_value << std::endl;
//|       return false;
//|     }
//|   } else if(copysign(1,result_value) != copysign(1,val)) {
//|     std::cerr << "I got " << std::hexfloat << result_value << " but I was expecting " << val
//|               << std::endl;
//|     return false;
//|   } else if (result_value != val) {
//|     std::cerr << vals << std::endl;
//|     std::cerr << "I got " << std::hexfloat << result_value << " but I was expecting " << val
//|               << std::endl;
//|     std::cerr << std::dec;
//|     std::cerr << "string: " << vals << std::endl;
//|     return false;
//|   }
//|   return true;
//| }
//|
//|
//| void all_32bit_values() {
//|   char buffer[64];
//|   for (uint64_t w = 0; w <= 0xFFFFFFFF; w++) {
//|     float v32;
//|     if ((w % 1048576) == 0) {
//|       std::cout << ".";
//|       std::cout.flush();
//|     }
//|     uint32_t word = uint32_t(w);
//|     memcpy(&v32, &word, sizeof(v32));
//|     double v = v32;
//|
//|     {
//|       const char *string_end = to_string(v, buffer);
//|       std::string s(buffer, size_t(string_end-buffer));
//|       if(!basic_test_64bit(s,v)) {
//|         return;
//|       }
//|     }
//|   }
//|   std::cout << std::endl;
//| }
//|
//| int main() {
//|   all_32bit_values();
//|   std::cout << std::endl;
//|   std::cout << "all ok" << std::endl;
//|   return EXIT_SUCCESS;
//| }
// exhaustive32_64.cpp:20..47 (the `std::cerr` lines are the assert messages)
fn basic_test_64bit(vals: &str, val: f64) -> bool {
    let result = from_chars_f64(vals.as_bytes());
    let result_value = result.value;
    if result.ec != Errc::Ok && result.ec != Errc::ResultOutOfRange {
        eprintln!(" I could not parse {vals}");
        return false;
    }
    if val.is_nan() {
        if !result_value.is_nan() {
            eprintln!("{vals}\nnot nan{result_value}");
            return false;
        }
    } else if result_value.is_sign_negative() != val.is_sign_negative() {
        eprintln!("I got {result_value:?} but I was expecting {val:?}");
        return false;
    } else if result_value != val {
        eprintln!("{vals}\nI got {result_value:?} but I was expecting {val:?}\nstring: {vals}");
        return false;
    }
    true
}

// exhaustive32_64.cpp:50..71
#[test]
fn ff_exhaustive32_64_bounded() {
    for i in 0..EXHAUSTIVE_N {
        let word = ((i * EXHAUSTIVE_STRIDE) & 0xFFFF_FFFF) as u32;
        let v32 = f32::from_bits(word);
        let v = f64::from(v32);
        let s = format!("{:.16e}", v); // max_digits10 - 1 of double
        assert!(basic_test_64bit(&s, v), "w={word:#x} s={s}");
    }
}

//|   auto written = std::snprintf(buffer, 128, "%.*e",
//|                                64, d);
//|   return buffer + written;
//| }
//|
//| void all_32bit_values() {
//|   char buffer[128];
//|   for (uint64_t w = 0; w <= 0xFFFFFFFF; w++) {
//|     float v32;
//|     if ((w % 1048576) == 0) {
//|       std::cout << ".";
//|       std::cout.flush();
//|     }
//|     uint32_t word = uint32_t(w);
//|     memcpy(&v32, &word, sizeof(v32));
//|     double v = v32;
//|
//|     {
//|       const char *string_end = to_string(v, buffer);
//|       double result_value;
//|       auto result = fast_float::from_chars(buffer, string_end, result_value);
//|       // Starting with version 4.0 for fast_float, we return result_out_of_range if the
//|       // value is either too small (too close to zero) or too large (effectively infinity).
//|       // So std::errc::result_out_of_range is normal for well-formed input strings.
//|       if (result.ec != std::errc() && result.ec != std::errc::result_out_of_range) {
//|         std::cerr << "parsing error ? " << buffer << std::endl;
//|         abort();
//|       }
//|       if (std::isnan(v)) {
//|         if (!std::isnan(result_value)) {
//|           std::cerr << "not nan" << buffer << std::endl;
//|           abort();
//|         }
//|       } else if(copysign(1,result_value) != copysign(1,v)) {
//|         std::cerr << "I got " << std::hexfloat << result_value << " but I was expecting " << v
//|               << std::endl;
//|         abort();
//|       } else if (std::isnan(v)) {
//|         if (!std::isnan(result_value)) {
//|           std::cerr << "not nan" << buffer << std::endl;
//|           abort();
//|         }
//|       } else if (result_value != v) {
//|         std::cerr << "no match ? " << buffer << std::endl;
//|         std::cout << "started with " << std::hexfloat << v << std::endl;
//|         std::cout << "got back " << std::hexfloat << result_value << std::endl;
//|         std::cout << std::dec;
//|         abort();
//|       }
//|     }
//|   }
//|   std::cout << std::endl;
//| }
//|
//| int main() {
//|   all_32bit_values();
//|   std::cout << std::endl;
//|   std::cout << "all ok" << std::endl;
//|   return EXIT_SUCCESS;
//| }
// long_exhaustive32_64.cpp:15..62 (same loop; `to_string` writes 64 digits; failures `abort()` here: assert)
#[test]
fn ff_long_exhaustive32_64_bounded() {
    for i in 0..EXHAUSTIVE_N {
        let word = ((i * EXHAUSTIVE_STRIDE) & 0xFFFF_FFFF) as u32;
        let v32 = f32::from_bits(word);
        let v = f64::from(v32);
        let buffer = format!("{:.64e}", v);
        let result = from_chars_f64(buffer.as_bytes());
        let result_value = result.value;
        // Starting with version 4.0 for fast_float, we return result_out_of_range if the
        // value is either too small (too close to zero) or too large (effectively infinity).
        assert!(
            result.ec == Errc::Ok || result.ec == Errc::ResultOutOfRange,
            "parsing error ? {buffer}"
        );
        if v.is_nan() {
            assert!(result_value.is_nan(), "not nan{buffer}");
        } else if result_value.is_sign_negative() != v.is_sign_negative() {
            panic!("I got {result_value:?} but I was expecting {v:?}");
        } else {
            assert!(result_value == v, "no match ? {buffer}");
        }
    }
}

//| bool tester() {
//|   std::random_device rd;
//|   std::mt19937 gen(rd());
//|   for (int q = 18; q <= 27; q++) {
//|     std::cout << "q = " << -q << std::endl;
//|     uint64_t power5 = 1;
//|     for (int k = 0; k < q; k++) {
//|       power5 *= 5;
//|     }
//|     uint64_t low_threshold = 0x20000000000000 / power5 + 1;
//|     uint64_t threshold = 0xFFFFFFFFFFFFFFFF / power5;
//|     std::uniform_int_distribution<uint64_t> dis(low_threshold, threshold);
//|     for (size_t i = 0; i < 10000; i++) {
//|       uint64_t mantissa = dis(gen) * power5;
//|       std::stringstream ss;
//|       ss << mantissa;
//|       ss << "e";
//|       ss << -q;
//|       std::string to_be_parsed = ss.str();
//|       std::pair<double, bool> expected_double =
//|           strtod_from_string(to_be_parsed.c_str());
//|       double result_value;
//|       auto result =
//|           fast_float::from_chars(to_be_parsed.data(), to_be_parsed.data() + to_be_parsed.size(), result_value);
//|       if (result.ec != std::errc() && result.ec != std::errc::result_out_of_range) {
//|         std::cout << to_be_parsed << std::endl;
//|         std::cerr << " I could not parse " << std::endl;
//|         return false;
//|       }
//|       if (result_value != expected_double.first) {
//|         std::cout << to_be_parsed << std::endl;
//|         std::cerr << std::hexfloat << result_value << std::endl;
//|         std::cerr << std::hexfloat << expected_double.first << std::endl;
//|         std::cerr << " Mismatch " << std::endl;
//|         return false;
//|       }
//|     }
//|   }
//|   return true;
//| }
//|
//| int main() {
//|   if (tester()) {
//|     std::cout << std::endl;
//|     std::cout << "all ok" << std::endl;
//|     return EXIT_SUCCESS;
//|   }
//|   std::cerr << std::endl;
//|   std::cerr << "errors were encountered" << std::endl;
//|   return EXIT_FAILURE;
//| }
// powersoffive_hardround.cpp:84..134. All 10 x 10000 values, as in the original; `std::mt19937` seeded from
// `std::random_device` is replaced by the wyhash `RandomEngine` with a fixed seed (the original is not
// reproducible), and `dis(gen)` by `low + next() % (threshold - low + 1)`.
#[test]
fn ff_powersoffive_hardround_double() {
    let mut gen = RandomEngine::new(1234344);
    for q in 18..=27 {
        let mut power5: u64 = 1;
        for _ in 0..q {
            power5 *= 5;
        }
        let low_threshold: u64 = 0x20000000000000 / power5 + 1;
        let threshold: u64 = 0xFFFFFFFFFFFFFFFF / power5;
        for _ in 0..10000 {
            let mantissa = (low_threshold + gen.next() % (threshold - low_threshold + 1)) * power5;
            let to_be_parsed = format!("{mantissa}e{}", -q);
            let expected_double = strtod_c(&to_be_parsed);
            let result = from_chars_f64(to_be_parsed.as_bytes());
            assert!(
                result.ec == Errc::Ok || result.ec == Errc::ResultOutOfRange,
                "{to_be_parsed}: I could not parse"
            );
            assert!(result.value == expected_double, "{to_be_parsed}: Mismatch");
        }
    }
}
