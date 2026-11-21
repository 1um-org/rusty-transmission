//! Migration (PORT-02h, D-698, D-697) of the wide-integer library's own tests for the API paths our callers use:
//! `UintWide::{from_u64, from_hex_str, from_be_bytes, to_be_bytes}`, `<<=`, `>>=`, `+=`, `&`, `==`, `powm`.
//! Original C++ lines are the `//|` comments; file names are under `upstream/third-party/wide-integer/`.
//! Tests are not edited to fit the shim; see docs/audit/batches/P02/B92-P02h-wide-note.md for the mapping.

use super::*;

fn h<const N: usize>(s: &str) -> UintWide<N> {
    UintWide::<N>::from_hex_str(s)
}

// ---- examples/example005_powm.cpp (also run from test/test_uintwide_t_examples.cpp:30) ----
#[test]
fn libtest_example005_powm() {
    //|   constexpr uint256_t b("0xDA4033C9B1B0675C20B7879EA63FFFBEEBEC3F89F78D22C393FAD98E7AE9BF69");
    //|   constexpr uint256_t p("0xA4748AD2DAFEED29C73927BD0945EF45EFEC9DAA95CC59390D406FC27236A174");
    //|   constexpr uint256_t m("0xB6EC4DAB21E2856D488D669C210DC1FAD00366F92D602B1D42B88E24531F907E");
    //|   const uint256_t c = powm(b, p, m);
    //|     (c == "0x5231F0EF6BBB3E78B9D7B1FA5F86EFA932E71BABD8A1CFF2C9EE5C396284ED07");
    let b = h::<256>("0xDA4033C9B1B0675C20B7879EA63FFFBEEBEC3F89F78D22C393FAD98E7AE9BF69");
    let p = h::<256>("0xA4748AD2DAFEED29C73927BD0945EF45EFEC9DAA95CC59390D406FC27236A174");
    let m = h::<256>("0xB6EC4DAB21E2856D488D669C210DC1FAD00366F92D602B1D42B88E24531F907E");
    let c = powm(&b, &p, &m);
    assert!(c == h::<256>("0x5231F0EF6BBB3E78B9D7B1FA5F86EFA932E71BABD8A1CFF2C9EE5C396284ED07"));
}

// ---- test/test_arithmetic.hpp:954 (Boost test_arithmetic run through the uintwide backend:
//      test_uintwide_t_boost_backend_via_test_arithmetic.cpp); first overload form, same value ----
#[test]
fn libtest_arithmetic_powm_3_4_13() {
    //|    BOOST_CHECK_EQUAL(powm(Real(3), Real(4), Real(13)), 81 % 13);
    let r = powm(&UintWide::<256>::from_u64(3), &UintWide::<256>::from_u64(4), &UintWide::<256>::from_u64(13));
    assert_eq!(r, UintWide::<256>::from_u64(81 % 13));
}

// ---- test/test_uintwide_t_edge_cases.cpp:925-946 (random loop; fixed spot values, b > m) ----
#[test]
fn libtest_edge_powm_zero_and_one_exponent() {
    //|     while(!(b_gen > m_gen)) { ... }
    //|     const auto powm_zero_result = powm(b_gen, 0U, m_gen);
    //|     const auto powm_one_result  = powm(b_gen, 1U, m_gen);
    //|     const auto result_powm_checks_are_ok = (   (powm_zero_result == one_as_small_unsigned_type())
    //|                                             && (powm_one_result  == (b_gen % m_gen)));
    // spot values from Python (b % m computed there)
    let b = h::<256>("0xc414ca7c96bee1c3cabf5f788ee24acb8cd272e0909e4060842507646bc9947a");
    let m = h::<256>("0xcfc3208fadac30337be09a37d7f7853c88cdc00154cd00057b");
    let b_mod_m = h::<256>("0x32fef573b6597abdbe01851435edaec66a47b0c84841e4a96b");
    assert_eq!(powm(&b, &UintWide::<64>::from_u64(0), &m), UintWide::<256>::from_u64(1));
    assert_eq!(powm(&b, &UintWide::<64>::from_u64(1), &m), b_mod_m);
}

// ---- test/test_uintwide_t_edge_cases.cpp:1010-1021 (random loop; fixed spot values) ----
#[test]
fn libtest_edge_powm_zero_exponent_modulus_one() {
    //|     const auto powm_zero_one_result = powm(b_gen, 0U, one_as_small_unsigned_type());
    //|     const auto result_powm_zero_one_is_ok = (powm_zero_one_result == zero_as_small_unsigned_type());
    let b = h::<256>("0xc414ca7c96bee1c3cabf5f788ee24acb8cd272e0909e4060842507646bc9947a");
    assert_eq!(
        powm(&b, &UintWide::<64>::from_u64(0), &UintWide::<256>::from_u64(1)),
        UintWide::<256>::from_u64(0)
    );
    let max = h::<256>("0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff");
    assert_eq!(
        powm(&max, &UintWide::<64>::from_u64(0), &UintWide::<256>::from_u64(1)),
        UintWide::<256>::from_u64(0)
    );
}

