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
    let r = powm(
        &UintWide::<256>::from_u64(3),
        &UintWide::<256>::from_u64(4),
        &UintWide::<256>::from_u64(13),
    );
    assert_eq!(r, UintWide::<256>::from_u64(81 % 13));
}

// ---- test/test_uintwide_t_edge_cases.cpp:925-946 (random loop; fixed spot values, b > m) ----
#[test]
fn libtest_edge_powm_zero_and_one_exponent() {
    //|     while(!(b_gen > m_gen)) // NOLINT(altera-id-dependent-backward-branch)
    //|     {
    //|       b_gen = generate_wide_integer_value<local_uintwide_t_small_unsigned_type>();
    //|       m_gen = generate_wide_integer_value<local_uintwide_t_small_unsigned_type>();
    //|     }
    //|     const auto powm_zero_result = powm(b_gen, 0U, m_gen);
    //|     const auto powm_one_result  = powm(b_gen, 1U, m_gen);
    //|     const auto result_powm_checks_are_ok = (   (powm_zero_result == one_as_small_unsigned_type())
    //|                                             && (powm_one_result  == (b_gen % m_gen)));
    // spot values from Python (b % m computed there)
    let b = h::<256>("0xc414ca7c96bee1c3cabf5f788ee24acb8cd272e0909e4060842507646bc9947a");
    let m = h::<256>("0xcfc3208fadac30337be09a37d7f7853c88cdc00154cd00057b");
    let b_mod_m = h::<256>("0x32fef573b6597abdbe01851435edaec66a47b0c84841e4a96b");
    assert_eq!(
        powm(&b, &UintWide::<64>::from_u64(0), &m),
        UintWide::<256>::from_u64(1)
    );
    assert_eq!(powm(&b, &UintWide::<64>::from_u64(1), &m), b_mod_m);
}

// ---- test/test_uintwide_t_edge_cases.cpp:1010-1021 (random loop; fixed spot values) ----
#[test]
fn libtest_edge_powm_zero_exponent_modulus_one() {
    //|     const auto powm_zero_one_result = powm(b_gen, 0U, one_as_small_unsigned_type());
    //|     const auto result_powm_zero_one_is_ok = (powm_zero_one_result == zero_as_small_unsigned_type());
    let b = h::<256>("0xc414ca7c96bee1c3cabf5f788ee24acb8cd272e0909e4060842507646bc9947a");
    assert_eq!(
        powm(
            &b,
            &UintWide::<64>::from_u64(0),
            &UintWide::<256>::from_u64(1)
        ),
        UintWide::<256>::from_u64(0)
    );
    let max = h::<256>("0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff");
    assert_eq!(
        powm(
            &max,
            &UintWide::<64>::from_u64(0),
            &UintWide::<256>::from_u64(1)
        ),
        UintWide::<256>::from_u64(0)
    );
}

// ---- test/test_uintwide_t_edge_cases.cpp:1023-1050 (random loop; fixed spot values) ----
#[test]
fn libtest_edge_powm_two() {
    //|     const auto b_gen = generate_wide_integer_value<local_uintwide_t_small_unsigned_type>(true, local_base::dec, digits10_to_get_b);
    //|     const auto m_gen = generate_wide_integer_value<local_uintwide_t_small_unsigned_type>(true, local_base::dec, digits10_to_get_m);
    //|     const auto powm_two_result  = powm(b_gen, 2U, m_gen);
    //|     const auto powm_two_control = static_cast<local_uintwide_t_small_unsigned_type>((b_gen * b_gen) % m_gen);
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
    //|     const auto result_is_ok = ((inc_value_p > inc_value) && (inc_value_p == local_uint128_t("0x00000000000000020000000000000000")));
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
    //|     const std::vector<std::uint8_t>
    //|       input
    //|       (
    //|         {
    //|           0x00, 0x00, 0x00, 0xff,
    //|           0xff, 0xff, 0xff, 0xff,
    //|           0xff, 0xff, 0x21, 0x62,
    //|           0xff, 0xff, 0xff, 0xff,
    //|           0x21
    //|         }
    //|     );
    //|     local_uint_type p0_local { };
    //|     import_bits
    //|     (
    //|       p0_local,
    //|       input.cbegin(),
    //|       input.cend(),
    //|       static_cast<unsigned>(UINT8_C(8))
    //|     );
    //|     std::stringstream strm_local { };
    //|     strm_local << std::hex << p0_local;
    //|     const std::string str_local { strm_local.str() };
    //|     const bool result_import_is_ok { str_local == "ffffffffffffff2162ffffffff21" };
    //|     std::vector<std::uint8_t> export_local(input.size());
    //|     export_bits(p0_local, export_local.begin(), static_cast<unsigned>(UINT8_C(8)));
    //|     const bool result_export_is_ok
    //|     {
    //|       export_local == std::vector<std::uint8_t>( { 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x21, 0x62, 0xff, 0xff, 0xff, 0xff, 0x21, 0x00, 0x00, 0x00 } )
    //|     };
    let input: Vec<u8> = vec![
        0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x21, 0x62, 0xff, 0xff, 0xff,
        0xff, 0x21,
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
        vec![
            0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0x21, 0x62, 0xff, 0xff, 0xff, 0xff, 0x21,
            0x00, 0x00, 0x00
        ]
    );
}

