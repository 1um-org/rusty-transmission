use crate::*;
//@ upstream: libtransmission/tr-popcount.h
//| // This file Copyright © Mnemosyne LLC.
//| // It may be used under GPLv2 (SPDX: GPL-2.0-only), GPLv3 (SPDX: GPL-3.0-only),
//| // or any future license endorsed by Mnemosyne LLC.
//| // License text can be found in the licenses/ folder.
//|
//| #ifndef __TRANSMISSION__
// [no-equivalent: include restriction]
//| #error only libtransmission should #include this header.
// [no-equivalent: include restriction]
//| #endif
// [no-equivalent: include restriction]
//|
//| #ifndef TR_POPCNT_H
// [no-equivalent: include guard]
//| #define TR_POPCNT_H
// [no-equivalent: include guard]
//|
//| #include <array>
// [no-equivalent: #include of C++ standard library]
//| #include <cstdint>
// [no-equivalent: #include of C++ standard library]
//| #include <type_traits>
// [no-equivalent: #include of C++ standard library]
//|
//| /* Avoid defining irrelevant helpers that might interfere with other
//|  * preprocessor logic. */
//| #if (defined(_MSVC_LANG) && _MSVC_LANG >= 202002L) || __cplusplus >= 202002L
// [no-equivalent: preprocessor directive]
//| #define TR_HAVE_STD_POPCOUNT
// [no-equivalent: preprocessor directive]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| #if defined(TR_HAVE_STD_POPCOUNT)
// [no-equivalent: preprocessor directive]
//| #include <bit>
// [no-equivalent: #include of C++ standard library]
//| #endif
// [no-equivalent: preprocessor directive]
//|
//| template<typename T>
//| struct tr_popcnt
//| {
//|     static_assert(std::is_integral_v<T> != 0, "Can only popcnt integral types");
// [no-equivalent: static_assert]
//|
//|     static_assert(sizeof(T) <= sizeof(uint64_t), "Unsupported size");
// [no-equivalent: static_assert]
//|
//|     /* Needed regularly to avoid sign extension / get unsigned shift behavior.
//|      */
//|     using unsigned_T = typename std::make_unsigned_t<T>;
// [deviation: tr_popcount.002]
pub type tr_popcnt__unsigned_T<T> = <T as shim::CInt>::Unsigned;
//|
//|     /* Sanity tests. */
//|     static_assert(sizeof(unsigned_T) == sizeof(T), "Unsigned type somehow smaller than signed type");
// [no-equivalent: static_assert]
//|     static_assert(std::is_integral_v<unsigned_T> != 0, "Unsigned type somehow non integral");
// [no-equivalent: static_assert]
//|
//| #if defined(TR_HAVE_STD_POPCOUNT)
// [no-equivalent: preprocessor directive]
//|     /* If we have std::popcount just use that. */
//|     static constexpr unsigned count(T v)
//|     {
impl<T: shim::CInt> tr_popcnt<T> {
    pub fn count(v: T) -> u32 {
//|         auto const unsigned_v = static_cast<unsigned_T>(v);
        let unsigned_v: tr_popcnt__unsigned_T<T> = v.cast();
//|         return static_cast<unsigned>(std::popcount(unsigned_v));
        // [gap: stl std::popcount; generic count_ones needs a CInt method in the shim]
        // [deviation: tr_popcount.001]
        return shim::CInt::count_ones(unsigned_v);
//|     }
    }
}
//| #else
// [no-equivalent: preprocessor directive]
//|     /* Generic implementation. */
//|     static constexpr unsigned count(T v)
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|     {
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|         /* To avoid signed shifts. */
//|         auto unsigned_v = static_cast<unsigned_T>(v);
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|
//|         if constexpr (sizeof(T) <= sizeof(uint16_t))
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|         {
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             /* Use LUT for small sizes. In reality we only need half a
//|              * byte for each value if ever hit a case where perf is
//|              * limited by severe bottleneck on L1D this can be
//|              * optimized. */
//|             constexpr auto PopcntLut = std::array<uint8_t, 256>{
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|                 0, 1, 1, 2, 1, 2, 2, 3, 1, 2, 2, 3, 2, 3, 3, 4, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 1, 2, 2, 3, 2,
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|                 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3,
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|                 3, 4, 3, 4, 4, 5, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5,
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|                 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 1, 2, 2, 3, 2, 3, 3, 4, 2, 3, 3, 4, 3, 4, 4, 5, 2, 3, 3, 4,
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|                 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4,
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|                 5, 5, 6, 5, 6, 6, 7, 2, 3, 3, 4, 3, 4, 4, 5, 3, 4, 4, 5, 4, 5, 5, 6, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6,
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|                 6, 7, 3, 4, 4, 5, 4, 5, 5, 6, 4, 5, 5, 6, 5, 6, 6, 7, 4, 5, 5, 6, 5, 6, 6, 7, 5, 6, 6, 7, 6, 7, 7, 8
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             };
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             if constexpr (sizeof(T) == sizeof(uint8_t))
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             {
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|                 return PopcntLut[unsigned_v];
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             }
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             else
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             {
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|                 return PopcntLut[unsigned_v & 0xFF] + PopcntLut[unsigned_v >> 8];
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             }
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|         }
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|         else
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|         {
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             /* for larger sizes use implementation described here:
//|              * http://en.wikipedia.org/wiki/Hamming_weight#Efficient_implementation
//|              */
//|             constexpr auto M1 = static_cast<unsigned_T>(0x5555555555555555LL);
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             constexpr auto M2 = static_cast<unsigned_T>(0x3333333333333333LL);
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             constexpr auto M4 = static_cast<unsigned_T>(0x0F0F0F0F0F0F0F0FLL);
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             constexpr auto H01 = static_cast<unsigned_T>(0x0101010101010101LL);
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|
//|             unsigned_v = unsigned_v - ((unsigned_v >> 1) & M1);
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             unsigned_v = (unsigned_v & M2) + ((unsigned_v >> 2) & M2);
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             unsigned_v = (unsigned_v + (unsigned_v >> 4)) & M4;
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|
//|             unsigned_v = unsigned_v * H01;
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|             return unsigned_v >> (8 * sizeof(T) - 8);
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|         }
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//|     }
// [no-equivalent: inactive configuration (TR_HAVE_STD_POPCOUNT)]
//| #endif
// [no-equivalent: preprocessor directive]
//| };
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct tr_popcnt<T> {
    // [gap: empty class template; PhantomData keeps the type parameter used]
    _marker: std::marker::PhantomData<T>,
}
//|
//| #endif
// [no-equivalent: include guard]