// ---- test/test_uintwide_t_edge_cases.cpp:1023-1050 (random loop; fixed spot values) ----
#[test]
fn libtest_edge_powm_two() {
    //|     const auto b_gen = generate_wide_integer_value<...>(true, local_base::dec, digits10_to_get_b);
    //|     const auto m_gen = generate_wide_integer_value<...>(true, local_base::dec, digits10_to_get_m);
    //|     const auto powm_two_result  = powm(b_gen, 2U, m_gen);
    //|     const auto powm_two_control = static_cast<...>((b_gen * b_gen) % m_gen);
    // b = 5896341853497020780002135772166828 (34 digits), m = 208888978961916786784081374834688172842401 (42 digits),
    // b*b % m = 0xbb031b2523a9d1e7c0c20f842459fb22fd (Python)
    let b = h::<256>("0x122b64c12329dcabee2fa182efaac");
    let m = h::<256>("0x265de99f6a972f6ba091a32a69028ad5da1");
    let r = powm(&b, &UintWide::<64>::from_u64(2), &m);
    assert_eq!(r, h::<256>("0xbb031b2523a9d1e7c0c20f842459fb22fd"));
}

// ---- test/test_uintwide_t_spot_values.cpp:649-675 (pow, not powm; same exponent set, modulus 2^128 via wrap) ----
// Not migrated: `pow` is not provided by the shim (see the note).

// ---- test/test_uintwide_t_spot_values.cpp:435-451 (issue 266, increment) ----
#[test]
fn libtest_spot_issue_266_inc() {
    //|     local_uint128_t inc_value  ("0x0000000000000001FFFFFFFFFFFFFFFF");
    //|     local_uint128_t inc_value_p(++(local_uint128_t(inc_value)));
    //|     (inc_value_p > inc_value) && (inc_value_p == local_uint128_t("0x00000000000000020000000000000000"))
    // `++x` is `x += 1u8` in the shim; `>` is not provided (ordering is not in the API), checked through the bytes
    let inc_value = h::<128>("0x0000000000000001FFFFFFFFFFFFFFFF");
    let mut inc_value_p = inc_value.clone();
    inc_value_p += 1u8;
    assert!(inc_value_p.to_be_bytes() > inc_value.to_be_bytes());
    assert!(inc_value_p == h::<128>("0x00000000000000020000000000000000"));
}

// ---- test/test_uintwide_t_spot_values.cpp:20-73 (issue 429, import_bits / export_bits) ----
#[test]
fn libtest_spot_issue_429_import_export() {
    //|     const std::vector<std::uint8_t> input ({ 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff,
    //|       0xff, 0xff, 0x21, 0x62, 0xff, 0xff, 0xff, 0xff, 0x21 });
    //|     import_bits(p0_local, input.cbegin(), input.cend(), 8U);
    //|     strm_local << std::hex << p0_local;
    //|     const bool result_import_is_ok { str_local == "ffffffffffffff2162ffffffff21" };
    //|     export_bits(p0_local, export_local.begin(), 8U);
    //|     export_local == { 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x21, 0x62, 0xff, 0xff, 0xff, 0xff, 0x21, 0x00, 0x00, 0x00 }
    let input: Vec<u8> = vec![
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x21, 0x62, 0xff, 0xff, 0xff, 0xff, 0x21,
    ];
    let p0 = UintWide::<256>::from_be_bytes(&input);
    // `<< std::hex` is compared as the value of the same hex string
    assert!(p0 == h::<256>("0xffffffffffffff2162ffffffff21"));
    // our export is fixed width (`my_width2 / 8` bytes, big-endian, leading zeros kept); the C++ export writes the
    // significant bytes first and pads with zeros after them: same bytes, so strip our leading zeros and pad
    let be = p0.to_be_bytes();
    assert_eq!(be.len(), 32);
    let first = be.iter().position(|&x| x != 0).unwrap();
    let mut export_local = be[first..].to_vec();
    export_local.resize(input.len(), 0);
    assert_eq!(
        export_local,
        vec![0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x21, 0x62, 0xff, 0xff, 0xff, 0xff, 0x21, 0x00, 0x00, 0x00]
    );
}