// ---- test/test_uintwide_t_spot_values.cpp:306-433 (issue 316, import_bits / export_bits on uint1024) ----
const BIN_128_SOURCE_OF_BITS_IMPORTED: [u8; 128] = [
    142, 215, 17, 233, 75, 7, 202, 91, 88, 53, 153, 106, 94, 112, 136, 40, 229, 3, 176, 116, 42,
    179, 23, 109, 103, 70, 57, 154, 157, 110, 148, 87, 86, 78, 175, 99, 6, 111, 16, 103, 142, 61,
    253, 224, 39, 52, 137, 252, 56, 116, 147, 71, 168, 16, 155, 245, 197, 97, 57, 69, 226, 13, 239,
    164, 40, 228, 250, 130, 128, 186, 150, 3, 64, 81, 241, 165, 43, 136, 99, 79, 124, 188, 50, 46,
    152, 197, 205, 204, 103, 254, 61, 143, 94, 31, 6, 98, 165, 16, 223, 175, 30, 87, 156, 176, 232,
    56, 179, 56, 184, 220, 100, 141, 212, 201, 55, 246, 199, 117, 28, 154, 51, 140, 5, 95, 102,
    187, 133, 248,
];

#[test]
fn libtest_spot_issue_316_import_export_original() {
    //|     auto big_int = local_uint1024_t { };
    //|     import_bits(big_int,
    //|                 bin_128_source_of_bits_imported.cbegin(),
    //|                 bin_128_source_of_bits_imported.cend());
    //|     constexpr auto j = static_cast<int>(INT8_C(50));
    //|     const auto big_int_50 = big_int + j;
    //|     for(auto i = static_cast<int>(INT8_C(0)); i < j; ++i)
    //|       out.fill(static_cast<uint8_t>(UINT8_C(0x55)));
    //|       ++big_int;
    //|       static_cast<void>
    //|       (
    //|         export_bits
    //|         (
    //|           big_int,
    //|           out.begin(),
    //|           static_cast<unsigned int>
    //|           (
    //|             std::numeric_limits<typename import_export_array_type::value_type>::digits
    //|           )
    //|         )
    //|       );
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
    //|     import_bits(val_made_from_bits_imported,
    //|                 bin_128_source_of_bits_imported.cbegin(),
    //|                 bin_128_source_of_bits_imported.cend());
    //|     static_cast<void>
    //|     (
    //|       export_bits
    //|       (
    //|         val_made_from_bits_imported,
    //|         bin_128_made_from_bits_exported.begin(),
    //|         static_cast<unsigned int>
    //|         (
    //|           std::numeric_limits<typename import_export_array_type::value_type>::digits
    //|         )
    //|       )
    //|     );
    //|     const auto result_import_and_export_same_is_ok =
    //|       std::equal(bin_128_source_of_bits_imported.cbegin(),
    //|                  bin_128_source_of_bits_imported.cend(),
    //|                  bin_128_made_from_bits_exported.cbegin());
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
    //|     std::uint32_t to_shift = 111;   // NOLINT(cppcoreguidelines-avoid-magic-numbers,readability-magic-numbers)
    //|     local_uint512_t value2 = 31337; // NOLINT(cppcoreguidelines-avoid-magic-numbers,readability-magic-numbers)
    //|     local_int512_t shift = (value << to_shift);
    //|     value = shift | static_cast<local_int512_t>(value2); // ::math::wide_integer::int512_t | ::math::wide_integer::uint512_t
    //|     result_is_ok = ((value == local_int512_t("2596148429267413814265248164641385")) && result_is_ok);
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

// ---- examples/example002_shl_shr.cpp:23-29 (run from test/test_uintwide_t_examples.cpp) ----
#[test]
fn libtest_example002_shl_shr() {
    //|  constexpr uint256_t a("0xF4DF741DE58BCB2F37F18372026EF9CBCFC456CB80AF54D53BDEED78410065DE");
    //|   constexpr uint256_t c = (a << 67); // NOLINT(cppcoreguidelines-avoid-magic-numbers,readability-magic-numbers)
    //|   constexpr uint256_t d = (a >> 79); // NOLINT(cppcoreguidelines-avoid-magic-numbers,readability-magic-numbers)
    //|  const auto result_is_ok = (   (c == "0xBF8C1B901377CE5E7E22B65C057AA6A9DEF76BC208032EF00000000000000000")
    //|                             && (d == "0x1E9BEE83BCB17965E6FE306E404DDF3979F88AD97015E"));
    // `a << 67` and `a >> 79` are `<<=` / `>>=` on a copy
    let a = h::<256>("0xF4DF741DE58BCB2F37F18372026EF9CBCFC456CB80AF54D53BDEED78410065DE");
    let mut c = a.clone();
    c <<= 67usize;
    let mut d = a.clone();
    d >>= 79usize;
    assert!(c == h::<256>("0xBF8C1B901377CE5E7E22B65C057AA6A9DEF76BC208032EF00000000000000000"));
    assert!(d == h::<256>("0x1E9BEE83BCB17965E6FE306E404DDF3979F88AD97015E"));
}

// ---- examples/example001a_div_mod.cpp:28-34 and test/test_uintwide_t_spot_values.cpp:1495-1512 (uint512 a % b) ----
#[test]
fn libtest_example001a_mod_remainder_is_divisor_minus_one() {
    //|    constexpr uint512_t a("698937339790347543053797400564366118744312537138445607919548628175822115805812983955794321304304417541511379093392776018867245622409026835324102460829431");
    //|    constexpr uint512_t b("100041341335406267530943777943625254875702684549707174207105689918734693139781");
    //|    constexpr uint512_t d = (a % b);
    //|    constexpr bool d_is_ok = (d == "100041341335406267530943777943625254875702684549707174207105689918734693139780");
    // `a % b` is `powm(a, 1, b)`; decimals given as hex (Python); the quotient `a / b` line is not migrated (no `/`)
    let a = h::<512>("0xd5855a536be3c8597c812ba8f099dd81ddb6722c48eb3efbbbb18b5702117266a9f906624edbb7d0fddcb1cf573c68b84077ff4e5fec38efd53f56a1347eef7");
    let b = h::<512>("0xdd2d64820b07bf87ea266edea0711518cdc6166db8d9361c8f611d4922a98545");
    let d = powm(&a, &UintWide::<64>::from_u64(1), &b);
    assert!(d == h::<512>("0xdd2d64820b07bf87ea266edea0711518cdc6166db8d9361c8f611d4922a98544"));
}

// ---- test/test_uintwide_t_spot_values.cpp:1546-1571 (uint256 a % b) ----
#[test]
fn libtest_spot_uint256_mod() {
    //|    constexpr uint256_t a("0xF4DF741DE58BCB2F37F18372026EF9CBCFC456CB80AF54D53BDEED78410065DE");
    //|    constexpr uint256_t b("0x166D63E0202B3D90ECCEAA046341AB504658F55B974A7FD63733ECF89DD0DF75");
    //|    constexpr uint256_t m("0x14998D5CA3DB6385F7DEDF4621DE48A9104AC13797C6567713D7ABC216D7AB4C");
    //|    constexpr auto result_mod_is_ok = ((a % b) == m);
    // `a % b` is `powm(a, 1, b)`; the `a * b` and `a / b` lines are not migrated (no public `*`, no `/`)
    let a = h::<256>("0xF4DF741DE58BCB2F37F18372026EF9CBCFC456CB80AF54D53BDEED78410065DE");
    let b = h::<256>("0x166D63E0202B3D90ECCEAA046341AB504658F55B974A7FD63733ECF89DD0DF75");
    let m = h::<256>("0x14998D5CA3DB6385F7DEDF4621DE48A9104AC13797C6567713D7ABC216D7AB4C");
    assert!(powm(&a, &UintWide::<64>::from_u64(1), &b) == m);
}

// ---- test/test_uintwide_t_spot_values.cpp:1575-1582 (issue 274, a % 1 and a % 7) ----
#[test]
fn libtest_spot_issue_274_mod_1_and_7() {
    //|      constexpr auto result_mod1_is_ok  = ((a % int { INT8_C(1) }) == 0);
    //|      constexpr auto result_mod7u_is_ok = ((a % unsigned { UINT8_C(7) }) == unsigned { UINT8_C(3) });
    // `a % m` is `powm(a, 1, m)`; same `a` as above
    let a = h::<256>("0xF4DF741DE58BCB2F37F18372026EF9CBCFC456CB80AF54D53BDEED78410065DE");
    let one = UintWide::<64>::from_u64(1);
    assert!(powm(&a, &one, &UintWide::<256>::from_u64(1)) == UintWide::<256>::from_u64(0));
    assert!(powm(&a, &one, &UintWide::<256>::from_u64(7)) == UintWide::<256>::from_u64(3));
}

// ---- examples/example012_rsa_crypto.cpp:384-435 (RSA 2048, encrypt = powm(ch, e, n), decrypt = powm(c, d, n)) ----
#[test]
fn libtest_example012_rsa_2048_round_trip() {
    //|  const rsa_integral_type e("0x100000001");
    //|  const rsa_integral_type n("0xD9F3094B36634C05A02AE1A5569035107A48029E39B3C6A1853817F063E18E761C0C538E55FF2C7E53D603BB35CABB3B8D07F82AA0AFDEAF7441FCF6746C5BCAAA2CDE398AD73EDB9C340C3FFCA559132581EAF8F65C13D02F3445A932A3E1FADB5912F7553EDEC5047E4D0ED06EE87EFFC549E194D38E06B73A971C961688BA2D4AA4F450D2523372F317D41D06F9F0360E962CE953A69F36C53C370799FCFBA195E8F691EBE862F84AE4BBD7747BC14499BD0EFFFCDC7154325908355C2FFC5B3948B8102B33AA2420381470E4EE858380FF0EEA58288516C263F6D51DBBD0E477D1393A0A3EE60E1FDE4330856665BF522006608A6104C138C0F39E09C4C5");
    //|  const rsa_integral_type d("0x1BF009CADDC664B4404D59711FDE16D7C55822449DE1C5A084D22ED5791FDAA37EA538867FC91A17E6856E277C2DEDD70CA8BF6EC44B0E729917A88E5988CC561D948DDEEA46E21FD8FF46CCE7657C94BFB1BDF40B3B30D4595A8BC3A15F1D4AD4C665C09B3B265BA19CDB0B89CBAADD0097FF52E9F6E594F86829C5BB4E9BA0200F12FA6DC60FD28DEC0D194F08DEB50F5A7749540160D6E8338E75B11165B76F4650C2FCCE08F979AD9941DAEDAA5E328473BF712F8F549C36967F5E15477DC643D1F48D563139134E5CDC4BB84F9782CD5125E864E067CB980290F215CB41090E297BAC2714EFBA61115D85613851C2DE50A82F4AB526B88C61B7C9A0B589");
    //|  const typename rsa_type::crypto_string out_str = rsa.encrypt(in_str);
    //|  const std::string                     res_str = rsa.decrypt(out_str);
    //|  const auto res_ch_a_manual = static_cast<char>(static_cast<typename rsa_integral_type::limb_type>(powm(out_str[0U], d, n)));
    //|  result_is_ok = ((res_ch_a_manual == 'a')   && result_is_ok);
    // `rsa.encrypt` is `powm(my_uintwide_t(ch), e, n)` (example012 line 107); only powm and from_hex_str are used
    let e = h::<2048>("0x100000001");
    let n = h::<2048>("0xD9F3094B36634C05A02AE1A5569035107A48029E39B3C6A1853817F063E18E761C0C538E55FF2C7E53D603BB35CABB3B8D07F82AA0AFDEAF7441FCF6746C5BCAAA2CDE398AD73EDB9C340C3FFCA559132581EAF8F65C13D02F3445A932A3E1FADB5912F7553EDEC5047E4D0ED06EE87EFFC549E194D38E06B73A971C961688BA2D4AA4F450D2523372F317D41D06F9F0360E962CE953A69F36C53C370799FCFBA195E8F691EBE862F84AE4BBD7747BC14499BD0EFFFCDC7154325908355C2FFC5B3948B8102B33AA2420381470E4EE858380FF0EEA58288516C263F6D51DBBD0E477D1393A0A3EE60E1FDE4330856665BF522006608A6104C138C0F39E09C4C5");
    let d = h::<2048>("0x1BF009CADDC664B4404D59711FDE16D7C55822449DE1C5A084D22ED5791FDAA37EA538867FC91A17E6856E277C2DEDD70CA8BF6EC44B0E729917A88E5988CC561D948DDEEA46E21FD8FF46CCE7657C94BFB1BDF40B3B30D4595A8BC3A15F1D4AD4C665C09B3B265BA19CDB0B89CBAADD0097FF52E9F6E594F86829C5BB4E9BA0200F12FA6DC60FD28DEC0D194F08DEB50F5A7749540160D6E8338E75B11165B76F4650C2FCCE08F979AD9941DAEDAA5E328473BF712F8F549C36967F5E15477DC643D1F48D563139134E5CDC4BB84F9782CD5125E864E067CB980290F215CB41090E297BAC2714EFBA61115D85613851C2DE50A82F4AB526B88C61B7C9A0B589");
    for ch in [b'a', b'b', b'c'] {
        let c = powm(&UintWide::<2048>::from_u64(ch as u64), &e, &n);
        let r = powm(&c, &d, &n);
        assert_eq!(r.as_u8(), ch);
        assert!(r == UintWide::<2048>::from_u64(ch as u64));
    }
}

// ---- test/test_uintwide_t_edge_cases.cpp:1740-1765 (overshift, unsigned; random u, shifts 300..1900 step 100) ----
#[test]
fn libtest_edge_overshift_unsigned() {
    //|     for( ; shift_amount  < static_cast<unsigned>(UINT32_C(2000)); // NOLINT(altera-id-dependent-backward-branch)
    //|           shift_amount += static_cast<unsigned>(UINT32_C(100)))
    //|      const auto u_gen = generate_wide_integer_value<local_uintwide_t_small_unsigned_type>();
    //|      const auto u_left_u  = local_uintwide_t_small_unsigned_type(u_gen) << static_cast<std::uint32_t>(shift_amount);
    //|      const auto u_right_u = local_uintwide_t_small_unsigned_type(u_gen) >> static_cast<std::uint32_t>(shift_amount);
    //|      result_overshift_is_ok = ((u_left_u  == zero_as_small_unsigned_type()) && result_overshift_is_ok);
    //|      result_overshift_is_ok = ((u_right_u == zero_as_small_unsigned_type()) && result_overshift_is_ok);
    // `<<`/`>>` as `<<=`/`>>=`; the random `u_gen` is one fixed value (and the all-ones value); the int32 shift
    // copies of the loop are the same operation as the uint32 ones (shift count is a usize in the shim)
    let zero = UintWide::<256>::from_u64(0);
    for u in [
        h::<256>("0xc414ca7c96bee1c3cabf5f788ee24acb8cd272e0909e4060842507646bc9947a"),
        h::<256>("0xffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff"),
    ] {
        let mut shift_amount = 300usize;
        while shift_amount < 2000 {
            let mut l = u.clone();
            l <<= shift_amount;
            let mut r = u.clone();
            r >>= shift_amount;
            assert!(l == zero);
            assert!(r == zero);
            shift_amount += 100;
        }
    }
}