// ---- test/test_uintwide_t_spot_values.cpp:306-433 (issue 316, import_bits / export_bits on uint1024) ----
const BIN_128_SOURCE_OF_BITS_IMPORTED: [u8; 128] = [
    142, 215, 17, 233, 75, 7, 202, 91, 88, 53, 153, 106, 94, 112, 136, 40, 229, 3, 176, 116, 42, 179, 23, 109, 103, 70,
    57, 154, 157, 110, 148, 87, 86, 78, 175, 99, 6, 111, 16, 103, 142, 61, 253, 224, 39, 52, 137, 252, 56, 116, 147,
    71, 168, 16, 155, 245, 197, 97, 57, 69, 226, 13, 239, 164, 40, 228, 250, 130, 128, 186, 150, 3, 64, 81, 241, 165,
    43, 136, 99, 79, 124, 188, 50, 46, 152, 197, 205, 204, 103, 254, 61, 143, 94, 31, 6, 98, 165, 16, 223, 175, 30,
    87, 156, 176, 232, 56, 179, 56, 184, 220, 100, 141, 212, 201, 55, 246, 199, 117, 28, 154, 51, 140, 5, 95, 102,
    187, 133, 248,
];

#[test]
fn libtest_spot_issue_316_import_export_original() {
    //|     auto big_int = local_uint1024_t { };
    //|     import_bits(big_int, bin_128_source_of_bits_imported.cbegin(), bin_128_source_of_bits_imported.cend());
    //|     constexpr auto j = static_cast<int>(INT8_C(50));
    //|     const auto big_int_50 = big_int + j;
    //|     for(auto i = static_cast<int>(INT8_C(0)); i < j; ++i)
    //|       out.fill(static_cast<uint8_t>(UINT8_C(0x55)));
    //|       ++big_int;
    //|       export_bits(big_int, out.begin(), 8);
    //|     const auto result_increment_and_export_is_ok = (big_int == big_int_50);
    //|     import_bits(big_int, out.cbegin(), out.cend());
    //|     const auto result_increment_export_and_import_is_ok = (big_int == big_int_50);
    // `big_int + j` and `++big_int` are `+= 50u8` / `+= 1u8` in the shim
    let mut big_int = UintWide::<1024>::from_be_bytes(&BIN_128_SOURCE_OF_BITS_IMPORTED);
    let mut big_int_50 = big_int.clone();
    big_int_50 += 50u8;
    let mut out: Vec<u8> = vec![0x55; 128];
    for _ in 0..50 {
        out.fill(0x55);
        big_int += 1u8;
        out = big_int.to_be_bytes();
    }
    assert!(big_int == big_int_50);
    big_int = UintWide::<1024>::from_be_bytes(&out);
    assert!(big_int == big_int_50);
}

#[test]
fn libtest_spot_issue_316_import_export_extended() {
    //|     import_bits(val_made_from_bits_imported, bin_128_source_of_bits_imported.cbegin(), bin_128_source_of_bits_imported.cend());
    //|     export_bits(val_made_from_bits_imported, bin_128_made_from_bits_exported.begin(), 8);
    //|     std::equal(bin_128_source_of_bits_imported.cbegin(), bin_128_source_of_bits_imported.cend(), bin_128_made_from_bits_exported.cbegin());
    let v = UintWide::<1024>::from_be_bytes(&BIN_128_SOURCE_OF_BITS_IMPORTED);
    let exported = v.to_be_bytes();
    assert_eq!(exported.as_slice(), &BIN_128_SOURCE_OF_BITS_IMPORTED[..]);
}

// ---- test/test_uintwide_t_spot_values.cpp:770-785 (BitOr[2^111, 31337], uint512) ----
#[test]
fn libtest_spot_shift_111_or_31337() {
    //|     // BitOr[2^111, 31337]
    //|     // 2596148429267413814265248164641385
    //|     local_int512_t value = 1;
    //|     std::uint32_t to_shift = 111;
    //|     local_uint512_t value2 = 31337;
    //|     local_int512_t shift = (value << to_shift);
    //|     value = shift | static_cast<local_int512_t>(value2);
    //|     ((value == local_int512_t("2596148429267413814265248164641385")
    // unsigned 512 instead of int512 (same bits); `|` is `+=` because bit 111 and 31337 do not overlap;
    // 2596148429267413814265248164641385 given as its hex (Python)
    let mut value = UintWide::<512>::from_u64(1);
    let to_shift = 111usize;
    let value2 = 31337u64;
    value <<= to_shift;
    value += value2;
    assert!(value == h::<512>("0x8000000000000000000000007a69"));
}

// ---- test/test_uintwide_t_edge_cases.cpp:301-416 (test_various_edge_operations, shift lines; Boost-compared) ----
// Not migrated as written (Boost control values, `backend()` access, negative shift counts).
