//! Hand-written replacement for the parts of RapidJSON that `variant-json.cc` uses
//! (RULEBOOK 5.3). Behaviour is a line-by-line port of the vendored library
//! (`upstream/third-party/rapidjson`), so error codes, error offsets, number
//! classification (`Int`/`Uint`/`Int64`/`Uint64`/`Double`) and writer output are
//! identical to the C++.
//!
//! Change of approach (reported): serde_json is NOT used. Its error offsets, number
//! classification and double formatting cannot reproduce RapidJSON (Grisu2 `dtoa`,
//! `StrtodNormalPrecision`, `AutoUTFInputStream` offset quirks), so the Reader, the
//! Writer and the PrettyWriter are direct ports and there is no dependency.
//!
//! API choices:
//! * Names keep rapidjson's spelling (`Null`, `Bool`, `StartObject`, `GetParseErrorCode`,
//!   `kParseErrorDocumentEmpty`, `GetParseError_En`, ...); `Reader::parse` is lower case as
//!   in RULEBOOK 5.3 (`Parse` is an alias).
//! * `(const Ch* str, SizeType len)` pairs are collapsed into one `&[u8]` (its length is
//!   `len`). A handler's `String`/`Key` therefore have the shape `(str: &[u8], copy: bool)`
//!   and `EndObject`/`EndArray` take the member count.
//! * The stream is explicit, as in `parse_json`: `MemoryStream::new(bytes)`,
//!   `AutoUTFInputStream::new(ms)`, then `Reader::parse(&mut eis, &mut handler, flags)`.
//!   `eis.Peek()` / `eis.Tell()` have rapidjson's exact (prefetching) semantics, so the
//!   `pos` computation of `parse_json` translates unchanged. `Peek()` returns `u32`.
//! * Output streams implement the `OutputStream` trait (`Put`, `Flush`); `Writer::new(&mut os)`.
//!   `Writer::String`/`Key` take the byte slice; `EndObject`/`EndArray` take no argument.
//!   Every method returns `bool` like rapidjson (false only for NaN/Inf doubles, which
//!   write nothing but still emit the separator, as rapidjson does).
//! * Only `ParseFlags::Default` and `ParseFlags::StopWhenDone` are implemented (the only
//!   flags upstream uses). The writer has the default flags (no NaN/Inf output, no
//!   encoding validation: bytes >= 0x80 are copied verbatim).
//! * Parser nesting is recursive like rapidjson's non-iterative parser; a handler that
//!   returns false from StartObject/StartArray (upstream does at depth 64) bounds it.

#![allow(nonstandard_style)]

//@ upstream: third-party/rapidjson/include/rapidjson/rapidjson.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_RAPIDJSON_H_
//| #define RAPIDJSON_RAPIDJSON_H_
//|
//| /*!\file rapidjson.h
//|     \brief common definitions and configuration
//|
//|     \see RAPIDJSON_CONFIG
//|  */
//|
//| /*! \defgroup RAPIDJSON_CONFIG RapidJSON configuration
//|     \brief Configuration macros for library features
//|
//|     Some RapidJSON features are configurable to adapt the library to a wide
//|     variety of platforms, environments and usage scenarios.  Most of the
//|     features can be configured in terms of overridden or predefined
//|     preprocessor macros at compile-time.
//|
//|     Some additional customization is available in the \ref RAPIDJSON_ERRORS APIs.
//|
//|     \note These macros should be given on the compiler command-line
//|           (where applicable)  to avoid inconsistent values when compiling
//|           different translation units of a single application.
//|  */
//|
//| #include <cstdlib>  // malloc(), realloc(), free(), size_t
//| #include <cstring>  // memset(), memcpy(), memmove(), memcmp()
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_VERSION_STRING
//| //
//| // ALWAYS synchronize the following 3 macros with corresponding variables in /CMakeLists.txt.
//| //
//|
//| //!@cond RAPIDJSON_HIDDEN_FROM_DOXYGEN
//| // token stringification
//| #define RAPIDJSON_STRINGIFY(x) RAPIDJSON_DO_STRINGIFY(x)
//| #define RAPIDJSON_DO_STRINGIFY(x) #x
//|
//| // token concatenation
//| #define RAPIDJSON_JOIN(X, Y) RAPIDJSON_DO_JOIN(X, Y)
//| #define RAPIDJSON_DO_JOIN(X, Y) RAPIDJSON_DO_JOIN2(X, Y)
//| #define RAPIDJSON_DO_JOIN2(X, Y) X##Y
//| //!@endcond
//|
//| /*! \def RAPIDJSON_MAJOR_VERSION
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief Major version of RapidJSON in integer.
//| */
//| /*! \def RAPIDJSON_MINOR_VERSION
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief Minor version of RapidJSON in integer.
//| */
//| /*! \def RAPIDJSON_PATCH_VERSION
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief Patch version of RapidJSON in integer.
//| */
//| /*! \def RAPIDJSON_VERSION_STRING
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief Version of RapidJSON in "<major>.<minor>.<patch>" string format.
//| */
//| #define RAPIDJSON_MAJOR_VERSION 1
//| #define RAPIDJSON_MINOR_VERSION 1
//| #define RAPIDJSON_PATCH_VERSION 0
//| #define RAPIDJSON_VERSION_STRING \
//|     RAPIDJSON_STRINGIFY(RAPIDJSON_MAJOR_VERSION.RAPIDJSON_MINOR_VERSION.RAPIDJSON_PATCH_VERSION)
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_NAMESPACE_(BEGIN|END)
//| /*! \def RAPIDJSON_NAMESPACE
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief   provide custom rapidjson namespace
//|
//|     In order to avoid symbol clashes and/or "One Definition Rule" errors
//|     between multiple inclusions of (different versions of) RapidJSON in
//|     a single binary, users can customize the name of the main RapidJSON
//|     namespace.
//|
//|     In case of a single nesting level, defining \c RAPIDJSON_NAMESPACE
//|     to a custom name (e.g. \c MyRapidJSON) is sufficient.  If multiple
//|     levels are needed, both \ref RAPIDJSON_NAMESPACE_BEGIN and \ref
//|     RAPIDJSON_NAMESPACE_END need to be defined as well:
//|
//|     \code
//|     // in some .cpp file
//|     #define RAPIDJSON_NAMESPACE my::rapidjson
//|     #define RAPIDJSON_NAMESPACE_BEGIN namespace my { namespace rapidjson {
//|     #define RAPIDJSON_NAMESPACE_END   } }
//|     #include "rapidjson/..."
//|     \endcode
//|
//|     \see rapidjson
//|  */
//| /*! \def RAPIDJSON_NAMESPACE_BEGIN
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief   provide custom rapidjson namespace (opening expression)
//|     \see RAPIDJSON_NAMESPACE
//| */
//| /*! \def RAPIDJSON_NAMESPACE_END
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief   provide custom rapidjson namespace (closing expression)
//|     \see RAPIDJSON_NAMESPACE
//| */
//| #ifndef RAPIDJSON_NAMESPACE
//| #define RAPIDJSON_NAMESPACE rapidjson
//| #endif
//| #ifndef RAPIDJSON_NAMESPACE_BEGIN
//| #define RAPIDJSON_NAMESPACE_BEGIN namespace RAPIDJSON_NAMESPACE {
//| #endif
//| #ifndef RAPIDJSON_NAMESPACE_END
//| #define RAPIDJSON_NAMESPACE_END }
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // __cplusplus macro
//|
//| //!@cond RAPIDJSON_HIDDEN_FROM_DOXYGEN
//|
//| #if defined(_MSC_VER)
//| #define RAPIDJSON_CPLUSPLUS _MSVC_LANG
//| #else
//| #define RAPIDJSON_CPLUSPLUS __cplusplus
//| #endif
//|
//| //!@endcond
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_HAS_STDSTRING
//|
//| #ifndef RAPIDJSON_HAS_STDSTRING
//| #ifdef RAPIDJSON_DOXYGEN_RUNNING
//| #define RAPIDJSON_HAS_STDSTRING 1 // force generation of documentation
//| #else
//| #define RAPIDJSON_HAS_STDSTRING 0 // no std::string support by default
//| #endif
//| /*! \def RAPIDJSON_HAS_STDSTRING
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief Enable RapidJSON support for \c std::string
//|
//|     By defining this preprocessor symbol to \c 1, several convenience functions for using
//|     \ref rapidjson::GenericValue with \c std::string are enabled, especially
//|     for construction and comparison.
//|
//|     \hideinitializer
//| */
//| #endif // !defined(RAPIDJSON_HAS_STDSTRING)
//|
//| #if RAPIDJSON_HAS_STDSTRING
//| #include <string>
//| #endif // RAPIDJSON_HAS_STDSTRING
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_USE_MEMBERSMAP
//|
//| /*! \def RAPIDJSON_USE_MEMBERSMAP
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief Enable RapidJSON support for object members handling in a \c std::multimap
//|
//|     By defining this preprocessor symbol to \c 1, \ref rapidjson::GenericValue object
//|     members are stored in a \c std::multimap for faster lookup and deletion times, a
//|     trade off with a slightly slower insertion time and a small object allocat(or)ed
//|     memory overhead.
//|
//|     \hideinitializer
//| */
//| #ifndef RAPIDJSON_USE_MEMBERSMAP
//| #define RAPIDJSON_USE_MEMBERSMAP 0 // not by default
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_NO_INT64DEFINE
//|
//| /*! \def RAPIDJSON_NO_INT64DEFINE
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief Use external 64-bit integer types.
//|
//|     RapidJSON requires the 64-bit integer types \c int64_t and  \c uint64_t types
//|     to be available at global scope.
//|
//|     If users have their own definition, define RAPIDJSON_NO_INT64DEFINE to
//|     prevent RapidJSON from defining its own types.
//| */
//| #ifndef RAPIDJSON_NO_INT64DEFINE
//| //!@cond RAPIDJSON_HIDDEN_FROM_DOXYGEN
//| #if defined(_MSC_VER) && (_MSC_VER < 1800) // Visual Studio 2013
//| #include "msinttypes/stdint.h"
//| #include "msinttypes/inttypes.h"
//| #else
//| // Other compilers should have this.
//| #include <stdint.h>
//| #include <inttypes.h>
//| #endif
//| //!@endcond
//| #ifdef RAPIDJSON_DOXYGEN_RUNNING
//| #define RAPIDJSON_NO_INT64DEFINE
//| #endif
//| #endif // RAPIDJSON_NO_INT64TYPEDEF
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_FORCEINLINE
//|
//| #ifndef RAPIDJSON_FORCEINLINE
//| //!@cond RAPIDJSON_HIDDEN_FROM_DOXYGEN
//| #if defined(_MSC_VER) && defined(NDEBUG)
//| #define RAPIDJSON_FORCEINLINE __forceinline
//| #elif defined(__GNUC__) && __GNUC__ >= 4 && defined(NDEBUG)
//| #define RAPIDJSON_FORCEINLINE __attribute__((always_inline))
//| #else
//| #define RAPIDJSON_FORCEINLINE
//| #endif
//| //!@endcond
//| #endif // RAPIDJSON_FORCEINLINE
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_ENDIAN
//| #define RAPIDJSON_LITTLEENDIAN  0   //!< Little endian machine
//| #define RAPIDJSON_BIGENDIAN     1   //!< Big endian machine
//|
//| //! Endianness of the machine.
//| /*!
//|     \def RAPIDJSON_ENDIAN
//|     \ingroup RAPIDJSON_CONFIG
//|
//|     GCC 4.6 provided macro for detecting endianness of the target machine. But other
//|     compilers may not have this. User can define RAPIDJSON_ENDIAN to either
//|     \ref RAPIDJSON_LITTLEENDIAN or \ref RAPIDJSON_BIGENDIAN.
//|
//|     Default detection implemented with reference to
//|     \li https://gcc.gnu.org/onlinedocs/gcc-4.6.0/cpp/Common-Predefined-Macros.html
//|     \li http://www.boost.org/doc/libs/1_42_0/boost/detail/endian.hpp
//| */
//| #ifndef RAPIDJSON_ENDIAN
//| // Detect with GCC 4.6's macro
//| #  ifdef __BYTE_ORDER__
//| #    if __BYTE_ORDER__ == __ORDER_LITTLE_ENDIAN__
//| #      define RAPIDJSON_ENDIAN RAPIDJSON_LITTLEENDIAN
//| #    elif __BYTE_ORDER__ == __ORDER_BIG_ENDIAN__
//| #      define RAPIDJSON_ENDIAN RAPIDJSON_BIGENDIAN
//| #    else
//| #      error Unknown machine endianness detected. User needs to define RAPIDJSON_ENDIAN.
//| #    endif // __BYTE_ORDER__
//| // Detect with GLIBC's endian.h
//| #  elif defined(__GLIBC__)
//| #    include <endian.h>
//| #    if (__BYTE_ORDER == __LITTLE_ENDIAN)
//| #      define RAPIDJSON_ENDIAN RAPIDJSON_LITTLEENDIAN
//| #    elif (__BYTE_ORDER == __BIG_ENDIAN)
//| #      define RAPIDJSON_ENDIAN RAPIDJSON_BIGENDIAN
//| #    else
//| #      error Unknown machine endianness detected. User needs to define RAPIDJSON_ENDIAN.
//| #   endif // __GLIBC__
//| // Detect with _LITTLE_ENDIAN and _BIG_ENDIAN macro
//| #  elif defined(_LITTLE_ENDIAN) && !defined(_BIG_ENDIAN)
//| #    define RAPIDJSON_ENDIAN RAPIDJSON_LITTLEENDIAN
//| #  elif defined(_BIG_ENDIAN) && !defined(_LITTLE_ENDIAN)
//| #    define RAPIDJSON_ENDIAN RAPIDJSON_BIGENDIAN
//| // Detect with architecture macros
//| #  elif defined(__sparc) || defined(__sparc__) || defined(_POWER) || defined(__powerpc__) || defined(__ppc__) || defined(__ppc64__) || defined(__hpux) || defined(__hppa) || defined(_MIPSEB) || defined(_POWER) || defined(__s390__)
//| #    define RAPIDJSON_ENDIAN RAPIDJSON_BIGENDIAN
//| #  elif defined(__i386__) || defined(__alpha__) || defined(__ia64) || defined(__ia64__) || defined(_M_IX86) || defined(_M_IA64) || defined(_M_ALPHA) || defined(__amd64) || defined(__amd64__) || defined(_M_AMD64) || defined(__x86_64) || defined(__x86_64__) || defined(_M_X64) || defined(__bfin__)
//| #    define RAPIDJSON_ENDIAN RAPIDJSON_LITTLEENDIAN
//| #  elif defined(_MSC_VER) && (defined(_M_ARM) || defined(_M_ARM64))
//| #    define RAPIDJSON_ENDIAN RAPIDJSON_LITTLEENDIAN
//| #  elif defined(RAPIDJSON_DOXYGEN_RUNNING)
//| #    define RAPIDJSON_ENDIAN
//| #  else
//| #    error Unknown machine endianness detected. User needs to define RAPIDJSON_ENDIAN.
//| #  endif
//| #endif // RAPIDJSON_ENDIAN
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_64BIT
//|
//| //! Whether using 64-bit architecture
//| #ifndef RAPIDJSON_64BIT
//| #if defined(__LP64__) || (defined(__x86_64__) && defined(__ILP32__)) || defined(_WIN64) || defined(__EMSCRIPTEN__)
//| #define RAPIDJSON_64BIT 1
//| #else
//| #define RAPIDJSON_64BIT 0
//| #endif
//| #endif // RAPIDJSON_64BIT
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_ALIGN
//|
//| //! Data alignment of the machine.
//| /*! \ingroup RAPIDJSON_CONFIG
//|     \param x pointer to align
//|
//|     Some machines require strict data alignment. The default is 8 bytes.
//|     User can customize by defining the RAPIDJSON_ALIGN function macro.
//| */
//| #ifndef RAPIDJSON_ALIGN
//| #define RAPIDJSON_ALIGN(x) (((x) + static_cast<size_t>(7u)) & ~static_cast<size_t>(7u))
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_UINT64_C2
//|
//| //! Construct a 64-bit literal by a pair of 32-bit integer.
//| /*!
//|     64-bit literal with or without ULL suffix is prone to compiler warnings.
//|     UINT64_C() is C macro which cause compilation problems.
//|     Use this macro to define 64-bit constants by a pair of 32-bit integer.
//| */
//| #ifndef RAPIDJSON_UINT64_C2
//| #define RAPIDJSON_UINT64_C2(high32, low32) ((static_cast<uint64_t>(high32) << 32) | static_cast<uint64_t>(low32))
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_48BITPOINTER_OPTIMIZATION
//|
//| //! Use only lower 48-bit address for some pointers.
//| /*!
//|     \ingroup RAPIDJSON_CONFIG
//|
//|     This optimization uses the fact that current X86-64 architecture only implement lower 48-bit virtual address.
//|     The higher 16-bit can be used for storing other data.
//|     \c GenericValue uses this optimization to reduce its size form 24 bytes to 16 bytes in 64-bit architecture.
//| */
//| #ifndef RAPIDJSON_48BITPOINTER_OPTIMIZATION
//| #if defined(__amd64__) || defined(__amd64) || defined(__x86_64__) || defined(__x86_64) || defined(_M_X64) || defined(_M_AMD64)
//| #define RAPIDJSON_48BITPOINTER_OPTIMIZATION 1
//| #else
//| #define RAPIDJSON_48BITPOINTER_OPTIMIZATION 0
//| #endif
//| #endif // RAPIDJSON_48BITPOINTER_OPTIMIZATION
//|
//| #if RAPIDJSON_48BITPOINTER_OPTIMIZATION == 1
//| #if RAPIDJSON_64BIT != 1
//| #error RAPIDJSON_48BITPOINTER_OPTIMIZATION can only be set to 1 when RAPIDJSON_64BIT=1
//| #endif
//| #define RAPIDJSON_SETPOINTER(type, p, x) (p = reinterpret_cast<type *>((reinterpret_cast<uintptr_t>(p) & static_cast<uintptr_t>(RAPIDJSON_UINT64_C2(0xFFFF0000, 0x00000000))) | reinterpret_cast<uintptr_t>(reinterpret_cast<const void*>(x))))
//| #define RAPIDJSON_GETPOINTER(type, p) (reinterpret_cast<type *>(reinterpret_cast<uintptr_t>(p) & static_cast<uintptr_t>(RAPIDJSON_UINT64_C2(0x0000FFFF, 0xFFFFFFFF))))
//| #else
//| #define RAPIDJSON_SETPOINTER(type, p, x) (p = (x))
//| #define RAPIDJSON_GETPOINTER(type, p) (p)
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_SSE2/RAPIDJSON_SSE42/RAPIDJSON_NEON/RAPIDJSON_SIMD
//|
//| /*! \def RAPIDJSON_SIMD
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief Enable SSE2/SSE4.2/Neon optimization.
//|
//|     RapidJSON supports optimized implementations for some parsing operations
//|     based on the SSE2, SSE4.2 or NEon SIMD extensions on modern Intel
//|     or ARM compatible processors.
//|
//|     To enable these optimizations, three different symbols can be defined;
//|     \code
//|     // Enable SSE2 optimization.
//|     #define RAPIDJSON_SSE2
//|
//|     // Enable SSE4.2 optimization.
//|     #define RAPIDJSON_SSE42
//|     \endcode
//|
//|     // Enable ARM Neon optimization.
//|     #define RAPIDJSON_NEON
//|     \endcode
//|
//|     \c RAPIDJSON_SSE42 takes precedence over SSE2, if both are defined.
//|
//|     If any of these symbols is defined, RapidJSON defines the macro
//|     \c RAPIDJSON_SIMD to indicate the availability of the optimized code.
//| */
//| #if defined(RAPIDJSON_SSE2) || defined(RAPIDJSON_SSE42) \
//|     || defined(RAPIDJSON_NEON) || defined(RAPIDJSON_DOXYGEN_RUNNING)
//| #define RAPIDJSON_SIMD
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_NO_SIZETYPEDEFINE
//|
//| #ifndef RAPIDJSON_NO_SIZETYPEDEFINE
//| /*! \def RAPIDJSON_NO_SIZETYPEDEFINE
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief User-provided \c SizeType definition.
//|
//|     In order to avoid using 32-bit size types for indexing strings and arrays,
//|     define this preprocessor symbol and provide the type rapidjson::SizeType
//|     before including RapidJSON:
//|     \code
//|     #define RAPIDJSON_NO_SIZETYPEDEFINE
//|     namespace rapidjson { typedef ::std::size_t SizeType; }
//|     #include "rapidjson/..."
//|     \endcode
//|
//|     \see rapidjson::SizeType
//| */
//| #ifdef RAPIDJSON_DOXYGEN_RUNNING
//| #define RAPIDJSON_NO_SIZETYPEDEFINE
//| #endif
//| RAPIDJSON_NAMESPACE_BEGIN
//| //! Size type (for string lengths, array sizes, etc.)
//| /*! RapidJSON uses 32-bit array/string indices even on 64-bit platforms,
//|     instead of using \c size_t. Users may override the SizeType by defining
//|     \ref RAPIDJSON_NO_SIZETYPEDEFINE.
//| */
// [no-equivalent: licence, include guards, platform and compiler macros, assertion, SIMD and library configuration: not ported (Rust needs none)]
//| typedef unsigned SizeType;
pub type SizeType = u32;
//| RAPIDJSON_NAMESPACE_END
//| #endif
//|
//| // always import std::size_t to rapidjson namespace
//| RAPIDJSON_NAMESPACE_BEGIN
//| using std::size_t;
//| RAPIDJSON_NAMESPACE_END
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_ASSERT
//|
//| //! Assertion.
//| /*! \ingroup RAPIDJSON_CONFIG
//|     By default, rapidjson uses C \c assert() for internal assertions.
//|     User can override it by defining RAPIDJSON_ASSERT(x) macro.
//|
//|     \note Parsing errors are handled and can be customized by the
//|           \ref RAPIDJSON_ERRORS APIs.
//| */
//| #ifndef RAPIDJSON_ASSERT
//| #include <cassert>
//| #define RAPIDJSON_ASSERT(x) assert(x)
//| #endif // RAPIDJSON_ASSERT
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_STATIC_ASSERT
//|
//| // Prefer C++11 static_assert, if available
//| #ifndef RAPIDJSON_STATIC_ASSERT
//| #if RAPIDJSON_CPLUSPLUS >= 201103L || ( defined(_MSC_VER) && _MSC_VER >= 1800 )
//| #define RAPIDJSON_STATIC_ASSERT(x) \
//|    static_assert(x, RAPIDJSON_STRINGIFY(x))
//| #endif // C++11
//| #endif // RAPIDJSON_STATIC_ASSERT
//|
//| // Adopt C++03 implementation from boost
//| #ifndef RAPIDJSON_STATIC_ASSERT
//| #ifndef __clang__
//| //!@cond RAPIDJSON_HIDDEN_FROM_DOXYGEN
//| #endif
//| RAPIDJSON_NAMESPACE_BEGIN
//| template <bool x> struct STATIC_ASSERTION_FAILURE;
//| template <> struct STATIC_ASSERTION_FAILURE<true> { enum { value = 1 }; };
//| template <size_t x> struct StaticAssertTest {};
//| RAPIDJSON_NAMESPACE_END
//|
//| #if defined(__GNUC__) || defined(__clang__)
//| #define RAPIDJSON_STATIC_ASSERT_UNUSED_ATTRIBUTE __attribute__((unused))
//| #else
//| #define RAPIDJSON_STATIC_ASSERT_UNUSED_ATTRIBUTE
//| #endif
//| #ifndef __clang__
//| //!@endcond
//| #endif
//|
//| /*! \def RAPIDJSON_STATIC_ASSERT
//|     \brief (Internal) macro to check for conditions at compile-time
//|     \param x compile-time condition
//|     \hideinitializer
//|  */
//| #define RAPIDJSON_STATIC_ASSERT(x) \
//|     typedef ::RAPIDJSON_NAMESPACE::StaticAssertTest< \
//|       sizeof(::RAPIDJSON_NAMESPACE::STATIC_ASSERTION_FAILURE<bool(x) >)> \
//|     RAPIDJSON_JOIN(StaticAssertTypedef, __LINE__) RAPIDJSON_STATIC_ASSERT_UNUSED_ATTRIBUTE
//| #endif // RAPIDJSON_STATIC_ASSERT
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_LIKELY, RAPIDJSON_UNLIKELY
//|
//| //! Compiler branching hint for expression with high probability to be true.
//| /*!
//|     \ingroup RAPIDJSON_CONFIG
//|     \param x Boolean expression likely to be true.
//| */
//| #ifndef RAPIDJSON_LIKELY
//| #if defined(__GNUC__) || defined(__clang__)
//| #define RAPIDJSON_LIKELY(x) __builtin_expect(!!(x), 1)
//| #else
//| #define RAPIDJSON_LIKELY(x) (x)
//| #endif
//| #endif
//|
//| //! Compiler branching hint for expression with low probability to be true.
//| /*!
//|     \ingroup RAPIDJSON_CONFIG
//|     \param x Boolean expression unlikely to be true.
//| */
//| #ifndef RAPIDJSON_UNLIKELY
//| #if defined(__GNUC__) || defined(__clang__)
//| #define RAPIDJSON_UNLIKELY(x) __builtin_expect(!!(x), 0)
//| #else
//| #define RAPIDJSON_UNLIKELY(x) (x)
//| #endif
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // Helpers
//|
//| //!@cond RAPIDJSON_HIDDEN_FROM_DOXYGEN
//|
//| #define RAPIDJSON_MULTILINEMACRO_BEGIN do {
//| #define RAPIDJSON_MULTILINEMACRO_END \
//| } while((void)0, 0)
//|
//| // adopted from Boost
//| #define RAPIDJSON_VERSION_CODE(x,y,z) \
//|   (((x)*100000) + ((y)*100) + (z))
//|
//| #if defined(__has_builtin)
//| #define RAPIDJSON_HAS_BUILTIN(x) __has_builtin(x)
//| #else
//| #define RAPIDJSON_HAS_BUILTIN(x) 0
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_DIAG_PUSH/POP, RAPIDJSON_DIAG_OFF
//|
//| #if defined(__GNUC__)
//| #define RAPIDJSON_GNUC \
//|     RAPIDJSON_VERSION_CODE(__GNUC__,__GNUC_MINOR__,__GNUC_PATCHLEVEL__)
//| #endif
//|
//| #if defined(__clang__) || (defined(RAPIDJSON_GNUC) && RAPIDJSON_GNUC >= RAPIDJSON_VERSION_CODE(4,2,0))
//|
//| #define RAPIDJSON_PRAGMA(x) _Pragma(RAPIDJSON_STRINGIFY(x))
//| #define RAPIDJSON_DIAG_PRAGMA(x) RAPIDJSON_PRAGMA(GCC diagnostic x)
//| #define RAPIDJSON_DIAG_OFF(x) \
//|     RAPIDJSON_DIAG_PRAGMA(ignored RAPIDJSON_STRINGIFY(RAPIDJSON_JOIN(-W,x)))
//|
//| // push/pop support in Clang and GCC>=4.6
//| #if defined(__clang__) || (defined(RAPIDJSON_GNUC) && RAPIDJSON_GNUC >= RAPIDJSON_VERSION_CODE(4,6,0))
//| #define RAPIDJSON_DIAG_PUSH RAPIDJSON_DIAG_PRAGMA(push)
//| #define RAPIDJSON_DIAG_POP  RAPIDJSON_DIAG_PRAGMA(pop)
//| #else // GCC >= 4.2, < 4.6
//| #define RAPIDJSON_DIAG_PUSH /* ignored */
//| #define RAPIDJSON_DIAG_POP /* ignored */
//| #endif
//|
//| #elif defined(_MSC_VER)
//|
//| // pragma (MSVC specific)
//| #define RAPIDJSON_PRAGMA(x) __pragma(x)
//| #define RAPIDJSON_DIAG_PRAGMA(x) RAPIDJSON_PRAGMA(warning(x))
//|
//| #define RAPIDJSON_DIAG_OFF(x) RAPIDJSON_DIAG_PRAGMA(disable: x)
//| #define RAPIDJSON_DIAG_PUSH RAPIDJSON_DIAG_PRAGMA(push)
//| #define RAPIDJSON_DIAG_POP  RAPIDJSON_DIAG_PRAGMA(pop)
//|
//| #else
//|
//| #define RAPIDJSON_DIAG_OFF(x) /* ignored */
//| #define RAPIDJSON_DIAG_PUSH   /* ignored */
//| #define RAPIDJSON_DIAG_POP    /* ignored */
//|
//| #endif // RAPIDJSON_DIAG_*
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // C++11 features
//|
//| #ifndef RAPIDJSON_HAS_CXX11
//| #define RAPIDJSON_HAS_CXX11 (RAPIDJSON_CPLUSPLUS >= 201103L)
//| #endif
//|
//| #ifndef RAPIDJSON_HAS_CXX11_RVALUE_REFS
//| #if RAPIDJSON_HAS_CXX11
//| #define RAPIDJSON_HAS_CXX11_RVALUE_REFS 1
//| #elif defined(__clang__)
//| #if __has_feature(cxx_rvalue_references) && \
//|     (defined(_MSC_VER) || defined(_LIBCPP_VERSION) || defined(__GLIBCXX__) && __GLIBCXX__ >= 20080306)
//| #define RAPIDJSON_HAS_CXX11_RVALUE_REFS 1
//| #else
//| #define RAPIDJSON_HAS_CXX11_RVALUE_REFS 0
//| #endif
//| #elif (defined(RAPIDJSON_GNUC) && (RAPIDJSON_GNUC >= RAPIDJSON_VERSION_CODE(4,3,0)) && defined(__GXX_EXPERIMENTAL_CXX0X__)) || \
//|       (defined(_MSC_VER) && _MSC_VER >= 1600) || \
//|       (defined(__SUNPRO_CC) && __SUNPRO_CC >= 0x5140 && defined(__GXX_EXPERIMENTAL_CXX0X__))
//|
//| #define RAPIDJSON_HAS_CXX11_RVALUE_REFS 1
//| #else
//| #define RAPIDJSON_HAS_CXX11_RVALUE_REFS 0
//| #endif
//| #endif // RAPIDJSON_HAS_CXX11_RVALUE_REFS
//|
//| #if RAPIDJSON_HAS_CXX11_RVALUE_REFS
//| #include <utility> // std::move
//| #endif
//|
//| #ifndef RAPIDJSON_HAS_CXX11_NOEXCEPT
//| #if RAPIDJSON_HAS_CXX11
//| #define RAPIDJSON_HAS_CXX11_NOEXCEPT 1
//| #elif defined(__clang__)
//| #define RAPIDJSON_HAS_CXX11_NOEXCEPT __has_feature(cxx_noexcept)
//| #elif (defined(RAPIDJSON_GNUC) && (RAPIDJSON_GNUC >= RAPIDJSON_VERSION_CODE(4,6,0)) && defined(__GXX_EXPERIMENTAL_CXX0X__)) || \
//|     (defined(_MSC_VER) && _MSC_VER >= 1900) || \
//|     (defined(__SUNPRO_CC) && __SUNPRO_CC >= 0x5140 && defined(__GXX_EXPERIMENTAL_CXX0X__))
//| #define RAPIDJSON_HAS_CXX11_NOEXCEPT 1
//| #else
//| #define RAPIDJSON_HAS_CXX11_NOEXCEPT 0
//| #endif
//| #endif
//| #ifndef RAPIDJSON_NOEXCEPT
//| #if RAPIDJSON_HAS_CXX11_NOEXCEPT
//| #define RAPIDJSON_NOEXCEPT noexcept
//| #else
//| #define RAPIDJSON_NOEXCEPT throw()
//| #endif // RAPIDJSON_HAS_CXX11_NOEXCEPT
//| #endif
//|
//| // no automatic detection, yet
//| #ifndef RAPIDJSON_HAS_CXX11_TYPETRAITS
//| #if (defined(_MSC_VER) && _MSC_VER >= 1700)
//| #define RAPIDJSON_HAS_CXX11_TYPETRAITS 1
//| #else
//| #define RAPIDJSON_HAS_CXX11_TYPETRAITS 0
//| #endif
//| #endif
//|
//| #ifndef RAPIDJSON_HAS_CXX11_RANGE_FOR
//| #if defined(__clang__)
//| #define RAPIDJSON_HAS_CXX11_RANGE_FOR __has_feature(cxx_range_for)
//| #elif (defined(RAPIDJSON_GNUC) && (RAPIDJSON_GNUC >= RAPIDJSON_VERSION_CODE(4,6,0)) && defined(__GXX_EXPERIMENTAL_CXX0X__)) || \
//|       (defined(_MSC_VER) && _MSC_VER >= 1700) || \
//|       (defined(__SUNPRO_CC) && __SUNPRO_CC >= 0x5140 && defined(__GXX_EXPERIMENTAL_CXX0X__))
//| #define RAPIDJSON_HAS_CXX11_RANGE_FOR 1
//| #else
//| #define RAPIDJSON_HAS_CXX11_RANGE_FOR 0
//| #endif
//| #endif // RAPIDJSON_HAS_CXX11_RANGE_FOR
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // C++17 features
//|
//| #ifndef RAPIDJSON_HAS_CXX17
//| #define RAPIDJSON_HAS_CXX17 (RAPIDJSON_CPLUSPLUS >= 201703L)
//| #endif
//|
//| #if RAPIDJSON_HAS_CXX17
//| # define RAPIDJSON_DELIBERATE_FALLTHROUGH [[fallthrough]]
//| #elif defined(__has_cpp_attribute)
//| # if __has_cpp_attribute(clang::fallthrough)
//| #  define RAPIDJSON_DELIBERATE_FALLTHROUGH [[clang::fallthrough]]
//| # elif __has_cpp_attribute(fallthrough)
//| #  define RAPIDJSON_DELIBERATE_FALLTHROUGH __attribute__((fallthrough))
//| # else
//| #  define RAPIDJSON_DELIBERATE_FALLTHROUGH
//| # endif
//| #else
//| # define RAPIDJSON_DELIBERATE_FALLTHROUGH
//| #endif
//|
//| //!@endcond
//|
//| //! Assertion (in non-throwing contexts).
//|  /*! \ingroup RAPIDJSON_CONFIG
//|     Some functions provide a \c noexcept guarantee, if the compiler supports it.
//|     In these cases, the \ref RAPIDJSON_ASSERT macro cannot be overridden to
//|     throw an exception.  This macro adds a separate customization point for
//|     such cases.
//|
//|     Defaults to C \c assert() (as \ref RAPIDJSON_ASSERT), if \c noexcept is
//|     supported, and to \ref RAPIDJSON_ASSERT otherwise.
//|  */
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_NOEXCEPT_ASSERT
//|
//| #ifndef RAPIDJSON_NOEXCEPT_ASSERT
//| #ifdef RAPIDJSON_ASSERT_THROWS
//| #include <cassert>
//| #define RAPIDJSON_NOEXCEPT_ASSERT(x) assert(x)
//| #else
//| #define RAPIDJSON_NOEXCEPT_ASSERT(x) RAPIDJSON_ASSERT(x)
//| #endif // RAPIDJSON_ASSERT_THROWS
//| #endif // RAPIDJSON_NOEXCEPT_ASSERT
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // malloc/realloc/free
//|
//| #ifndef RAPIDJSON_MALLOC
//| ///! customization point for global \c malloc
//| #define RAPIDJSON_MALLOC(size) std::malloc(size)
//| #endif
//| #ifndef RAPIDJSON_REALLOC
//| ///! customization point for global \c realloc
//| #define RAPIDJSON_REALLOC(ptr, new_size) std::realloc(ptr, new_size)
//| #endif
//| #ifndef RAPIDJSON_FREE
//| ///! customization point for global \c free
//| #define RAPIDJSON_FREE(ptr) std::free(ptr)
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // new/delete
//|
//| #ifndef RAPIDJSON_NEW
//| ///! customization point for global \c new
//| #define RAPIDJSON_NEW(TypeName) new TypeName
//| #endif
//| #ifndef RAPIDJSON_DELETE
//| ///! customization point for global \c delete
//| #define RAPIDJSON_DELETE(x) delete x
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // Type
//|
//| /*! \namespace rapidjson
//|     \brief main RapidJSON namespace
//|     \see RAPIDJSON_NAMESPACE
//| */
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| //! Type of JSON value
//| enum Type {
//|     kNullType = 0,      //!< null
//|     kFalseType = 1,     //!< false
//|     kTrueType = 2,      //!< true
//|     kObjectType = 3,    //!< object
//|     kArrayType = 4,     //!< array
//|     kStringType = 5,    //!< string
//|     kNumberType = 6     //!< number
//| };
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #endif // RAPIDJSON_RAPIDJSON_H_
// [no-equivalent: rest of rapidjson.h: Allocator/Stream/Handler concept doc, type-trait macros, UNLIKELY, helpers; not ported]
//@ upstream: third-party/rapidjson/include/rapidjson/error/error.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_ERROR_ERROR_H_
//| #define RAPIDJSON_ERROR_ERROR_H_
//|
//| #include "../rapidjson.h"
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(padded)
//| #endif
//|
//| /*! \file error.h */
//|
//| /*! \defgroup RAPIDJSON_ERRORS RapidJSON error handling */
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_ERROR_CHARTYPE
//|
//| //! Character type of error messages.
//| /*! \ingroup RAPIDJSON_ERRORS
//|     The default character type is \c char.
//|     On Windows, user can define this macro as \c TCHAR for supporting both
//|     unicode/non-unicode settings.
//| */
//| #ifndef RAPIDJSON_ERROR_CHARTYPE
//| #define RAPIDJSON_ERROR_CHARTYPE char
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // RAPIDJSON_ERROR_STRING
//|
//| //! Macro for converting string literal to \ref RAPIDJSON_ERROR_CHARTYPE[].
//| /*! \ingroup RAPIDJSON_ERRORS
//|     By default this conversion macro does nothing.
//|     On Windows, user can define this macro as \c _T(x) for supporting both
//|     unicode/non-unicode settings.
//| */
//| #ifndef RAPIDJSON_ERROR_STRING
//| #define RAPIDJSON_ERROR_STRING(x) x
//| #endif
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // ParseErrorCode
//|
//| //! Error code of parsing.
//| /*! \ingroup RAPIDJSON_ERRORS
//|     \see GenericReader::Parse, GenericReader::GetParseErrorCode
//| */
// [no-equivalent: licence, include guards, includes, doc comment]
//| enum ParseErrorCode {
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ParseErrorCode {
    //|     kParseErrorNone = 0,                        //!< No error.
    kParseErrorNone = 0,
    //|
    //|     kParseErrorDocumentEmpty,                   //!< The document is empty.
    kParseErrorDocumentEmpty,
    //|     kParseErrorDocumentRootNotSingular,         //!< The document root must not follow by other values.
    kParseErrorDocumentRootNotSingular,
    //|
    //|     kParseErrorValueInvalid,                    //!< Invalid value.
    kParseErrorValueInvalid,
    //|
    //|     kParseErrorObjectMissName,                  //!< Missing a name for object member.
    kParseErrorObjectMissName,
    //|     kParseErrorObjectMissColon,                 //!< Missing a colon after a name of object member.
    kParseErrorObjectMissColon,
    //|     kParseErrorObjectMissCommaOrCurlyBracket,   //!< Missing a comma or '}' after an object member.
    kParseErrorObjectMissCommaOrCurlyBracket,
    //|
    //|     kParseErrorArrayMissCommaOrSquareBracket,   //!< Missing a comma or ']' after an array element.
    kParseErrorArrayMissCommaOrSquareBracket,
    //|
    //|     kParseErrorStringUnicodeEscapeInvalidHex,   //!< Incorrect hex digit after \\u escape in string.
    kParseErrorStringUnicodeEscapeInvalidHex,
    //|     kParseErrorStringUnicodeSurrogateInvalid,   //!< The surrogate pair in string is invalid.
    kParseErrorStringUnicodeSurrogateInvalid,
    //|     kParseErrorStringEscapeInvalid,             //!< Invalid escape character in string.
    kParseErrorStringEscapeInvalid,
    //|     kParseErrorStringMissQuotationMark,         //!< Missing a closing quotation mark in string.
    kParseErrorStringMissQuotationMark,
    //|     kParseErrorStringInvalidEncoding,           //!< Invalid encoding in string.
    kParseErrorStringInvalidEncoding,
    //|
    //|     kParseErrorNumberTooBig,                    //!< Number too big to be stored in double.
    kParseErrorNumberTooBig,
    //|     kParseErrorNumberMissFraction,              //!< Miss fraction part in number.
    kParseErrorNumberMissFraction,
    //|     kParseErrorNumberMissExponent,              //!< Miss exponent in number.
    kParseErrorNumberMissExponent,
    //|
    //|     kParseErrorTermination,                     //!< Parsing was terminated.
    kParseErrorTermination,
    //|     kParseErrorUnspecificSyntaxError            //!< Unspecific syntax error.
    kParseErrorUnspecificSyntaxError,
    //| };
}
use ParseErrorCode::*;
//|
//| //! Result of parsing (wraps ParseErrorCode)
//| /*!
//|     \ingroup RAPIDJSON_ERRORS
//|     \code
//|         Document doc;
//|         ParseResult ok = doc.Parse("[42]");
//|         if (!ok) {
//|             fprintf(stderr, "JSON parse error: %s (%u)",
//|                     GetParseError_En(ok.Code()), ok.Offset());
//|             exit(EXIT_FAILURE);
//|         }
//|     \endcode
//|     \see GenericReader::Parse, GenericDocument::Parse
//| */
//| struct ParseResult {
//|     //!! Unspecified boolean type
//|     typedef bool (ParseResult::*BooleanType)() const;
//| public:
//|     //! Default constructor, no error.
//|     ParseResult() : code_(kParseErrorNone), offset_(0) {}
//|     //! Constructor to set an error.
//|     ParseResult(ParseErrorCode code, size_t offset) : code_(code), offset_(offset) {}
//|
//|     //! Get the error code.
//|     ParseErrorCode Code() const { return code_; }
//|     //! Get the error offset, if \ref IsError(), 0 otherwise.
//|     size_t Offset() const { return offset_; }
//|
//|     //! Explicit conversion to \c bool, returns \c true, iff !\ref IsError().
//|     operator BooleanType() const { return !IsError() ? &ParseResult::IsError : NULL; }
//|     //! Whether the result is an error.
//|     bool IsError() const { return code_ != kParseErrorNone; }
//|
//|     bool operator==(const ParseResult& that) const { return code_ == that.code_; }
//|     bool operator==(ParseErrorCode code) const { return code_ == code; }
//|     friend bool operator==(ParseErrorCode code, const ParseResult & err) { return code == err.code_; }
//|
//|     bool operator!=(const ParseResult& that) const { return !(*this == that); }
//|     bool operator!=(ParseErrorCode code) const { return !(*this == code); }
//|     friend bool operator!=(ParseErrorCode code, const ParseResult & err) { return err != code; }
//|
//|     //! Reset error code.
//|     void Clear() { Set(kParseErrorNone); }
//|     //! Update error code and offset.
//|     void Set(ParseErrorCode code, size_t offset = 0) { code_ = code; offset_ = offset; }
//|
//| private:
//|     ParseErrorCode code_;
//|     size_t offset_;
//| };
// [no-equivalent: ParseResult (code_, offset_, constructors, comparison): the code and offset are the Rust ParseError, in the reader.h section; the default state is Reader::new, HasParseError and GetParseErrorCode read the Reader fields]
//|
//| //! Function pointer type of GetParseError().
//| /*! \ingroup RAPIDJSON_ERRORS
//|
//|     This is the prototype for \c GetParseError_X(), where \c X is a locale.
//|     User can dynamically change locale in runtime, e.g.:
//| \code
//|     GetParseErrorFunc GetParseError = GetParseError_En; // or whatever
//|     const RAPIDJSON_ERROR_CHARTYPE* s = GetParseError(document.GetParseErrorCode());
//| \endcode
//| */
//| typedef const RAPIDJSON_ERROR_CHARTYPE* (*GetParseErrorFunc)(ParseErrorCode);
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // ValidateErrorCode
//|
//| //! Error codes when validating.
//| /*! \ingroup RAPIDJSON_ERRORS
//|     \see GenericSchemaValidator
//| */
//| enum ValidateErrorCode {
//|     kValidateErrors    = -1,                   //!< Top level error code when kValidateContinueOnErrorsFlag set.
//|     kValidateErrorNone = 0,                    //!< No error.
//|
//|     kValidateErrorMultipleOf,                  //!< Number is not a multiple of the 'multipleOf' value.
//|     kValidateErrorMaximum,                     //!< Number is greater than the 'maximum' value.
//|     kValidateErrorExclusiveMaximum,            //!< Number is greater than or equal to the 'maximum' value.
//|     kValidateErrorMinimum,                     //!< Number is less than the 'minimum' value.
//|     kValidateErrorExclusiveMinimum,            //!< Number is less than or equal to the 'minimum' value.
//|
//|     kValidateErrorMaxLength,                   //!< String is longer than the 'maxLength' value.
//|     kValidateErrorMinLength,                   //!< String is longer than the 'maxLength' value.
//|     kValidateErrorPattern,                     //!< String does not match the 'pattern' regular expression.
//|
//|     kValidateErrorMaxItems,                    //!< Array is longer than the 'maxItems' value.
//|     kValidateErrorMinItems,                    //!< Array is shorter than the 'minItems' value.
//|     kValidateErrorUniqueItems,                 //!< Array has duplicate items but 'uniqueItems' is true.
//|     kValidateErrorAdditionalItems,             //!< Array has additional items that are not allowed by the schema.
//|
//|     kValidateErrorMaxProperties,               //!< Object has more members than 'maxProperties' value.
//|     kValidateErrorMinProperties,               //!< Object has less members than 'minProperties' value.
//|     kValidateErrorRequired,                    //!< Object is missing one or more members required by the schema.
//|     kValidateErrorAdditionalProperties,        //!< Object has additional members that are not allowed by the schema.
//|     kValidateErrorPatternProperties,           //!< See other errors.
//|     kValidateErrorDependencies,                //!< Object has missing property or schema dependencies.
//|
//|     kValidateErrorEnum,                        //!< Property has a value that is not one of its allowed enumerated values.
//|     kValidateErrorType,                        //!< Property has a type that is not allowed by the schema.
//|
//|     kValidateErrorOneOf,                       //!< Property did not match any of the sub-schemas specified by 'oneOf'.
//|     kValidateErrorOneOfMatch,                  //!< Property matched more than one of the sub-schemas specified by 'oneOf'.
//|     kValidateErrorAllOf,                       //!< Property did not match all of the sub-schemas specified by 'allOf'.
//|     kValidateErrorAnyOf,                       //!< Property did not match any of the sub-schemas specified by 'anyOf'.
//|     kValidateErrorNot,                         //!< Property matched the sub-schema specified by 'not'.
//|
//|     kValidateErrorReadOnly,                    //!< Property is read-only but has been provided when validation is for writing
//|     kValidateErrorWriteOnly                    //!< Property is write-only but has been provided when validation is for reading
//| };
//|
//| //! Function pointer type of GetValidateError().
//| /*! \ingroup RAPIDJSON_ERRORS
//|
//|     This is the prototype for \c GetValidateError_X(), where \c X is a locale.
//|     User can dynamically change locale in runtime, e.g.:
//| \code
//|     GetValidateErrorFunc GetValidateError = GetValidateError_En; // or whatever
//|     const RAPIDJSON_ERROR_CHARTYPE* s = GetValidateError(validator.GetInvalidSchemaCode());
//| \endcode
//| */
//| typedef const RAPIDJSON_ERROR_CHARTYPE* (*GetValidateErrorFunc)(ValidateErrorCode);
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // SchemaErrorCode
//|
//| //! Error codes when validating.
//| /*! \ingroup RAPIDJSON_ERRORS
//|     \see GenericSchemaValidator
//| */
//| enum SchemaErrorCode {
//|     kSchemaErrorNone = 0,                      //!< No error.
//|
//|     kSchemaErrorStartUnknown,                  //!< Pointer to start of schema does not resolve to a location in the document
//|     kSchemaErrorRefPlainName,                  //!< $ref fragment must be a JSON pointer
//|     kSchemaErrorRefInvalid,                    //!< $ref must not be an empty string
//|     kSchemaErrorRefPointerInvalid,             //!< $ref fragment is not a valid JSON pointer at offset
//|     kSchemaErrorRefUnknown,                    //!< $ref does not resolve to a location in the target document
//|     kSchemaErrorRefCyclical,                   //!< $ref is cyclical
//|     kSchemaErrorRefNoRemoteProvider,           //!< $ref is remote but there is no remote provider
//|     kSchemaErrorRefNoRemoteSchema,             //!< $ref is remote but the remote provider did not return a schema
//|     kSchemaErrorRegexInvalid,                  //!< Invalid regular expression in 'pattern' or 'patternProperties'
//|     kSchemaErrorSpecUnknown,                   //!< JSON schema draft or OpenAPI version is not recognized
//|     kSchemaErrorSpecUnsupported,               //!< JSON schema draft or OpenAPI version is not supported
//|     kSchemaErrorSpecIllegal,                   //!< Both JSON schema draft and OpenAPI version found in document
//|     kSchemaErrorReadOnlyAndWriteOnly           //!< Property must not be both 'readOnly' and 'writeOnly'
//| };
//|
//| //! Function pointer type of GetSchemaError().
//| /*! \ingroup RAPIDJSON_ERRORS
//|
//|     This is the prototype for \c GetSchemaError_X(), where \c X is a locale.
//|     User can dynamically change locale in runtime, e.g.:
//| \code
//|     GetSchemaErrorFunc GetSchemaError = GetSchemaError_En; // or whatever
//|     const RAPIDJSON_ERROR_CHARTYPE* s = GetSchemaError(validator.GetInvalidSchemaCode());
//| \endcode
//| */
//| typedef const RAPIDJSON_ERROR_CHARTYPE* (*GetSchemaErrorFunc)(SchemaErrorCode);
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // PointerParseErrorCode
//|
//| //! Error code of JSON pointer parsing.
//| /*! \ingroup RAPIDJSON_ERRORS
//|     \see GenericPointer::GenericPointer, GenericPointer::GetParseErrorCode
//| */
//| enum PointerParseErrorCode {
//|     kPointerParseErrorNone = 0,                     //!< The parse is successful
//|
//|     kPointerParseErrorTokenMustBeginWithSolidus,    //!< A token must begin with a '/'
//|     kPointerParseErrorInvalidEscape,                //!< Invalid escape
//|     kPointerParseErrorInvalidPercentEncoding,       //!< Invalid percent encoding in URI fragment
//|     kPointerParseErrorCharacterMustPercentEncode    //!< A character must percent encoded in URI fragment
//| };
//|
//| //! Function pointer type of GetPointerParseError().
//| /*! \ingroup RAPIDJSON_ERRORS
//|
//|     This is the prototype for \c GetPointerParseError_X(), where \c X is a locale.
//|     User can dynamically change locale in runtime, e.g.:
//| \code
//|     GetPointerParseErrorFunc GetPointerParseError = GetPointerParseError_En; // or whatever
//|     const RAPIDJSON_ERROR_CHARTYPE* s = GetPointerParseError(pointer.GetParseErrorCode());
//| \endcode
//| */
//| typedef const RAPIDJSON_ERROR_CHARTYPE* (*GetPointerParseErrorFunc)(PointerParseErrorCode);
//|
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #endif // RAPIDJSON_ERROR_ERROR_H_
// [no-equivalent: ValidateErrorCode, schema error codes, error callbacks: not ported]
//@ upstream: third-party/rapidjson/include/rapidjson/error/en.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_ERROR_EN_H_
//| #define RAPIDJSON_ERROR_EN_H_
//|
//| #include "error.h"
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(switch-enum)
//| RAPIDJSON_DIAG_OFF(covered-switch-default)
//| #endif
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| //! Maps error code of parsing into error message.
//| /*!
//|     \ingroup RAPIDJSON_ERRORS
//|     \param parseErrorCode Error code obtained in parsing.
//|     \return the error message.
//|     \note User can make a copy of this function for localization.
//|         Using switch-case is safer for future modification of error codes.
//| */
// [no-equivalent: licence, include guards, includes, doc comment]
//| inline const RAPIDJSON_ERROR_CHARTYPE* GetParseError_En(ParseErrorCode parseErrorCode) {
/// `rapidjson::GetParseError_En`.
pub fn GetParseError_En(code: ParseErrorCode) -> &'static str {
    match code {
        //|     switch (parseErrorCode) {
        //|         case kParseErrorNone:                           return RAPIDJSON_ERROR_STRING("No error.");
        kParseErrorNone => "No error.",
        //|
        //|         case kParseErrorDocumentEmpty:                  return RAPIDJSON_ERROR_STRING("The document is empty.");
        kParseErrorDocumentEmpty => "The document is empty.",
        //|         case kParseErrorDocumentRootNotSingular:        return RAPIDJSON_ERROR_STRING("The document root must not be followed by other values.");
        kParseErrorDocumentRootNotSingular => {
            "The document root must not be followed by other values."
        }
        //|
        //|         case kParseErrorValueInvalid:                   return RAPIDJSON_ERROR_STRING("Invalid value.");
        kParseErrorValueInvalid => "Invalid value.",
        //|
        //|         case kParseErrorObjectMissName:                 return RAPIDJSON_ERROR_STRING("Missing a name for object member.");
        kParseErrorObjectMissName => "Missing a name for object member.",
        //|         case kParseErrorObjectMissColon:                return RAPIDJSON_ERROR_STRING("Missing a colon after a name of object member.");
        kParseErrorObjectMissColon => "Missing a colon after a name of object member.",
        //|         case kParseErrorObjectMissCommaOrCurlyBracket:  return RAPIDJSON_ERROR_STRING("Missing a comma or '}' after an object member.");
        kParseErrorObjectMissCommaOrCurlyBracket => {
            "Missing a comma or '}' after an object member."
        }
        //|
        //|         case kParseErrorArrayMissCommaOrSquareBracket:  return RAPIDJSON_ERROR_STRING("Missing a comma or ']' after an array element.");
        kParseErrorArrayMissCommaOrSquareBracket => {
            "Missing a comma or ']' after an array element."
        }
        //|
        //|         case kParseErrorStringUnicodeEscapeInvalidHex:  return RAPIDJSON_ERROR_STRING("Incorrect hex digit after \\u escape in string.");
        kParseErrorStringUnicodeEscapeInvalidHex => {
            "Incorrect hex digit after \\u escape in string."
        }
        //|         case kParseErrorStringUnicodeSurrogateInvalid:  return RAPIDJSON_ERROR_STRING("The surrogate pair in string is invalid.");
        kParseErrorStringUnicodeSurrogateInvalid => "The surrogate pair in string is invalid.",
        //|         case kParseErrorStringEscapeInvalid:            return RAPIDJSON_ERROR_STRING("Invalid escape character in string.");
        kParseErrorStringEscapeInvalid => "Invalid escape character in string.",
        //|         case kParseErrorStringMissQuotationMark:        return RAPIDJSON_ERROR_STRING("Missing a closing quotation mark in string.");
        kParseErrorStringMissQuotationMark => "Missing a closing quotation mark in string.",
        //|         case kParseErrorStringInvalidEncoding:          return RAPIDJSON_ERROR_STRING("Invalid encoding in string.");
        kParseErrorStringInvalidEncoding => "Invalid encoding in string.",
        //|
        //|         case kParseErrorNumberTooBig:                   return RAPIDJSON_ERROR_STRING("Number too big to be stored in double.");
        kParseErrorNumberTooBig => "Number too big to be stored in double.",
        //|         case kParseErrorNumberMissFraction:             return RAPIDJSON_ERROR_STRING("Miss fraction part in number.");
        kParseErrorNumberMissFraction => "Miss fraction part in number.",
        //|         case kParseErrorNumberMissExponent:             return RAPIDJSON_ERROR_STRING("Miss exponent in number.");
        kParseErrorNumberMissExponent => "Miss exponent in number.",
        //|
        //|         case kParseErrorTermination:                    return RAPIDJSON_ERROR_STRING("Terminate parsing due to Handler error.");
        kParseErrorTermination => "Terminate parsing due to Handler error.",
        //|         case kParseErrorUnspecificSyntaxError:          return RAPIDJSON_ERROR_STRING("Unspecific syntax error.");
        kParseErrorUnspecificSyntaxError => "Unspecific syntax error.",
        //|
        //|         default:                                        return RAPIDJSON_ERROR_STRING("Unknown error.");
        // [no-equivalent: default arm: the Rust match over the enum is exhaustive]
        //|     }
        //| }
    }
}
//|
//| //! Maps error code of validation into error message.
//| /*!
//|     \ingroup RAPIDJSON_ERRORS
//|     \param validateErrorCode Error code obtained from validator.
//|     \return the error message.
//|     \note User can make a copy of this function for localization.
//|         Using switch-case is safer for future modification of error codes.
//| */
//| inline const RAPIDJSON_ERROR_CHARTYPE* GetValidateError_En(ValidateErrorCode validateErrorCode) {
//|     switch (validateErrorCode) {
//|         case kValidateErrors:                           return RAPIDJSON_ERROR_STRING("One or more validation errors have occurred");
//|         case kValidateErrorNone:                        return RAPIDJSON_ERROR_STRING("No error.");
//|
//|         case kValidateErrorMultipleOf:                  return RAPIDJSON_ERROR_STRING("Number '%actual' is not a multiple of the 'multipleOf' value '%expected'.");
//|         case kValidateErrorMaximum:                     return RAPIDJSON_ERROR_STRING("Number '%actual' is greater than the 'maximum' value '%expected'.");
//|         case kValidateErrorExclusiveMaximum:            return RAPIDJSON_ERROR_STRING("Number '%actual' is greater than or equal to the 'exclusiveMaximum' value '%expected'.");
//|         case kValidateErrorMinimum:                     return RAPIDJSON_ERROR_STRING("Number '%actual' is less than the 'minimum' value '%expected'.");
//|         case kValidateErrorExclusiveMinimum:            return RAPIDJSON_ERROR_STRING("Number '%actual' is less than or equal to the 'exclusiveMinimum' value '%expected'.");
//|
//|         case kValidateErrorMaxLength:                   return RAPIDJSON_ERROR_STRING("String '%actual' is longer than the 'maxLength' value '%expected'.");
//|         case kValidateErrorMinLength:                   return RAPIDJSON_ERROR_STRING("String '%actual' is shorter than the 'minLength' value '%expected'.");
//|         case kValidateErrorPattern:                     return RAPIDJSON_ERROR_STRING("String '%actual' does not match the 'pattern' regular expression.");
//|
//|         case kValidateErrorMaxItems:                    return RAPIDJSON_ERROR_STRING("Array of length '%actual' is longer than the 'maxItems' value '%expected'.");
//|         case kValidateErrorMinItems:                    return RAPIDJSON_ERROR_STRING("Array of length '%actual' is shorter than the 'minItems' value '%expected'.");
//|         case kValidateErrorUniqueItems:                 return RAPIDJSON_ERROR_STRING("Array has duplicate items at indices '%duplicates' but 'uniqueItems' is true.");
//|         case kValidateErrorAdditionalItems:             return RAPIDJSON_ERROR_STRING("Array has an additional item at index '%disallowed' that is not allowed by the schema.");
//|
//|         case kValidateErrorMaxProperties:               return RAPIDJSON_ERROR_STRING("Object has '%actual' members which is more than 'maxProperties' value '%expected'.");
//|         case kValidateErrorMinProperties:               return RAPIDJSON_ERROR_STRING("Object has '%actual' members which is less than 'minProperties' value '%expected'.");
//|         case kValidateErrorRequired:                    return RAPIDJSON_ERROR_STRING("Object is missing the following members required by the schema: '%missing'.");
//|         case kValidateErrorAdditionalProperties:        return RAPIDJSON_ERROR_STRING("Object has an additional member '%disallowed' that is not allowed by the schema.");
//|         case kValidateErrorPatternProperties:           return RAPIDJSON_ERROR_STRING("Object has 'patternProperties' that are not allowed by the schema.");
//|         case kValidateErrorDependencies:                return RAPIDJSON_ERROR_STRING("Object has missing property or schema dependencies, refer to following errors.");
//|
//|         case kValidateErrorEnum:                        return RAPIDJSON_ERROR_STRING("Property has a value that is not one of its allowed enumerated values.");
//|         case kValidateErrorType:                        return RAPIDJSON_ERROR_STRING("Property has a type '%actual' that is not in the following list: '%expected'.");
//|
//|         case kValidateErrorOneOf:                       return RAPIDJSON_ERROR_STRING("Property did not match any of the sub-schemas specified by 'oneOf', refer to following errors.");
//|         case kValidateErrorOneOfMatch:                  return RAPIDJSON_ERROR_STRING("Property matched more than one of the sub-schemas specified by 'oneOf', indices '%matches'.");
//|         case kValidateErrorAllOf:                       return RAPIDJSON_ERROR_STRING("Property did not match all of the sub-schemas specified by 'allOf', refer to following errors.");
//|         case kValidateErrorAnyOf:                       return RAPIDJSON_ERROR_STRING("Property did not match any of the sub-schemas specified by 'anyOf', refer to following errors.");
//|         case kValidateErrorNot:                         return RAPIDJSON_ERROR_STRING("Property matched the sub-schema specified by 'not'.");
//|
//|         case kValidateErrorReadOnly:                    return RAPIDJSON_ERROR_STRING("Property is read-only but has been provided when validation is for writing.");
//|         case kValidateErrorWriteOnly:                   return RAPIDJSON_ERROR_STRING("Property is write-only but has been provided when validation is for reading.");
//|
//|         default:                                        return RAPIDJSON_ERROR_STRING("Unknown error.");
//|     }
//| }
//|
//| //! Maps error code of schema document compilation into error message.
//| /*!
//|     \ingroup RAPIDJSON_ERRORS
//|     \param schemaErrorCode Error code obtained from compiling the schema document.
//|     \return the error message.
//|     \note User can make a copy of this function for localization.
//|         Using switch-case is safer for future modification of error codes.
//| */
//|   inline const RAPIDJSON_ERROR_CHARTYPE* GetSchemaError_En(SchemaErrorCode schemaErrorCode) {
//|       switch (schemaErrorCode) {
//|           case kSchemaErrorNone:                        return RAPIDJSON_ERROR_STRING("No error.");
//|
//|           case kSchemaErrorStartUnknown:                return RAPIDJSON_ERROR_STRING("Pointer '%value' to start of schema does not resolve to a location in the document.");
//|           case kSchemaErrorRefPlainName:                return RAPIDJSON_ERROR_STRING("$ref fragment '%value' must be a JSON pointer.");
//|           case kSchemaErrorRefInvalid:                  return RAPIDJSON_ERROR_STRING("$ref must not be an empty string.");
//|           case kSchemaErrorRefPointerInvalid:           return RAPIDJSON_ERROR_STRING("$ref fragment '%value' is not a valid JSON pointer at offset '%offset'.");
//|           case kSchemaErrorRefUnknown:                  return RAPIDJSON_ERROR_STRING("$ref '%value' does not resolve to a location in the target document.");
//|           case kSchemaErrorRefCyclical:                 return RAPIDJSON_ERROR_STRING("$ref '%value' is cyclical.");
//|           case kSchemaErrorRefNoRemoteProvider:         return RAPIDJSON_ERROR_STRING("$ref is remote but there is no remote provider.");
//|           case kSchemaErrorRefNoRemoteSchema:           return RAPIDJSON_ERROR_STRING("$ref '%value' is remote but the remote provider did not return a schema.");
//|           case kSchemaErrorRegexInvalid:                return RAPIDJSON_ERROR_STRING("Invalid regular expression '%value' in 'pattern' or 'patternProperties'.");
//|           case kSchemaErrorSpecUnknown:                 return RAPIDJSON_ERROR_STRING("JSON schema draft or OpenAPI version is not recognized.");
//|           case kSchemaErrorSpecUnsupported:             return RAPIDJSON_ERROR_STRING("JSON schema draft or OpenAPI version is not supported.");
//|           case kSchemaErrorSpecIllegal:                 return RAPIDJSON_ERROR_STRING("Both JSON schema draft and OpenAPI version found in document.");
//|           case kSchemaErrorReadOnlyAndWriteOnly:        return RAPIDJSON_ERROR_STRING("Property must not be both 'readOnly' and 'writeOnly'.");
//|
//|           default:                                      return RAPIDJSON_ERROR_STRING("Unknown error.");
//|     }
//|   }
//|
//| //! Maps error code of pointer parse into error message.
//| /*!
//|     \ingroup RAPIDJSON_ERRORS
//|     \param pointerParseErrorCode Error code obtained from pointer parse.
//|     \return the error message.
//|     \note User can make a copy of this function for localization.
//|         Using switch-case is safer for future modification of error codes.
//| */
//| inline const RAPIDJSON_ERROR_CHARTYPE* GetPointerParseError_En(PointerParseErrorCode pointerParseErrorCode) {
//|     switch (pointerParseErrorCode) {
//|         case kPointerParseErrorNone:                       return RAPIDJSON_ERROR_STRING("No error.");
//|
//|         case kPointerParseErrorTokenMustBeginWithSolidus:  return RAPIDJSON_ERROR_STRING("A token must begin with a '/'.");
//|         case kPointerParseErrorInvalidEscape:              return RAPIDJSON_ERROR_STRING("Invalid escape.");
//|         case kPointerParseErrorInvalidPercentEncoding:     return RAPIDJSON_ERROR_STRING("Invalid percent encoding in URI fragment.");
//|         case kPointerParseErrorCharacterMustPercentEncode: return RAPIDJSON_ERROR_STRING("A character must be percent encoded in a URI fragment.");
//|
//|         default:                                           return RAPIDJSON_ERROR_STRING("Unknown error.");
//|     }
//| }
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #endif // RAPIDJSON_ERROR_EN_H_
// [no-equivalent: GetValidateError_En, GetSchemaError_En, GetPointerParseError_En and the closing guards: not ported]
//@ upstream: third-party/rapidjson/include/rapidjson/memorystream.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_MEMORYSTREAM_H_
//| #define RAPIDJSON_MEMORYSTREAM_H_
//|
//| #include "stream.h"
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(unreachable-code)
//| RAPIDJSON_DIAG_OFF(missing-noreturn)
//| #endif
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| //! Represents an in-memory input byte stream.
//| /*!
//|     This class is mainly for being wrapped by EncodedInputStream or AutoUTFInputStream.
//|
//|     It is similar to FileReadBuffer but the source is an in-memory buffer instead of a file.
//|
//|     Differences between MemoryStream and StringStream:
//|     1. StringStream has encoding but MemoryStream is a byte stream.
//|     2. MemoryStream needs size of the source buffer and the buffer don't need to be null terminated. StringStream assume null-terminated string as source.
//|     3. MemoryStream supports Peek4() for encoding detection. StringStream is specified with an encoding so it should not have Peek4().
//|     \note implements Stream concept
//| */
// [no-equivalent: licence, include guards, clang diagnostics, doc comment]
//| struct MemoryStream {
//|     typedef char Ch; // byte
//|
// [no-equivalent: typedef char Ch: the Rust stream is bytes (u8)]
//|     MemoryStream(const Ch *src, size_t size) : src_(src), begin_(src), end_(src + size), size_(size) {}
impl<'a> MemoryStream<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, src: 0 }
    }

    //|
    //|     Ch Peek() const { return RAPIDJSON_UNLIKELY(src_ == end_) ? '\0' : *src_; }
    pub fn Peek(&self) -> u8 {
        self.data.get(self.src).copied().unwrap_or(0)
    }
    //|     Ch Take() { return RAPIDJSON_UNLIKELY(src_ == end_) ? '\0' : *src_++; }
    pub fn Take(&mut self) -> u8 {
        match self.data.get(self.src) {
            Some(&b) => {
                self.src += 1;
                b
            }
            None => 0,
        }
    }
    //|     size_t Tell() const { return static_cast<size_t>(src_ - begin_); }
    pub fn Tell(&self) -> usize {
        self.src
    }

    //|
    //|     Ch* PutBegin() { RAPIDJSON_ASSERT(false); return 0; }
    //|     void Put(Ch) { RAPIDJSON_ASSERT(false); }
    //|     void Flush() { RAPIDJSON_ASSERT(false); }
    //|     size_t PutEnd(Ch*) { RAPIDJSON_ASSERT(false); return 0; }
    //|
    // [no-equivalent: PutBegin, Put, Flush, PutEnd: assert(false) stubs, the Rust input stream has no output methods]
    //|     // For encoding detection only.
    //|     const Ch* Peek4() const {
    //|         return Tell() + 4 <= size_ ? src_ : 0;
    //|     }
    fn Peek4(&self) -> Option<[u8; 4]> {
        self.data
            .get(self.src..self.src + 4)
            .and_then(|b| b.try_into().ok())
    }
}

//|
//|     const Ch* src_;     //!< Current read position.
//|     const Ch* begin_;   //!< Original head of the string.
//|     const Ch* end_;     //!< End of stream.
//|     size_t size_;       //!< Size of the stream.
/// `rapidjson::MemoryStream`.
#[derive(Clone, Copy, Debug)]
pub struct MemoryStream<'a> {
    data: &'a [u8],
    src: usize,
    // [gap: Rust-only] src_ is `src`; begin_, end_ and size_ are the slice `data`
    //| };
}
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #endif // RAPIDJSON_MEMORYBUFFER_H_
// [no-equivalent: closing guards]

//@ upstream: third-party/rapidjson/include/rapidjson/encodings.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_ENCODINGS_H_
//| #define RAPIDJSON_ENCODINGS_H_
//|
//| #include "rapidjson.h"
//|
//| #if defined(_MSC_VER) && !defined(__clang__)
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(4244) // conversion from 'type1' to 'type2', possible loss of data
//| RAPIDJSON_DIAG_OFF(4702)  // unreachable code
//| #elif defined(__GNUC__)
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(effc++)
//| RAPIDJSON_DIAG_OFF(overflow)
//| #endif
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // Encoding
//|
//| /*! \class rapidjson::Encoding
//|     \brief Concept for encoding of Unicode characters.
//|
//| \code
//| concept Encoding {
//|     typename Ch;    //! Type of character. A "character" is actually a code unit in unicode's definition.
//|
//|     enum { supportUnicode = 1 }; // or 0 if not supporting unicode
//|
//|     //! \brief Encode a Unicode codepoint to an output stream.
//|     //! \param os Output stream.
//|     //! \param codepoint An unicode codepoint, ranging from 0x0 to 0x10FFFF inclusively.
//|     template<typename OutputStream>
//|     static void Encode(OutputStream& os, unsigned codepoint);
//|
//|     //! \brief Decode a Unicode codepoint from an input stream.
//|     //! \param is Input stream.
//|     //! \param codepoint Output of the unicode codepoint.
//|     //! \return true if a valid codepoint can be decoded from the stream.
//|     template <typename InputStream>
//|     static bool Decode(InputStream& is, unsigned* codepoint);
//|
//|     //! \brief Validate one Unicode codepoint from an encoded stream.
//|     //! \param is Input stream to obtain codepoint.
//|     //! \param os Output for copying one codepoint.
//|     //! \return true if it is valid.
//|     //! \note This function just validating and copying the codepoint without actually decode it.
//|     template <typename InputStream, typename OutputStream>
//|     static bool Validate(InputStream& is, OutputStream& os);
//|
//|     // The following functions are deal with byte streams.
//|
//|     //! Take a character from input byte stream, skip BOM if exist.
//|     template <typename InputByteStream>
//|     static CharType TakeBOM(InputByteStream& is);
//|
//|     //! Take a character from input byte stream.
//|     template <typename InputByteStream>
//|     static Ch Take(InputByteStream& is);
//|
//|     //! Put BOM to output byte stream.
//|     template <typename OutputByteStream>
//|     static void PutBOM(OutputByteStream& os);
//|
//|     //! Put a character to output byte stream.
//|     template <typename OutputByteStream>
//|     static void Put(OutputByteStream& os, Ch c);
//| };
//| \endcode
//| */
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // UTF8
//|
//| //! UTF-8 encoding.
//| /*! http://en.wikipedia.org/wiki/UTF-8
//|     http://tools.ietf.org/html/rfc3629
//|     \tparam CharType Code unit for storing 8-bit UTF-8 data. Default is char.
//|     \note implements Encoding concept
//| */
//| template<typename CharType = char>
//| struct UTF8 {
//|     typedef CharType Ch;
//|
//|     enum { supportUnicode = 1 };
//|
// [no-equivalent: licence, guards, includes, Encoding concept doc, UTF8 struct head (typedef, supportUnicode)]
//|     template<typename OutputStream>
//|     static void Encode(OutputStream& os, unsigned codepoint) {
fn utf8_encode(out: &mut Vec<u8>, cp: u32) {
    //|         if (codepoint <= 0x7F)
    if cp <= 0x7F {
        //|             os.Put(static_cast<Ch>(codepoint & 0xFF));
        out.push((cp & 0xFF) as u8);
    //|         else if (codepoint <= 0x7FF) {
    } else if cp <= 0x7FF {
        //|             os.Put(static_cast<Ch>(0xC0 | ((codepoint >> 6) & 0xFF)));
        out.push((0xC0 | ((cp >> 6) & 0xFF)) as u8);
        //|             os.Put(static_cast<Ch>(0x80 | ((codepoint & 0x3F))));
        out.push((0x80 | (cp & 0x3F)) as u8);
    //|         }
    //|         else if (codepoint <= 0xFFFF) {
    } else if cp <= 0xFFFF {
        //|             os.Put(static_cast<Ch>(0xE0 | ((codepoint >> 12) & 0xFF)));
        out.push((0xE0 | ((cp >> 12) & 0xFF)) as u8);
        //|             os.Put(static_cast<Ch>(0x80 | ((codepoint >> 6) & 0x3F)));
        out.push((0x80 | ((cp >> 6) & 0x3F)) as u8);
        //|             os.Put(static_cast<Ch>(0x80 | (codepoint & 0x3F)));
        out.push((0x80 | (cp & 0x3F)) as u8);
    //|         }
    //|         else {
    } else {
        //|             RAPIDJSON_ASSERT(codepoint <= 0x10FFFF);
        // [no-equivalent: RAPIDJSON_ASSERT (debug only)]
        //|             os.Put(static_cast<Ch>(0xF0 | ((codepoint >> 18) & 0xFF)));
        out.push((0xF0 | ((cp >> 18) & 0xFF)) as u8);
        //|             os.Put(static_cast<Ch>(0x80 | ((codepoint >> 12) & 0x3F)));
        out.push((0x80 | ((cp >> 12) & 0x3F)) as u8);
        //|             os.Put(static_cast<Ch>(0x80 | ((codepoint >> 6) & 0x3F)));
        out.push((0x80 | ((cp >> 6) & 0x3F)) as u8);
        //|             os.Put(static_cast<Ch>(0x80 | (codepoint & 0x3F)));
        out.push((0x80 | (cp & 0x3F)) as u8);
        //|         }
    }
    //|     }
}

//|
//|     template<typename OutputStream>
//|     static void EncodeUnsafe(OutputStream& os, unsigned codepoint) {
//|         if (codepoint <= 0x7F)
//|             PutUnsafe(os, static_cast<Ch>(codepoint & 0xFF));
//|         else if (codepoint <= 0x7FF) {
//|             PutUnsafe(os, static_cast<Ch>(0xC0 | ((codepoint >> 6) & 0xFF)));
//|             PutUnsafe(os, static_cast<Ch>(0x80 | ((codepoint & 0x3F))));
//|         }
//|         else if (codepoint <= 0xFFFF) {
//|             PutUnsafe(os, static_cast<Ch>(0xE0 | ((codepoint >> 12) & 0xFF)));
//|             PutUnsafe(os, static_cast<Ch>(0x80 | ((codepoint >> 6) & 0x3F)));
//|             PutUnsafe(os, static_cast<Ch>(0x80 | (codepoint & 0x3F)));
//|         }
//|         else {
//|             RAPIDJSON_ASSERT(codepoint <= 0x10FFFF);
//|             PutUnsafe(os, static_cast<Ch>(0xF0 | ((codepoint >> 18) & 0xFF)));
//|             PutUnsafe(os, static_cast<Ch>(0x80 | ((codepoint >> 12) & 0x3F)));
//|             PutUnsafe(os, static_cast<Ch>(0x80 | ((codepoint >> 6) & 0x3F)));
//|             PutUnsafe(os, static_cast<Ch>(0x80 | (codepoint & 0x3F)));
//|         }
//|     }
//|
// [no-equivalent: UTF8::EncodeUnsafe: not ported (the Rust parser only needs Encode)]
//|     template <typename InputStream>
//|     static bool Decode(InputStream& is, unsigned* codepoint) {
//| #define RAPIDJSON_COPY() c = is.Take(); *codepoint = (*codepoint << 6) | (static_cast<unsigned char>(c) & 0x3Fu)
//| #define RAPIDJSON_TRANS(mask) result &= ((GetRange(static_cast<unsigned char>(c)) & mask) != 0)
//| #define RAPIDJSON_TAIL() RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x70)
//|         typename InputStream::Ch c = is.Take();
//|         if (!(c & 0x80)) {
//|             *codepoint = static_cast<unsigned char>(c);
//|             return true;
//|         }
//|
//|         unsigned char type = GetRange(static_cast<unsigned char>(c));
//|         if (type >= 32) {
//|             *codepoint = 0;
//|         } else {
//|             *codepoint = (0xFFu >> type) & static_cast<unsigned char>(c);
//|         }
//|         bool result = true;
//|         switch (type) {
//|         case 2: RAPIDJSON_TAIL(); return result;
//|         case 3: RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); return result;
//|         case 4: RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x50); RAPIDJSON_TAIL(); return result;
//|         case 5: RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x10); RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); return result;
//|         case 6: RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); return result;
//|         case 10: RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x20); RAPIDJSON_TAIL(); return result;
//|         case 11: RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x60); RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); return result;
//|         default: return false;
//|         }
//| #undef RAPIDJSON_COPY
//| #undef RAPIDJSON_TRANS
//| #undef RAPIDJSON_TAIL
//|     }
// [no-equivalent: UTF8::Decode: Rust in AutoUTFInputStream::decode_utf8 (encodedstream.h section; the impl block cannot be split)]
//|
//|     template <typename InputStream, typename OutputStream>
//|     static bool Validate(InputStream& is, OutputStream& os) {
//| #define RAPIDJSON_COPY() if (c != '\0') os.Put(c = is.Take())
//| #define RAPIDJSON_TRANS(mask) result &= ((GetRange(static_cast<unsigned char>(c)) & mask) != 0)
//| #define RAPIDJSON_TAIL() RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x70)
//|         Ch c = static_cast<Ch>(-1);
//|         RAPIDJSON_COPY();
//|         if (!(c & 0x80))
//|             return true;
//|
//|         bool result = true;
//|         switch (GetRange(static_cast<unsigned char>(c))) {
//|         case 2: RAPIDJSON_TAIL(); return result;
//|         case 3: RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); return result;
//|         case 4: RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x50); RAPIDJSON_TAIL(); return result;
//|         case 5: RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x10); RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); return result;
//|         case 6: RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); return result;
//|         case 10: RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x20); RAPIDJSON_TAIL(); return result;
//|         case 11: RAPIDJSON_COPY(); RAPIDJSON_TRANS(0x60); RAPIDJSON_TAIL(); RAPIDJSON_TAIL(); return result;
//|         default: return false;
//|         }
//| #undef RAPIDJSON_COPY
//| #undef RAPIDJSON_TRANS
//| #undef RAPIDJSON_TAIL
//|     }
//|
// [no-equivalent: UTF8::Validate: not ported (the Reader has no validate flag)]
//|     static unsigned char GetRange(unsigned char c) {
fn utf8_get_range(c: u8) -> u8 {
    //|         // Referring to DFA of http://bjoern.hoehrmann.de/utf-8/decoder/dfa/
    //|         // With new mapping 1 -> 0x10, 7 -> 0x20, 9 -> 0x40, such that AND operation can test multiple types.
    //|         static const unsigned char type[] = {
    const TYPE: [u8; 256] = {
        //|             0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,  0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
        //|             0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,  0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
        //|             0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,  0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
        //|             0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,  0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,
        //|             0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,0x10,
        //|             0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,0x40,
        //|             0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,
        //|             0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,0x20,
        //|             8,8,2,2,2,2,2,2,2,2,2,2,2,2,2,2,  2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,2,
        //|             10,3,3,3,3,3,3,3,3,3,3,3,3,4,3,3, 11,6,6,6,5,8,8,8,8,8,8,8,8,8,8,8,
        let mut t = [0u8; 256];
        let mut i = 0x80;
        while i < 0x90 {
            t[i] = 0x10;
            i += 1;
        }
        while i < 0xA0 {
            t[i] = 0x40;
            i += 1;
        }
        while i < 0xC0 {
            t[i] = 0x20;
            i += 1;
        }
        // 0xC0, 0xC1
        t[0xC0] = 8;
        t[0xC1] = 8;
        i = 0xC2;
        while i < 0xE0 {
            t[i] = 2;
            i += 1;
        }
        t[0xE0] = 10;
        i = 0xE1;
        while i < 0xED {
            t[i] = 3;
            i += 1;
        }
        t[0xED] = 4;
        t[0xEE] = 3;
        t[0xEF] = 3;
        t[0xF0] = 11;
        t[0xF1] = 6;
        t[0xF2] = 6;
        t[0xF3] = 6;
        t[0xF4] = 5;
        i = 0xF5;
        while i < 0x100 {
            t[i] = 8;
            i += 1;
        }
        t
        //|         };
    };
    //|         return type[c];
    TYPE[c as usize]
    //|     }
}

//|
//|     template <typename InputByteStream>
//|     static CharType TakeBOM(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         typename InputByteStream::Ch c = Take(is);
//|         if (static_cast<unsigned char>(c) != 0xEFu) return c;
//|         c = is.Take();
//|         if (static_cast<unsigned char>(c) != 0xBBu) return c;
//|         c = is.Take();
//|         if (static_cast<unsigned char>(c) != 0xBFu) return c;
//|         c = is.Take();
//|         return c;
//|     }
//|
//|     template <typename InputByteStream>
//|     static Ch Take(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         return static_cast<Ch>(is.Take());
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void PutBOM(OutputByteStream& os) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xEFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xBBu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xBFu));
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void Put(OutputByteStream& os, Ch c) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>(c));
//|     }
//| };
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // UTF16
//|
//| //! UTF-16 encoding.
//| /*! http://en.wikipedia.org/wiki/UTF-16
//|     http://tools.ietf.org/html/rfc2781
//|     \tparam CharType Type for storing 16-bit UTF-16 data. Default is wchar_t. C++11 may use char16_t instead.
//|     \note implements Encoding concept
//|
//|     \note For in-memory access, no need to concern endianness. The code units and code points are represented by CPU's endianness.
//|     For streaming, use UTF16LE and UTF16BE, which handle endianness.
//| */
//| template<typename CharType = wchar_t>
//| struct UTF16 {
//|     typedef CharType Ch;
//|     RAPIDJSON_STATIC_ASSERT(sizeof(Ch) >= 2);
//|
//|     enum { supportUnicode = 1 };
//|
//|     template<typename OutputStream>
//|     static void Encode(OutputStream& os, unsigned codepoint) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 2);
//|         if (codepoint <= 0xFFFF) {
//|             RAPIDJSON_ASSERT(codepoint < 0xD800 || codepoint > 0xDFFF); // Code point itself cannot be surrogate pair
//|             os.Put(static_cast<typename OutputStream::Ch>(codepoint));
//|         }
//|         else {
//|             RAPIDJSON_ASSERT(codepoint <= 0x10FFFF);
//|             unsigned v = codepoint - 0x10000;
//|             os.Put(static_cast<typename OutputStream::Ch>((v >> 10) | 0xD800));
//|             os.Put(static_cast<typename OutputStream::Ch>((v & 0x3FF) | 0xDC00));
//|         }
//|     }
//|
//|
//|     template<typename OutputStream>
//|     static void EncodeUnsafe(OutputStream& os, unsigned codepoint) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 2);
//|         if (codepoint <= 0xFFFF) {
//|             RAPIDJSON_ASSERT(codepoint < 0xD800 || codepoint > 0xDFFF); // Code point itself cannot be surrogate pair
//|             PutUnsafe(os, static_cast<typename OutputStream::Ch>(codepoint));
//|         }
//|         else {
//|             RAPIDJSON_ASSERT(codepoint <= 0x10FFFF);
//|             unsigned v = codepoint - 0x10000;
//|             PutUnsafe(os, static_cast<typename OutputStream::Ch>((v >> 10) | 0xD800));
//|             PutUnsafe(os, static_cast<typename OutputStream::Ch>((v & 0x3FF) | 0xDC00));
//|         }
//|     }
//|
//|     template <typename InputStream>
//|     static bool Decode(InputStream& is, unsigned* codepoint) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputStream::Ch) >= 2);
//|         typename InputStream::Ch c = is.Take();
//|         if (c < 0xD800 || c > 0xDFFF) {
//|             *codepoint = static_cast<unsigned>(c);
//|             return true;
//|         }
//|         else if (c <= 0xDBFF) {
//|             *codepoint = (static_cast<unsigned>(c) & 0x3FF) << 10;
//|             c = is.Take();
//|             *codepoint |= (static_cast<unsigned>(c) & 0x3FF);
//|             *codepoint += 0x10000;
//|             return c >= 0xDC00 && c <= 0xDFFF;
//|         }
//|         return false;
//|     }
//|
//|     template <typename InputStream, typename OutputStream>
//|     static bool Validate(InputStream& is, OutputStream& os) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputStream::Ch) >= 2);
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 2);
//|         typename InputStream::Ch c;
//|         os.Put(static_cast<typename OutputStream::Ch>(c = is.Take()));
//|         if (c < 0xD800 || c > 0xDFFF)
//|             return true;
//|         else if (c <= 0xDBFF) {
//|             os.Put(c = is.Take());
//|             return c >= 0xDC00 && c <= 0xDFFF;
//|         }
//|         return false;
//|     }
//| };
//|
//| //! UTF-16 little endian encoding.
//| template<typename CharType = wchar_t>
//| struct UTF16LE : UTF16<CharType> {
//|     template <typename InputByteStream>
//|     static CharType TakeBOM(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         CharType c = Take(is);
//|         return static_cast<uint16_t>(c) == 0xFEFFu ? Take(is) : c;
//|     }
//|
//|     template <typename InputByteStream>
//|     static CharType Take(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         unsigned c = static_cast<uint8_t>(is.Take());
//|         c |= static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 8;
//|         return static_cast<CharType>(c);
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void PutBOM(OutputByteStream& os) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xFEu));
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void Put(OutputByteStream& os, CharType c) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>(static_cast<unsigned>(c) & 0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>((static_cast<unsigned>(c) >> 8) & 0xFFu));
//|     }
//| };
//|
//| //! UTF-16 big endian encoding.
//| template<typename CharType = wchar_t>
//| struct UTF16BE : UTF16<CharType> {
//|     template <typename InputByteStream>
//|     static CharType TakeBOM(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         CharType c = Take(is);
//|         return static_cast<uint16_t>(c) == 0xFEFFu ? Take(is) : c;
//|     }
//|
//|     template <typename InputByteStream>
//|     static CharType Take(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         unsigned c = static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 8;
//|         c |= static_cast<unsigned>(static_cast<uint8_t>(is.Take()));
//|         return static_cast<CharType>(c);
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void PutBOM(OutputByteStream& os) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xFEu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xFFu));
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void Put(OutputByteStream& os, CharType c) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>((static_cast<unsigned>(c) >> 8) & 0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(static_cast<unsigned>(c) & 0xFFu));
//|     }
//| };
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // UTF32
//|
//| //! UTF-32 encoding.
//| /*! http://en.wikipedia.org/wiki/UTF-32
//|     \tparam CharType Type for storing 32-bit UTF-32 data. Default is unsigned. C++11 may use char32_t instead.
//|     \note implements Encoding concept
//|
//|     \note For in-memory access, no need to concern endianness. The code units and code points are represented by CPU's endianness.
//|     For streaming, use UTF32LE and UTF32BE, which handle endianness.
//| */
//| template<typename CharType = unsigned>
//| struct UTF32 {
//|     typedef CharType Ch;
//|     RAPIDJSON_STATIC_ASSERT(sizeof(Ch) >= 4);
//|
//|     enum { supportUnicode = 1 };
//|
//|     template<typename OutputStream>
//|     static void Encode(OutputStream& os, unsigned codepoint) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 4);
//|         RAPIDJSON_ASSERT(codepoint <= 0x10FFFF);
//|         os.Put(codepoint);
//|     }
//|
//|     template<typename OutputStream>
//|     static void EncodeUnsafe(OutputStream& os, unsigned codepoint) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputStream::Ch) >= 4);
//|         RAPIDJSON_ASSERT(codepoint <= 0x10FFFF);
//|         PutUnsafe(os, codepoint);
//|     }
//|
//|     template <typename InputStream>
//|     static bool Decode(InputStream& is, unsigned* codepoint) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputStream::Ch) >= 4);
//|         Ch c = is.Take();
//|         *codepoint = c;
//|         return c <= 0x10FFFF;
//|     }
//|
//|     template <typename InputStream, typename OutputStream>
//|     static bool Validate(InputStream& is, OutputStream& os) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputStream::Ch) >= 4);
//|         Ch c;
//|         os.Put(c = is.Take());
//|         return c <= 0x10FFFF;
//|     }
//| };
//|
//| //! UTF-32 little endian enocoding.
//| template<typename CharType = unsigned>
//| struct UTF32LE : UTF32<CharType> {
//|     template <typename InputByteStream>
//|     static CharType TakeBOM(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         CharType c = Take(is);
//|         return static_cast<uint32_t>(c) == 0x0000FEFFu ? Take(is) : c;
//|     }
//|
//|     template <typename InputByteStream>
//|     static CharType Take(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         unsigned c = static_cast<uint8_t>(is.Take());
//|         c |= static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 8;
//|         c |= static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 16;
//|         c |= static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 24;
//|         return static_cast<CharType>(c);
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void PutBOM(OutputByteStream& os) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xFEu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0x00u));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0x00u));
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void Put(OutputByteStream& os, CharType c) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>(c & 0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>((c >> 8) & 0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>((c >> 16) & 0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>((c >> 24) & 0xFFu));
//|     }
//| };
//|
//| //! UTF-32 big endian encoding.
//| template<typename CharType = unsigned>
//| struct UTF32BE : UTF32<CharType> {
//|     template <typename InputByteStream>
//|     static CharType TakeBOM(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         CharType c = Take(is);
//|         return static_cast<uint32_t>(c) == 0x0000FEFFu ? Take(is) : c;
//|     }
//|
//|     template <typename InputByteStream>
//|     static CharType Take(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         unsigned c = static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 24;
//|         c |= static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 16;
//|         c |= static_cast<unsigned>(static_cast<uint8_t>(is.Take())) << 8;
//|         c |= static_cast<unsigned>(static_cast<uint8_t>(is.Take()));
//|         return static_cast<CharType>(c);
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void PutBOM(OutputByteStream& os) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0x00u));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0x00u));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xFEu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(0xFFu));
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void Put(OutputByteStream& os, CharType c) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>((c >> 24) & 0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>((c >> 16) & 0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>((c >> 8) & 0xFFu));
//|         os.Put(static_cast<typename OutputByteStream::Ch>(c & 0xFFu));
//|     }
//| };
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // ASCII
//|
//| //! ASCII encoding.
//| /*! http://en.wikipedia.org/wiki/ASCII
//|     \tparam CharType Code unit for storing 7-bit ASCII data. Default is char.
//|     \note implements Encoding concept
//| */
//| template<typename CharType = char>
//| struct ASCII {
//|     typedef CharType Ch;
//|
//|     enum { supportUnicode = 0 };
//|
//|     template<typename OutputStream>
//|     static void Encode(OutputStream& os, unsigned codepoint) {
//|         RAPIDJSON_ASSERT(codepoint <= 0x7F);
//|         os.Put(static_cast<Ch>(codepoint & 0xFF));
//|     }
//|
//|     template<typename OutputStream>
//|     static void EncodeUnsafe(OutputStream& os, unsigned codepoint) {
//|         RAPIDJSON_ASSERT(codepoint <= 0x7F);
//|         PutUnsafe(os, static_cast<Ch>(codepoint & 0xFF));
//|     }
//|
//|     template <typename InputStream>
//|     static bool Decode(InputStream& is, unsigned* codepoint) {
//|         uint8_t c = static_cast<uint8_t>(is.Take());
//|         *codepoint = c;
//|         return c <= 0X7F;
//|     }
//|
//|     template <typename InputStream, typename OutputStream>
//|     static bool Validate(InputStream& is, OutputStream& os) {
//|         uint8_t c = static_cast<uint8_t>(is.Take());
//|         os.Put(static_cast<typename OutputStream::Ch>(c));
//|         return c <= 0x7F;
//|     }
//|
//|     template <typename InputByteStream>
//|     static CharType TakeBOM(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         uint8_t c = static_cast<uint8_t>(Take(is));
//|         return static_cast<Ch>(c);
//|     }
//|
//|     template <typename InputByteStream>
//|     static Ch Take(InputByteStream& is) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//|         return static_cast<Ch>(is.Take());
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void PutBOM(OutputByteStream& os) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         (void)os;
//|     }
//|
//|     template <typename OutputByteStream>
//|     static void Put(OutputByteStream& os, Ch c) {
//|         RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//|         os.Put(static_cast<typename OutputByteStream::Ch>(c));
//|     }
//| };
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // AutoUTF
//|
// [no-equivalent: UTF8 BOM and Put helpers; UTF16, UTF16LE/BE, UTF32, UTF32LE/BE and ASCII classes: only their Decode (306-322, 438-444) and Take (350-356, 383-389, 465-473, 504-512) are ported, as AutoUTFInputStream::decode and take_unit (encodedstream.h section)]
//| //! Runtime-specified UTF encoding type of a stream.
//| enum UTFType {
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UTFType {
    //|     kUTF8 = 0,      //!< UTF-8.
    kUTF8 = 0,
    //|     kUTF16LE = 1,   //!< UTF-16 little endian.
    kUTF16LE,
    //|     kUTF16BE = 2,   //!< UTF-16 big endian.
    kUTF16BE,
    //|     kUTF32LE = 3,   //!< UTF-32 little endian.
    kUTF32LE,
    //|     kUTF32BE = 4    //!< UTF-32 big endian.
    kUTF32BE,
    //| };
}

//|
//| //! Dynamically select encoding according to stream's runtime-specified UTF encoding type.
//| /*! \note This class can be used with AutoUTFInputtStream and AutoUTFOutputStream, which provides GetType().
//| */
//| template<typename CharType>
//| struct AutoUTF {
//|     typedef CharType Ch;
//|
//|     enum { supportUnicode = 1 };
//|
//| #define RAPIDJSON_ENCODINGS_FUNC(x) UTF8<Ch>::x, UTF16LE<Ch>::x, UTF16BE<Ch>::x, UTF32LE<Ch>::x, UTF32BE<Ch>::x
//|
//|     template<typename OutputStream>
//|     static RAPIDJSON_FORCEINLINE void Encode(OutputStream& os, unsigned codepoint) {
//|         typedef void (*EncodeFunc)(OutputStream&, unsigned);
//|         static const EncodeFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Encode) };
//|         (*f[os.GetType()])(os, codepoint);
//|     }
//|
//|     template<typename OutputStream>
//|     static RAPIDJSON_FORCEINLINE void EncodeUnsafe(OutputStream& os, unsigned codepoint) {
//|         typedef void (*EncodeFunc)(OutputStream&, unsigned);
//|         static const EncodeFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(EncodeUnsafe) };
//|         (*f[os.GetType()])(os, codepoint);
//|     }
//|
// [no-equivalent: AutoUTF struct head, Encode, EncodeUnsafe]
//|     template <typename InputStream>
//|     static RAPIDJSON_FORCEINLINE bool Decode(InputStream& is, unsigned* codepoint) {
//|         typedef bool (*DecodeFunc)(InputStream&, unsigned*);
//|         static const DecodeFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Decode) };
//|         return (*f[is.GetType()])(is, codepoint);
//|     }
//|
// [no-equivalent: AutoUTF::Decode: Rust in AutoUTFInputStream::decode (encodedstream.h section; the impl block cannot be split)]
//|     template <typename InputStream, typename OutputStream>
//|     static RAPIDJSON_FORCEINLINE bool Validate(InputStream& is, OutputStream& os) {
//|         typedef bool (*ValidateFunc)(InputStream&, OutputStream&);
//|         static const ValidateFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Validate) };
//|         return (*f[is.GetType()])(is, os);
//|     }
//|
//| #undef RAPIDJSON_ENCODINGS_FUNC
//| };
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // Transcoder
//|
//| //! Encoding conversion.
//| template<typename SourceEncoding, typename TargetEncoding>
//| struct Transcoder {
//|     //! Take one Unicode codepoint from source encoding, convert it to target encoding and put it to the output stream.
//|     template<typename InputStream, typename OutputStream>
//|     static RAPIDJSON_FORCEINLINE bool Transcode(InputStream& is, OutputStream& os) {
//|         unsigned codepoint;
//|         if (!SourceEncoding::Decode(is, &codepoint))
//|             return false;
//|         TargetEncoding::Encode(os, codepoint);
//|         return true;
//|     }
//|
//|     template<typename InputStream, typename OutputStream>
//|     static RAPIDJSON_FORCEINLINE bool TranscodeUnsafe(InputStream& is, OutputStream& os) {
//|         unsigned codepoint;
//|         if (!SourceEncoding::Decode(is, &codepoint))
//|             return false;
//|         TargetEncoding::EncodeUnsafe(os, codepoint);
//|         return true;
//|     }
//|
//|     //! Validate one Unicode codepoint from an encoded stream.
//|     template<typename InputStream, typename OutputStream>
//|     static RAPIDJSON_FORCEINLINE bool Validate(InputStream& is, OutputStream& os) {
//|         return Transcode(is, os);   // Since source/target encoding is different, must transcode.
//|     }
//| };
//|
//| // Forward declaration.
//| template<typename Stream>
//| inline void PutUnsafe(Stream& stream, typename Stream::Ch c);
//|
//| //! Specialization of Transcoder with same source and target encoding.
//| template<typename Encoding>
//| struct Transcoder<Encoding, Encoding> {
//|     template<typename InputStream, typename OutputStream>
//|     static RAPIDJSON_FORCEINLINE bool Transcode(InputStream& is, OutputStream& os) {
//|         os.Put(is.Take());  // Just copy one code unit. This semantic is different from primary template class.
//|         return true;
//|     }
//|
//|     template<typename InputStream, typename OutputStream>
//|     static RAPIDJSON_FORCEINLINE bool TranscodeUnsafe(InputStream& is, OutputStream& os) {
//|         PutUnsafe(os, is.Take());  // Just copy one code unit. This semantic is different from primary template class.
//|         return true;
//|     }
//|
//|     template<typename InputStream, typename OutputStream>
//|     static RAPIDJSON_FORCEINLINE bool Validate(InputStream& is, OutputStream& os) {
//|         return Encoding::Validate(is, os);  // source/target encoding are the same
//|     }
//| };
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #if defined(__GNUC__) || (defined(_MSC_VER) && !defined(__clang__))
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #endif // RAPIDJSON_ENCODINGS_H_
// [no-equivalent: AutoUTF::Validate, Transcoder, closing guards: not ported]

//@ upstream: third-party/rapidjson/include/rapidjson/encodedstream.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_ENCODEDSTREAM_H_
//| #define RAPIDJSON_ENCODEDSTREAM_H_
//|
//| #include "stream.h"
//| #include "memorystream.h"
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(effc++)
//| #endif
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(padded)
//| #endif
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| //! Input byte stream wrapper with a statically bound encoding.
//| /*!
//|     \tparam Encoding The interpretation of encoding of the stream. Either UTF8, UTF16LE, UTF16BE, UTF32LE, UTF32BE.
//|     \tparam InputByteStream Type of input byte stream. For example, FileReadStream.
//| */
//| template <typename Encoding, typename InputByteStream>
//| class EncodedInputStream {
//|     RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//| public:
//|     typedef typename Encoding::Ch Ch;
//|
//|     EncodedInputStream(InputByteStream& is) : is_(is) {
//|         current_ = Encoding::TakeBOM(is_);
//|     }
//|
//|     Ch Peek() const { return current_; }
//|     Ch Take() { Ch c = current_; current_ = Encoding::Take(is_); return c; }
//|     size_t Tell() const { return is_.Tell(); }
//|
//|     // Not implemented
//|     void Put(Ch) { RAPIDJSON_ASSERT(false); }
//|     void Flush() { RAPIDJSON_ASSERT(false); }
//|     Ch* PutBegin() { RAPIDJSON_ASSERT(false); return 0; }
//|     size_t PutEnd(Ch*) { RAPIDJSON_ASSERT(false); return 0; }
//|
//| private:
//|     EncodedInputStream(const EncodedInputStream&);
//|     EncodedInputStream& operator=(const EncodedInputStream&);
//|
//|     InputByteStream& is_;
//|     Ch current_;
//| };
//|
//| //! Specialized for UTF8 MemoryStream.
//| template <>
//| class EncodedInputStream<UTF8<>, MemoryStream> {
//| public:
//|     typedef UTF8<>::Ch Ch;
//|
//|     EncodedInputStream(MemoryStream& is) : is_(is) {
//|         if (static_cast<unsigned char>(is_.Peek()) == 0xEFu) is_.Take();
//|         if (static_cast<unsigned char>(is_.Peek()) == 0xBBu) is_.Take();
//|         if (static_cast<unsigned char>(is_.Peek()) == 0xBFu) is_.Take();
//|     }
//|     Ch Peek() const { return is_.Peek(); }
//|     Ch Take() { return is_.Take(); }
//|     size_t Tell() const { return is_.Tell(); }
//|
//|     // Not implemented
//|     void Put(Ch) {}
//|     void Flush() {}
//|     Ch* PutBegin() { return 0; }
//|     size_t PutEnd(Ch*) { return 0; }
//|
//|     MemoryStream& is_;
//|
//| private:
//|     EncodedInputStream(const EncodedInputStream&);
//|     EncodedInputStream& operator=(const EncodedInputStream&);
//| };
//|
//| //! Output byte stream wrapper with statically bound encoding.
//| /*!
//|     \tparam Encoding The interpretation of encoding of the stream. Either UTF8, UTF16LE, UTF16BE, UTF32LE, UTF32BE.
//|     \tparam OutputByteStream Type of input byte stream. For example, FileWriteStream.
//| */
//| template <typename Encoding, typename OutputByteStream>
//| class EncodedOutputStream {
//|     RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//| public:
//|     typedef typename Encoding::Ch Ch;
//|
//|     EncodedOutputStream(OutputByteStream& os, bool putBOM = true) : os_(os) {
//|         if (putBOM)
//|             Encoding::PutBOM(os_);
//|     }
//|
//|     void Put(Ch c) { Encoding::Put(os_, c);  }
//|     void Flush() { os_.Flush(); }
//|
//|     // Not implemented
//|     Ch Peek() const { RAPIDJSON_ASSERT(false); return 0;}
//|     Ch Take() { RAPIDJSON_ASSERT(false); return 0;}
//|     size_t Tell() const { RAPIDJSON_ASSERT(false);  return 0; }
//|     Ch* PutBegin() { RAPIDJSON_ASSERT(false); return 0; }
//|     size_t PutEnd(Ch*) { RAPIDJSON_ASSERT(false); return 0; }
//|
//| private:
//|     EncodedOutputStream(const EncodedOutputStream&);
//|     EncodedOutputStream& operator=(const EncodedOutputStream&);
//|
//|     OutputByteStream& os_;
//| };
//|
//| #define RAPIDJSON_ENCODINGS_FUNC(x) UTF8<Ch>::x, UTF16LE<Ch>::x, UTF16BE<Ch>::x, UTF32LE<Ch>::x, UTF32BE<Ch>::x
//|
//| //! Input stream wrapper with dynamically bound encoding and automatic encoding detection.
//| /*!
//|     \tparam CharType Type of character for reading.
//|     \tparam InputByteStream type of input byte stream to be wrapped.
//| */
// [no-equivalent: licence, guards, includes, EncodedInputStream, EncodedOutputStream, AutoUTFOutputStream, macro]
//| template <typename CharType, typename InputByteStream>
//| class AutoUTFInputStream {
//|     RAPIDJSON_STATIC_ASSERT(sizeof(typename InputByteStream::Ch) == 1);
//| public:
//|     typedef CharType Ch;
//|
// [no-equivalent: static assert and Ch typedef (the Rust stream yields u32)]
//|     //! Constructor.
//|     /*!
//|         \param is input stream to be wrapped.
//|         \param type UTF encoding type if it is not detected from the stream.
//|     */
//|     AutoUTFInputStream(InputByteStream& is, UTFType type = kUTF8) : is_(&is), type_(type), hasBOM_(false) {
impl<'a> AutoUTFInputStream<'a> {
    pub fn new(is: MemoryStream<'a>) -> Self {
        let mut s = Self {
            is,
            type_: UTFType::kUTF8,
            current: 0,
            has_bom: false,
        };
        //|         RAPIDJSON_ASSERT(type >= kUTF8 && type <= kUTF32BE);
        //|         DetectType();
        s.detect_type();
        //|         static const TakeFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Take) };
        //|         takeFunc_ = f[type_];
        // [no-equivalent: takeFunc_ selection: the Rust matches on type_ in take_unit]
        //|         current_ = takeFunc_(*is_);
        s.current = s.take_unit();
        //|     }
        s
    }

    //|
    //|     UTFType GetType() const { return type_; }
    pub fn GetType(&self) -> UTFType {
        self.type_
    }
    //|     bool HasBOM() const { return hasBOM_; }
    pub fn HasBOM(&self) -> bool {
        self.has_bom
    }
    //|
    //|     Ch Peek() const { return current_; }
    pub fn Peek(&self) -> u32 {
        self.current
    }
    //|     Ch Take() { Ch c = current_; current_ = takeFunc_(*is_); return c; }
    pub fn Take(&mut self) -> u32 {
        let c = self.current;
        self.current = self.take_unit();
        c
    }
    //|     size_t Tell() const { return is_->Tell(); }
    pub fn Tell(&self) -> usize {
        self.is.Tell()
    }

    //|
    //|     // Not implemented
    //|     void Put(Ch) { RAPIDJSON_ASSERT(false); }
    //|     void Flush() { RAPIDJSON_ASSERT(false); }
    //|     Ch* PutBegin() { RAPIDJSON_ASSERT(false); return 0; }
    //|     size_t PutEnd(Ch*) { RAPIDJSON_ASSERT(false); return 0; }
    //|
    //| private:
    //|     AutoUTFInputStream(const AutoUTFInputStream&);
    //|     AutoUTFInputStream& operator=(const AutoUTFInputStream&);
    // [no-equivalent: Put, Flush, PutBegin, PutEnd stubs and the private copy constructor]
    //|
    //|     // Detect encoding type with BOM or RFC 4627
    //|     void DetectType() {
    fn detect_type(&mut self) {
        //|         // BOM (Byte Order Mark):
        //|         // 00 00 FE FF  UTF-32BE
        //|         // FF FE 00 00  UTF-32LE
        //|         // FE FF        UTF-16BE
        //|         // FF FE        UTF-16LE
        //|         // EF BB BF     UTF-8
        //|
        //|         const unsigned char* c = reinterpret_cast<const unsigned char *>(is_->Peek4());
        //|         if (!c)
        //|             return;
        let Some(c) = self.is.Peek4() else { return };
        //|
        //|         unsigned bom = static_cast<unsigned>(c[0] | (c[1] << 8) | (c[2] << 16) | (c[3] << 24));
        let bom = u32::from_le_bytes(c);
        //|         hasBOM_ = false;
        self.has_bom = false;
        // [gap: Rust-only] `skip` counts the bytes of the BOM that C takes inside each branch of the chain
        let mut skip = 0;
        //|         if (bom == 0xFFFE0000)                  { type_ = kUTF32BE; hasBOM_ = true; is_->Take(); is_->Take(); is_->Take(); is_->Take(); }
        if bom == 0xFFFE0000 {
            self.type_ = UTFType::kUTF32BE;
            skip = 4;
        //|         else if (bom == 0x0000FEFF)             { type_ = kUTF32LE; hasBOM_ = true; is_->Take(); is_->Take(); is_->Take(); is_->Take(); }
        } else if bom == 0x0000FEFF {
            self.type_ = UTFType::kUTF32LE;
            skip = 4;
        //|         else if ((bom & 0xFFFF) == 0xFFFE)      { type_ = kUTF16BE; hasBOM_ = true; is_->Take(); is_->Take();                           }
        } else if (bom & 0xFFFF) == 0xFFFE {
            self.type_ = UTFType::kUTF16BE;
            skip = 2;
        //|         else if ((bom & 0xFFFF) == 0xFEFF)      { type_ = kUTF16LE; hasBOM_ = true; is_->Take(); is_->Take();                           }
        } else if (bom & 0xFFFF) == 0xFEFF {
            self.type_ = UTFType::kUTF16LE;
            skip = 2;
        //|         else if ((bom & 0xFFFFFF) == 0xBFBBEF)  { type_ = kUTF8;    hasBOM_ = true; is_->Take(); is_->Take(); is_->Take();              }
        } else if (bom & 0xFFFFFF) == 0xBFBBEF {
            self.type_ = UTFType::kUTF8;
            skip = 3;
            // the hasBOM_ = true and the is_->Take() calls of the five branches above are done once here
        }
        if skip > 0 {
            self.has_bom = true;
            for _ in 0..skip {
                self.is.Take();
            }
        }
        //|
        //|         // RFC 4627: Section 3
        //|         // "Since the first two characters of a JSON text will always be ASCII
        //|         // characters [RFC0020], it is possible to determine whether an octet
        //|         // stream is UTF-8, UTF-16 (BE or LE), or UTF-32 (BE or LE) by looking
        //|         // at the pattern of nulls in the first four octets."
        //|         // 00 00 00 xx  UTF-32BE
        //|         // 00 xx 00 xx  UTF-16BE
        //|         // xx 00 00 00  UTF-32LE
        //|         // xx 00 xx 00  UTF-16LE
        //|         // xx xx xx xx  UTF-8
        //|
        //|         if (!hasBOM_) {
        if !self.has_bom {
            //|             int pattern = (c[0] ? 1 : 0) | (c[1] ? 2 : 0) | (c[2] ? 4 : 0) | (c[3] ? 8 : 0);
            let pattern = (c[0] != 0) as u32
                | ((c[1] != 0) as u32) << 1
                | ((c[2] != 0) as u32) << 2
                | ((c[3] != 0) as u32) << 3;
            //|             switch (pattern) {
            match pattern {
                //|             case 0x08: type_ = kUTF32BE; break;
                0x08 => self.type_ = UTFType::kUTF32BE,
                //|             case 0x0A: type_ = kUTF16BE; break;
                0x0A => self.type_ = UTFType::kUTF16BE,
                //|             case 0x01: type_ = kUTF32LE; break;
                0x01 => self.type_ = UTFType::kUTF32LE,
                //|             case 0x05: type_ = kUTF16LE; break;
                0x05 => self.type_ = UTFType::kUTF16LE,
                //|             case 0x0F: type_ = kUTF8;    break;
                0x0F => self.type_ = UTFType::kUTF8,
                //|             default: break; // Use type defined by user.
                //|             }
                //|         }
                _ => {}
            }
        }
        //|
        //|         // Runtime check whether the size of character type is sufficient. It only perform checks with assertion.
        //|         if (type_ == kUTF16LE || type_ == kUTF16BE) RAPIDJSON_ASSERT(sizeof(Ch) >= 2);
        //|         if (type_ == kUTF32LE || type_ == kUTF32BE) RAPIDJSON_ASSERT(sizeof(Ch) >= 4);
        // [no-equivalent: Ch size checks (assert only)]
        //|     }
    }

    // [gap: ports the Take functions of UTF8, UTF16LE, UTF16BE, UTF32LE and UTF32BE (encodings.h section, Rust-only here because the impl block cannot be split), reached in C through takeFunc_]

    fn take_unit(&mut self) -> u32 {
        let is = &mut self.is;
        match self.type_ {
            UTFType::kUTF8 => is.Take() as u32,
            UTFType::kUTF16LE => u16::from_le_bytes([is.Take(), is.Take()]) as u32,
            UTFType::kUTF16BE => u16::from_be_bytes([is.Take(), is.Take()]) as u32,
            UTFType::kUTF32LE => u32::from_le_bytes([is.Take(), is.Take(), is.Take(), is.Take()]),
            UTFType::kUTF32BE => u32::from_be_bytes([is.Take(), is.Take(), is.Take(), is.Take()]),
        }
    }

    // [gap: ports the Decode functions of AutoUTF, UTF8, UTF16 and UTF32 (encodings.h section, Rust-only here because the impl block cannot be split)]
    /// `AutoUTF<unsigned>::Decode`: one code point from code units. false = invalid.
    fn decode(&mut self) -> (bool, u32) {
        match self.type_ {
            UTFType::kUTF8 => self.decode_utf8(),
            UTFType::kUTF16LE | UTFType::kUTF16BE => {
                let c = self.Take();
                if !(0xD800..=0xDFFF).contains(&c) {
                    (true, c)
                } else if c <= 0xDBFF {
                    let c2 = self.Take();
                    let ok = (0xDC00..=0xDFFF).contains(&c2);
                    (
                        ok,
                        (((c - 0xD800) << 10) | (c2.wrapping_sub(0xDC00) & 0x3FF))
                            .wrapping_add(0x10000),
                    )
                } else {
                    (false, 0)
                }
            }
            UTFType::kUTF32LE | UTFType::kUTF32BE => {
                let c = self.Take();
                (c <= 0x10FFFF, c)
            }
        }
    }

    fn decode_utf8(&mut self) -> (bool, u32) {
        let mut c = self.Take();
        if c & 0x80 == 0 {
            return (true, c & 0xFF);
        }
        let ty = utf8_get_range((c & 0xFF) as u8);
        let mut cp: u32 = if ty >= 32 {
            0
        } else {
            (0xFFu32 >> ty) & (c & 0xFF)
        };
        let mut result = true;
        macro_rules! copy {
            () => {
                c = self.Take();
                cp = (cp << 6) | (c & 0x3F);
            };
        }
        macro_rules! trans {
            ($mask:expr) => {
                result &= (utf8_get_range((c & 0xFF) as u8) & $mask) != 0;
            };
        }
        macro_rules! tail {
            () => {
                copy!();
                trans!(0x70);
            };
        }
        match ty {
            2 => {
                tail!();
            }
            3 => {
                tail!();
                tail!();
            }
            4 => {
                copy!();
                trans!(0x50);
                tail!();
            }
            5 => {
                copy!();
                trans!(0x10);
                tail!();
                tail!();
            }
            6 => {
                tail!();
                tail!();
                tail!();
            }
            10 => {
                copy!();
                trans!(0x20);
                tail!();
            }
            11 => {
                copy!();
                trans!(0x60);
                tail!();
                tail!();
            }
            _ => return (false, cp),
        }
        (result, cp)
    }
}

//|
//|     typedef Ch (*TakeFunc)(InputByteStream& is);
// [no-equivalent: TakeFunc typedef]
//|     InputByteStream* is_;
/// `rapidjson::AutoUTFInputStream<unsigned, MemoryStream>`. Yields code units (as `u32`).
#[derive(Clone, Debug)]
pub struct AutoUTFInputStream<'a> {
    is: MemoryStream<'a>,
    //|     UTFType type_;
    type_: UTFType,
    //|     Ch current_;
    current: u32,
    //|     TakeFunc takeFunc_;
    // [no-equivalent: takeFunc_ field]
    //|     bool hasBOM_;
    has_bom: bool,
    //| };
}
//|
//| //! Output stream wrapper with dynamically bound encoding and automatic encoding detection.
//| /*!
//|     \tparam CharType Type of character for writing.
//|     \tparam OutputByteStream type of output byte stream to be wrapped.
//| */
//| template <typename CharType, typename OutputByteStream>
//| class AutoUTFOutputStream {
//|     RAPIDJSON_STATIC_ASSERT(sizeof(typename OutputByteStream::Ch) == 1);
//| public:
//|     typedef CharType Ch;
//|
//|     //! Constructor.
//|     /*!
//|         \param os output stream to be wrapped.
//|         \param type UTF encoding type.
//|         \param putBOM Whether to write BOM at the beginning of the stream.
//|     */
//|     AutoUTFOutputStream(OutputByteStream& os, UTFType type, bool putBOM) : os_(&os), type_(type) {
//|         RAPIDJSON_ASSERT(type >= kUTF8 && type <= kUTF32BE);
//|
//|         // Runtime check whether the size of character type is sufficient. It only perform checks with assertion.
//|         if (type_ == kUTF16LE || type_ == kUTF16BE) RAPIDJSON_ASSERT(sizeof(Ch) >= 2);
//|         if (type_ == kUTF32LE || type_ == kUTF32BE) RAPIDJSON_ASSERT(sizeof(Ch) >= 4);
//|
//|         static const PutFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(Put) };
//|         putFunc_ = f[type_];
//|
//|         if (putBOM)
//|             PutBOM();
//|     }
//|
//|     UTFType GetType() const { return type_; }
//|
//|     void Put(Ch c) { putFunc_(*os_, c); }
//|     void Flush() { os_->Flush(); }
//|
//|     // Not implemented
//|     Ch Peek() const { RAPIDJSON_ASSERT(false); return 0;}
//|     Ch Take() { RAPIDJSON_ASSERT(false); return 0;}
//|     size_t Tell() const { RAPIDJSON_ASSERT(false); return 0; }
//|     Ch* PutBegin() { RAPIDJSON_ASSERT(false); return 0; }
//|     size_t PutEnd(Ch*) { RAPIDJSON_ASSERT(false); return 0; }
//|
//| private:
//|     AutoUTFOutputStream(const AutoUTFOutputStream&);
//|     AutoUTFOutputStream& operator=(const AutoUTFOutputStream&);
//|
//|     void PutBOM() {
//|         typedef void (*PutBOMFunc)(OutputByteStream&);
//|         static const PutBOMFunc f[] = { RAPIDJSON_ENCODINGS_FUNC(PutBOM) };
//|         f[type_](*os_);
//|     }
//|
//|     typedef void (*PutFunc)(OutputByteStream&, Ch);
//|
//|     OutputByteStream* os_;
//|     UTFType type_;
//|     PutFunc putFunc_;
//| };
//|
//| #undef RAPIDJSON_ENCODINGS_FUNC
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #endif // RAPIDJSON_FILESTREAM_H_
// [no-equivalent: Put/Flush stubs of other streams, AutoUTFOutputStream, closing guards]
//@ upstream: third-party/rapidjson/include/rapidjson/internal/pow10.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_POW10_
//| #define RAPIDJSON_POW10_
//|
//| #include "../rapidjson.h"
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//| namespace internal {
//|
// [no-equivalent: licence, include guards, namespace]
//| //! Computes integer powers of 10 in double (10.0^n).
//| /*! This function uses lookup table for fast and accurate results.
//|     \param n non-negative exponent. Must <= 308.
//|     \return 10.0^n
//| */
//| inline double Pow10(int n) {
//|     static const double e[] = { // 1e-0...1e308: 309 * 8 bytes = 2472 bytes
//|         1e+0,
//|         1e+1,  1e+2,  1e+3,  1e+4,  1e+5,  1e+6,  1e+7,  1e+8,  1e+9,  1e+10, 1e+11, 1e+12, 1e+13, 1e+14, 1e+15, 1e+16, 1e+17, 1e+18, 1e+19, 1e+20,
//|         1e+21, 1e+22, 1e+23, 1e+24, 1e+25, 1e+26, 1e+27, 1e+28, 1e+29, 1e+30, 1e+31, 1e+32, 1e+33, 1e+34, 1e+35, 1e+36, 1e+37, 1e+38, 1e+39, 1e+40,
//|         1e+41, 1e+42, 1e+43, 1e+44, 1e+45, 1e+46, 1e+47, 1e+48, 1e+49, 1e+50, 1e+51, 1e+52, 1e+53, 1e+54, 1e+55, 1e+56, 1e+57, 1e+58, 1e+59, 1e+60,
//|         1e+61, 1e+62, 1e+63, 1e+64, 1e+65, 1e+66, 1e+67, 1e+68, 1e+69, 1e+70, 1e+71, 1e+72, 1e+73, 1e+74, 1e+75, 1e+76, 1e+77, 1e+78, 1e+79, 1e+80,
//|         1e+81, 1e+82, 1e+83, 1e+84, 1e+85, 1e+86, 1e+87, 1e+88, 1e+89, 1e+90, 1e+91, 1e+92, 1e+93, 1e+94, 1e+95, 1e+96, 1e+97, 1e+98, 1e+99, 1e+100,
//|         1e+101,1e+102,1e+103,1e+104,1e+105,1e+106,1e+107,1e+108,1e+109,1e+110,1e+111,1e+112,1e+113,1e+114,1e+115,1e+116,1e+117,1e+118,1e+119,1e+120,
//|         1e+121,1e+122,1e+123,1e+124,1e+125,1e+126,1e+127,1e+128,1e+129,1e+130,1e+131,1e+132,1e+133,1e+134,1e+135,1e+136,1e+137,1e+138,1e+139,1e+140,
//|         1e+141,1e+142,1e+143,1e+144,1e+145,1e+146,1e+147,1e+148,1e+149,1e+150,1e+151,1e+152,1e+153,1e+154,1e+155,1e+156,1e+157,1e+158,1e+159,1e+160,
//|         1e+161,1e+162,1e+163,1e+164,1e+165,1e+166,1e+167,1e+168,1e+169,1e+170,1e+171,1e+172,1e+173,1e+174,1e+175,1e+176,1e+177,1e+178,1e+179,1e+180,
//|         1e+181,1e+182,1e+183,1e+184,1e+185,1e+186,1e+187,1e+188,1e+189,1e+190,1e+191,1e+192,1e+193,1e+194,1e+195,1e+196,1e+197,1e+198,1e+199,1e+200,
//|         1e+201,1e+202,1e+203,1e+204,1e+205,1e+206,1e+207,1e+208,1e+209,1e+210,1e+211,1e+212,1e+213,1e+214,1e+215,1e+216,1e+217,1e+218,1e+219,1e+220,
//|         1e+221,1e+222,1e+223,1e+224,1e+225,1e+226,1e+227,1e+228,1e+229,1e+230,1e+231,1e+232,1e+233,1e+234,1e+235,1e+236,1e+237,1e+238,1e+239,1e+240,
//|         1e+241,1e+242,1e+243,1e+244,1e+245,1e+246,1e+247,1e+248,1e+249,1e+250,1e+251,1e+252,1e+253,1e+254,1e+255,1e+256,1e+257,1e+258,1e+259,1e+260,
//|         1e+261,1e+262,1e+263,1e+264,1e+265,1e+266,1e+267,1e+268,1e+269,1e+270,1e+271,1e+272,1e+273,1e+274,1e+275,1e+276,1e+277,1e+278,1e+279,1e+280,
//|         1e+281,1e+282,1e+283,1e+284,1e+285,1e+286,1e+287,1e+288,1e+289,1e+290,1e+291,1e+292,1e+293,1e+294,1e+295,1e+296,1e+297,1e+298,1e+299,1e+300,
//|         1e+301,1e+302,1e+303,1e+304,1e+305,1e+306,1e+307,1e+308
//|     };
/// `10^0 ..= 10^308` as the exact doubles `"1eN".parse::<f64>()` gives (a unit test compares every entry).
const POW10: [f64; 309] = [
    1e0, 1e1, 1e2, 1e3, 1e4, 1e5, 1e6, 1e7, 1e8, 1e9, 1e10, 1e11, 1e12, 1e13, 1e14, 1e15, 1e16,
    1e17, 1e18, 1e19, 1e20, 1e21, 1e22, 1e23, 1e24, 1e25, 1e26, 1e27, 1e28, 1e29, 1e30, 1e31, 1e32,
    1e33, 1e34, 1e35, 1e36, 1e37, 1e38, 1e39, 1e40, 1e41, 1e42, 1e43, 1e44, 1e45, 1e46, 1e47, 1e48,
    1e49, 1e50, 1e51, 1e52, 1e53, 1e54, 1e55, 1e56, 1e57, 1e58, 1e59, 1e60, 1e61, 1e62, 1e63, 1e64,
    1e65, 1e66, 1e67, 1e68, 1e69, 1e70, 1e71, 1e72, 1e73, 1e74, 1e75, 1e76, 1e77, 1e78, 1e79, 1e80,
    1e81, 1e82, 1e83, 1e84, 1e85, 1e86, 1e87, 1e88, 1e89, 1e90, 1e91, 1e92, 1e93, 1e94, 1e95, 1e96,
    1e97, 1e98, 1e99, 1e100, 1e101, 1e102, 1e103, 1e104, 1e105, 1e106, 1e107, 1e108, 1e109, 1e110,
    1e111, 1e112, 1e113, 1e114, 1e115, 1e116, 1e117, 1e118, 1e119, 1e120, 1e121, 1e122, 1e123,
    1e124, 1e125, 1e126, 1e127, 1e128, 1e129, 1e130, 1e131, 1e132, 1e133, 1e134, 1e135, 1e136,
    1e137, 1e138, 1e139, 1e140, 1e141, 1e142, 1e143, 1e144, 1e145, 1e146, 1e147, 1e148, 1e149,
    1e150, 1e151, 1e152, 1e153, 1e154, 1e155, 1e156, 1e157, 1e158, 1e159, 1e160, 1e161, 1e162,
    1e163, 1e164, 1e165, 1e166, 1e167, 1e168, 1e169, 1e170, 1e171, 1e172, 1e173, 1e174, 1e175,
    1e176, 1e177, 1e178, 1e179, 1e180, 1e181, 1e182, 1e183, 1e184, 1e185, 1e186, 1e187, 1e188,
    1e189, 1e190, 1e191, 1e192, 1e193, 1e194, 1e195, 1e196, 1e197, 1e198, 1e199, 1e200, 1e201,
    1e202, 1e203, 1e204, 1e205, 1e206, 1e207, 1e208, 1e209, 1e210, 1e211, 1e212, 1e213, 1e214,
    1e215, 1e216, 1e217, 1e218, 1e219, 1e220, 1e221, 1e222, 1e223, 1e224, 1e225, 1e226, 1e227,
    1e228, 1e229, 1e230, 1e231, 1e232, 1e233, 1e234, 1e235, 1e236, 1e237, 1e238, 1e239, 1e240,
    1e241, 1e242, 1e243, 1e244, 1e245, 1e246, 1e247, 1e248, 1e249, 1e250, 1e251, 1e252, 1e253,
    1e254, 1e255, 1e256, 1e257, 1e258, 1e259, 1e260, 1e261, 1e262, 1e263, 1e264, 1e265, 1e266,
    1e267, 1e268, 1e269, 1e270, 1e271, 1e272, 1e273, 1e274, 1e275, 1e276, 1e277, 1e278, 1e279,
    1e280, 1e281, 1e282, 1e283, 1e284, 1e285, 1e286, 1e287, 1e288, 1e289, 1e290, 1e291, 1e292,
    1e293, 1e294, 1e295, 1e296, 1e297, 1e298, 1e299, 1e300, 1e301, 1e302, 1e303, 1e304, 1e305,
    1e306, 1e307, 1e308,
];

//|     RAPIDJSON_ASSERT(n >= 0 && n <= 308);
// [no-equivalent: RAPIDJSON_ASSERT(n >= 0 && n <= 308): the slice index panics out of range]
//|     return e[n];
fn pow10(n: i32) -> f64 {
    POW10[n as usize]
    //| }
}
//|
//| } // namespace internal
//| RAPIDJSON_NAMESPACE_END
//|
//| #endif // RAPIDJSON_POW10_
// [no-equivalent: closing namespaces and guard]

//@ upstream: third-party/rapidjson/include/rapidjson/internal/strtod.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_STRTOD_
//| #define RAPIDJSON_STRTOD_
//|
//| #include "ieee754.h"
//| #include "biginteger.h"
//| #include "diyfp.h"
//| #include "pow10.h"
//| #include <climits>
//| #include <limits>
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//| namespace internal {
//|
// [no-equivalent: licence, include guards, includes, namespace]
//| inline double FastPath(double significand, int exp) {
fn fast_path(significand: f64, exp: i32) -> f64 {
    //|     if (exp < -308)
    if exp < -308 {
        //|         return 0.0;
        0.0
    //|     else if (exp >= 0)
    } else if exp >= 0 {
        //|         return significand * internal::Pow10(exp);
        significand * pow10(exp)
    //|     else
    } else {
        //|         return significand / internal::Pow10(-exp);
        significand / pow10(-exp)
        //| }
    }
}

//|
//| inline double StrtodNormalPrecision(double d, int p) {
fn strtod_normal_precision(mut d: f64, p: i32) -> f64 {
    //|     if (p < -308) {
    if p < -308 {
        //|         // Prevent expSum < -308, making Pow10(p) = 0
        //|         d = FastPath(d, -308);
        d = fast_path(d, -308);
        //|         d = FastPath(d, p + 308);
        d = fast_path(d, p + 308);
    //|     }
    //|     else
    } else {
        //|         d = FastPath(d, p);
        d = fast_path(d, p);
    }
    //|     return d;
    d
    //| }
}
//|
//| template <typename T>
//| inline T Min3(T a, T b, T c) {
//|     T m = a;
//|     if (m > b) m = b;
//|     if (m > c) m = c;
//|     return m;
//| }
//|
//| inline int CheckWithinHalfULP(double b, const BigInteger& d, int dExp) {
//|     const Double db(b);
//|     const uint64_t bInt = db.IntegerSignificand();
//|     const int bExp = db.IntegerExponent();
//|     const int hExp = bExp - 1;
//|
//|     int dS_Exp2 = 0, dS_Exp5 = 0, bS_Exp2 = 0, bS_Exp5 = 0, hS_Exp2 = 0, hS_Exp5 = 0;
//|
//|     // Adjust for decimal exponent
//|     if (dExp >= 0) {
//|         dS_Exp2 += dExp;
//|         dS_Exp5 += dExp;
//|     }
//|     else {
//|         bS_Exp2 -= dExp;
//|         bS_Exp5 -= dExp;
//|         hS_Exp2 -= dExp;
//|         hS_Exp5 -= dExp;
//|     }
//|
//|     // Adjust for binary exponent
//|     if (bExp >= 0)
//|         bS_Exp2 += bExp;
//|     else {
//|         dS_Exp2 -= bExp;
//|         hS_Exp2 -= bExp;
//|     }
//|
//|     // Adjust for half ulp exponent
//|     if (hExp >= 0)
//|         hS_Exp2 += hExp;
//|     else {
//|         dS_Exp2 -= hExp;
//|         bS_Exp2 -= hExp;
//|     }
//|
//|     // Remove common power of two factor from all three scaled values
//|     int common_Exp2 = Min3(dS_Exp2, bS_Exp2, hS_Exp2);
//|     dS_Exp2 -= common_Exp2;
//|     bS_Exp2 -= common_Exp2;
//|     hS_Exp2 -= common_Exp2;
//|
//|     BigInteger dS = d;
//|     dS.MultiplyPow5(static_cast<unsigned>(dS_Exp5)) <<= static_cast<unsigned>(dS_Exp2);
//|
//|     BigInteger bS(bInt);
//|     bS.MultiplyPow5(static_cast<unsigned>(bS_Exp5)) <<= static_cast<unsigned>(bS_Exp2);
//|
//|     BigInteger hS(1);
//|     hS.MultiplyPow5(static_cast<unsigned>(hS_Exp5)) <<= static_cast<unsigned>(hS_Exp2);
//|
//|     BigInteger delta(0);
//|     dS.Difference(bS, &delta);
//|
//|     return delta.Compare(hS);
//| }
//|
//| inline bool StrtodFast(double d, int p, double* result) {
//|     // Use fast path for string-to-double conversion if possible
//|     // see http://www.exploringbinary.com/fast-path-decimal-to-floating-point-conversion/
//|     if (p > 22  && p < 22 + 16) {
//|         // Fast Path Cases In Disguise
//|         d *= internal::Pow10(p - 22);
//|         p = 22;
//|     }
//|
//|     if (p >= -22 && p <= 22 && d <= 9007199254740991.0) { // 2^53 - 1
//|         *result = FastPath(d, p);
//|         return true;
//|     }
//|     else
//|         return false;
//| }
//|
//| // Compute an approximation and see if it is within 1/2 ULP
//| template<typename Ch>
//| inline bool StrtodDiyFp(const Ch* decimals, int dLen, int dExp, double* result) {
//|     uint64_t significand = 0;
//|     int i = 0;   // 2^64 - 1 = 18446744073709551615, 1844674407370955161 = 0x1999999999999999
//|     for (; i < dLen; i++) {
//|         if (significand  >  RAPIDJSON_UINT64_C2(0x19999999, 0x99999999) ||
//|             (significand == RAPIDJSON_UINT64_C2(0x19999999, 0x99999999) && decimals[i] >= Ch('5')))
//|             break;
//|         significand = significand * 10u + static_cast<unsigned>(decimals[i] - Ch('0'));
//|     }
//|
//|     if (i < dLen && decimals[i] >= Ch('5')) // Rounding
//|         significand++;
//|
//|     int remaining = dLen - i;
//|     const int kUlpShift = 3;
//|     const int kUlp = 1 << kUlpShift;
//|     int64_t error = (remaining == 0) ? 0 : kUlp / 2;
//|
//|     DiyFp v(significand, 0);
//|     v = v.Normalize();
//|     error <<= -v.e;
//|
//|     dExp += remaining;
//|
//|     int actualExp;
//|     DiyFp cachedPower = GetCachedPower10(dExp, &actualExp);
//|     if (actualExp != dExp) {
//|         static const DiyFp kPow10[] = {
//|             DiyFp(RAPIDJSON_UINT64_C2(0xa0000000, 0x00000000), -60),  // 10^1
//|             DiyFp(RAPIDJSON_UINT64_C2(0xc8000000, 0x00000000), -57),  // 10^2
//|             DiyFp(RAPIDJSON_UINT64_C2(0xfa000000, 0x00000000), -54),  // 10^3
//|             DiyFp(RAPIDJSON_UINT64_C2(0x9c400000, 0x00000000), -50),  // 10^4
//|             DiyFp(RAPIDJSON_UINT64_C2(0xc3500000, 0x00000000), -47),  // 10^5
//|             DiyFp(RAPIDJSON_UINT64_C2(0xf4240000, 0x00000000), -44),  // 10^6
//|             DiyFp(RAPIDJSON_UINT64_C2(0x98968000, 0x00000000), -40)   // 10^7
//|         };
//|         int adjustment = dExp - actualExp;
//|         RAPIDJSON_ASSERT(adjustment >= 1 && adjustment < 8);
//|         v = v * kPow10[adjustment - 1];
//|         if (dLen + adjustment > 19) // has more digits than decimal digits in 64-bit
//|             error += kUlp / 2;
//|     }
//|
//|     v = v * cachedPower;
//|
//|     error += kUlp + (error == 0 ? 0 : 1);
//|
//|     const int oldExp = v.e;
//|     v = v.Normalize();
//|     error <<= oldExp - v.e;
//|
//|     const int effectiveSignificandSize = Double::EffectiveSignificandSize(64 + v.e);
//|     int precisionSize = 64 - effectiveSignificandSize;
//|     if (precisionSize + kUlpShift >= 64) {
//|         int scaleExp = (precisionSize + kUlpShift) - 63;
//|         v.f >>= scaleExp;
//|         v.e += scaleExp;
//|         error = (error >> scaleExp) + 1 + kUlp;
//|         precisionSize -= scaleExp;
//|     }
//|
//|     DiyFp rounded(v.f >> precisionSize, v.e + precisionSize);
//|     const uint64_t precisionBits = (v.f & ((uint64_t(1) << precisionSize) - 1)) * kUlp;
//|     const uint64_t halfWay = (uint64_t(1) << (precisionSize - 1)) * kUlp;
//|     if (precisionBits >= halfWay + static_cast<unsigned>(error)) {
//|         rounded.f++;
//|         if (rounded.f & (DiyFp::kDpHiddenBit << 1)) { // rounding overflows mantissa (issue #340)
//|             rounded.f >>= 1;
//|             rounded.e++;
//|         }
//|     }
//|
//|     *result = rounded.ToDouble();
//|
//|     return halfWay - static_cast<unsigned>(error) >= precisionBits || precisionBits >= halfWay + static_cast<unsigned>(error);
//| }
//|
//| template<typename Ch>
//| inline double StrtodBigInteger(double approx, const Ch* decimals, int dLen, int dExp) {
//|     RAPIDJSON_ASSERT(dLen >= 0);
//|     const BigInteger dInt(decimals, static_cast<unsigned>(dLen));
//|     Double a(approx);
//|     int cmp = CheckWithinHalfULP(a.Value(), dInt, dExp);
//|     if (cmp < 0)
//|         return a.Value();  // within half ULP
//|     else if (cmp == 0) {
//|         // Round towards even
//|         if (a.Significand() & 1)
//|             return a.NextPositiveDouble();
//|         else
//|             return a.Value();
//|     }
//|     else // adjustment
//|         return a.NextPositiveDouble();
//| }
//|
//| template<typename Ch>
//| inline double StrtodFullPrecision(double d, int p, const Ch* decimals, size_t length, size_t decimalPosition, int exp) {
//|     RAPIDJSON_ASSERT(d >= 0.0);
//|     RAPIDJSON_ASSERT(length >= 1);
//|
//|     double result = 0.0;
//|     if (StrtodFast(d, p, &result))
//|         return result;
//|
//|     RAPIDJSON_ASSERT(length <= INT_MAX);
//|     int dLen = static_cast<int>(length);
//|
//|     RAPIDJSON_ASSERT(length >= decimalPosition);
//|     RAPIDJSON_ASSERT(length - decimalPosition <= INT_MAX);
//|     int dExpAdjust = static_cast<int>(length - decimalPosition);
//|
//|     RAPIDJSON_ASSERT(exp >= INT_MIN + dExpAdjust);
//|     int dExp = exp - dExpAdjust;
//|
//|     // Make sure length+dExp does not overflow
//|     RAPIDJSON_ASSERT(dExp <= INT_MAX - dLen);
//|
//|     // Trim leading zeros
//|     while (dLen > 0 && *decimals == '0') {
//|         dLen--;
//|         decimals++;
//|     }
//|
//|     // Trim trailing zeros
//|     while (dLen > 0 && decimals[dLen - 1] == '0') {
//|         dLen--;
//|         dExp++;
//|     }
//|
//|     if (dLen == 0) { // Buffer only contains zeros.
//|         return 0.0;
//|     }
//|
//|     // Trim right-most digits
//|     const int kMaxDecimalDigit = 767 + 1;
//|     if (dLen > kMaxDecimalDigit) {
//|         dExp += dLen - kMaxDecimalDigit;
//|         dLen = kMaxDecimalDigit;
//|     }
//|
//|     // If too small, underflow to zero.
//|     // Any x <= 10^-324 is interpreted as zero.
//|     if (dLen + dExp <= -324)
//|         return 0.0;
//|
//|     // If too large, overflow to infinity.
//|     // Any x >= 10^309 is interpreted as +infinity.
//|     if (dLen + dExp > 309)
//|         return std::numeric_limits<double>::infinity();
//|
//|     if (StrtodDiyFp(decimals, dLen, dExp, &result))
//|         return result;
//|
//|     // Use approximation from StrtodDiyFp and make adjustment with BigInteger comparison
//|     return StrtodBigInteger(result, decimals, dLen, dExp);
//| }
//|
//| } // namespace internal
//| RAPIDJSON_NAMESPACE_END
//|
//| #endif // RAPIDJSON_STRTOD_
// [no-equivalent: Min3, CheckWithinHalfULP, StrtodFast, StrtodDiyFp, StrtodBigInteger, StrtodFullPrecision (full precision parsing is not ported: the Reader uses normal precision only), closing guards]

//@ upstream: third-party/rapidjson/include/rapidjson/reader.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_READER_H_
//| #define RAPIDJSON_READER_H_
//|
//| /*! \file reader.h */
//|
//| #include "allocators.h"
//| #include "stream.h"
//| #include "encodedstream.h"
//| #include "internal/clzll.h"
//| #include "internal/meta.h"
//| #include "internal/stack.h"
//| #include "internal/strtod.h"
//| #include <limits>
//|
//| #if defined(RAPIDJSON_SIMD) && defined(_MSC_VER)
//| #include <intrin.h>
//| #pragma intrinsic(_BitScanForward)
//| #endif
//| #ifdef RAPIDJSON_SSE42
//| #include <nmmintrin.h>
//| #elif defined(RAPIDJSON_SSE2)
//| #include <emmintrin.h>
//| #elif defined(RAPIDJSON_NEON)
//| #include <arm_neon.h>
//| #endif
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(old-style-cast)
//| RAPIDJSON_DIAG_OFF(padded)
//| RAPIDJSON_DIAG_OFF(switch-enum)
//| #elif defined(_MSC_VER)
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(4127)  // conditional expression is constant
//| RAPIDJSON_DIAG_OFF(4702)  // unreachable code
//| #endif
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(effc++)
//| #endif
//|
//| //!@cond RAPIDJSON_HIDDEN_FROM_DOXYGEN
//| #define RAPIDJSON_NOTHING /* deliberately empty */
//| #ifndef RAPIDJSON_PARSE_ERROR_EARLY_RETURN
//| #define RAPIDJSON_PARSE_ERROR_EARLY_RETURN(value) \
//|     RAPIDJSON_MULTILINEMACRO_BEGIN \
//|     if (RAPIDJSON_UNLIKELY(HasParseError())) { return value; } \
//|     RAPIDJSON_MULTILINEMACRO_END
//| #endif
//| #define RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID \
//|     RAPIDJSON_PARSE_ERROR_EARLY_RETURN(RAPIDJSON_NOTHING)
//| //!@endcond
//|
//| /*! \def RAPIDJSON_PARSE_ERROR_NORETURN
//|     \ingroup RAPIDJSON_ERRORS
//|     \brief Macro to indicate a parse error.
//|     \param parseErrorCode \ref rapidjson::ParseErrorCode of the error
//|     \param offset  position of the error in JSON input (\c size_t)
//|
//|     This macros can be used as a customization point for the internal
//|     error handling mechanism of RapidJSON.
//|
//|     A common usage model is to throw an exception instead of requiring the
//|     caller to explicitly check the \ref rapidjson::GenericReader::Parse's
//|     return value:
//|
//|     \code
//|     #define RAPIDJSON_PARSE_ERROR_NORETURN(parseErrorCode,offset) \
//|        throw ParseException(parseErrorCode, #parseErrorCode, offset)
//|
//|     #include <stdexcept>               // std::runtime_error
//|     #include "rapidjson/error/error.h" // rapidjson::ParseResult
//|
//|     struct ParseException : std::runtime_error, rapidjson::ParseResult {
//|       ParseException(rapidjson::ParseErrorCode code, const char* msg, size_t offset)
//|         : std::runtime_error(msg), ParseResult(code, offset) {}
//|     };
//|
//|     #include "rapidjson/reader.h"
//|     \endcode
//|
//|     \see RAPIDJSON_PARSE_ERROR, rapidjson::GenericReader::Parse
//|  */
//| #ifndef RAPIDJSON_PARSE_ERROR_NORETURN
//| #define RAPIDJSON_PARSE_ERROR_NORETURN(parseErrorCode, offset) \
//|     RAPIDJSON_MULTILINEMACRO_BEGIN \
//|     RAPIDJSON_ASSERT(!HasParseError()); /* Error can only be assigned once */ \
//|     SetParseError(parseErrorCode, offset); \
//|     RAPIDJSON_MULTILINEMACRO_END
//| #endif
//|
//| /*! \def RAPIDJSON_PARSE_ERROR
//|     \ingroup RAPIDJSON_ERRORS
//|     \brief (Internal) macro to indicate and handle a parse error.
//|     \param parseErrorCode \ref rapidjson::ParseErrorCode of the error
//|     \param offset  position of the error in JSON input (\c size_t)
//|
//|     Invokes RAPIDJSON_PARSE_ERROR_NORETURN and stops the parsing.
//|
//|     \see RAPIDJSON_PARSE_ERROR_NORETURN
//|     \hideinitializer
//|  */
//| #ifndef RAPIDJSON_PARSE_ERROR
//| #define RAPIDJSON_PARSE_ERROR(parseErrorCode, offset) \
//|     RAPIDJSON_MULTILINEMACRO_BEGIN \
//|     RAPIDJSON_PARSE_ERROR_NORETURN(parseErrorCode, offset); \
//|     RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID; \
//|     RAPIDJSON_MULTILINEMACRO_END
//| #endif
//|
//| #include "error/error.h" // ParseErrorCode, ParseResult
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // ParseFlag
//|
//| /*! \def RAPIDJSON_PARSE_DEFAULT_FLAGS
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief User-defined kParseDefaultFlags definition.
//|
//|     User can define this as any \c ParseFlag combinations.
//| */
//| #ifndef RAPIDJSON_PARSE_DEFAULT_FLAGS
//| #define RAPIDJSON_PARSE_DEFAULT_FLAGS kParseNoFlags
//| #endif
//|
//| //! Combination of parseFlags
//| /*! \see Reader::Parse, Document::Parse, Document::ParseInsitu, Document::ParseStream
//|  */
// [no-equivalent: licence, guards, includes, SIMD includes, error macros, ParseException, default-flags macro]
//| enum ParseFlag {
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseFlags {
    //|     kParseNoFlags = 0,              //!< No flags are set.
    Default,
    //|     kParseInsituFlag = 1,           //!< In-situ(destructive) parsing.
    //|     kParseValidateEncodingFlag = 2, //!< Validate encoding of JSON strings.
    //|     kParseIterativeFlag = 4,        //!< Iterative(constant complexity in terms of function call stack size) parsing.
    // [no-equivalent: kParseInsituFlag, kParseValidateEncodingFlag, kParseIterativeFlag: the Rust parser has no such flags]
    //|     kParseStopWhenDoneFlag = 8,     //!< After parsing a complete JSON root from stream, stop further processing the rest of stream. When this flag is used, parser will not generate kParseErrorDocumentRootNotSingular error.
    StopWhenDone,
    //|     kParseFullPrecisionFlag = 16,   //!< Parse number in full precision (but slower).
    //|     kParseCommentsFlag = 32,        //!< Allow one-line (//) and multi-line (/**/) comments.
    //|     kParseNumbersAsStringsFlag = 64,    //!< Parse all numbers (ints/doubles) as strings.
    //|     kParseTrailingCommasFlag = 128, //!< Allow trailing commas at the end of objects and arrays.
    //|     kParseNanAndInfFlag = 256,      //!< Allow parsing NaN, Inf, Infinity, -Inf and -Infinity as doubles.
    //|     kParseEscapedApostropheFlag = 512,  //!< Allow escaped apostrophe in strings.
    //|     kParseDefaultFlags = RAPIDJSON_PARSE_DEFAULT_FLAGS  //!< Default parse flags. Can be customized by defining RAPIDJSON_PARSE_DEFAULT_FLAGS
    // [no-equivalent: kParseFullPrecisionFlag to kParseDefaultFlags: not ported (normal precision, no comments, no NaN/Inf, no trailing commas); the default is the first variant]
    //| };
}

//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // Handler
//|
//| /*! \class rapidjson::Handler
//|     \brief Concept for receiving events from GenericReader upon parsing.
//|     The functions return true if no error occurs. If they return false,
//|     the event publisher should terminate the process.
//| \code
//| concept Handler {
//|     typename Ch;
//|
//|     bool Null();
//|     bool Bool(bool b);
//|     bool Int(int i);
//|     bool Uint(unsigned i);
//|     bool Int64(int64_t i);
//|     bool Uint64(uint64_t i);
//|     bool Double(double d);
//|     /// enabled via kParseNumbersAsStringsFlag, string is not null-terminated (use length)
//|     bool RawNumber(const Ch* str, SizeType length, bool copy);
//|     bool String(const Ch* str, SizeType length, bool copy);
//|     bool StartObject();
//|     bool Key(const Ch* str, SizeType length, bool copy);
//|     bool EndObject(SizeType memberCount);
//|     bool StartArray();
//|     bool EndArray(SizeType elementCount);
//| };
//| \endcode
//| */
//| ///////////////////////////////////////////////////////////////////////////////
//| // BaseReaderHandler
//|
//| //! Default implementation of Handler.
//| /*! This can be used as base class of any reader handler.
//|     \note implements Handler concept
//| */
// [no-equivalent: Handler concept documentation]
//| template<typename Encoding = UTF8<>, typename Derived = void>
//| struct BaseReaderHandler {
/// `rapidjson::BaseReaderHandler`: every callback defaults to "continue" (true).
pub trait Handler {
    //|     typedef typename Encoding::Ch Ch;
    //|
    //|     typedef typename internal::SelectIf<internal::IsSame<Derived, void>, BaseReaderHandler, Derived>::Type Override;
    //|
    //|     bool Default() { return true; }
    // [no-equivalent: Ch and Override typedefs, Default(): the Rust trait methods return true themselves]
    //|     bool Null() { return static_cast<Override&>(*this).Default(); }
    fn Null(&mut self) -> bool {
        true
    }
    //|     bool Bool(bool) { return static_cast<Override&>(*this).Default(); }
    fn Bool(&mut self, _b: bool) -> bool {
        true
    }
    //|     bool Int(int) { return static_cast<Override&>(*this).Default(); }
    fn Int(&mut self, _i: i32) -> bool {
        true
    }
    //|     bool Uint(unsigned) { return static_cast<Override&>(*this).Default(); }
    fn Uint(&mut self, _u: u32) -> bool {
        true
    }
    //|     bool Int64(int64_t) { return static_cast<Override&>(*this).Default(); }
    fn Int64(&mut self, _i: i64) -> bool {
        true
    }
    //|     bool Uint64(uint64_t) { return static_cast<Override&>(*this).Default(); }
    fn Uint64(&mut self, _u: u64) -> bool {
        true
    }
    //|     bool Double(double) { return static_cast<Override&>(*this).Default(); }
    fn Double(&mut self, _d: f64) -> bool {
        true
    }
    //|     /// enabled via kParseNumbersAsStringsFlag, string is not null-terminated (use length)
    //|     bool RawNumber(const Ch* str, SizeType len, bool copy) { return static_cast<Override&>(*this).String(str, len, copy); }
    // [no-equivalent: RawNumber: only used with kParseNumbersAsStringsFlag]
    //|     bool String(const Ch*, SizeType, bool) { return static_cast<Override&>(*this).Default(); }
    fn String(&mut self, _str: &[u8], _copy: bool) -> bool {
        true
    }
    //|     bool StartObject() { return static_cast<Override&>(*this).Default(); }
    fn StartObject(&mut self) -> bool {
        true
    }
    //|     bool Key(const Ch* str, SizeType len, bool copy) { return static_cast<Override&>(*this).String(str, len, copy); }
    fn Key(&mut self, _str: &[u8], _copy: bool) -> bool {
        true
    }
    //|     bool EndObject(SizeType) { return static_cast<Override&>(*this).Default(); }
    fn EndObject(&mut self, _member_count: SizeType) -> bool {
        true
    }
    //|     bool StartArray() { return static_cast<Override&>(*this).Default(); }
    fn StartArray(&mut self) -> bool {
        true
    }
    //|     bool EndArray(SizeType) { return static_cast<Override&>(*this).Default(); }
    fn EndArray(&mut self, _element_count: SizeType) -> bool {
        true
    }
    //| };
}

//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // StreamLocalCopy
//|
//| namespace internal {
//|
//| template<typename Stream, int = StreamTraits<Stream>::copyOptimization>
//| class StreamLocalCopy;
//|
//| //! Do copy optimization.
//| template<typename Stream>
//| class StreamLocalCopy<Stream, 1> {
//| public:
//|     StreamLocalCopy(Stream& original) : s(original), original_(original) {}
//|     ~StreamLocalCopy() { original_ = s; }
//|
//|     Stream s;
//|
//| private:
//|     StreamLocalCopy& operator=(const StreamLocalCopy&) /* = delete */;
//|
//|     Stream& original_;
//| };
//|
//| //! Keep reference.
//| template<typename Stream>
//| class StreamLocalCopy<Stream, 0> {
//| public:
//|     StreamLocalCopy(Stream& original) : s(original) {}
//|
//|     Stream& s;
//|
//| private:
//|     StreamLocalCopy& operator=(const StreamLocalCopy&) /* = delete */;
//| };
//|
//| } // namespace internal
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // SkipWhitespace
//|
//| //! Skip the JSON white spaces in a stream.
//| /*! \param is A input stream for skipping white spaces.
//|     \note This function has SSE2/SSE4.2 specialization.
//| */
// [no-equivalent: StreamLocalCopy (copy optimisation of the stream)]
//| template<typename InputStream>
//| void SkipWhitespace(InputStream& is) {
//|     internal::StreamLocalCopy<InputStream> copy(is);
//|     InputStream& s(copy.s);
//|
//|     typename InputStream::Ch c;
//|     while ((c = s.Peek()) == ' ' || c == '\n' || c == '\r' || c == '\t')
//|         s.Take();
//| }
//|
//| inline const char* SkipWhitespace(const char* p, const char* end) {
//|     while (p != end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t'))
//|         ++p;
//|     return p;
//| }
// [no-equivalent: SkipWhitespace (stream and pointer overloads): Rust in Reader::skip_ws (reader.h section, GenericReader part below; the impl block cannot be split)]
//|
//| #ifdef RAPIDJSON_SSE42
//| //! Skip whitespace with SSE 4.2 pcmpistrm instruction, testing 16 8-byte characters at once.
//| inline const char *SkipWhitespace_SIMD(const char* p) {
//|     // Fast return for single non-whitespace
//|     if (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
//|         ++p;
//|     else
//|         return p;
//|
//|     // 16-byte align to the next boundary
//|     const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
//|     while (p != nextAligned)
//|         if (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
//|             ++p;
//|         else
//|             return p;
//|
//|     // The rest of string using SIMD
//|     static const char whitespace[16] = " \n\r\t";
//|     const __m128i w = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespace[0]));
//|
//|     for (;; p += 16) {
//|         const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
//|         const int r = _mm_cmpistri(w, s, _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY | _SIDD_LEAST_SIGNIFICANT | _SIDD_NEGATIVE_POLARITY);
//|         if (r != 16)    // some of characters is non-whitespace
//|             return p + r;
//|     }
//| }
//|
//| inline const char *SkipWhitespace_SIMD(const char* p, const char* end) {
//|     // Fast return for single non-whitespace
//|     if (p != end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t'))
//|         ++p;
//|     else
//|         return p;
//|
//|     // The middle of string using SIMD
//|     static const char whitespace[16] = " \n\r\t";
//|     const __m128i w = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespace[0]));
//|
//|     for (; p <= end - 16; p += 16) {
//|         const __m128i s = _mm_loadu_si128(reinterpret_cast<const __m128i *>(p));
//|         const int r = _mm_cmpistri(w, s, _SIDD_UBYTE_OPS | _SIDD_CMP_EQUAL_ANY | _SIDD_LEAST_SIGNIFICANT | _SIDD_NEGATIVE_POLARITY);
//|         if (r != 16)    // some of characters is non-whitespace
//|             return p + r;
//|     }
//|
//|     return SkipWhitespace(p, end);
//| }
//|
//| #elif defined(RAPIDJSON_SSE2)
//|
//| //! Skip whitespace with SSE2 instructions, testing 16 8-byte characters at once.
//| inline const char *SkipWhitespace_SIMD(const char* p) {
//|     // Fast return for single non-whitespace
//|     if (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
//|         ++p;
//|     else
//|         return p;
//|
//|     // 16-byte align to the next boundary
//|     const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
//|     while (p != nextAligned)
//|         if (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
//|             ++p;
//|         else
//|             return p;
//|
//|     // The rest of string
//|     #define C16(c) { c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c }
//|     static const char whitespaces[4][16] = { C16(' '), C16('\n'), C16('\r'), C16('\t') };
//|     #undef C16
//|
//|     const __m128i w0 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[0][0]));
//|     const __m128i w1 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[1][0]));
//|     const __m128i w2 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[2][0]));
//|     const __m128i w3 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[3][0]));
//|
//|     for (;; p += 16) {
//|         const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
//|         __m128i x = _mm_cmpeq_epi8(s, w0);
//|         x = _mm_or_si128(x, _mm_cmpeq_epi8(s, w1));
//|         x = _mm_or_si128(x, _mm_cmpeq_epi8(s, w2));
//|         x = _mm_or_si128(x, _mm_cmpeq_epi8(s, w3));
//|         unsigned short r = static_cast<unsigned short>(~_mm_movemask_epi8(x));
//|         if (r != 0) {   // some of characters may be non-whitespace
//| #ifdef _MSC_VER         // Find the index of first non-whitespace
//|             unsigned long offset;
//|             _BitScanForward(&offset, r);
//|             return p + offset;
//| #else
//|             return p + __builtin_ffs(r) - 1;
//| #endif
//|         }
//|     }
//| }
//|
//| inline const char *SkipWhitespace_SIMD(const char* p, const char* end) {
//|     // Fast return for single non-whitespace
//|     if (p != end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t'))
//|         ++p;
//|     else
//|         return p;
//|
//|     // The rest of string
//|     #define C16(c) { c, c, c, c, c, c, c, c, c, c, c, c, c, c, c, c }
//|     static const char whitespaces[4][16] = { C16(' '), C16('\n'), C16('\r'), C16('\t') };
//|     #undef C16
//|
//|     const __m128i w0 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[0][0]));
//|     const __m128i w1 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[1][0]));
//|     const __m128i w2 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[2][0]));
//|     const __m128i w3 = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&whitespaces[3][0]));
//|
//|     for (; p <= end - 16; p += 16) {
//|         const __m128i s = _mm_loadu_si128(reinterpret_cast<const __m128i *>(p));
//|         __m128i x = _mm_cmpeq_epi8(s, w0);
//|         x = _mm_or_si128(x, _mm_cmpeq_epi8(s, w1));
//|         x = _mm_or_si128(x, _mm_cmpeq_epi8(s, w2));
//|         x = _mm_or_si128(x, _mm_cmpeq_epi8(s, w3));
//|         unsigned short r = static_cast<unsigned short>(~_mm_movemask_epi8(x));
//|         if (r != 0) {   // some of characters may be non-whitespace
//| #ifdef _MSC_VER         // Find the index of first non-whitespace
//|             unsigned long offset;
//|             _BitScanForward(&offset, r);
//|             return p + offset;
//| #else
//|             return p + __builtin_ffs(r) - 1;
//| #endif
//|         }
//|     }
//|
//|     return SkipWhitespace(p, end);
//| }
//|
//| #elif defined(RAPIDJSON_NEON)
//|
//| //! Skip whitespace with ARM Neon instructions, testing 16 8-byte characters at once.
//| inline const char *SkipWhitespace_SIMD(const char* p) {
//|     // Fast return for single non-whitespace
//|     if (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
//|         ++p;
//|     else
//|         return p;
//|
//|     // 16-byte align to the next boundary
//|     const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
//|     while (p != nextAligned)
//|         if (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t')
//|             ++p;
//|         else
//|             return p;
//|
//|     const uint8x16_t w0 = vmovq_n_u8(' ');
//|     const uint8x16_t w1 = vmovq_n_u8('\n');
//|     const uint8x16_t w2 = vmovq_n_u8('\r');
//|     const uint8x16_t w3 = vmovq_n_u8('\t');
//|
//|     for (;; p += 16) {
//|         const uint8x16_t s = vld1q_u8(reinterpret_cast<const uint8_t *>(p));
//|         uint8x16_t x = vceqq_u8(s, w0);
//|         x = vorrq_u8(x, vceqq_u8(s, w1));
//|         x = vorrq_u8(x, vceqq_u8(s, w2));
//|         x = vorrq_u8(x, vceqq_u8(s, w3));
//|
//|         x = vmvnq_u8(x);                       // Negate
//|         x = vrev64q_u8(x);                     // Rev in 64
//|         uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);   // extract
//|         uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);  // extract
//|
//|         if (low == 0) {
//|             if (high != 0) {
//|                 uint32_t lz = internal::clzll(high);
//|                 return p + 8 + (lz >> 3);
//|             }
//|         } else {
//|             uint32_t lz = internal::clzll(low);
//|             return p + (lz >> 3);
//|         }
//|     }
//| }
//|
//| inline const char *SkipWhitespace_SIMD(const char* p, const char* end) {
//|     // Fast return for single non-whitespace
//|     if (p != end && (*p == ' ' || *p == '\n' || *p == '\r' || *p == '\t'))
//|         ++p;
//|     else
//|         return p;
//|
//|     const uint8x16_t w0 = vmovq_n_u8(' ');
//|     const uint8x16_t w1 = vmovq_n_u8('\n');
//|     const uint8x16_t w2 = vmovq_n_u8('\r');
//|     const uint8x16_t w3 = vmovq_n_u8('\t');
//|
//|     for (; p <= end - 16; p += 16) {
//|         const uint8x16_t s = vld1q_u8(reinterpret_cast<const uint8_t *>(p));
//|         uint8x16_t x = vceqq_u8(s, w0);
//|         x = vorrq_u8(x, vceqq_u8(s, w1));
//|         x = vorrq_u8(x, vceqq_u8(s, w2));
//|         x = vorrq_u8(x, vceqq_u8(s, w3));
//|
//|         x = vmvnq_u8(x);                       // Negate
//|         x = vrev64q_u8(x);                     // Rev in 64
//|         uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);   // extract
//|         uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);  // extract
//|
//|         if (low == 0) {
//|             if (high != 0) {
//|                 uint32_t lz = internal::clzll(high);
//|                 return p + 8 + (lz >> 3);
//|             }
//|         } else {
//|             uint32_t lz = internal::clzll(low);
//|             return p + (lz >> 3);
//|         }
//|     }
//|
//|     return SkipWhitespace(p, end);
//| }
//|
//| #endif // RAPIDJSON_NEON
//|
//| #ifdef RAPIDJSON_SIMD
//| //! Template function specialization for InsituStringStream
//| template<> inline void SkipWhitespace(InsituStringStream& is) {
//|     is.src_ = const_cast<char*>(SkipWhitespace_SIMD(is.src_));
//| }
//|
//| //! Template function specialization for StringStream
//| template<> inline void SkipWhitespace(StringStream& is) {
//|     is.src_ = SkipWhitespace_SIMD(is.src_);
//| }
//|
//| template<> inline void SkipWhitespace(EncodedInputStream<UTF8<>, MemoryStream>& is) {
//|     is.is_.src_ = SkipWhitespace_SIMD(is.is_.src_, is.is_.end_);
//| }
//| #endif // RAPIDJSON_SIMD
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // GenericReader
//|
//| //! SAX-style JSON parser. Use \ref Reader for UTF8 encoding and default allocator.
//| /*! GenericReader parses JSON text from a stream, and send events synchronously to an
//|     object implementing Handler concept.
//|
//|     It needs to allocate a stack for storing a single decoded string during
//|     non-destructive parsing.
//|
//|     For in-situ parsing, the decoded string is directly written to the source
//|     text string, no temporary buffer is required.
//|
//|     A GenericReader object can be reused for parsing multiple JSON text.
//|
//|     \tparam SourceEncoding Encoding of the input stream.
//|     \tparam TargetEncoding Encoding of the parse output.
//|     \tparam StackAllocator Allocator type for stack.
//| */
// [no-equivalent: SIMD (SSE2, SSE4.2, NEON) SkipWhitespace overloads and their specialisations, GenericReader doc]
// [gap: Rust-only] Default: the Rust trait for Reader::new (C has the one constructor, reader.h 547-548, 543-548 with its doc)
impl Default for Reader {
    fn default() -> Self {
        Self::new()
    }
}

// [gap: ParseError: ParseResult of error.h (code_ and offset_, constructor ParseResult(code, offset), error.h 106-141), with Res the Result that carries it]
/// A parse failure: the error code and the offset it is reported at.
#[derive(Clone, Copy, Debug)]
struct ParseError {
    code: ParseErrorCode,
    offset: usize,
}

type Res<T = ()> = Result<T, ParseError>;

//| template <typename SourceEncoding, typename TargetEncoding, typename StackAllocator = CrtAllocator>
//| class GenericReader {
//| public:
//|     typedef typename SourceEncoding::Ch Ch; //!< SourceEncoding character type
impl Reader {
    //|
    //|     //! Constructor.
    //|     /*! \param stackAllocator Optional allocator for allocating stack memory. (Only use for non-destructive parsing)
    //|         \param stackCapacity stack capacity in bytes for storing a single decoded string.  (Only use for non-destructive parsing)
    //|     */
    //|     GenericReader(StackAllocator* stackAllocator = 0, size_t stackCapacity = kDefaultStackCapacity) :
    //|         stack_(stackAllocator, stackCapacity), parseResult_(), state_(IterativeParsingStartState) {}
    pub fn new() -> Self {
        Self {
            code: kParseErrorNone,
            offset: 0,
            depth: 0,
            max_depth: usize::MAX,
        }
    }
    // [gap: Rust-only] Reader::with_max_depth: a depth cap, C has no such limit (the iterative parser is the only deep-input guard)
    /// A reader that stops with `kParseErrorTermination` at `max_depth` nested containers.
    pub fn with_max_depth(max_depth: usize) -> Self {
        Self {
            max_depth,
            ..Self::new()
        }
    }

    //|
    //|     //! Parse JSON text.
    //|     /*! \tparam parseFlags Combination of \ref ParseFlag.
    //|         \tparam InputStream Type of input stream, implementing Stream concept.
    //|         \tparam Handler Type of handler, implementing Handler concept.
    //|         \param is Input stream to be parsed.
    //|         \param handler The handler to receive events.
    //|         \return Whether the parsing is successful.
    //|     */
    //|     template <unsigned parseFlags, typename InputStream, typename Handler>
    //|     ParseResult Parse(InputStream& is, Handler& handler) {
    //|         if (parseFlags & kParseIterativeFlag)
    //|             return IterativeParse<parseFlags>(is, handler);
    //|
    //|         parseResult_.Clear();
    //|
    //|         ClearStackOnExit scope(*this);
    /// `Parse<flags>(is, handler)`. Returns true on success.
    pub fn parse<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        flags: ParseFlags,
    ) -> bool {
        self.code = kParseErrorNone;
        self.offset = 0;
        self.depth = 0;
        if let Err(e) = self.parse_inner(is, handler, flags) {
            self.code = e.code;
            self.offset = e.offset;
        }
        !self.HasParseError()
    }
    //|
    //|         SkipWhitespaceAndComments<parseFlags>(is);
    //|         RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_);
    //|
    //|         if (RAPIDJSON_UNLIKELY(is.Peek() == '\0')) {
    //|             RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorDocumentEmpty, is.Tell());
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_);
    //|         }
    //|         else {
    //|             ParseValue<parseFlags>(is, handler);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_);
    //|
    //|             if (!(parseFlags & kParseStopWhenDoneFlag)) {
    //|                 SkipWhitespaceAndComments<parseFlags>(is);
    //|                 RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_);
    //|
    //|                 if (RAPIDJSON_UNLIKELY(is.Peek() != '\0')) {
    //|                     RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorDocumentRootNotSingular, is.Tell());
    //|                     RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_);
    //|                 }
    //|             }
    //|         }
    //|
    //|         return parseResult_;
    //|     }
    // [no-equivalent: body of Parse (SkipWhitespaceAndComments, the empty-document and root-singular checks, ParseValue): Rust in Reader::parse_inner (below, reader.h section)]
    //|
    //|     //! Parse JSON text (with \ref kParseDefaultFlags)
    //|     /*! \tparam InputStream Type of input stream, implementing Stream concept
    //|         \tparam Handler Type of handler, implementing Handler concept.
    //|         \param is Input stream to be parsed.
    //|         \param handler The handler to receive events.
    //|         \return Whether the parsing is successful.
    //|     */
    //|     template <typename InputStream, typename Handler>
    //|     ParseResult Parse(InputStream& is, Handler& handler) {
    //|         return Parse<kParseDefaultFlags>(is, handler);
    //|     }
    pub fn Parse<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        flags: ParseFlags,
    ) -> bool {
        self.parse(is, handler, flags)
    }
    // [gap: ports the body of Parse (reader.h 566-590): the Rust returns Result and `parse` records the code and offset]
    fn parse_inner<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        flags: ParseFlags,
    ) -> Res {
        Self::skip_ws(is);
        if is.Peek() == 0 {
            return Self::error(kParseErrorDocumentEmpty, is.Tell());
        }
        self.parse_value(is, handler)?;
        if flags != ParseFlags::StopWhenDone {
            Self::skip_ws(is);
            if is.Peek() != 0 {
                return Self::error(kParseErrorDocumentRootNotSingular, is.Tell());
            }
        }
        Ok(())
    }
    //|
    //|     //! Initialize JSON text token-by-token parsing
    //|     /*!
    //|      */
    //|     void IterativeParseInit() {
    //|         parseResult_.Clear();
    //|         state_ = IterativeParsingStartState;
    //|     }
    //|
    //|     //! Parse one token from JSON text
    //|     /*! \tparam InputStream Type of input stream, implementing Stream concept
    //|         \tparam Handler Type of handler, implementing Handler concept.
    //|         \param is Input stream to be parsed.
    //|         \param handler The handler to receive events.
    //|         \return Whether the parsing is successful.
    //|      */
    //|     template <unsigned parseFlags, typename InputStream, typename Handler>
    //|     bool IterativeParseNext(InputStream& is, Handler& handler) {
    //|         while (RAPIDJSON_LIKELY(is.Peek() != '\0')) {
    //|             SkipWhitespaceAndComments<parseFlags>(is);
    //|
    //|             Token t = Tokenize(is.Peek());
    //|             IterativeParsingState n = Predict(state_, t);
    //|             IterativeParsingState d = Transit<parseFlags>(state_, t, n, is, handler);
    //|
    //|             // If we've finished or hit an error...
    //|             if (RAPIDJSON_UNLIKELY(IsIterativeParsingCompleteState(d))) {
    //|                 // Report errors.
    //|                 if (d == IterativeParsingErrorState) {
    //|                     HandleError(state_, is);
    //|                     return false;
    //|                 }
    //|
    //|                 // Transition to the finish state.
    //|                 RAPIDJSON_ASSERT(d == IterativeParsingFinishState);
    //|                 state_ = d;
    //|
    //|                 // If StopWhenDone is not set...
    //|                 if (!(parseFlags & kParseStopWhenDoneFlag)) {
    //|                     // ... and extra non-whitespace data is found...
    //|                     SkipWhitespaceAndComments<parseFlags>(is);
    //|                     if (is.Peek() != '\0') {
    //|                         // ... this is considered an error.
    //|                         HandleError(state_, is);
    //|                         return false;
    //|                     }
    //|                 }
    //|
    //|                 // Success! We are done!
    //|                 return true;
    //|             }
    //|
    //|             // Transition to the new state.
    //|             state_ = d;
    //|
    //|             // If we parsed anything other than a delimiter, we invoked the handler, so we can return true now.
    //|             if (!IsIterativeParsingDelimiterState(n))
    //|                 return true;
    //|         }
    //|
    //|         // We reached the end of file.
    //|         stack_.Clear();
    //|
    //|         if (state_ != IterativeParsingFinishState) {
    //|             HandleError(state_, is);
    //|             return false;
    //|         }
    //|
    //|         return true;
    //|     }
    //|
    //|     //! Check if token-by-token parsing JSON text is complete
    //|     /*! \return Whether the JSON has been fully decoded.
    //|      */
    //|     RAPIDJSON_FORCEINLINE bool IterativeParseComplete() const {
    //|         return IsIterativeParsingCompleteState(state_);
    //|     }
    //|
    // [no-equivalent: IterativeParseInit, IterativeParseNext, IterativeParseComplete: not ported]
    //|     //! Whether a parse error has occurred in the last parsing.
    //|     bool HasParseError() const { return parseResult_.IsError(); }
    pub fn HasParseError(&self) -> bool {
        self.code != kParseErrorNone
    }
    //|
    //|     //! Get the \ref ParseErrorCode of last parsing.
    //|     ParseErrorCode GetParseErrorCode() const { return parseResult_.Code(); }
    pub fn GetParseErrorCode(&self) -> ParseErrorCode {
        self.code
    }
    //|
    //|     //! Get the position of last parsing error in input, 0 otherwise.
    //|     size_t GetErrorOffset() const { return parseResult_.Offset(); }
    pub fn GetErrorOffset(&self) -> usize {
        self.offset
    }
    //|
    //| protected:
    // [no-equivalent: protected:]
    //|     void SetParseError(ParseErrorCode code, size_t offset) { parseResult_.Set(code, offset); }
    fn error<T>(code: ParseErrorCode, offset: usize) -> Res<T> {
        Err(ParseError { code, offset })
    }
    //|
    //| private:
    //|     // Prohibit copy constructor & assignment operator.
    //|     GenericReader(const GenericReader&);
    //|     GenericReader& operator=(const GenericReader&);
    //|
    //|     void ClearStack() { stack_.Clear(); }
    //|
    //|     // clear stack on any exit from ParseStream, e.g. due to exception
    //|     struct ClearStackOnExit {
    //|         explicit ClearStackOnExit(GenericReader& r) : r_(r) {}
    //|         ~ClearStackOnExit() { r_.ClearStack(); }
    //|     private:
    //|         GenericReader& r_;
    //|         ClearStackOnExit(const ClearStackOnExit&);
    //|         ClearStackOnExit& operator=(const ClearStackOnExit&);
    //|     };
    //|
    // [no-equivalent: private copy constructor, ClearStack, ClearStackOnExit]
    //|     template<unsigned parseFlags, typename InputStream>
    //|     void SkipWhitespaceAndComments(InputStream& is) {
    //|         SkipWhitespace(is);
    //|
    //|         if (parseFlags & kParseCommentsFlag) {
    //|             while (RAPIDJSON_UNLIKELY(Consume(is, '/'))) {
    //|                 if (Consume(is, '*')) {
    //|                     while (true) {
    //|                         if (RAPIDJSON_UNLIKELY(is.Peek() == '\0'))
    //|                             RAPIDJSON_PARSE_ERROR(kParseErrorUnspecificSyntaxError, is.Tell());
    //|                         else if (Consume(is, '*')) {
    //|                             if (Consume(is, '/'))
    //|                                 break;
    //|                         }
    //|                         else
    //|                             is.Take();
    //|                     }
    //|                 }
    //|                 else if (RAPIDJSON_LIKELY(Consume(is, '/')))
    //|                     while (is.Peek() != '\0' && is.Take() != '\n') {}
    //|                 else
    //|                     RAPIDJSON_PARSE_ERROR(kParseErrorUnspecificSyntaxError, is.Tell());
    //|
    //|                 SkipWhitespace(is);
    //|             }
    //|         }
    // [no-equivalent: kParseCommentsFlag handling of SkipWhitespaceAndComments (comment skipping): not ported, skip_ws skips whitespace only]
    //|     }
    fn skip_ws(is: &mut AutoUTFInputStream<'_>) {
        while matches!(is.Peek(), 0x20 | 0x0A | 0x0D | 0x09) {
            is.Take();
        }
    }
    // [gap: Rust-only] depth cap: C has no equivalent in the recursive parser
    /// Consumes the opening bracket, applies the depth cap, parses the container.
    fn parse_container<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        is_object: bool,
    ) -> Res {
        is.Take(); // '{' or '['
        if self.depth + 1 >= self.max_depth {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        self.depth += 1;
        let r = if is_object {
            self.parse_object(is, handler)
        } else {
            self.parse_array(is, handler)
        };
        self.depth -= 1;
        r
    }
    //|
    //|     // Parse object: { string : value, ... }
    //|     template<unsigned parseFlags, typename InputStream, typename Handler>
    //|     void ParseObject(InputStream& is, Handler& handler) {
    //|         RAPIDJSON_ASSERT(is.Peek() == '{');
    //|         is.Take();  // Skip '{'
    //|
    //|         if (RAPIDJSON_UNLIKELY(!handler.StartObject()))
    //|             RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|
    //|         SkipWhitespaceAndComments<parseFlags>(is);
    //|         RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|
    //|         if (Consume(is, '}')) {
    //|             if (RAPIDJSON_UNLIKELY(!handler.EndObject(0)))  // empty object
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|             return;
    //|         }
    //|
    //|         for (SizeType memberCount = 0;;) {
    //|             if (RAPIDJSON_UNLIKELY(is.Peek() != '"'))
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissName, is.Tell());
    //|
    //|             ParseString<parseFlags>(is, handler, true);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|
    //|             SkipWhitespaceAndComments<parseFlags>(is);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|
    //|             if (RAPIDJSON_UNLIKELY(!Consume(is, ':')))
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissColon, is.Tell());
    //|
    //|             SkipWhitespaceAndComments<parseFlags>(is);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|
    //|             ParseValue<parseFlags>(is, handler);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|
    //|             SkipWhitespaceAndComments<parseFlags>(is);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|
    //|             ++memberCount;
    //|
    //|             switch (is.Peek()) {
    //|                 case ',':
    //|                     is.Take();
    //|                     SkipWhitespaceAndComments<parseFlags>(is);
    //|                     RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|                     break;
    //|                 case '}':
    //|                     is.Take();
    //|                     if (RAPIDJSON_UNLIKELY(!handler.EndObject(memberCount)))
    //|                         RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|                     return;
    //|                 default:
    //|                     RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissCommaOrCurlyBracket, is.Tell()); break; // This useless break is only for making warning and coverage happy
    //|             }
    //|
    //|             if (parseFlags & kParseTrailingCommasFlag) {
    //|                 if (is.Peek() == '}') {
    //|                     if (RAPIDJSON_UNLIKELY(!handler.EndObject(memberCount)))
    //|                         RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|                     is.Take();
    //|                     return;
    //|                 }
    //|             }
    //|         }
    //|     }
    fn parse_object<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
    ) -> Res {
        if !handler.StartObject() {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        Self::skip_ws(is);
        if Self::consume(is, b'}') {
            if !handler.EndObject(0) {
                return Self::error(kParseErrorTermination, is.Tell());
            }
            return Ok(());
        }
        let mut member_count: SizeType = 0;
        loop {
            if is.Peek() != b'"' as u32 {
                return Self::error(kParseErrorObjectMissName, is.Tell());
            }
            self.parse_string(is, handler, true)?;
            Self::skip_ws(is);
            if !Self::consume(is, b':') {
                return Self::error(kParseErrorObjectMissColon, is.Tell());
            }
            Self::skip_ws(is);
            self.parse_value(is, handler)?;
            Self::skip_ws(is);
            member_count = member_count.wrapping_add(1);
            match is.Peek() {
                0x2C => {
                    is.Take();
                    Self::skip_ws(is);
                }
                0x7D => {
                    is.Take();
                    if !handler.EndObject(member_count) {
                        return Self::error(kParseErrorTermination, is.Tell());
                    }
                    return Ok(());
                }
                _ => return Self::error(kParseErrorObjectMissCommaOrCurlyBracket, is.Tell()),
            }
        }
    }
    //|
    //|     // Parse array: [ value, ... ]
    //|     template<unsigned parseFlags, typename InputStream, typename Handler>
    //|     void ParseArray(InputStream& is, Handler& handler) {
    //|         RAPIDJSON_ASSERT(is.Peek() == '[');
    //|         is.Take();  // Skip '['
    //|
    //|         if (RAPIDJSON_UNLIKELY(!handler.StartArray()))
    //|             RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|
    //|         SkipWhitespaceAndComments<parseFlags>(is);
    //|         RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|
    //|         if (Consume(is, ']')) {
    //|             if (RAPIDJSON_UNLIKELY(!handler.EndArray(0))) // empty array
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|             return;
    //|         }
    //|
    //|         for (SizeType elementCount = 0;;) {
    //|             ParseValue<parseFlags>(is, handler);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|
    //|             ++elementCount;
    //|             SkipWhitespaceAndComments<parseFlags>(is);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|
    //|             if (Consume(is, ',')) {
    //|                 SkipWhitespaceAndComments<parseFlags>(is);
    //|                 RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|             }
    //|             else if (Consume(is, ']')) {
    //|                 if (RAPIDJSON_UNLIKELY(!handler.EndArray(elementCount)))
    //|                     RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|                 return;
    //|             }
    //|             else
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorArrayMissCommaOrSquareBracket, is.Tell());
    //|
    //|             if (parseFlags & kParseTrailingCommasFlag) {
    //|                 if (is.Peek() == ']') {
    //|                     if (RAPIDJSON_UNLIKELY(!handler.EndArray(elementCount)))
    //|                         RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|                     is.Take();
    //|                     return;
    //|                 }
    //|             }
    //|         }
    //|     }
    fn parse_array<H: Handler>(&mut self, is: &mut AutoUTFInputStream<'_>, handler: &mut H) -> Res {
        if !handler.StartArray() {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        Self::skip_ws(is);
        if Self::consume(is, b']') {
            if !handler.EndArray(0) {
                return Self::error(kParseErrorTermination, is.Tell());
            }
            return Ok(());
        }
        let mut element_count: SizeType = 0;
        loop {
            self.parse_value(is, handler)?;
            element_count = element_count.wrapping_add(1);
            Self::skip_ws(is);
            if Self::consume(is, b',') {
                Self::skip_ws(is);
            } else if Self::consume(is, b']') {
                if !handler.EndArray(element_count) {
                    return Self::error(kParseErrorTermination, is.Tell());
                }
                return Ok(());
            } else {
                return Self::error(kParseErrorArrayMissCommaOrSquareBracket, is.Tell());
            }
        }
    }
    //|
    //|     template<unsigned parseFlags, typename InputStream, typename Handler>
    //|     void ParseNull(InputStream& is, Handler& handler) {
    //|         RAPIDJSON_ASSERT(is.Peek() == 'n');
    //|         is.Take();
    //|
    //|         if (RAPIDJSON_LIKELY(Consume(is, 'u') && Consume(is, 'l') && Consume(is, 'l'))) {
    //|             if (RAPIDJSON_UNLIKELY(!handler.Null()))
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|         }
    //|         else
    //|             RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, is.Tell());
    //|     }
    //|
    //|     template<unsigned parseFlags, typename InputStream, typename Handler>
    //|     void ParseTrue(InputStream& is, Handler& handler) {
    //|         RAPIDJSON_ASSERT(is.Peek() == 't');
    //|         is.Take();
    //|
    //|         if (RAPIDJSON_LIKELY(Consume(is, 'r') && Consume(is, 'u') && Consume(is, 'e'))) {
    //|             if (RAPIDJSON_UNLIKELY(!handler.Bool(true)))
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|         }
    //|         else
    //|             RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, is.Tell());
    //|     }
    //|
    //|     template<unsigned parseFlags, typename InputStream, typename Handler>
    //|     void ParseFalse(InputStream& is, Handler& handler) {
    //|         RAPIDJSON_ASSERT(is.Peek() == 'f');
    //|         is.Take();
    //|
    //|         if (RAPIDJSON_LIKELY(Consume(is, 'a') && Consume(is, 'l') && Consume(is, 's') && Consume(is, 'e'))) {
    //|             if (RAPIDJSON_UNLIKELY(!handler.Bool(false)))
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorTermination, is.Tell());
    //|         }
    //|         else
    //|             RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, is.Tell());
    //|     }
    fn parse_literal<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        rest: &[u8],
        err: ParseErrorCode,
        call: impl FnOnce(&mut H) -> bool,
        handler: &mut H,
    ) -> Res {
        is.Take(); // the first letter
        for &ch in rest {
            if !Self::consume(is, ch) {
                return Self::error(err, is.Tell());
            }
        }
        if !call(handler) {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        Ok(())
    }
    //|
    //|     template<typename InputStream>
    //|     RAPIDJSON_FORCEINLINE static bool Consume(InputStream& is, typename InputStream::Ch expect) {
    //|         if (RAPIDJSON_LIKELY(is.Peek() == expect)) {
    //|             is.Take();
    //|             return true;
    //|         }
    //|         else
    //|             return false;
    //|     }
    fn consume(is: &mut AutoUTFInputStream<'_>, expect: u8) -> bool {
        if is.Peek() == expect as u32 {
            is.Take();
            true
        } else {
            false
        }
    }
    //|
    //|     // Helper function to parse four hexadecimal digits in \uXXXX in ParseString().
    //|     template<typename InputStream>
    //|     unsigned ParseHex4(InputStream& is, size_t escapeOffset) {
    //|         unsigned codepoint = 0;
    //|         for (int i = 0; i < 4; i++) {
    //|             Ch c = is.Peek();
    //|             codepoint <<= 4;
    //|             codepoint += static_cast<unsigned>(c);
    //|             if (c >= '0' && c <= '9')
    //|                 codepoint -= '0';
    //|             else if (c >= 'A' && c <= 'F')
    //|                 codepoint -= 'A' - 10;
    //|             else if (c >= 'a' && c <= 'f')
    //|                 codepoint -= 'a' - 10;
    //|             else {
    //|                 RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorStringUnicodeEscapeInvalidHex, escapeOffset);
    //|                 RAPIDJSON_PARSE_ERROR_EARLY_RETURN(0);
    //|             }
    //|             is.Take();
    //|         }
    //|         return codepoint;
    //|     }
    fn parse_hex4(is: &mut AutoUTFInputStream<'_>, escape_offset: usize) -> Res<u32> {
        let mut cp = 0u32;
        for _ in 0..4 {
            let c = is.Peek();
            cp <<= 4;
            cp = cp.wrapping_add(c);
            if (0x30..=0x39).contains(&c) {
                cp = cp.wrapping_sub(0x30);
            } else if (0x41..=0x46).contains(&c) {
                cp = cp.wrapping_sub(0x41 - 10);
            } else if (0x61..=0x66).contains(&c) {
                cp = cp.wrapping_sub(0x61 - 10);
            } else {
                return Self::error(kParseErrorStringUnicodeEscapeInvalidHex, escape_offset);
            }
            is.Take();
        }
        Ok(cp)
    }
    //|
    //|     template <typename CharType>
    //|     class StackStream {
    //|     public:
    //|         typedef CharType Ch;
    //|
    //|         StackStream(internal::Stack<StackAllocator>& stack) : stack_(stack), length_(0) {}
    //|         RAPIDJSON_FORCEINLINE void Put(Ch c) {
    //|             *stack_.template Push<Ch>() = c;
    //|             ++length_;
    //|         }
    //|
    //|         RAPIDJSON_FORCEINLINE void* Push(SizeType count) {
    //|             length_ += count;
    //|             return stack_.template Push<Ch>(count);
    //|         }
    //|
    //|         size_t Length() const { return length_; }
    //|
    //|         Ch* Pop() {
    //|             return stack_.template Pop<Ch>(length_);
    //|         }
    //|
    //|     private:
    //|         StackStream(const StackStream&);
    //|         StackStream& operator=(const StackStream&);
    //|
    //|         internal::Stack<StackAllocator>& stack_;
    //|         SizeType length_;
    //|     };
    //|
    //|     // Parse string and generate String event. Different code paths for kParseInsituFlag.
    // [no-equivalent: StackStream: the Rust decodes into a Vec<u8>]
    //|     template<unsigned parseFlags, typename InputStream, typename Handler>
    //|     void ParseString(InputStream& is, Handler& handler, bool isKey = false) {
    //|         internal::StreamLocalCopy<InputStream> copy(is);
    //|         InputStream& s(copy.s);
    //|
    //|         RAPIDJSON_ASSERT(s.Peek() == '\"');
    //|         s.Take();  // Skip '\"'
    //|
    //|         bool success = false;
    //|         if (parseFlags & kParseInsituFlag) {
    //|             typename InputStream::Ch *head = s.PutBegin();
    //|             ParseStringToStream<parseFlags, SourceEncoding, SourceEncoding>(s, s);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|             size_t length = s.PutEnd(head) - 1;
    //|             RAPIDJSON_ASSERT(length <= 0xFFFFFFFF);
    //|             const typename TargetEncoding::Ch* const str = reinterpret_cast<typename TargetEncoding::Ch*>(head);
    //|             success = (isKey ? handler.Key(str, SizeType(length), false) : handler.String(str, SizeType(length), false));
    //|         }
    //|         else {
    //|             StackStream<typename TargetEncoding::Ch> stackStream(stack_);
    //|             ParseStringToStream<parseFlags, SourceEncoding, TargetEncoding>(s, stackStream);
    //|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|             SizeType length = static_cast<SizeType>(stackStream.Length()) - 1;
    //|             const typename TargetEncoding::Ch* const str = stackStream.Pop();
    //|             success = (isKey ? handler.Key(str, length, true) : handler.String(str, length, true));
    //|         }
    //|         if (RAPIDJSON_UNLIKELY(!success))
    //|             RAPIDJSON_PARSE_ERROR(kParseErrorTermination, s.Tell());
    //|     }
    //|
    //|     // Parse string to an output is
    //|     // This function handles the prefix/suffix double quotes, escaping, and optional encoding validation.
    //|     template<unsigned parseFlags, typename SEncoding, typename TEncoding, typename InputStream, typename OutputStream>
    //|     RAPIDJSON_FORCEINLINE void ParseStringToStream(InputStream& is, OutputStream& os) {
    //| //!@cond RAPIDJSON_HIDDEN_FROM_DOXYGEN
    //| #define Z16 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
    //|         static const char escape[256] = {
    //|             Z16, Z16, 0, 0,'\"', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, '/',
    //|             Z16, Z16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,'\\', 0, 0, 0,
    //|             0, 0,'\b', 0, 0, 0,'\f', 0, 0, 0, 0, 0, 0, 0,'\n', 0,
    //|             0, 0,'\r', 0,'\t', 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    //|             Z16, Z16, Z16, Z16, Z16, Z16, Z16, Z16
    //|         };
    //| #undef Z16
    //| //!@endcond
    //|
    //|         for (;;) {
    //|             // Scan and copy string before "\\\"" or < 0x20. This is an optional optimzation.
    //|             if (!(parseFlags & kParseValidateEncodingFlag))
    //|                 ScanCopyUnescapedString(is, os);
    //|
    //|             Ch c = is.Peek();
    //|             if (RAPIDJSON_UNLIKELY(c == '\\')) {    // Escape
    //|                 size_t escapeOffset = is.Tell();    // For invalid escaping, report the initial '\\' as error offset
    //|                 is.Take();
    //|                 Ch e = is.Peek();
    //|                 if ((sizeof(Ch) == 1 || unsigned(e) < 256) && RAPIDJSON_LIKELY(escape[static_cast<unsigned char>(e)])) {
    //|                     is.Take();
    //|                     os.Put(static_cast<typename TEncoding::Ch>(escape[static_cast<unsigned char>(e)]));
    //|                 }
    //|                 else if ((parseFlags & kParseEscapedApostropheFlag) && RAPIDJSON_LIKELY(e == '\'')) { // Allow escaped apostrophe
    //|                     is.Take();
    //|                     os.Put('\'');
    //|                 }
    //|                 else if (RAPIDJSON_LIKELY(e == 'u')) {    // Unicode
    //|                     is.Take();
    //|                     unsigned codepoint = ParseHex4(is, escapeOffset);
    //|                     RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|                     if (RAPIDJSON_UNLIKELY(codepoint >= 0xD800 && codepoint <= 0xDFFF)) {
    //|                         // high surrogate, check if followed by valid low surrogate
    //|                         if (RAPIDJSON_LIKELY(codepoint <= 0xDBFF)) {
    //|                             // Handle UTF-16 surrogate pair
    //|                             if (RAPIDJSON_UNLIKELY(!Consume(is, '\\') || !Consume(is, 'u')))
    //|                                 RAPIDJSON_PARSE_ERROR(kParseErrorStringUnicodeSurrogateInvalid, escapeOffset);
    //|                             unsigned codepoint2 = ParseHex4(is, escapeOffset);
    //|                             RAPIDJSON_PARSE_ERROR_EARLY_RETURN_VOID;
    //|                             if (RAPIDJSON_UNLIKELY(codepoint2 < 0xDC00 || codepoint2 > 0xDFFF))
    //|                                 RAPIDJSON_PARSE_ERROR(kParseErrorStringUnicodeSurrogateInvalid, escapeOffset);
    //|                             codepoint = (((codepoint - 0xD800) << 10) | (codepoint2 - 0xDC00)) + 0x10000;
    //|                         }
    //|                         // single low surrogate
    //|                         else
    //|                         {
    //|                             RAPIDJSON_PARSE_ERROR(kParseErrorStringUnicodeSurrogateInvalid, escapeOffset);
    //|                         }
    //|                     }
    //|                     TEncoding::Encode(os, codepoint);
    //|                 }
    //|                 else
    //|                     RAPIDJSON_PARSE_ERROR(kParseErrorStringEscapeInvalid, escapeOffset);
    //|             }
    //|             else if (RAPIDJSON_UNLIKELY(c == '"')) {    // Closing double quote
    //|                 is.Take();
    //|                 os.Put('\0');   // null-terminate the string
    //|                 return;
    //|             }
    //|             else if (RAPIDJSON_UNLIKELY(static_cast<unsigned>(c) < 0x20)) { // RFC 4627: unescaped = %x20-21 / %x23-5B / %x5D-10FFFF
    //|                 if (c == '\0')
    //|                     RAPIDJSON_PARSE_ERROR(kParseErrorStringMissQuotationMark, is.Tell());
    //|                 else
    //|                     RAPIDJSON_PARSE_ERROR(kParseErrorStringInvalidEncoding, is.Tell());
    //|             }
    //|             else {
    //|                 size_t offset = is.Tell();
    //|                 if (RAPIDJSON_UNLIKELY((parseFlags & kParseValidateEncodingFlag ?
    //|                     !Transcoder<SEncoding, TEncoding>::Validate(is, os) :
    //|                     !Transcoder<SEncoding, TEncoding>::Transcode(is, os))))
    //|                     RAPIDJSON_PARSE_ERROR(kParseErrorStringInvalidEncoding, offset);
    //|             }
    //|         }
    //|     }
    fn parse_string<H: Handler>(
        &mut self,
        is: &mut AutoUTFInputStream<'_>,
        handler: &mut H,
        is_key: bool,
    ) -> Res {
        is.Take(); // '"'
        let mut os: Vec<u8> = Vec::new();
        loop {
            let c = is.Peek();
            if c == 0x5C {
                let escape_offset = is.Tell();
                is.Take();
                let e = is.Peek();
                let simple = match e {
                    0x22 => Some(b'"'),
                    0x2F => Some(b'/'),
                    0x5C => Some(b'\\'),
                    0x62 => Some(0x08),
                    0x66 => Some(0x0C),
                    0x6E => Some(b'\n'),
                    0x72 => Some(b'\r'),
                    0x74 => Some(b'\t'),
                    _ => None,
                };
                if let Some(ch) = simple {
                    is.Take();
                    os.push(ch);
                } else if e == 0x75 {
                    is.Take();
                    let mut cp = Self::parse_hex4(is, escape_offset)?;
                    if (0xD800..=0xDFFF).contains(&cp) {
                        if cp <= 0xDBFF {
                            if !Self::consume(is, b'\\') || !Self::consume(is, b'u') {
                                return Self::error(
                                    kParseErrorStringUnicodeSurrogateInvalid,
                                    escape_offset,
                                );
                            }
                            let cp2 = Self::parse_hex4(is, escape_offset)?;
                            if !(0xDC00..=0xDFFF).contains(&cp2) {
                                return Self::error(
                                    kParseErrorStringUnicodeSurrogateInvalid,
                                    escape_offset,
                                );
                            }
                            cp = (((cp - 0xD800) << 10) | (cp2 - 0xDC00)) + 0x10000;
                        } else {
                            return Self::error(
                                kParseErrorStringUnicodeSurrogateInvalid,
                                escape_offset,
                            );
                        }
                    }
                    utf8_encode(&mut os, cp);
                } else {
                    return Self::error(kParseErrorStringEscapeInvalid, escape_offset);
                }
            } else if c == 0x22 {
                is.Take();
                break;
            } else if c < 0x20 {
                if c == 0 {
                    return Self::error(kParseErrorStringMissQuotationMark, is.Tell());
                }
                return Self::error(kParseErrorStringInvalidEncoding, is.Tell());
            } else {
                let offset = is.Tell();
                let (ok, cp) = is.decode();
                if !ok {
                    return Self::error(kParseErrorStringInvalidEncoding, offset);
                }
                utf8_encode(&mut os, cp);
            }
        }
        let ok = if is_key {
            handler.Key(&os, true)
        } else {
            handler.String(&os, true)
        };
        if !ok {
            return Self::error(kParseErrorTermination, is.Tell());
        }
        Ok(())
    }
    //|
    //|     template<typename InputStream, typename OutputStream>
    //|     static RAPIDJSON_FORCEINLINE void ScanCopyUnescapedString(InputStream&, OutputStream&) {
    //|             // Do nothing for generic version
    //|     }
    //|
    //| #if defined(RAPIDJSON_SSE2) || defined(RAPIDJSON_SSE42)
    //|     // StringStream -> StackStream<char>
    //|     static RAPIDJSON_FORCEINLINE void ScanCopyUnescapedString(StringStream& is, StackStream<char>& os) {
    //|         const char* p = is.src_;
    //|
    //|         // Scan one by one until alignment (unaligned load may cross page boundary and cause crash)
    //|         const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
    //|         while (p != nextAligned)
    //|             if (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20)) {
    //|                 is.src_ = p;
    //|                 return;
    //|             }
    //|             else
    //|                 os.Put(*p++);
    //|
    //|         // The rest of string using SIMD
    //|         static const char dquote[16] = { '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"' };
    //|         static const char bslash[16] = { '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\' };
    //|         static const char space[16]  = { 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F };
    //|         const __m128i dq = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&dquote[0]));
    //|         const __m128i bs = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&bslash[0]));
    //|         const __m128i sp = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&space[0]));
    //|
    //|         for (;; p += 16) {
    //|             const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
    //|             const __m128i t1 = _mm_cmpeq_epi8(s, dq);
    //|             const __m128i t2 = _mm_cmpeq_epi8(s, bs);
    //|             const __m128i t3 = _mm_cmpeq_epi8(_mm_max_epu8(s, sp), sp); // s < 0x20 <=> max(s, 0x1F) == 0x1F
    //|             const __m128i x = _mm_or_si128(_mm_or_si128(t1, t2), t3);
    //|             unsigned short r = static_cast<unsigned short>(_mm_movemask_epi8(x));
    //|             if (RAPIDJSON_UNLIKELY(r != 0)) {   // some of characters is escaped
    //|                 SizeType length;
    //|     #ifdef _MSC_VER         // Find the index of first escaped
    //|                 unsigned long offset;
    //|                 _BitScanForward(&offset, r);
    //|                 length = offset;
    //|     #else
    //|                 length = static_cast<SizeType>(__builtin_ffs(r) - 1);
    //|     #endif
    //|                 if (length != 0) {
    //|                     char* q = reinterpret_cast<char*>(os.Push(length));
    //|                     for (size_t i = 0; i < length; i++)
    //|                         q[i] = p[i];
    //|
    //|                     p += length;
    //|                 }
    //|                 break;
    //|             }
    //|             _mm_storeu_si128(reinterpret_cast<__m128i *>(os.Push(16)), s);
    //|         }
    //|
    //|         is.src_ = p;
    //|     }
    //|
    //|     // InsituStringStream -> InsituStringStream
    //|     static RAPIDJSON_FORCEINLINE void ScanCopyUnescapedString(InsituStringStream& is, InsituStringStream& os) {
    //|         RAPIDJSON_ASSERT(&is == &os);
    //|         (void)os;
    //|
    //|         if (is.src_ == is.dst_) {
    //|             SkipUnescapedString(is);
    //|             return;
    //|         }
    //|
    //|         char* p = is.src_;
    //|         char *q = is.dst_;
    //|
    //|         // Scan one by one until alignment (unaligned load may cross page boundary and cause crash)
    //|         const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
    //|         while (p != nextAligned)
    //|             if (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20)) {
    //|                 is.src_ = p;
    //|                 is.dst_ = q;
    //|                 return;
    //|             }
    //|             else
    //|                 *q++ = *p++;
    //|
    //|         // The rest of string using SIMD
    //|         static const char dquote[16] = { '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"' };
    //|         static const char bslash[16] = { '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\' };
    //|         static const char space[16] = { 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F };
    //|         const __m128i dq = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&dquote[0]));
    //|         const __m128i bs = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&bslash[0]));
    //|         const __m128i sp = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&space[0]));
    //|
    //|         for (;; p += 16, q += 16) {
    //|             const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
    //|             const __m128i t1 = _mm_cmpeq_epi8(s, dq);
    //|             const __m128i t2 = _mm_cmpeq_epi8(s, bs);
    //|             const __m128i t3 = _mm_cmpeq_epi8(_mm_max_epu8(s, sp), sp); // s < 0x20 <=> max(s, 0x1F) == 0x1F
    //|             const __m128i x = _mm_or_si128(_mm_or_si128(t1, t2), t3);
    //|             unsigned short r = static_cast<unsigned short>(_mm_movemask_epi8(x));
    //|             if (RAPIDJSON_UNLIKELY(r != 0)) {   // some of characters is escaped
    //|                 size_t length;
    //| #ifdef _MSC_VER         // Find the index of first escaped
    //|                 unsigned long offset;
    //|                 _BitScanForward(&offset, r);
    //|                 length = offset;
    //| #else
    //|                 length = static_cast<size_t>(__builtin_ffs(r) - 1);
    //| #endif
    //|                 for (const char* pend = p + length; p != pend; )
    //|                     *q++ = *p++;
    //|                 break;
    //|             }
    //|             _mm_storeu_si128(reinterpret_cast<__m128i *>(q), s);
    //|         }
    //|
    //|         is.src_ = p;
    //|         is.dst_ = q;
    //|     }
    //|
    //|     // When read/write pointers are the same for insitu stream, just skip unescaped characters
    //|     static RAPIDJSON_FORCEINLINE void SkipUnescapedString(InsituStringStream& is) {
    //|         RAPIDJSON_ASSERT(is.src_ == is.dst_);
    //|         char* p = is.src_;
    //|
    //|         // Scan one by one until alignment (unaligned load may cross page boundary and cause crash)
    //|         const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
    //|         for (; p != nextAligned; p++)
    //|             if (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20)) {
    //|                 is.src_ = is.dst_ = p;
    //|                 return;
    //|             }
    //|
    //|         // The rest of string using SIMD
    //|         static const char dquote[16] = { '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"' };
    //|         static const char bslash[16] = { '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\' };
    //|         static const char space[16] = { 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F };
    //|         const __m128i dq = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&dquote[0]));
    //|         const __m128i bs = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&bslash[0]));
    //|         const __m128i sp = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&space[0]));
    //|
    //|         for (;; p += 16) {
    //|             const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
    //|             const __m128i t1 = _mm_cmpeq_epi8(s, dq);
    //|             const __m128i t2 = _mm_cmpeq_epi8(s, bs);
    //|             const __m128i t3 = _mm_cmpeq_epi8(_mm_max_epu8(s, sp), sp); // s < 0x20 <=> max(s, 0x1F) == 0x1F
    //|             const __m128i x = _mm_or_si128(_mm_or_si128(t1, t2), t3);
    //|             unsigned short r = static_cast<unsigned short>(_mm_movemask_epi8(x));
    //|             if (RAPIDJSON_UNLIKELY(r != 0)) {   // some of characters is escaped
    //|                 size_t length;
    //| #ifdef _MSC_VER         // Find the index of first escaped
    //|                 unsigned long offset;
    //|                 _BitScanForward(&offset, r);
    //|                 length = offset;
    //| #else
    //|                 length = static_cast<size_t>(__builtin_ffs(r) - 1);
    //| #endif
    //|                 p += length;
    //|                 break;
    //|             }
    //|         }
    //|
    //|         is.src_ = is.dst_ = p;
    //|     }
    //| #elif defined(RAPIDJSON_NEON)
    //|     // StringStream -> StackStream<char>
    //|     static RAPIDJSON_FORCEINLINE void ScanCopyUnescapedString(StringStream& is, StackStream<char>& os) {
    //|         const char* p = is.src_;
    //|
    //|         // Scan one by one until alignment (unaligned load may cross page boundary and cause crash)
    //|         const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
    //|         while (p != nextAligned)
    //|             if (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20)) {
    //|                 is.src_ = p;
    //|                 return;
    //|             }
    //|             else
    //|                 os.Put(*p++);
    //|
    //|         // The rest of string using SIMD
    //|         const uint8x16_t s0 = vmovq_n_u8('"');
    //|         const uint8x16_t s1 = vmovq_n_u8('\\');
    //|         const uint8x16_t s2 = vmovq_n_u8('\b');
    //|         const uint8x16_t s3 = vmovq_n_u8(32);
    //|
    //|         for (;; p += 16) {
    //|             const uint8x16_t s = vld1q_u8(reinterpret_cast<const uint8_t *>(p));
    //|             uint8x16_t x = vceqq_u8(s, s0);
    //|             x = vorrq_u8(x, vceqq_u8(s, s1));
    //|             x = vorrq_u8(x, vceqq_u8(s, s2));
    //|             x = vorrq_u8(x, vcltq_u8(s, s3));
    //|
    //|             x = vrev64q_u8(x);                     // Rev in 64
    //|             uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);   // extract
    //|             uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);  // extract
    //|
    //|             SizeType length = 0;
    //|             bool escaped = false;
    //|             if (low == 0) {
    //|                 if (high != 0) {
    //|                     uint32_t lz = internal::clzll(high);
    //|                     length = 8 + (lz >> 3);
    //|                     escaped = true;
    //|                 }
    //|             } else {
    //|                 uint32_t lz = internal::clzll(low);
    //|                 length = lz >> 3;
    //|                 escaped = true;
    //|             }
    //|             if (RAPIDJSON_UNLIKELY(escaped)) {   // some of characters is escaped
    //|                 if (length != 0) {
    //|                     char* q = reinterpret_cast<char*>(os.Push(length));
    //|                     for (size_t i = 0; i < length; i++)
    //|                         q[i] = p[i];
    //|
    //|                     p += length;
    //|                 }
    //|                 break;
    //|             }
    //|             vst1q_u8(reinterpret_cast<uint8_t *>(os.Push(16)), s);
    //|         }
    //|
    //|         is.src_ = p;
    //|     }
    //|
    //|     // InsituStringStream -> InsituStringStream
    //|     static RAPIDJSON_FORCEINLINE void ScanCopyUnescapedString(InsituStringStream& is, InsituStringStream& os) {
    //|         RAPIDJSON_ASSERT(&is == &os);
    //|         (void)os;
    //|
    //|         if (is.src_ == is.dst_) {
    //|             SkipUnescapedString(is);
    //|             return;
    //|         }
    //|
    //|         char* p = is.src_;
    //|         char *q = is.dst_;
    //|
    //|         // Scan one by one until alignment (unaligned load may cross page boundary and cause crash)
    //|         const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
    //|         while (p != nextAligned)
    //|             if (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20)) {
    //|                 is.src_ = p;
    //|                 is.dst_ = q;
    //|                 return;
    //|             }
    //|             else
    //|                 *q++ = *p++;
    //|
    //|         // The rest of string using SIMD
    //|         const uint8x16_t s0 = vmovq_n_u8('"');
    //|         const uint8x16_t s1 = vmovq_n_u8('\\');
    //|         const uint8x16_t s2 = vmovq_n_u8('\b');
    //|         const uint8x16_t s3 = vmovq_n_u8(32);
    //|
    //|         for (;; p += 16, q += 16) {
    //|             const uint8x16_t s = vld1q_u8(reinterpret_cast<uint8_t *>(p));
    //|             uint8x16_t x = vceqq_u8(s, s0);
    //|             x = vorrq_u8(x, vceqq_u8(s, s1));
    //|             x = vorrq_u8(x, vceqq_u8(s, s2));
    //|             x = vorrq_u8(x, vcltq_u8(s, s3));
    //|
    //|             x = vrev64q_u8(x);                     // Rev in 64
    //|             uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);   // extract
    //|             uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);  // extract
    //|
    //|             SizeType length = 0;
    //|             bool escaped = false;
    //|             if (low == 0) {
    //|                 if (high != 0) {
    //|                     uint32_t lz = internal::clzll(high);
    //|                     length = 8 + (lz >> 3);
    //|                     escaped = true;
    //|                 }
    //|             } else {
    //|                 uint32_t lz = internal::clzll(low);
    //|                 length = lz >> 3;
    //|                 escaped = true;
    //|             }
    //|             if (RAPIDJSON_UNLIKELY(escaped)) {   // some of characters is escaped
    //|                 for (const char* pend = p + length; p != pend; ) {
    //|                     *q++ = *p++;
    //|                 }
    //|                 break;
    //|             }
    //|             vst1q_u8(reinterpret_cast<uint8_t *>(q), s);
    //|         }
    //|
    //|         is.src_ = p;
    //|         is.dst_ = q;
    //|     }
    //|
    //|     // When read/write pointers are the same for insitu stream, just skip unescaped characters
    //|     static RAPIDJSON_FORCEINLINE void SkipUnescapedString(InsituStringStream& is) {
    //|         RAPIDJSON_ASSERT(is.src_ == is.dst_);
    //|         char* p = is.src_;
    //|
    //|         // Scan one by one until alignment (unaligned load may cross page boundary and cause crash)
    //|         const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
    //|         for (; p != nextAligned; p++)
    //|             if (RAPIDJSON_UNLIKELY(*p == '\"') || RAPIDJSON_UNLIKELY(*p == '\\') || RAPIDJSON_UNLIKELY(static_cast<unsigned>(*p) < 0x20)) {
    //|                 is.src_ = is.dst_ = p;
    //|                 return;
    //|             }
    //|
    //|         // The rest of string using SIMD
    //|         const uint8x16_t s0 = vmovq_n_u8('"');
    //|         const uint8x16_t s1 = vmovq_n_u8('\\');
    //|         const uint8x16_t s2 = vmovq_n_u8('\b');
    //|         const uint8x16_t s3 = vmovq_n_u8(32);
    //|
    //|         for (;; p += 16) {
    //|             const uint8x16_t s = vld1q_u8(reinterpret_cast<uint8_t *>(p));
    //|             uint8x16_t x = vceqq_u8(s, s0);
    //|             x = vorrq_u8(x, vceqq_u8(s, s1));
    //|             x = vorrq_u8(x, vceqq_u8(s, s2));
    //|             x = vorrq_u8(x, vcltq_u8(s, s3));
    //|
    //|             x = vrev64q_u8(x);                     // Rev in 64
    //|             uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);   // extract
    //|             uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);  // extract
    //|
    //|             if (low == 0) {
    //|                 if (high != 0) {
    //|                     uint32_t lz = internal::clzll(high);
    //|                     p += 8 + (lz >> 3);
    //|                     break;
    //|                 }
    //|             } else {
    //|                 uint32_t lz = internal::clzll(low);
    //|                 p += lz >> 3;
    //|                 break;
    //|             }
    //|         }
    //|
    //|         is.src_ = is.dst_ = p;
    //|     }
    //| #endif // RAPIDJSON_NEON
    //|
    //|     template<typename InputStream, typename StackCharacter, bool backup, bool pushOnTake>
    //|     class NumberStream;
    //|
    //|     template<typename InputStream, typename StackCharacter>
    //|     class NumberStream<InputStream, StackCharacter, false, false> {
    //|     public:
    //|         typedef typename InputStream::Ch Ch;
    //|
    //|         NumberStream(GenericReader& reader, InputStream& s) : is(s) { (void)reader;  }
    //|
    //|         RAPIDJSON_FORCEINLINE Ch Peek() const { return is.Peek(); }
    //|         RAPIDJSON_FORCEINLINE Ch TakePush() { return is.Take(); }
    //|         RAPIDJSON_FORCEINLINE Ch Take() { return is.Take(); }
    //|         RAPIDJSON_FORCEINLINE void Push(char) {}
    //|
    //|         size_t Tell() { return is.Tell(); }
    //|         size_t Length() { return 0; }
    //|         const StackCharacter* Pop() { return 0; }
    //|
    //|     protected:
    //|         NumberStream& operator=(const NumberStream&);
    //|
    //|         InputStream& is;
    //|     };
    //|
    //|     template<typename InputStream, typename StackCharacter>
    //|     class NumberStream<InputStream, StackCharacter, true, false> : public NumberStream<InputStream, StackCharacter, false, false> {
    //|         typedef NumberStream<InputStream, StackCharacter, false, false> Base;
    //|     public:
    //|         NumberStream(GenericReader& reader, InputStream& s) : Base(reader, s), stackStream(reader.stack_) {}
    //|
    //|         RAPIDJSON_FORCEINLINE Ch TakePush() {
    //|             stackStream.Put(static_cast<StackCharacter>(Base::is.Peek()));
    //|             return Base::is.Take();
    //|         }
    //|
    //|         RAPIDJSON_FORCEINLINE void Push(StackCharacter c) {
    //|             stackStream.Put(c);
    //|         }
    //|
    //|         size_t Length() { return stackStream.Length(); }
    //|
    //|         const StackCharacter* Pop() {
    //|             stackStream.Put('\0');
    //|             return stackStream.Pop();
    //|         }
    //|
    //|     private:
    //|         StackStream<StackCharacter> stackStream;
    //|     };
    //|
    //|     template<typename InputStream, typename StackCharacter>
    //|     class NumberStream<InputStream, StackCharacter, true, true> : public NumberStream<InputStream, StackCharacter, true, false> {
    //|         typedef NumberStream<InputStream, StackCharacter, true, false> Base;
    //|     public:
    //|         NumberStream(GenericReader& reader, InputStream& s) : Base(reader, s) {}
    //|
    //|         RAPIDJSON_FORCEINLINE Ch Take() { return Base::TakePush(); }
    //|     };
    //|
    // [no-equivalent: ScanCopyUnescapedString, SkipUnescapedString (SIMD and scalar variants), NumberStream]
    //|     template<unsigned parseFlags, typename InputStream, typename Handler>
    //|     void ParseNumber(InputStream& is, Handler& handler) {
    //|         typedef typename internal::SelectIf<internal::BoolType<(parseFlags & kParseNumbersAsStringsFlag) != 0>, typename TargetEncoding::Ch, char>::Type NumberCharacter;
    //|
    //|         internal::StreamLocalCopy<InputStream> copy(is);
    //|         NumberStream<InputStream, NumberCharacter,
    //|             ((parseFlags & kParseNumbersAsStringsFlag) != 0) ?
    //|                 ((parseFlags & kParseInsituFlag) == 0) :
    //|                 ((parseFlags & kParseFullPrecisionFlag) != 0),
    //|             (parseFlags & kParseNumbersAsStringsFlag) != 0 &&
    //|                 (parseFlags & kParseInsituFlag) == 0> s(*this, copy.s);
    //|
    //|         size_t startOffset = s.Tell();
    //|         double d = 0.0;
    //|         bool useNanOrInf = false;
    //|
    //|         // Parse minus
    //|         bool minus = Consume(s, '-');
    //|
    //|         // Parse int: zero / ( digit1-9 *DIGIT )
    //|         unsigned i = 0;
    //|         uint64_t i64 = 0;
    //|         bool use64bit = false;
    //|         int significandDigit = 0;
    //|         if (RAPIDJSON_UNLIKELY(s.Peek() == '0')) {
    //|             i = 0;
    //|             s.TakePush();
    //|         }
    //|         else if (RAPIDJSON_LIKELY(s.Peek() >= '1' && s.Peek() <= '9')) {
    //|             i = static_cast<unsigned>(s.TakePush() - '0');
    //|
    //|             if (minus)
    //|                 while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                     if (RAPIDJSON_UNLIKELY(i >= 214748364)) { // 2^31 = 2147483648
    //|                         if (RAPIDJSON_LIKELY(i != 214748364 || s.Peek() > '8')) {
    //|                             i64 = i;
    //|                             use64bit = true;
    //|                             break;
    //|                         }
    //|                     }
    //|                     i = i * 10 + static_cast<unsigned>(s.TakePush() - '0');
    //|                     significandDigit++;
    //|                 }
    //|             else
    //|                 while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                     if (RAPIDJSON_UNLIKELY(i >= 429496729)) { // 2^32 - 1 = 4294967295
    //|                         if (RAPIDJSON_LIKELY(i != 429496729 || s.Peek() > '5')) {
    //|                             i64 = i;
    //|                             use64bit = true;
    //|                             break;
    //|                         }
    //|                     }
    //|                     i = i * 10 + static_cast<unsigned>(s.TakePush() - '0');
    //|                     significandDigit++;
    //|                 }
    //|         }
    //|         // Parse NaN or Infinity here
    //|         else if ((parseFlags & kParseNanAndInfFlag) && RAPIDJSON_LIKELY((s.Peek() == 'I' || s.Peek() == 'N'))) {
    //|             if (Consume(s, 'N')) {
    //|                 if (Consume(s, 'a') && Consume(s, 'N')) {
    //|                     d = std::numeric_limits<double>::quiet_NaN();
    //|                     useNanOrInf = true;
    //|                 }
    //|             }
    //|             else if (RAPIDJSON_LIKELY(Consume(s, 'I'))) {
    //|                 if (Consume(s, 'n') && Consume(s, 'f')) {
    //|                     d = (minus ? -std::numeric_limits<double>::infinity() : std::numeric_limits<double>::infinity());
    //|                     useNanOrInf = true;
    //|
    //|                     if (RAPIDJSON_UNLIKELY(s.Peek() == 'i' && !(Consume(s, 'i') && Consume(s, 'n')
    //|                                                                 && Consume(s, 'i') && Consume(s, 't') && Consume(s, 'y')))) {
    //|                         RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, s.Tell());
    //|                     }
    //|                 }
    //|             }
    //|
    //|             if (RAPIDJSON_UNLIKELY(!useNanOrInf)) {
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, s.Tell());
    //|             }
    //|         }
    //|         else
    //|             RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, s.Tell());
    //|
    //|         // Parse 64bit int
    //|         bool useDouble = false;
    //|         if (use64bit) {
    //|             if (minus)
    //|                 while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                      if (RAPIDJSON_UNLIKELY(i64 >= RAPIDJSON_UINT64_C2(0x0CCCCCCC, 0xCCCCCCCC))) // 2^63 = 9223372036854775808
    //|                         if (RAPIDJSON_LIKELY(i64 != RAPIDJSON_UINT64_C2(0x0CCCCCCC, 0xCCCCCCCC) || s.Peek() > '8')) {
    //|                             d = static_cast<double>(i64);
    //|                             useDouble = true;
    //|                             break;
    //|                         }
    //|                     i64 = i64 * 10 + static_cast<unsigned>(s.TakePush() - '0');
    //|                     significandDigit++;
    //|                 }
    //|             else
    //|                 while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                     if (RAPIDJSON_UNLIKELY(i64 >= RAPIDJSON_UINT64_C2(0x19999999, 0x99999999))) // 2^64 - 1 = 18446744073709551615
    //|                         if (RAPIDJSON_LIKELY(i64 != RAPIDJSON_UINT64_C2(0x19999999, 0x99999999) || s.Peek() > '5')) {
    //|                             d = static_cast<double>(i64);
    //|                             useDouble = true;
    //|                             break;
    //|                         }
    //|                     i64 = i64 * 10 + static_cast<unsigned>(s.TakePush() - '0');
    //|                     significandDigit++;
    //|                 }
    //|         }
    //|
    //|         // Force double for big integer
    //|         if (useDouble) {
    //|             while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                 d = d * 10 + (s.TakePush() - '0');
    //|             }
    //|         }
    //|
    //|         // Parse frac = decimal-point 1*DIGIT
    //|         int expFrac = 0;
    //|         size_t decimalPosition;
    //|         if (!useNanOrInf && Consume(s, '.')) {
    //|             decimalPosition = s.Length();
    //|
    //|             if (RAPIDJSON_UNLIKELY(!(s.Peek() >= '0' && s.Peek() <= '9')))
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorNumberMissFraction, s.Tell());
    //|
    //|             if (!useDouble) {
    //| #if RAPIDJSON_64BIT
    //|                 // Use i64 to store significand in 64-bit architecture
    //|                 if (!use64bit)
    //|                     i64 = i;
    //|
    //|                 while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                     if (i64 > RAPIDJSON_UINT64_C2(0x1FFFFF, 0xFFFFFFFF)) // 2^53 - 1 for fast path
    //|                         break;
    //|                     else {
    //|                         i64 = i64 * 10 + static_cast<unsigned>(s.TakePush() - '0');
    //|                         --expFrac;
    //|                         if (i64 != 0)
    //|                             significandDigit++;
    //|                     }
    //|                 }
    //|
    //|                 d = static_cast<double>(i64);
    //| #else
    //|                 // Use double to store significand in 32-bit architecture
    //|                 d = static_cast<double>(use64bit ? i64 : i);
    //| #endif
    //|                 useDouble = true;
    //|             }
    //|
    //|             while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                 if (significandDigit < 17) {
    //|                     d = d * 10.0 + (s.TakePush() - '0');
    //|                     --expFrac;
    //|                     if (RAPIDJSON_LIKELY(d > 0.0))
    //|                         significandDigit++;
    //|                 }
    //|                 else
    //|                     s.TakePush();
    //|             }
    //|         }
    //|         else
    //|             decimalPosition = s.Length(); // decimal position at the end of integer.
    //|
    //|         // Parse exp = e [ minus / plus ] 1*DIGIT
    //|         int exp = 0;
    //|         if (!useNanOrInf && (Consume(s, 'e') || Consume(s, 'E'))) {
    //|             if (!useDouble) {
    //|                 d = static_cast<double>(use64bit ? i64 : i);
    //|                 useDouble = true;
    //|             }
    //|
    //|             bool expMinus = false;
    //|             if (Consume(s, '+'))
    //|                 ;
    //|             else if (Consume(s, '-'))
    //|                 expMinus = true;
    //|
    //|             if (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                 exp = static_cast<int>(s.Take() - '0');
    //|                 if (expMinus) {
    //|                     // (exp + expFrac) must not underflow int => we're detecting when -exp gets
    //|                     // dangerously close to INT_MIN (a pessimistic next digit 9 would push it into
    //|                     // underflow territory):
    //|                     //
    //|                     //        -(exp * 10 + 9) + expFrac >= INT_MIN
    //|                     //   <=>  exp <= (expFrac - INT_MIN - 9) / 10
    //|                     RAPIDJSON_ASSERT(expFrac <= 0);
    //|                     int maxExp = (expFrac + 2147483639) / 10;
    //|
    //|                     while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                         exp = exp * 10 + static_cast<int>(s.Take() - '0');
    //|                         if (RAPIDJSON_UNLIKELY(exp > maxExp)) {
    //|                             while (RAPIDJSON_UNLIKELY(s.Peek() >= '0' && s.Peek() <= '9'))  // Consume the rest of exponent
    //|                                 s.Take();
    //|                         }
    //|                     }
    //|                 }
    //|                 else {  // positive exp
    //|                     int maxExp = 308 - expFrac;
    //|                     while (RAPIDJSON_LIKELY(s.Peek() >= '0' && s.Peek() <= '9')) {
    //|                         exp = exp * 10 + static_cast<int>(s.Take() - '0');
    //|                         if (RAPIDJSON_UNLIKELY(exp > maxExp))
    //|                             RAPIDJSON_PARSE_ERROR(kParseErrorNumberTooBig, startOffset);
    //|                     }
    //|                 }
    //|             }
    //|             else
    //|                 RAPIDJSON_PARSE_ERROR(kParseErrorNumberMissExponent, s.Tell());
    //|
    //|             if (expMinus)
    //|                 exp = -exp;
    //|         }
    //|
    //|         // Finish parsing, call event according to the type of number.
    //|         bool cont = true;
    //|
    //|         if (parseFlags & kParseNumbersAsStringsFlag) {
    //|             if (parseFlags & kParseInsituFlag) {
    //|                 s.Pop();  // Pop stack no matter if it will be used or not.
    //|                 typename InputStream::Ch* head = is.PutBegin();
    //|                 const size_t length = s.Tell() - startOffset;
    //|                 RAPIDJSON_ASSERT(length <= 0xFFFFFFFF);
    //|                 // unable to insert the \0 character here, it will erase the comma after this number
    //|                 const typename TargetEncoding::Ch* const str = reinterpret_cast<typename TargetEncoding::Ch*>(head);
    //|                 cont = handler.RawNumber(str, SizeType(length), false);
    //|             }
    //|             else {
    //|                 SizeType numCharsToCopy = static_cast<SizeType>(s.Length());
    //|                 GenericStringStream<UTF8<NumberCharacter> > srcStream(s.Pop());
    //|                 StackStream<typename TargetEncoding::Ch> dstStream(stack_);
    //|                 while (numCharsToCopy--) {
    //|                     Transcoder<UTF8<typename TargetEncoding::Ch>, TargetEncoding>::Transcode(srcStream, dstStream);
    //|                 }
    //|                 dstStream.Put('\0');
    //|                 const typename TargetEncoding::Ch* str = dstStream.Pop();
    //|                 const SizeType length = static_cast<SizeType>(dstStream.Length()) - 1;
    //|                 cont = handler.RawNumber(str, SizeType(length), true);
    //|             }
    //|         }
    //|         else {
    //|            size_t length = s.Length();
    //|            const NumberCharacter* decimal = s.Pop();  // Pop stack no matter if it will be used or not.
    //|
    //|            if (useDouble) {
    //|                int p = exp + expFrac;
    //|                if (parseFlags & kParseFullPrecisionFlag)
    //|                    d = internal::StrtodFullPrecision(d, p, decimal, length, decimalPosition, exp);
    //|                else
    //|                    d = internal::StrtodNormalPrecision(d, p);
    //|
    //|                // Use > max, instead of == inf, to fix bogus warning -Wfloat-equal
    //|                if (d > (std::numeric_limits<double>::max)()) {
    //|                    // Overflow
    //|                    // TODO: internal::StrtodX should report overflow (or underflow)
    //|                    RAPIDJSON_PARSE_ERROR(kParseErrorNumberTooBig, startOffset);
    //|                }
    //|
    //|                cont = handler.Double(minus ? -d : d);
    //|            }
    //|            else if (useNanOrInf) {
    //|                cont = handler.Double(d);
    //|            }
    //|            else {
    //|                if (use64bit) {
    //|                    if (minus)
    //|                        cont = handler.Int64(static_cast<int64_t>(~i64 + 1));
    //|                    else
    //|                        cont = handler.Uint64(i64);
    //|                }
    //|                else {
    //|                    if (minus)
    //|                        cont = handler.Int(static_cast<int32_t>(~i + 1));
    //|                    else
    //|                        cont = handler.Uint(i);
    //|                }
    //|            }
    //|         }
    //|         if (RAPIDJSON_UNLIKELY(!cont))
    //|             RAPIDJSON_PARSE_ERROR(kParseErrorTermination, startOffset);
    //|     }
    fn parse_number<H: Handler>(is: &mut AutoUTFInputStream<'_>, handler: &mut H) -> Res {
        let start_offset = is.Tell();
        let minus = Self::consume(is, b'-');
        let mut n = Self::parse_int_part(is, minus)?;
        let exp_frac = Self::parse_fraction(is, &mut n)?;
        let exp = Self::parse_exponent(is, &mut n, exp_frac, start_offset)?;
        n.emit(handler, exp + exp_frac, start_offset)
    }
    /// The integer part: accumulated as `u32`, then `u64`, then `f64`, as soon as the next digit would not fit
    /// (the limits differ for a negative number).
    fn parse_int_part(is: &mut AutoUTFInputStream<'_>, minus: bool) -> Res<Number> {
        let mut n = Number {
            minus,
            i: 0,
            i64v: 0,
            use64bit: false,
            use_double: false,
            d: 0.0,
            significand_digit: 0,
        };
        // (u32 limit, its last digit, u64 limit, its last digit)
        let (lim32, last32, lim64, last64): (u32, u32, u64, u32) = if minus {
            (214748364, 0x38, 0x0CCC_CCCC_CCCC_CCCC, 0x38)
        } else {
            (429496729, 0x35, 0x1999_9999_9999_9999, 0x35)
        };
        if is.Peek() == 0x30 {
            is.Take();
        } else if (0x31..=0x39).contains(&is.Peek()) {
            n.i = is.Take() - 0x30;
            while is_digit(is.Peek()) {
                if n.i >= lim32 && (n.i != lim32 || is.Peek() > last32) {
                    n.i64v = n.i as u64;
                    n.use64bit = true;
                    break;
                }
                n.i = n.i * 10 + (is.Take() - 0x30);
                n.significand_digit += 1;
            }
        } else {
            return Self::error(kParseErrorValueInvalid, is.Tell());
        }
        if n.use64bit {
            while is_digit(is.Peek()) {
                if n.i64v >= lim64 && (n.i64v != lim64 || is.Peek() > last64) {
                    n.d = n.i64v as f64;
                    n.use_double = true;
                    break;
                }
                n.i64v = n
                    .i64v
                    .wrapping_mul(10)
                    .wrapping_add((is.Take() - 0x30) as u64);
                n.significand_digit += 1;
            }
        }
        if n.use_double {
            while is_digit(is.Peek()) {
                n.d = n.d * 10.0 + (is.Take() - 0x30) as f64;
            }
        }
        Ok(n)
    }
    /// The fraction, if any: switches `n` to a double; returns the decimal exponent it adds.
    fn parse_fraction(is: &mut AutoUTFInputStream<'_>, n: &mut Number) -> Res<i32> {
        let mut exp_frac: i32 = 0;
        if Self::consume(is, b'.') {
            if !is_digit(is.Peek()) {
                return Self::error(kParseErrorNumberMissFraction, is.Tell());
            }
            if !n.use_double {
                if !n.use64bit {
                    n.i64v = n.i as u64;
                }
                while is_digit(is.Peek()) {
                    if n.i64v > 0x1FFFFFFFFFFFFF {
                        break;
                    }
                    n.i64v = n.i64v * 10 + (is.Take() - 0x30) as u64;
                    exp_frac -= 1;
                    if n.i64v != 0 {
                        n.significand_digit += 1;
                    }
                }
                n.d = n.i64v as f64;
                n.use_double = true;
            }
            while is_digit(is.Peek()) {
                if n.significand_digit < 17 {
                    n.d = n.d * 10.0 + (is.Take() - 0x30) as f64;
                    exp_frac -= 1;
                    if n.d > 0.0 {
                        n.significand_digit += 1;
                    }
                } else {
                    is.Take();
                }
            }
        }
        Ok(exp_frac)
    }
    /// The exponent, if any: switches `n` to a double; returns its value (negated for `e-`).
    fn parse_exponent(
        is: &mut AutoUTFInputStream<'_>,
        n: &mut Number,
        exp_frac: i32,
        start_offset: usize,
    ) -> Res<i32> {
        if !(Self::consume(is, b'e') || Self::consume(is, b'E')) {
            return Ok(0);
        }
        if !n.use_double {
            n.d = if n.use64bit {
                n.i64v as f64
            } else {
                n.i as f64
            };
            n.use_double = true;
        }
        let mut exp_minus = false;
        if Self::consume(is, b'+') {
        } else if Self::consume(is, b'-') {
            exp_minus = true;
        }
        if !is_digit(is.Peek()) {
            return Self::error(kParseErrorNumberMissExponent, is.Tell());
        }
        let mut exp = (is.Take() - 0x30) as i32;
        if exp_minus {
            let max_exp = (exp_frac + 2147483639) / 10;
            while is_digit(is.Peek()) {
                exp = exp.wrapping_mul(10).wrapping_add((is.Take() - 0x30) as i32);
                if exp > max_exp {
                    while is_digit(is.Peek()) {
                        is.Take();
                    }
                }
            }
        } else {
            let max_exp = 308 - exp_frac;
            while is_digit(is.Peek()) {
                exp = exp.wrapping_mul(10).wrapping_add((is.Take() - 0x30) as i32);
                if exp > max_exp {
                    return Self::error(kParseErrorNumberTooBig, start_offset);
                }
            }
        }
        Ok(if exp_minus { -exp } else { exp })
    }
    //|
    //|     // Parse any JSON value
    //|     template<unsigned parseFlags, typename InputStream, typename Handler>
    //|     void ParseValue(InputStream& is, Handler& handler) {
    //|         switch (is.Peek()) {
    //|             case 'n': ParseNull  <parseFlags>(is, handler); break;
    //|             case 't': ParseTrue  <parseFlags>(is, handler); break;
    //|             case 'f': ParseFalse <parseFlags>(is, handler); break;
    //|             case '"': ParseString<parseFlags>(is, handler); break;
    //|             case '{': ParseObject<parseFlags>(is, handler); break;
    //|             case '[': ParseArray <parseFlags>(is, handler); break;
    //|             default :
    //|                       ParseNumber<parseFlags>(is, handler);
    //|                       break;
    //|
    //|         }
    //|     }
    fn parse_value<H: Handler>(&mut self, is: &mut AutoUTFInputStream<'_>, handler: &mut H) -> Res {
        match is.Peek() {
            0x6E => self.parse_literal(is, b"ull", kParseErrorValueInvalid, |h| h.Null(), handler),
            0x74 => self.parse_literal(
                is,
                b"rue",
                kParseErrorValueInvalid,
                |h| h.Bool(true),
                handler,
            ),
            0x66 => self.parse_literal(
                is,
                b"alse",
                kParseErrorValueInvalid,
                |h| h.Bool(false),
                handler,
            ),
            0x22 => self.parse_string(is, handler, false),
            0x7B => self.parse_container(is, handler, true),
            0x5B => self.parse_container(is, handler, false),
            _ => Self::parse_number(is, handler),
        }
    }
}
//|
//|     // Iterative Parsing
//|
//|     // States
//|     enum IterativeParsingState {
//|         IterativeParsingFinishState = 0, // sink states at top
//|         IterativeParsingErrorState,      // sink states at top
//|         IterativeParsingStartState,
//|
//|         // Object states
//|         IterativeParsingObjectInitialState,
//|         IterativeParsingMemberKeyState,
//|         IterativeParsingMemberValueState,
//|         IterativeParsingObjectFinishState,
//|
//|         // Array states
//|         IterativeParsingArrayInitialState,
//|         IterativeParsingElementState,
//|         IterativeParsingArrayFinishState,
//|
//|         // Single value state
//|         IterativeParsingValueState,
//|
//|         // Delimiter states (at bottom)
//|         IterativeParsingElementDelimiterState,
//|         IterativeParsingMemberDelimiterState,
//|         IterativeParsingKeyValueDelimiterState,
//|
//|         cIterativeParsingStateCount
//|     };
//|
//|     // Tokens
//|     enum Token {
//|         LeftBracketToken = 0,
//|         RightBracketToken,
//|
//|         LeftCurlyBracketToken,
//|         RightCurlyBracketToken,
//|
//|         CommaToken,
//|         ColonToken,
//|
//|         StringToken,
//|         FalseToken,
//|         TrueToken,
//|         NullToken,
//|         NumberToken,
//|
//|         kTokenCount
//|     };
//|
//|     RAPIDJSON_FORCEINLINE Token Tokenize(Ch c) const {
//|
//| //!@cond RAPIDJSON_HIDDEN_FROM_DOXYGEN
//| #define N NumberToken
//| #define N16 N,N,N,N,N,N,N,N,N,N,N,N,N,N,N,N
//|         // Maps from ASCII to Token
//|         static const unsigned char tokenMap[256] = {
//|             N16, // 00~0F
//|             N16, // 10~1F
//|             N, N, StringToken, N, N, N, N, N, N, N, N, N, CommaToken, N, N, N, // 20~2F
//|             N, N, N, N, N, N, N, N, N, N, ColonToken, N, N, N, N, N, // 30~3F
//|             N16, // 40~4F
//|             N, N, N, N, N, N, N, N, N, N, N, LeftBracketToken, N, RightBracketToken, N, N, // 50~5F
//|             N, N, N, N, N, N, FalseToken, N, N, N, N, N, N, N, NullToken, N, // 60~6F
//|             N, N, N, N, TrueToken, N, N, N, N, N, N, LeftCurlyBracketToken, N, RightCurlyBracketToken, N, N, // 70~7F
//|             N16, N16, N16, N16, N16, N16, N16, N16 // 80~FF
//|         };
//| #undef N
//| #undef N16
//| //!@endcond
//|
//|         if (sizeof(Ch) == 1 || static_cast<unsigned>(c) < 256)
//|             return static_cast<Token>(tokenMap[static_cast<unsigned char>(c)]);
//|         else
//|             return NumberToken;
//|     }
//|
//|     RAPIDJSON_FORCEINLINE IterativeParsingState Predict(IterativeParsingState state, Token token) const {
//|         // current state x one lookahead token -> new state
//|         static const char G[cIterativeParsingStateCount][kTokenCount] = {
//|             // Finish(sink state)
//|             {
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState
//|             },
//|             // Error(sink state)
//|             {
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState
//|             },
//|             // Start
//|             {
//|                 IterativeParsingArrayInitialState,  // Left bracket
//|                 IterativeParsingErrorState,         // Right bracket
//|                 IterativeParsingObjectInitialState, // Left curly bracket
//|                 IterativeParsingErrorState,         // Right curly bracket
//|                 IterativeParsingErrorState,         // Comma
//|                 IterativeParsingErrorState,         // Colon
//|                 IterativeParsingValueState,         // String
//|                 IterativeParsingValueState,         // False
//|                 IterativeParsingValueState,         // True
//|                 IterativeParsingValueState,         // Null
//|                 IterativeParsingValueState          // Number
//|             },
//|             // ObjectInitial
//|             {
//|                 IterativeParsingErrorState,         // Left bracket
//|                 IterativeParsingErrorState,         // Right bracket
//|                 IterativeParsingErrorState,         // Left curly bracket
//|                 IterativeParsingObjectFinishState,  // Right curly bracket
//|                 IterativeParsingErrorState,         // Comma
//|                 IterativeParsingErrorState,         // Colon
//|                 IterativeParsingMemberKeyState,     // String
//|                 IterativeParsingErrorState,         // False
//|                 IterativeParsingErrorState,         // True
//|                 IterativeParsingErrorState,         // Null
//|                 IterativeParsingErrorState          // Number
//|             },
//|             // MemberKey
//|             {
//|                 IterativeParsingErrorState,             // Left bracket
//|                 IterativeParsingErrorState,             // Right bracket
//|                 IterativeParsingErrorState,             // Left curly bracket
//|                 IterativeParsingErrorState,             // Right curly bracket
//|                 IterativeParsingErrorState,             // Comma
//|                 IterativeParsingKeyValueDelimiterState, // Colon
//|                 IterativeParsingErrorState,             // String
//|                 IterativeParsingErrorState,             // False
//|                 IterativeParsingErrorState,             // True
//|                 IterativeParsingErrorState,             // Null
//|                 IterativeParsingErrorState              // Number
//|             },
//|             // MemberValue
//|             {
//|                 IterativeParsingErrorState,             // Left bracket
//|                 IterativeParsingErrorState,             // Right bracket
//|                 IterativeParsingErrorState,             // Left curly bracket
//|                 IterativeParsingObjectFinishState,      // Right curly bracket
//|                 IterativeParsingMemberDelimiterState,   // Comma
//|                 IterativeParsingErrorState,             // Colon
//|                 IterativeParsingErrorState,             // String
//|                 IterativeParsingErrorState,             // False
//|                 IterativeParsingErrorState,             // True
//|                 IterativeParsingErrorState,             // Null
//|                 IterativeParsingErrorState              // Number
//|             },
//|             // ObjectFinish(sink state)
//|             {
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState
//|             },
//|             // ArrayInitial
//|             {
//|                 IterativeParsingArrayInitialState,      // Left bracket(push Element state)
//|                 IterativeParsingArrayFinishState,       // Right bracket
//|                 IterativeParsingObjectInitialState,     // Left curly bracket(push Element state)
//|                 IterativeParsingErrorState,             // Right curly bracket
//|                 IterativeParsingErrorState,             // Comma
//|                 IterativeParsingErrorState,             // Colon
//|                 IterativeParsingElementState,           // String
//|                 IterativeParsingElementState,           // False
//|                 IterativeParsingElementState,           // True
//|                 IterativeParsingElementState,           // Null
//|                 IterativeParsingElementState            // Number
//|             },
//|             // Element
//|             {
//|                 IterativeParsingErrorState,             // Left bracket
//|                 IterativeParsingArrayFinishState,       // Right bracket
//|                 IterativeParsingErrorState,             // Left curly bracket
//|                 IterativeParsingErrorState,             // Right curly bracket
//|                 IterativeParsingElementDelimiterState,  // Comma
//|                 IterativeParsingErrorState,             // Colon
//|                 IterativeParsingErrorState,             // String
//|                 IterativeParsingErrorState,             // False
//|                 IterativeParsingErrorState,             // True
//|                 IterativeParsingErrorState,             // Null
//|                 IterativeParsingErrorState              // Number
//|             },
//|             // ArrayFinish(sink state)
//|             {
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState
//|             },
//|             // Single Value (sink state)
//|             {
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState, IterativeParsingErrorState,
//|                 IterativeParsingErrorState
//|             },
//|             // ElementDelimiter
//|             {
//|                 IterativeParsingArrayInitialState,      // Left bracket(push Element state)
//|                 IterativeParsingArrayFinishState,       // Right bracket
//|                 IterativeParsingObjectInitialState,     // Left curly bracket(push Element state)
//|                 IterativeParsingErrorState,             // Right curly bracket
//|                 IterativeParsingErrorState,             // Comma
//|                 IterativeParsingErrorState,             // Colon
//|                 IterativeParsingElementState,           // String
//|                 IterativeParsingElementState,           // False
//|                 IterativeParsingElementState,           // True
//|                 IterativeParsingElementState,           // Null
//|                 IterativeParsingElementState            // Number
//|             },
//|             // MemberDelimiter
//|             {
//|                 IterativeParsingErrorState,         // Left bracket
//|                 IterativeParsingErrorState,         // Right bracket
//|                 IterativeParsingErrorState,         // Left curly bracket
//|                 IterativeParsingObjectFinishState,  // Right curly bracket
//|                 IterativeParsingErrorState,         // Comma
//|                 IterativeParsingErrorState,         // Colon
//|                 IterativeParsingMemberKeyState,     // String
//|                 IterativeParsingErrorState,         // False
//|                 IterativeParsingErrorState,         // True
//|                 IterativeParsingErrorState,         // Null
//|                 IterativeParsingErrorState          // Number
//|             },
//|             // KeyValueDelimiter
//|             {
//|                 IterativeParsingArrayInitialState,      // Left bracket(push MemberValue state)
//|                 IterativeParsingErrorState,             // Right bracket
//|                 IterativeParsingObjectInitialState,     // Left curly bracket(push MemberValue state)
//|                 IterativeParsingErrorState,             // Right curly bracket
//|                 IterativeParsingErrorState,             // Comma
//|                 IterativeParsingErrorState,             // Colon
//|                 IterativeParsingMemberValueState,       // String
//|                 IterativeParsingMemberValueState,       // False
//|                 IterativeParsingMemberValueState,       // True
//|                 IterativeParsingMemberValueState,       // Null
//|                 IterativeParsingMemberValueState        // Number
//|             },
//|         }; // End of G
//|
//|         return static_cast<IterativeParsingState>(G[state][token]);
//|     }
//|
//|     // Make an advance in the token stream and state based on the candidate destination state which was returned by Transit().
//|     // May return a new state on state pop.
//|     template <unsigned parseFlags, typename InputStream, typename Handler>
//|     RAPIDJSON_FORCEINLINE IterativeParsingState Transit(IterativeParsingState src, Token token, IterativeParsingState dst, InputStream& is, Handler& handler) {
//|         (void)token;
//|
//|         switch (dst) {
//|         case IterativeParsingErrorState:
//|             return dst;
//|
//|         case IterativeParsingObjectInitialState:
//|         case IterativeParsingArrayInitialState:
//|         {
//|             // Push the state(Element or MemeberValue) if we are nested in another array or value of member.
//|             // In this way we can get the correct state on ObjectFinish or ArrayFinish by frame pop.
//|             IterativeParsingState n = src;
//|             if (src == IterativeParsingArrayInitialState || src == IterativeParsingElementDelimiterState)
//|                 n = IterativeParsingElementState;
//|             else if (src == IterativeParsingKeyValueDelimiterState)
//|                 n = IterativeParsingMemberValueState;
//|             // Push current state.
//|             *stack_.template Push<SizeType>(1) = n;
//|             // Initialize and push the member/element count.
//|             *stack_.template Push<SizeType>(1) = 0;
//|             // Call handler
//|             bool hr = (dst == IterativeParsingObjectInitialState) ? handler.StartObject() : handler.StartArray();
//|             // On handler short circuits the parsing.
//|             if (!hr) {
//|                 RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorTermination, is.Tell());
//|                 return IterativeParsingErrorState;
//|             }
//|             else {
//|                 is.Take();
//|                 return dst;
//|             }
//|         }
//|
//|         case IterativeParsingMemberKeyState:
//|             ParseString<parseFlags>(is, handler, true);
//|             if (HasParseError())
//|                 return IterativeParsingErrorState;
//|             else
//|                 return dst;
//|
//|         case IterativeParsingKeyValueDelimiterState:
//|             RAPIDJSON_ASSERT(token == ColonToken);
//|             is.Take();
//|             return dst;
//|
//|         case IterativeParsingMemberValueState:
//|             // Must be non-compound value. Or it would be ObjectInitial or ArrayInitial state.
//|             ParseValue<parseFlags>(is, handler);
//|             if (HasParseError()) {
//|                 return IterativeParsingErrorState;
//|             }
//|             return dst;
//|
//|         case IterativeParsingElementState:
//|             // Must be non-compound value. Or it would be ObjectInitial or ArrayInitial state.
//|             ParseValue<parseFlags>(is, handler);
//|             if (HasParseError()) {
//|                 return IterativeParsingErrorState;
//|             }
//|             return dst;
//|
//|         case IterativeParsingMemberDelimiterState:
//|         case IterativeParsingElementDelimiterState:
//|             is.Take();
//|             // Update member/element count.
//|             *stack_.template Top<SizeType>() = *stack_.template Top<SizeType>() + 1;
//|             return dst;
//|
//|         case IterativeParsingObjectFinishState:
//|         {
//|             // Transit from delimiter is only allowed when trailing commas are enabled
//|             if (!(parseFlags & kParseTrailingCommasFlag) && src == IterativeParsingMemberDelimiterState) {
//|                 RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorObjectMissName, is.Tell());
//|                 return IterativeParsingErrorState;
//|             }
//|             // Get member count.
//|             SizeType c = *stack_.template Pop<SizeType>(1);
//|             // If the object is not empty, count the last member.
//|             if (src == IterativeParsingMemberValueState)
//|                 ++c;
//|             // Restore the state.
//|             IterativeParsingState n = static_cast<IterativeParsingState>(*stack_.template Pop<SizeType>(1));
//|             // Transit to Finish state if this is the topmost scope.
//|             if (n == IterativeParsingStartState)
//|                 n = IterativeParsingFinishState;
//|             // Call handler
//|             bool hr = handler.EndObject(c);
//|             // On handler short circuits the parsing.
//|             if (!hr) {
//|                 RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorTermination, is.Tell());
//|                 return IterativeParsingErrorState;
//|             }
//|             else {
//|                 is.Take();
//|                 return n;
//|             }
//|         }
//|
//|         case IterativeParsingArrayFinishState:
//|         {
//|             // Transit from delimiter is only allowed when trailing commas are enabled
//|             if (!(parseFlags & kParseTrailingCommasFlag) && src == IterativeParsingElementDelimiterState) {
//|                 RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorValueInvalid, is.Tell());
//|                 return IterativeParsingErrorState;
//|             }
//|             // Get element count.
//|             SizeType c = *stack_.template Pop<SizeType>(1);
//|             // If the array is not empty, count the last element.
//|             if (src == IterativeParsingElementState)
//|                 ++c;
//|             // Restore the state.
//|             IterativeParsingState n = static_cast<IterativeParsingState>(*stack_.template Pop<SizeType>(1));
//|             // Transit to Finish state if this is the topmost scope.
//|             if (n == IterativeParsingStartState)
//|                 n = IterativeParsingFinishState;
//|             // Call handler
//|             bool hr = handler.EndArray(c);
//|             // On handler short circuits the parsing.
//|             if (!hr) {
//|                 RAPIDJSON_PARSE_ERROR_NORETURN(kParseErrorTermination, is.Tell());
//|                 return IterativeParsingErrorState;
//|             }
//|             else {
//|                 is.Take();
//|                 return n;
//|             }
//|         }
//|
//|         default:
//|             // This branch is for IterativeParsingValueState actually.
//|             // Use `default:` rather than
//|             // `case IterativeParsingValueState:` is for code coverage.
//|
//|             // The IterativeParsingStartState is not enumerated in this switch-case.
//|             // It is impossible for that case. And it can be caught by following assertion.
//|
//|             // The IterativeParsingFinishState is not enumerated in this switch-case either.
//|             // It is a "derivative" state which cannot triggered from Predict() directly.
//|             // Therefore it cannot happen here. And it can be caught by following assertion.
//|             RAPIDJSON_ASSERT(dst == IterativeParsingValueState);
//|
//|             // Must be non-compound value. Or it would be ObjectInitial or ArrayInitial state.
//|             ParseValue<parseFlags>(is, handler);
//|             if (HasParseError()) {
//|                 return IterativeParsingErrorState;
//|             }
//|             return IterativeParsingFinishState;
//|         }
//|     }
//|
//|     template <typename InputStream>
//|     void HandleError(IterativeParsingState src, InputStream& is) {
//|         if (HasParseError()) {
//|             // Error flag has been set.
//|             return;
//|         }
//|
//|         switch (src) {
//|         case IterativeParsingStartState:            RAPIDJSON_PARSE_ERROR(kParseErrorDocumentEmpty, is.Tell()); return;
//|         case IterativeParsingFinishState:           RAPIDJSON_PARSE_ERROR(kParseErrorDocumentRootNotSingular, is.Tell()); return;
//|         case IterativeParsingObjectInitialState:
//|         case IterativeParsingMemberDelimiterState:  RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissName, is.Tell()); return;
//|         case IterativeParsingMemberKeyState:        RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissColon, is.Tell()); return;
//|         case IterativeParsingMemberValueState:      RAPIDJSON_PARSE_ERROR(kParseErrorObjectMissCommaOrCurlyBracket, is.Tell()); return;
//|         case IterativeParsingKeyValueDelimiterState:
//|         case IterativeParsingArrayInitialState:
//|         case IterativeParsingElementDelimiterState: RAPIDJSON_PARSE_ERROR(kParseErrorValueInvalid, is.Tell()); return;
//|         default: RAPIDJSON_ASSERT(src == IterativeParsingElementState); RAPIDJSON_PARSE_ERROR(kParseErrorArrayMissCommaOrSquareBracket, is.Tell()); return;
//|         }
//|     }
//|
//|     RAPIDJSON_FORCEINLINE bool IsIterativeParsingDelimiterState(IterativeParsingState s) const {
//|         return s >= IterativeParsingElementDelimiterState;
//|     }
//|
//|     RAPIDJSON_FORCEINLINE bool IsIterativeParsingCompleteState(IterativeParsingState s) const {
//|         return s <= IterativeParsingErrorState;
//|     }
//|
//|     template <unsigned parseFlags, typename InputStream, typename Handler>
//|     ParseResult IterativeParse(InputStream& is, Handler& handler) {
//|         parseResult_.Clear();
//|         ClearStackOnExit scope(*this);
//|         IterativeParsingState state = IterativeParsingStartState;
//|
//|         SkipWhitespaceAndComments<parseFlags>(is);
//|         RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_);
//|         while (is.Peek() != '\0') {
//|             Token t = Tokenize(is.Peek());
//|             IterativeParsingState n = Predict(state, t);
//|             IterativeParsingState d = Transit<parseFlags>(state, t, n, is, handler);
//|
//|             if (d == IterativeParsingErrorState) {
//|                 HandleError(state, is);
//|                 break;
//|             }
//|
//|             state = d;
//|
//|             // Do not further consume streams if a root JSON has been parsed.
//|             if ((parseFlags & kParseStopWhenDoneFlag) && state == IterativeParsingFinishState)
//|                 break;
//|
//|             SkipWhitespaceAndComments<parseFlags>(is);
//|             RAPIDJSON_PARSE_ERROR_EARLY_RETURN(parseResult_);
//|         }
//|
//|         // Handle the end of file.
//|         if (state != IterativeParsingFinishState)
//|             HandleError(state, is);
//|
//|         return parseResult_;
//|     }
//|
//|     static const size_t kDefaultStackCapacity = 256;    //!< Default stack capacity in bytes for storing a single decoded string.
// [no-equivalent: iterative parser (states, tokens, Predict, Transit, HandleError, IterativeParse): not ported, the Rust parser is recursive; kDefaultStackCapacity]
/// `rapidjson::GenericReader<AutoUTF<unsigned>, UTF8<char>>`.
#[derive(Debug)]
pub struct Reader {
    //|     internal::Stack<StackAllocator> stack_;  //!< A stack for storing decoded string temporarily during non-destructive parsing.
    // [no-equivalent: stack_: the Rust decodes each string into a Vec<u8>]
    //|     ParseResult parseResult_;
    code: ParseErrorCode,
    offset: usize,
    // [gap: Rust-only] depth and max_depth belong to the depth cap
    /// Open containers right now.
    depth: usize,
    /// A container that would make `depth + 1 >= max_depth` ends the parse with
    /// `kParseErrorTermination` (as if the handler had refused it). Unbounded by default.
    max_depth: usize,
    //|     IterativeParsingState state_;
    // [no-equivalent: state_: iterative parser state]
    //| }; // class GenericReader
}
//|
//| //! Reader with UTF8 encoding and default allocator.
//| typedef GenericReader<UTF8<>, UTF8<> > Reader;

// [gap: Rust-only] is_digit: the digit tests of C ParseNumber, as one helper
fn is_digit(c: u32) -> bool {
    (0x30..=0x39).contains(&c)
}

// [gap: struct Number holds the locals of C ParseNumber (reader.h 1480-1490, 1551: d, i, i64, use64bit, useDouble, significandDigit, minus)]
/// What `parse_number` has read: the sign and the value in the narrowest form that holds it (`i`, `i64v`, `d`).
struct Number {
    minus: bool,
    i: u32,
    i64v: u64,
    use64bit: bool,
    use_double: bool,
    d: f64,
    significand_digit: i32,
}

// [gap: impl Number: emit is the dispatch at the end of C ParseNumber (reader.h 1683-1747): Double, Int64/Uint64, Int/Uint]
impl Number {
    /// Hands the number to `handler` as `Double` (scaled by `10^p`), `Int64`/`Uint64` or `Int`/`Uint`.
    fn emit<H: Handler>(mut self, handler: &mut H, p: i32, start_offset: usize) -> Res {
        let cont;
        if self.use_double {
            self.d = strtod_normal_precision(self.d, p);
            if self.d > f64::MAX {
                return Reader::error(kParseErrorNumberTooBig, start_offset);
            }
            cont = handler.Double(if self.minus { -self.d } else { self.d });
        } else if self.use64bit {
            cont = if self.minus {
                handler.Int64((!self.i64v).wrapping_add(1) as i64)
            } else {
                handler.Uint64(self.i64v)
            };
        } else {
            cont = if self.minus {
                handler.Int((!self.i).wrapping_add(1) as i32)
            } else {
                handler.Uint(self.i)
            };
        }
        if !cont {
            return Reader::error(kParseErrorTermination, start_offset);
        }
        Ok(())
    }
}
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #if defined(__clang__) || defined(_MSC_VER)
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #endif // RAPIDJSON_READER_H_
// [no-equivalent: closing namespaces and guards]

//@ upstream: third-party/rapidjson/include/rapidjson/internal/ieee754.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_IEEE754_
//| #define RAPIDJSON_IEEE754_
//|
//| #include "../rapidjson.h"
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//| namespace internal {
//|
//| class Double {
//| public:
//|     Double() {}
//|     Double(double d) : d_(d) {}
//|     Double(uint64_t u) : u_(u) {}
//|
//|     double Value() const { return d_; }
//|     uint64_t Uint64Value() const { return u_; }
//|
//|     double NextPositiveDouble() const {
//|         RAPIDJSON_ASSERT(!Sign());
//|         return Double(u_ + 1).Value();
//|     }
//|
//|     bool Sign() const { return (u_ & kSignMask) != 0; }
//|     uint64_t Significand() const { return u_ & kSignificandMask; }
//|     int Exponent() const { return static_cast<int>(((u_ & kExponentMask) >> kSignificandSize) - kExponentBias); }
//|
//|     bool IsNan() const { return (u_ & kExponentMask) == kExponentMask && Significand() != 0; }
//|     bool IsInf() const { return (u_ & kExponentMask) == kExponentMask && Significand() == 0; }
//|     bool IsNanOrInf() const { return (u_ & kExponentMask) == kExponentMask; }
//|     bool IsNormal() const { return (u_ & kExponentMask) != 0 || Significand() == 0; }
//|     bool IsZero() const { return (u_ & (kExponentMask | kSignificandMask)) == 0; }
//|
//|     uint64_t IntegerSignificand() const { return IsNormal() ? Significand() | kHiddenBit : Significand(); }
//|     int IntegerExponent() const { return (IsNormal() ? Exponent() : kDenormalExponent) - kSignificandSize; }
//|     uint64_t ToBias() const { return (u_ & kSignMask) ? ~u_ + 1 : u_ | kSignMask; }
//|
//|     static int EffectiveSignificandSize(int order) {
//|         if (order >= -1021)
//|             return 53;
//|         else if (order <= -1074)
//|             return 0;
//|         else
//|             return order + 1074;
//|     }
//|
//| private:
//|     static const int kSignificandSize = 52;
//|     static const int kExponentBias = 0x3FF;
//|     static const int kDenormalExponent = 1 - kExponentBias;
//|     static const uint64_t kSignMask = RAPIDJSON_UINT64_C2(0x80000000, 0x00000000);
//|     static const uint64_t kExponentMask = RAPIDJSON_UINT64_C2(0x7FF00000, 0x00000000);
//|     static const uint64_t kSignificandMask = RAPIDJSON_UINT64_C2(0x000FFFFF, 0xFFFFFFFF);
//|     static const uint64_t kHiddenBit = RAPIDJSON_UINT64_C2(0x00100000, 0x00000000);
//|
//|     union {
//|         double d_;
//|         uint64_t u_;
//|     };
//| };
//|
//| } // namespace internal
//| RAPIDJSON_NAMESPACE_END
//|
//| #endif // RAPIDJSON_IEEE754_
// [no-equivalent: class Double (bit access to a double: Value, Sign, Significand, Exponent, IsNan, IsInf, IsZero, ToBias, EffectiveSignificandSize, NextPositiveDouble) and its constants: the Rust uses f64::to_bits, is_sign_negative and `== 0.0` where it needs them; the DP_* constants Double feeds to DiyFp are in the diyfp.h section]

//@ upstream: third-party/rapidjson/include/rapidjson/internal/diyfp.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| // This is a C++ header-only implementation of Grisu2 algorithm from the publication:
//| // Loitsch, Florian. "Printing floating-point numbers quickly and accurately with
//| // integers." ACM Sigplan Notices 45.6 (2010): 233-243.
//|
//| #ifndef RAPIDJSON_DIYFP_H_
//| #define RAPIDJSON_DIYFP_H_
//|
//| #include "../rapidjson.h"
//| #include "clzll.h"
//| #include <limits>
//|
//| #if defined(_MSC_VER) && defined(_M_AMD64) && !defined(__INTEL_COMPILER)
//| #include <intrin.h>
//| #if !defined(_ARM64EC_)
//| #pragma intrinsic(_umul128)
//| #else
//| #pragma comment(lib,"softintrin")
//| #endif
//| #endif
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//| namespace internal {
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(effc++)
//| #endif
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(padded)
//| #endif
//|
// [no-equivalent: licence, guards, includes, MSVC intrinsics, namespace, diagnostics]
//| struct DiyFp {
//|     DiyFp() : f(), e() {}
//|
//|     DiyFp(uint64_t fp, int exp) : f(fp), e(exp) {}
// [no-equivalent: default and (f, e) constructors: the Rust builds DiyFp { f, e } literals]
impl DiyFp {
    //|
    //|     explicit DiyFp(double d) {
    //|         union {
    //|             double d;
    //|             uint64_t u64;
    //|         } u = { d };
    //|
    //|         int biased_e = static_cast<int>((u.u64 & kDpExponentMask) >> kDpSignificandSize);
    //|         uint64_t significand = (u.u64 & kDpSignificandMask);
    //|         if (biased_e != 0) {
    //|             f = significand + kDpHiddenBit;
    //|             e = biased_e - kDpExponentBias;
    //|         }
    //|         else {
    //|             f = significand;
    //|             e = kDpMinExponent + 1;
    //|         }
    //|     }
    fn from_double(d: f64) -> Self {
        let u = d.to_bits();
        let biased_e = ((u & DP_EXPONENT_MASK) >> DP_SIGNIFICAND_SIZE) as i32;
        let significand = u & DP_SIGNIFICAND_MASK;
        if biased_e != 0 {
            Self {
                f: significand + DP_HIDDEN_BIT,
                e: biased_e - DP_EXPONENT_BIAS,
            }
        } else {
            Self {
                f: significand,
                e: DP_MIN_EXPONENT + 1,
            }
        }
    }
    //|
    //|     DiyFp operator-(const DiyFp& rhs) const {
    //|         return DiyFp(f - rhs.f, e);
    //|     }
    fn sub(self, rhs: Self) -> Self {
        Self {
            f: self.f.wrapping_sub(rhs.f),
            e: self.e,
        }
    }
    //|
    //|     DiyFp operator*(const DiyFp& rhs) const {
    //| #if defined(_MSC_VER) && defined(_M_AMD64)
    //|         uint64_t h;
    //|         uint64_t l = _umul128(f, rhs.f, &h);
    //|         if (l & (uint64_t(1) << 63)) // rounding
    //|             h++;
    //|         return DiyFp(h, e + rhs.e + 64);
    //| #elif defined(__GNUC__) && (__GNUC__ > 4 || (__GNUC__ == 4 && __GNUC_MINOR__ >= 6)) && defined(__x86_64__)
    //|         __extension__ typedef unsigned __int128 uint128;
    //|         uint128 p = static_cast<uint128>(f) * static_cast<uint128>(rhs.f);
    //|         uint64_t h = static_cast<uint64_t>(p >> 64);
    //|         uint64_t l = static_cast<uint64_t>(p);
    //|         if (l & (uint64_t(1) << 63)) // rounding
    //|             h++;
    //|         return DiyFp(h, e + rhs.e + 64);
    //| #else
    //|         const uint64_t M32 = 0xFFFFFFFF;
    //|         const uint64_t a = f >> 32;
    //|         const uint64_t b = f & M32;
    //|         const uint64_t c = rhs.f >> 32;
    //|         const uint64_t d = rhs.f & M32;
    //|         const uint64_t ac = a * c;
    //|         const uint64_t bc = b * c;
    //|         const uint64_t ad = a * d;
    //|         const uint64_t bd = b * d;
    //|         uint64_t tmp = (bd >> 32) + (ad & M32) + (bc & M32);
    //|         tmp += 1U << 31;  /// mult_round
    //|         return DiyFp(ac + (ad >> 32) + (bc >> 32) + (tmp >> 32), e + rhs.e + 64);
    //| #endif
    //|     }
    fn mul(self, rhs: Self) -> Self {
        let p = (self.f as u128) * (rhs.f as u128);
        let mut h = (p >> 64) as u64;
        let l = p as u64;
        if l & (1u64 << 63) != 0 {
            h += 1;
        }
        Self {
            f: h,
            e: self.e + rhs.e + 64,
        }
    }
    //|
    //|     DiyFp Normalize() const {
    //|         int s = static_cast<int>(clzll(f));
    //|         return DiyFp(f << s, e - s);
    //|     }
    fn normalize(self) -> Self {
        let s = self.f.leading_zeros() as i32;
        Self {
            f: self.f << s,
            e: self.e - s,
        }
    }
    //|
    //|     DiyFp NormalizeBoundary() const {
    //|         DiyFp res = *this;
    //|         while (!(res.f & (kDpHiddenBit << 1))) {
    //|             res.f <<= 1;
    //|             res.e--;
    //|         }
    //|         res.f <<= (kDiySignificandSize - kDpSignificandSize - 2);
    //|         res.e = res.e - (kDiySignificandSize - kDpSignificandSize - 2);
    //|         return res;
    //|     }
    fn normalize_boundary(self) -> Self {
        let mut res = self;
        while res.f & (DP_HIDDEN_BIT << 1) == 0 {
            res.f <<= 1;
            res.e -= 1;
        }
        res.f <<= DIY_SIGNIFICAND_SIZE - DP_SIGNIFICAND_SIZE - 2;
        res.e -= DIY_SIGNIFICAND_SIZE - DP_SIGNIFICAND_SIZE - 2;
        res
    }
    //|
    //|     void NormalizedBoundaries(DiyFp* minus, DiyFp* plus) const {
    //|         DiyFp pl = DiyFp((f << 1) + 1, e - 1).NormalizeBoundary();
    //|         DiyFp mi = (f == kDpHiddenBit) ? DiyFp((f << 2) - 1, e - 2) : DiyFp((f << 1) - 1, e - 1);
    //|         mi.f <<= mi.e - pl.e;
    //|         mi.e = pl.e;
    //|         *plus = pl;
    //|         *minus = mi;
    //|     }
    fn normalized_boundaries(self) -> (Self, Self) {
        let pl = DiyFp {
            f: (self.f << 1) + 1,
            e: self.e - 1,
        }
        .normalize_boundary();
        let mut mi = if self.f == DP_HIDDEN_BIT {
            DiyFp {
                f: (self.f << 2) - 1,
                e: self.e - 2,
            }
        } else {
            DiyFp {
                f: (self.f << 1) - 1,
                e: self.e - 1,
            }
        };
        mi.f <<= mi.e - pl.e;
        mi.e = pl.e;
        (mi, pl)
    }
    //|
    //|     double ToDouble() const {
    //|         union {
    //|             double d;
    //|             uint64_t u64;
    //|         }u;
    //|         RAPIDJSON_ASSERT(f <= kDpHiddenBit + kDpSignificandMask);
    //|         if (e < kDpDenormalExponent) {
    //|             // Underflow.
    //|             return 0.0;
    //|         }
    //|         if (e >= kDpMaxExponent) {
    //|             // Overflow.
    //|             return std::numeric_limits<double>::infinity();
    //|         }
    //|         const uint64_t be = (e == kDpDenormalExponent && (f & kDpHiddenBit) == 0) ? 0 :
    //|             static_cast<uint64_t>(e + kDpExponentBias);
    //|         u.u64 = (f & kDpSignificandMask) | (be << kDpSignificandSize);
    //|         return u.d;
    //|     }
    //|
    // [no-equivalent: ToDouble: not ported (dtoa does not need it)]
}

//|     static const int kDiySignificandSize = 64;
const DIY_SIGNIFICAND_SIZE: i32 = 64;
//|     static const int kDpSignificandSize = 52;
const DP_SIGNIFICAND_SIZE: i32 = 52;
//|     static const int kDpExponentBias = 0x3FF + kDpSignificandSize;
const DP_EXPONENT_BIAS: i32 = 0x3FF + DP_SIGNIFICAND_SIZE;
//|     static const int kDpMaxExponent = 0x7FF - kDpExponentBias;
// [no-equivalent: kDpMaxExponent (only used by ToDouble)]
//|     static const int kDpMinExponent = -kDpExponentBias;
const DP_MIN_EXPONENT: i32 = -DP_EXPONENT_BIAS;
//|     static const int kDpDenormalExponent = -kDpExponentBias + 1;
// [no-equivalent: kDpDenormalExponent (only used by ToDouble)]
//|     static const uint64_t kDpExponentMask = RAPIDJSON_UINT64_C2(0x7FF00000, 0x00000000);
const DP_EXPONENT_MASK: u64 = 0x7FF0_0000_0000_0000;
//|     static const uint64_t kDpSignificandMask = RAPIDJSON_UINT64_C2(0x000FFFFF, 0xFFFFFFFF);
const DP_SIGNIFICAND_MASK: u64 = 0x000F_FFFF_FFFF_FFFF;
//|     static const uint64_t kDpHiddenBit = RAPIDJSON_UINT64_C2(0x00100000, 0x00000000);
const DP_HIDDEN_BIT: u64 = 0x0010_0000_0000_0000;

//|
//|     uint64_t f;
//|     int e;
//| };
#[derive(Clone, Copy)]
struct DiyFp {
    f: u64,
    e: i32,
}

//|
//| inline DiyFp GetCachedPowerByIndex(size_t index) {
//|     // 10^-348, 10^-340, ..., 10^340
//|     static const uint64_t kCachedPowers_F[] = {
//|         RAPIDJSON_UINT64_C2(0xfa8fd5a0, 0x081c0288), RAPIDJSON_UINT64_C2(0xbaaee17f, 0xa23ebf76),
//|         RAPIDJSON_UINT64_C2(0x8b16fb20, 0x3055ac76), RAPIDJSON_UINT64_C2(0xcf42894a, 0x5dce35ea),
//|         RAPIDJSON_UINT64_C2(0x9a6bb0aa, 0x55653b2d), RAPIDJSON_UINT64_C2(0xe61acf03, 0x3d1a45df),
//|         RAPIDJSON_UINT64_C2(0xab70fe17, 0xc79ac6ca), RAPIDJSON_UINT64_C2(0xff77b1fc, 0xbebcdc4f),
//|         RAPIDJSON_UINT64_C2(0xbe5691ef, 0x416bd60c), RAPIDJSON_UINT64_C2(0x8dd01fad, 0x907ffc3c),
//|         RAPIDJSON_UINT64_C2(0xd3515c28, 0x31559a83), RAPIDJSON_UINT64_C2(0x9d71ac8f, 0xada6c9b5),
//|         RAPIDJSON_UINT64_C2(0xea9c2277, 0x23ee8bcb), RAPIDJSON_UINT64_C2(0xaecc4991, 0x4078536d),
//|         RAPIDJSON_UINT64_C2(0x823c1279, 0x5db6ce57), RAPIDJSON_UINT64_C2(0xc2109436, 0x4dfb5637),
//|         RAPIDJSON_UINT64_C2(0x9096ea6f, 0x3848984f), RAPIDJSON_UINT64_C2(0xd77485cb, 0x25823ac7),
//|         RAPIDJSON_UINT64_C2(0xa086cfcd, 0x97bf97f4), RAPIDJSON_UINT64_C2(0xef340a98, 0x172aace5),
//|         RAPIDJSON_UINT64_C2(0xb23867fb, 0x2a35b28e), RAPIDJSON_UINT64_C2(0x84c8d4df, 0xd2c63f3b),
//|         RAPIDJSON_UINT64_C2(0xc5dd4427, 0x1ad3cdba), RAPIDJSON_UINT64_C2(0x936b9fce, 0xbb25c996),
//|         RAPIDJSON_UINT64_C2(0xdbac6c24, 0x7d62a584), RAPIDJSON_UINT64_C2(0xa3ab6658, 0x0d5fdaf6),
//|         RAPIDJSON_UINT64_C2(0xf3e2f893, 0xdec3f126), RAPIDJSON_UINT64_C2(0xb5b5ada8, 0xaaff80b8),
//|         RAPIDJSON_UINT64_C2(0x87625f05, 0x6c7c4a8b), RAPIDJSON_UINT64_C2(0xc9bcff60, 0x34c13053),
//|         RAPIDJSON_UINT64_C2(0x964e858c, 0x91ba2655), RAPIDJSON_UINT64_C2(0xdff97724, 0x70297ebd),
//|         RAPIDJSON_UINT64_C2(0xa6dfbd9f, 0xb8e5b88f), RAPIDJSON_UINT64_C2(0xf8a95fcf, 0x88747d94),
//|         RAPIDJSON_UINT64_C2(0xb9447093, 0x8fa89bcf), RAPIDJSON_UINT64_C2(0x8a08f0f8, 0xbf0f156b),
//|         RAPIDJSON_UINT64_C2(0xcdb02555, 0x653131b6), RAPIDJSON_UINT64_C2(0x993fe2c6, 0xd07b7fac),
//|         RAPIDJSON_UINT64_C2(0xe45c10c4, 0x2a2b3b06), RAPIDJSON_UINT64_C2(0xaa242499, 0x697392d3),
//|         RAPIDJSON_UINT64_C2(0xfd87b5f2, 0x8300ca0e), RAPIDJSON_UINT64_C2(0xbce50864, 0x92111aeb),
//|         RAPIDJSON_UINT64_C2(0x8cbccc09, 0x6f5088cc), RAPIDJSON_UINT64_C2(0xd1b71758, 0xe219652c),
//|         RAPIDJSON_UINT64_C2(0x9c400000, 0x00000000), RAPIDJSON_UINT64_C2(0xe8d4a510, 0x00000000),
//|         RAPIDJSON_UINT64_C2(0xad78ebc5, 0xac620000), RAPIDJSON_UINT64_C2(0x813f3978, 0xf8940984),
//|         RAPIDJSON_UINT64_C2(0xc097ce7b, 0xc90715b3), RAPIDJSON_UINT64_C2(0x8f7e32ce, 0x7bea5c70),
//|         RAPIDJSON_UINT64_C2(0xd5d238a4, 0xabe98068), RAPIDJSON_UINT64_C2(0x9f4f2726, 0x179a2245),
//|         RAPIDJSON_UINT64_C2(0xed63a231, 0xd4c4fb27), RAPIDJSON_UINT64_C2(0xb0de6538, 0x8cc8ada8),
//|         RAPIDJSON_UINT64_C2(0x83c7088e, 0x1aab65db), RAPIDJSON_UINT64_C2(0xc45d1df9, 0x42711d9a),
//|         RAPIDJSON_UINT64_C2(0x924d692c, 0xa61be758), RAPIDJSON_UINT64_C2(0xda01ee64, 0x1a708dea),
//|         RAPIDJSON_UINT64_C2(0xa26da399, 0x9aef774a), RAPIDJSON_UINT64_C2(0xf209787b, 0xb47d6b85),
//|         RAPIDJSON_UINT64_C2(0xb454e4a1, 0x79dd1877), RAPIDJSON_UINT64_C2(0x865b8692, 0x5b9bc5c2),
//|         RAPIDJSON_UINT64_C2(0xc83553c5, 0xc8965d3d), RAPIDJSON_UINT64_C2(0x952ab45c, 0xfa97a0b3),
//|         RAPIDJSON_UINT64_C2(0xde469fbd, 0x99a05fe3), RAPIDJSON_UINT64_C2(0xa59bc234, 0xdb398c25),
//|         RAPIDJSON_UINT64_C2(0xf6c69a72, 0xa3989f5c), RAPIDJSON_UINT64_C2(0xb7dcbf53, 0x54e9bece),
//|         RAPIDJSON_UINT64_C2(0x88fcf317, 0xf22241e2), RAPIDJSON_UINT64_C2(0xcc20ce9b, 0xd35c78a5),
//|         RAPIDJSON_UINT64_C2(0x98165af3, 0x7b2153df), RAPIDJSON_UINT64_C2(0xe2a0b5dc, 0x971f303a),
//|         RAPIDJSON_UINT64_C2(0xa8d9d153, 0x5ce3b396), RAPIDJSON_UINT64_C2(0xfb9b7cd9, 0xa4a7443c),
//|         RAPIDJSON_UINT64_C2(0xbb764c4c, 0xa7a44410), RAPIDJSON_UINT64_C2(0x8bab8eef, 0xb6409c1a),
//|         RAPIDJSON_UINT64_C2(0xd01fef10, 0xa657842c), RAPIDJSON_UINT64_C2(0x9b10a4e5, 0xe9913129),
//|         RAPIDJSON_UINT64_C2(0xe7109bfb, 0xa19c0c9d), RAPIDJSON_UINT64_C2(0xac2820d9, 0x623bf429),
//|         RAPIDJSON_UINT64_C2(0x80444b5e, 0x7aa7cf85), RAPIDJSON_UINT64_C2(0xbf21e440, 0x03acdd2d),
//|         RAPIDJSON_UINT64_C2(0x8e679c2f, 0x5e44ff8f), RAPIDJSON_UINT64_C2(0xd433179d, 0x9c8cb841),
//|         RAPIDJSON_UINT64_C2(0x9e19db92, 0xb4e31ba9), RAPIDJSON_UINT64_C2(0xeb96bf6e, 0xbadf77d9),
//|         RAPIDJSON_UINT64_C2(0xaf87023b, 0x9bf0ee6b)
//|     };
const CACHED_POWERS_F: [u64; 87] = [
    0xfa8fd5a0081c0288,
    0xbaaee17fa23ebf76,
    0x8b16fb203055ac76,
    0xcf42894a5dce35ea,
    0x9a6bb0aa55653b2d,
    0xe61acf033d1a45df,
    0xab70fe17c79ac6ca,
    0xff77b1fcbebcdc4f,
    0xbe5691ef416bd60c,
    0x8dd01fad907ffc3c,
    0xd3515c2831559a83,
    0x9d71ac8fada6c9b5,
    0xea9c227723ee8bcb,
    0xaecc49914078536d,
    0x823c12795db6ce57,
    0xc21094364dfb5637,
    0x9096ea6f3848984f,
    0xd77485cb25823ac7,
    0xa086cfcd97bf97f4,
    0xef340a98172aace5,
    0xb23867fb2a35b28e,
    0x84c8d4dfd2c63f3b,
    0xc5dd44271ad3cdba,
    0x936b9fcebb25c996,
    0xdbac6c247d62a584,
    0xa3ab66580d5fdaf6,
    0xf3e2f893dec3f126,
    0xb5b5ada8aaff80b8,
    0x87625f056c7c4a8b,
    0xc9bcff6034c13053,
    0x964e858c91ba2655,
    0xdff9772470297ebd,
    0xa6dfbd9fb8e5b88f,
    0xf8a95fcf88747d94,
    0xb94470938fa89bcf,
    0x8a08f0f8bf0f156b,
    0xcdb02555653131b6,
    0x993fe2c6d07b7fac,
    0xe45c10c42a2b3b06,
    0xaa242499697392d3,
    0xfd87b5f28300ca0e,
    0xbce5086492111aeb,
    0x8cbccc096f5088cc,
    0xd1b71758e219652c,
    0x9c40000000000000,
    0xe8d4a51000000000,
    0xad78ebc5ac620000,
    0x813f3978f8940984,
    0xc097ce7bc90715b3,
    0x8f7e32ce7bea5c70,
    0xd5d238a4abe98068,
    0x9f4f2726179a2245,
    0xed63a231d4c4fb27,
    0xb0de65388cc8ada8,
    0x83c7088e1aab65db,
    0xc45d1df942711d9a,
    0x924d692ca61be758,
    0xda01ee641a708dea,
    0xa26da3999aef774a,
    0xf209787bb47d6b85,
    0xb454e4a179dd1877,
    0x865b86925b9bc5c2,
    0xc83553c5c8965d3d,
    0x952ab45cfa97a0b3,
    0xde469fbd99a05fe3,
    0xa59bc234db398c25,
    0xf6c69a72a3989f5c,
    0xb7dcbf5354e9bece,
    0x88fcf317f22241e2,
    0xcc20ce9bd35c78a5,
    0x98165af37b2153df,
    0xe2a0b5dc971f303a,
    0xa8d9d1535ce3b396,
    0xfb9b7cd9a4a7443c,
    0xbb764c4ca7a44410,
    0x8bab8eefb6409c1a,
    0xd01fef10a657842c,
    0x9b10a4e5e9913129,
    0xe7109bfba19c0c9d,
    0xac2820d9623bf429,
    0x80444b5e7aa7cf85,
    0xbf21e44003acdd2d,
    0x8e679c2f5e44ff8f,
    0xd433179d9c8cb841,
    0x9e19db92b4e31ba9,
    0xeb96bf6ebadf77d9,
    0xaf87023b9bf0ee6b,
];
//|     static const int16_t kCachedPowers_E[] = {
//|         -1220, -1193, -1166, -1140, -1113, -1087, -1060, -1034, -1007,  -980,
//|         -954,  -927,  -901,  -874,  -847,  -821,  -794,  -768,  -741,  -715,
//|         -688,  -661,  -635,  -608,  -582,  -555,  -529,  -502,  -475,  -449,
//|         -422,  -396,  -369,  -343,  -316,  -289,  -263,  -236,  -210,  -183,
//|         -157,  -130,  -103,   -77,   -50,   -24,     3,    30,    56,    83,
//|         109,   136,   162,   189,   216,   242,   269,   295,   322,   348,
//|         375,   402,   428,   455,   481,   508,   534,   561,   588,   614,
//|         641,   667,   694,   720,   747,   774,   800,   827,   853,   880,
//|         907,   933,   960,   986,  1013,  1039,  1066
//|     };
const CACHED_POWERS_E: [i16; 87] = [
    -1220, -1193, -1166, -1140, -1113, -1087, -1060, -1034, -1007, -980, -954, -927, -901, -874,
    -847, -821, -794, -768, -741, -715, -688, -661, -635, -608, -582, -555, -529, -502, -475, -449,
    -422, -396, -369, -343, -316, -289, -263, -236, -210, -183, -157, -130, -103, -77, -50, -24, 3,
    30, 56, 83, 109, 136, 162, 189, 216, 242, 269, 295, 322, 348, 375, 402, 428, 455, 481, 508,
    534, 561, 588, 614, 641, 667, 694, 720, 747, 774, 800, 827, 853, 880, 907, 933, 960, 986, 1013,
    1039, 1066,
];
//|     RAPIDJSON_ASSERT(index < 87);
// [no-equivalent: RAPIDJSON_ASSERT(index < 87): the slice index panics]
//|     return DiyFp(kCachedPowers_F[index], kCachedPowers_E[index]);
//| }
// [no-equivalent: return DiyFp(kCachedPowers_F[index], kCachedPowers_E[index]): Rust in get_cached_power (diyfp.h section, below; the table lookup)]

//|
//| inline DiyFp GetCachedPower(int e, int* K) {
//|
//|     //int k = static_cast<int>(ceil((-61 - e) * 0.30102999566398114)) + 374;
//|     double dk = (-61 - e) * 0.30102999566398114 + 347;  // dk must be positive, so can do ceiling in positive
//|     int k = static_cast<int>(dk);
//|     if (dk - k > 0.0)
//|         k++;
//|
//|     unsigned index = static_cast<unsigned>((k >> 3) + 1);
//|     *K = -(-348 + static_cast<int>(index << 3));    // decimal exponent no need lookup table
//|
//|     return GetCachedPowerByIndex(index);
//| }
fn get_cached_power(e: i32) -> (DiyFp, i32) {
    let dk = (-61 - e) as f64 * 0.30102999566398114 + 347.0;
    let mut k = dk as i32;
    if dk - k as f64 > 0.0 {
        k += 1;
    }
    let index = ((k >> 3) + 1) as usize;
    let kk = -(-348 + ((index as i32) << 3));
    (
        DiyFp {
            f: CACHED_POWERS_F[index],
            e: CACHED_POWERS_E[index] as i32,
        },
        kk,
    )
}
//|
//| inline DiyFp GetCachedPower10(int exp, int *outExp) {
//|     RAPIDJSON_ASSERT(exp >= -348);
//|     unsigned index = static_cast<unsigned>(exp + 348) / 8u;
//|     *outExp = -348 + static_cast<int>(index) * 8;
//|     return GetCachedPowerByIndex(index);
//| }
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_POP
//| RAPIDJSON_DIAG_OFF(padded)
//| #endif
//|
//| } // namespace internal
//| RAPIDJSON_NAMESPACE_END
//|
//| #endif // RAPIDJSON_DIYFP_H_
// [no-equivalent: GetCachedPower10 (used by strtod full precision only: not ported), closing namespaces and guards]

//@ upstream: third-party/rapidjson/include/rapidjson/internal/dtoa.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| // This is a C++ header-only implementation of Grisu2 algorithm from the publication:
//| // Loitsch, Florian. "Printing floating-point numbers quickly and accurately with
//| // integers." ACM Sigplan Notices 45.6 (2010): 233-243.
//|
//| #ifndef RAPIDJSON_DTOA_
//| #define RAPIDJSON_DTOA_
//|
//| #include "itoa.h" // GetDigitsLut()
//| #include "diyfp.h"
//| #include "ieee754.h"
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//| namespace internal {
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(effc++)
//| RAPIDJSON_DIAG_OFF(array-bounds) // some gcc versions generate wrong warnings https://gcc.gnu.org/bugzilla/show_bug.cgi?id=59124
//| #endif
//|
// [no-equivalent: licence, guards, includes (itoa.h, diyfp.h, ieee754.h), namespaces, diagnostics]
//| inline void GrisuRound(char* buffer, int len, uint64_t delta, uint64_t rest, uint64_t ten_kappa, uint64_t wp_w) {
fn grisu_round(
    buffer: &mut [u8],
    len: usize,
    delta: u64,
    mut rest: u64,
    ten_kappa: u64,
    wp_w: u64,
) {
    //|     while (rest < wp_w && delta - rest >= ten_kappa &&
    //|            (rest + ten_kappa < wp_w ||  /// closer
    //|             wp_w - rest > rest + ten_kappa - wp_w)) {
    while rest < wp_w
        && delta - rest >= ten_kappa
        && (rest + ten_kappa < wp_w || wp_w - rest > rest + ten_kappa - wp_w)
    {
        //|         buffer[len - 1]--;
        buffer[len - 1] -= 1;
        //|         rest += ten_kappa;
        rest += ten_kappa;
        //|     }
    }
    //| }
}

//|
//| inline int CountDecimalDigit32(uint32_t n) {
fn count_decimal_digit32(n: u32) -> i32 {
    //|     // Simple pure C++ implementation was faster than __builtin_clz version in this situation.
    //|     if (n < 10) return 1;
    if n < 10 {
        1
    //|     if (n < 100) return 2;
    } else if n < 100 {
        2
    //|     if (n < 1000) return 3;
    } else if n < 1000 {
        3
    //|     if (n < 10000) return 4;
    } else if n < 10000 {
        4
    //|     if (n < 100000) return 5;
    } else if n < 100000 {
        5
    //|     if (n < 1000000) return 6;
    } else if n < 1000000 {
        6
    //|     if (n < 10000000) return 7;
    } else if n < 10000000 {
        7
    //|     if (n < 100000000) return 8;
    } else if n < 100000000 {
        8
    //|     // Will not reach 10 digits in DigitGen()
    //|     //if (n < 1000000000) return 9;
    //|     //return 10;
    //|     return 9;
    } else {
        9
        //| }
    }
}

//|
//| inline void DigitGen(const DiyFp& W, const DiyFp& Mp, uint64_t delta, char* buffer, int* len, int* K) {
//|     static const uint64_t kPow10[] = { 1ULL, 10ULL, 100ULL, 1000ULL, 10000ULL, 100000ULL, 1000000ULL, 10000000ULL, 100000000ULL,
//|                                        1000000000ULL, 10000000000ULL, 100000000000ULL, 1000000000000ULL,
//|                                        10000000000000ULL, 100000000000000ULL, 1000000000000000ULL,
//|                                        10000000000000000ULL, 100000000000000000ULL, 1000000000000000000ULL,
//|                                        10000000000000000000ULL };
const POW10_U64: [u64; 20] = [
    1,
    10,
    100,
    1000,
    10000,
    100000,
    1000000,
    10000000,
    100000000,
    1000000000,
    10000000000,
    100000000000,
    1000000000000,
    10000000000000,
    100000000000000,
    1000000000000000,
    10000000000000000,
    100000000000000000,
    1000000000000000000,
    10000000000000000000,
];

//|     const DiyFp one(uint64_t(1) << -Mp.e, Mp.e);
//|     const DiyFp wp_w = Mp - W;
//|     uint32_t p1 = static_cast<uint32_t>(Mp.f >> -one.e);
//|     uint64_t p2 = Mp.f & (one.f - 1);
//|     int kappa = CountDecimalDigit32(p1); // kappa in [0, 9]
//|     *len = 0;
fn digit_gen(w: DiyFp, mp: DiyFp, delta: u64, buffer: &mut [u8], len: &mut usize, k: &mut i32) {
    let one = DiyFp {
        f: 1u64 << (-mp.e),
        e: mp.e,
    };
    let p1 = (mp.f >> (-one.e)) as u32;
    let p2 = mp.f & (one.f - 1);
    *len = 0;
    let mut gen = DigitGen {
        buffer,
        len,
        k,
        one,
        wp_w: mp.sub(w).f,
    };
    if !gen.integral(p1, p2, delta) {
        gen.fractional(p2, delta);
    }
}

// [gap: struct DigitGen ports the arguments and locals that the two loops of C DigitGen (dtoa.h 72-114) share: buffer, len, K (dtoa.h 60), one, wp_w (66-67)]
/// The digits written by `digit_gen` so far (`buffer[..*len]`), the decimal exponent it adjusts (`k`) and what the
/// rounding step needs (`one`, `wp_w`).
struct DigitGen<'a> {
    buffer: &'a mut [u8],
    len: &'a mut usize,
    k: &'a mut i32,
    one: DiyFp,
    wp_w: u64,
}

impl DigitGen<'_> {
    // [gap: push ports dtoa.h 87-88 and 103-104: append a digit unless it is a leading zero]
    /// Appends `d` unless it is a leading zero.
    fn push(&mut self, d: u8) {
        if d != 0 || *self.len != 0 {
            self.buffer[*self.len] = b'0' + d;
            *self.len += 1;
        }
    }

    //|
    // [gap: integral ports the first loop of DigitGen (the while (kappa > 0) loop from dtoa.h 73); its first line is kappa = CountDecimalDigit32(p1), dtoa.h 70]
    /// The digits of the integral part `p1`; true when the digits are final (the remainder is within `delta`).
    fn integral(&mut self, mut p1: u32, p2: u64, delta: u64) -> bool {
        let mut kappa = count_decimal_digit32(p1);
        //|     while (kappa > 0) {
        while kappa > 0 {
            //|         uint32_t d = 0;
            //|         switch (kappa) {
            //|             case  9: d = p1 /  100000000; p1 %=  100000000; break;
            //|             case  8: d = p1 /   10000000; p1 %=   10000000; break;
            //|             case  7: d = p1 /    1000000; p1 %=    1000000; break;
            //|             case  6: d = p1 /     100000; p1 %=     100000; break;
            //|             case  5: d = p1 /      10000; p1 %=      10000; break;
            //|             case  4: d = p1 /       1000; p1 %=       1000; break;
            //|             case  3: d = p1 /        100; p1 %=        100; break;
            //|             case  2: d = p1 /         10; p1 %=         10; break;
            //|             case  1: d = p1;              p1 =           0; break;
            //|             default:;
            //|         }
            let div = POW10_U64[kappa as usize - 1] as u32;
            let d = p1 / div;
            p1 %= div;
            //|         if (d || *len)
            //|             buffer[(*len)++] = static_cast<char>('0' + static_cast<char>(d));
            self.push(d as u8);
            //|         kappa--;
            kappa -= 1;
            //|         uint64_t tmp = (static_cast<uint64_t>(p1) << -one.e) + p2;
            let tmp = ((p1 as u64) << (-self.one.e)) + p2;
            //|         if (tmp <= delta) {
            if tmp <= delta {
                //|             *K += kappa;
                *self.k += kappa;
                //|             GrisuRound(buffer, *len, delta, tmp, kPow10[kappa] << -one.e, wp_w.f);
                grisu_round(
                    self.buffer,
                    *self.len,
                    delta,
                    tmp,
                    POW10_U64[kappa as usize] << (-self.one.e),
                    self.wp_w,
                );
                //|             return;
                return true;
                //|         }
            }
            //|     }
        }
        //|
        //|     // kappa = 0
        false
    }

    //|     for (;;) {
    /// The digits of the fractional part `p2`, until the remainder is below `delta`.
    fn fractional(&mut self, mut p2: u64, mut delta: u64) {
        let mut kappa = 0i32;
        loop {
            //|         p2 *= 10;
            //|         delta *= 10;
            p2 = p2.wrapping_mul(10);
            delta = delta.wrapping_mul(10);
            //|         char d = static_cast<char>(p2 >> -one.e);
            //|         if (d || *len)
            //|             buffer[(*len)++] = static_cast<char>('0' + d);
            self.push((p2 >> (-self.one.e)) as u8);
            //|         p2 &= one.f - 1;
            p2 &= self.one.f - 1;
            //|         kappa--;
            kappa -= 1;
            //|         if (p2 < delta) {
            if p2 < delta {
                //|             *K += kappa;
                *self.k += kappa;
                //|             int index = -kappa;
                let index = -kappa;
                //|             GrisuRound(buffer, *len, delta, p2, one.f, wp_w.f * (index < 20 ? kPow10[index] : 0));
                let scale = if index < 20 {
                    POW10_U64[index as usize]
                } else {
                    0
                };
                grisu_round(
                    self.buffer,
                    *self.len,
                    delta,
                    p2,
                    self.one.f,
                    self.wp_w.wrapping_mul(scale),
                );
                //|             return;
                return;
                //|         }
            }
            //|     }
        }
        //| }
    }
}

//|
//| inline void Grisu2(double value, char* buffer, int* length, int* K) {
fn grisu2(value: f64, buffer: &mut [u8], length: &mut usize, k: &mut i32) {
    //|     const DiyFp v(value);
    let v = DiyFp::from_double(value);
    //|     DiyFp w_m, w_p;
    //|     v.NormalizedBoundaries(&w_m, &w_p);
    let (w_m, w_p) = v.normalized_boundaries();
    //|
    //|     const DiyFp c_mk = GetCachedPower(w_p.e, K);
    let (c_mk, kk) = get_cached_power(w_p.e);
    *k = kk;
    //|     const DiyFp W = v.Normalize() * c_mk;
    let w = v.normalize().mul(c_mk);
    //|     DiyFp Wp = w_p * c_mk;
    let mut wp = w_p.mul(c_mk);
    //|     DiyFp Wm = w_m * c_mk;
    let mut wm = w_m.mul(c_mk);
    //|     Wm.f++;
    wm.f += 1;
    //|     Wp.f--;
    wp.f -= 1;
    //|     DigitGen(W, Wp, Wp.f - Wm.f, buffer, length, K);
    digit_gen(w, wp, wp.f - wm.f, buffer, length, k);
    //| }
}

//|
//| inline char* WriteExponent(int K, char* buffer) {
fn write_exponent(mut k: i32, out: &mut Vec<u8>) {
    //|     if (K < 0) {
    //|         *buffer++ = '-';
    //|         K = -K;
    //|     }
    if k < 0 {
        out.push(b'-');
        k = -k;
    }
    //|
    //|     if (K >= 100) {
    if k >= 100 {
        //|         *buffer++ = static_cast<char>('0' + static_cast<char>(K / 100));
        out.push(b'0' + (k / 100) as u8);
        //|         K %= 100;
        k %= 100;
        //|         const char* d = GetDigitsLut() + K * 2;
        // [no-equivalent: GetDigitsLut (itoa.h) lookup: the Rust computes the two digits itself]
        //|         *buffer++ = d[0];
        out.push(b'0' + (k / 10) as u8);
        //|         *buffer++ = d[1];
        out.push(b'0' + (k % 10) as u8);
    //|     }
    //|     else if (K >= 10) {
    } else if k >= 10 {
        //|         const char* d = GetDigitsLut() + K * 2;
        // [no-equivalent: GetDigitsLut lookup]
        //|         *buffer++ = d[0];
        out.push(b'0' + (k / 10) as u8);
        //|         *buffer++ = d[1];
        out.push(b'0' + (k % 10) as u8);
    //|     }
    //|     else
    } else {
        //|         *buffer++ = static_cast<char>('0' + static_cast<char>(K));
        out.push(b'0' + k as u8);
    }
    //|
    //|     return buffer;
    // [no-equivalent: return buffer: the Rust pushes onto the Vec]
    //| }
}

//|
//| inline char* Prettify(char* buffer, int length, int k, int maxDecimalPlaces) {
//|     const int kk = length + k;  // 10^(kk-1) <= v < 10^kk
//|
//|     if (0 <= k && kk <= 21) {
// [no-equivalent: Prettify signature, kk and the first branch condition: Rust in prettify (below, dtoa.h section)]
// [gap: trim_zeros ports the two loops that drop trailing zeros after truncation (dtoa.h 172-175 and 191-194), as one helper]
/// The end of `buffer` once the zeros after position `floor` that `max_decimal_places` leaves are dropped: scans
/// down from `from` and keeps the first non-zero digit; `floor + 1` when there is none.
fn trim_zeros(buffer: &[u8], from: i32, floor: i32) -> usize {
    let mut i = from;
    while i > floor {
        if buffer[i as usize] != b'0' {
            return i as usize + 1;
        }
        i -= 1;
    }
    floor as usize + 1
}

//|         // 1234e7 -> 12340000000
//|         for (int i = length; i < kk; i++)
//|             buffer[i] = '0';
//|         buffer[kk] = '.';
//|         buffer[kk + 1] = '0';
//|         return &buffer[kk + 2];
//|     }
/// `0 <= k && kk <= 21`: `1234e2` -> `123400.0`; the end of the text in `buffer`.
fn prettify_integer(buffer: &mut [u8], length: i32, kk: i32) -> usize {
    for i in length..kk {
        buffer[i as usize] = b'0';
    }
    buffer[kk as usize] = b'.';
    buffer[kk as usize + 1] = b'0';
    kk as usize + 2
}

//|     else if (0 < kk && kk <= 21) {
//|         // 1234e-2 -> 12.34
//|         std::memmove(&buffer[kk + 1], &buffer[kk], static_cast<size_t>(length - kk));
/// `0 < kk && kk <= 21`: `1234e-2` -> `12.34`.
fn prettify_point_inside(
    buffer: &mut [u8],
    length: i32,
    k: i32,
    kk: i32,
    max_decimal_places: i32,
) -> usize {
    buffer.copy_within(kk as usize..length as usize, kk as usize + 1);
    //|         buffer[kk] = '.';
    buffer[kk as usize] = b'.';
    //|         if (0 > k + maxDecimalPlaces) {
    if 0 > k + max_decimal_places {
        //|             // When maxDecimalPlaces = 2, 1.2345 -> 1.23, 1.102 -> 1.1
        //|             // Remove extra trailing zeros (at least one) after truncation.
        //|             for (int i = kk + maxDecimalPlaces; i > kk + 1; i--)
        //|                 if (buffer[i] != '0')
        //|                     return &buffer[i + 1];
        //|             return &buffer[kk + 2]; // Reserve one zero
        trim_zeros(buffer, kk + max_decimal_places, kk + 1)
    //|         }
    //|         else
    } else {
        //|             return &buffer[length + 1];
        length as usize + 1
        //|     }
    }
}

//|     else if (-6 < kk && kk <= 0) {
//|         // 1234e-6 -> 0.001234
//|         const int offset = 2 - kk;
/// `-6 < kk && kk <= 0`: `1234e-6` -> `0.001234`.
fn prettify_leading_zeros(
    buffer: &mut [u8],
    length: i32,
    kk: i32,
    max_decimal_places: i32,
) -> usize {
    let offset = 2 - kk;
    //|         std::memmove(&buffer[offset], &buffer[0], static_cast<size_t>(length));
    buffer.copy_within(0..length as usize, offset as usize);
    //|         buffer[0] = '0';
    buffer[0] = b'0';
    //|         buffer[1] = '.';
    buffer[1] = b'.';
    //|         for (int i = 2; i < offset; i++)
    for i in 2..offset {
        //|             buffer[i] = '0';
        buffer[i as usize] = b'0';
    }
    //|         if (length - kk > maxDecimalPlaces) {
    if length - kk > max_decimal_places {
        //|             // When maxDecimalPlaces = 2, 0.123 -> 0.12, 0.102 -> 0.1
        //|             // Remove extra trailing zeros (at least one) after truncation.
        //|             for (int i = maxDecimalPlaces + 1; i > 2; i--)
        //|                 if (buffer[i] != '0')
        //|                     return &buffer[i + 1];
        //|             return &buffer[3]; // Reserve one zero
        trim_zeros(buffer, max_decimal_places + 1, 2)
    //|         }
    //|         else
    } else {
        //|             return &buffer[length + offset];
        (length + offset) as usize
        //|     }
    }
}

//|     else if (kk < -maxDecimalPlaces) {
//|         // Truncate to zero
//|         buffer[0] = '0';
//|         buffer[1] = '.';
//|         buffer[2] = '0';
//|         return &buffer[3];
//|     }
//|     else if (length == 1) {
//|         // 1e30
//|         buffer[1] = 'e';
//|         return WriteExponent(kk - 1, &buffer[2]);
//|     }
//|     else {
//|         // 1234e30 -> 1.234e33
//|         std::memmove(&buffer[2], &buffer[1], static_cast<size_t>(length - 1));
//|         buffer[1] = '.';
//|         buffer[length + 1] = 'e';
//|         return WriteExponent(kk - 1, &buffer[0 + length + 2]);
//|     }
//| }
// [no-equivalent: Prettify branches kk < -maxDecimalPlaces and the exponent forms (C 199-218): Rust in prettify (below, dtoa.h section)]
/// `internal::Prettify`; `digits` are the significant digits, result appended to `out`.
fn prettify(digits: &[u8], k: i32, max_decimal_places: i32, out: &mut Vec<u8>) {
    let length = digits.len() as i32;
    let kk = length + k; // 10^(kk-1) <= v < 10^kk
                         // Work on a scratch buffer like rapidjson (25 bytes in C++; here grown as needed).
    let mut buffer = [0u8; 64];
    buffer[..digits.len()].copy_from_slice(digits);
    let end = if 0 <= k && kk <= 21 {
        prettify_integer(&mut buffer, length, kk)
    } else if 0 < kk && kk <= 21 {
        prettify_point_inside(&mut buffer, length, k, kk, max_decimal_places)
    } else if -6 < kk && kk <= 0 {
        prettify_leading_zeros(&mut buffer, length, kk, max_decimal_places)
    } else if kk < -max_decimal_places {
        out.extend_from_slice(b"0.0");
        return;
    } else {
        out.push(buffer[0]);
        if length > 1 {
            out.push(b'.');
            out.extend_from_slice(&buffer[1..length as usize]);
        }
        out.push(b'e');
        write_exponent(kk - 1, out);
        return;
    };
    out.extend_from_slice(&buffer[..end]);
}

//|
//| inline char* dtoa(double value, char* buffer, int maxDecimalPlaces = 324) {
/// `internal::dtoa(value, buffer, maxDecimalPlaces)` appended to `out`.
fn dtoa(mut value: f64, max_decimal_places: i32, out: &mut Vec<u8>) {
    //|     RAPIDJSON_ASSERT(maxDecimalPlaces >= 1);
    debug_assert!(max_decimal_places >= 1);
    //|     Double d(value);
    // [no-equivalent: Double d(value): see ieee754.h, IsZero is `value == 0.0` and Sign is is_sign_negative]
    //|     if (d.IsZero()) {
    if value == 0.0 {
        //|         if (d.Sign())
        if value.is_sign_negative() {
            //|             *buffer++ = '-';     // -0.0, Issue #289
            out.push(b'-');
        }
        //|         buffer[0] = '0';
        //|         buffer[1] = '.';
        //|         buffer[2] = '0';
        //|         return &buffer[3];
        out.extend_from_slice(b"0.0");
    //|     }
    //|     else {
    } else {
        //|         if (value < 0) {
        if value < 0.0 {
            //|             *buffer++ = '-';
            //|             value = -value;
            out.push(b'-');
            value = -value;
            //|         }
        }
        //|         int length, K;
        let mut buf = [0u8; 32];
        let mut length = 0usize;
        let mut k = 0i32;
        //|         Grisu2(value, buffer, &length, &K);
        grisu2(value, &mut buf, &mut length, &mut k);
        //|         return Prettify(buffer, length, K, maxDecimalPlaces);
        prettify(&buf[..length], k, max_decimal_places, out);
        //|     }
    }
    //| }
}
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| } // namespace internal
//| RAPIDJSON_NAMESPACE_END
//|
//| #endif // RAPIDJSON_DTOA_
// [no-equivalent: closing diagnostics, namespaces and guards]

// ---------------------------------------------------------------------------------------
// Writer / PrettyWriter
// ---------------------------------------------------------------------------------------

//@ upstream: third-party/rapidjson/include/rapidjson/stream.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #include "rapidjson.h"
//|
//| #ifndef RAPIDJSON_STREAM_H_
//| #define RAPIDJSON_STREAM_H_
//|
//| #include "encodings.h"
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| //  Stream
//|
//| /*! \class rapidjson::Stream
//|     \brief Concept for reading and writing characters.
//|
//|     For read-only stream, no need to implement PutBegin(), Put(), Flush() and PutEnd().
//|
//|     For write-only stream, only need to implement Put() and Flush().
//|
//| \code
//| concept Stream {
//|     typename Ch;    //!< Character type of the stream.
//|
//|     //! Read the current character from stream without moving the read cursor.
//|     Ch Peek() const;
//|
//|     //! Read the current character from stream and moving the read cursor to next character.
//|     Ch Take();
//|
//|     //! Get the current read cursor.
//|     //! \return Number of characters read from start.
//|     size_t Tell();
//|
//|     //! Begin writing operation at the current read pointer.
//|     //! \return The begin writer pointer.
//|     Ch* PutBegin();
//|
//|     //! Write a character.
// [no-equivalent: licence, guards, includes, namespace and the reading half of the Stream concept (Peek, Take, Tell, PutBegin)]
//|     void Put(Ch c);
/// rapidjson's write-only stream concept (`Put`, `Flush`).
pub trait OutputStream {
    fn Put(&mut self, ch: u8);
    //|
    //|     //! Flush the buffer.
    //|     void Flush();
    fn Flush(&mut self);
    //|
    //|     //! End the writing operation.
    //|     //! \param begin The begin write pointer returned by PutBegin().
    //|     //! \return Number of characters written.
    //|     size_t PutEnd(Ch* begin);
    // [no-equivalent: PutEnd]
    //| }
}
//| \endcode
//| */
//|
//| //! Provides additional information for stream.
//| /*!
//|     By using traits pattern, this type provides a default configuration for stream.
//|     For custom stream, this type can be specialized for other configuration.
//|     See TEST(Reader, CustomStringStream) in readertest.cpp for example.
//| */
//| template<typename Stream>
//| struct StreamTraits {
//|     //! Whether to make local copy of stream for optimization during parsing.
//|     /*!
//|         By default, for safety, streams do not use local copy optimization.
//|         Stream that can be copied fast should specialize this, like StreamTraits<StringStream>.
//|     */
//|     enum { copyOptimization = 0 };
//| };
//|
//| //! Reserve n characters for writing to a stream.
//| template<typename Stream>
//| inline void PutReserve(Stream& stream, size_t count) {
//|     (void)stream;
//|     (void)count;
//| }
//|
//| //! Write character to a stream, presuming buffer is reserved.
//| template<typename Stream>
//| inline void PutUnsafe(Stream& stream, typename Stream::Ch c) {
//|     stream.Put(c);
//| }
//|
//| //! Put N copies of a character to a stream.
//| template<typename Stream, typename Ch>
//| inline void PutN(Stream& stream, Ch c, size_t n) {
//|     PutReserve(stream, n);
//|     for (size_t i = 0; i < n; i++)
//|         PutUnsafe(stream, c);
//| }
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // GenericStreamWrapper
//|
//| //! A Stream Wrapper
//| /*! \tThis string stream is a wrapper for any stream by just forwarding any
//|     \treceived message to the origin stream.
//|     \note implements Stream concept
//| */
//|
//| #if defined(_MSC_VER) && _MSC_VER <= 1800
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(4702)  // unreachable code
//| RAPIDJSON_DIAG_OFF(4512)  // assignment operator could not be generated
//| #endif
//|
//| template <typename InputStream, typename Encoding = UTF8<> >
//| class GenericStreamWrapper {
//| public:
//|     typedef typename Encoding::Ch Ch;
//|     GenericStreamWrapper(InputStream& is): is_(is) {}
//|
//|     Ch Peek() const { return is_.Peek(); }
//|     Ch Take() { return is_.Take(); }
//|     size_t Tell() { return is_.Tell(); }
//|     Ch* PutBegin() { return is_.PutBegin(); }
//|     void Put(Ch ch) { is_.Put(ch); }
//|     void Flush() { is_.Flush(); }
//|     size_t PutEnd(Ch* ch) { return is_.PutEnd(ch); }
//|
//|     // wrapper for MemoryStream
//|     const Ch* Peek4() const { return is_.Peek4(); }
//|
//|     // wrapper for AutoUTFInputStream
//|     UTFType GetType() const { return is_.GetType(); }
//|     bool HasBOM() const { return is_.HasBOM(); }
//|
//| protected:
//|     InputStream& is_;
//| };
//|
//| #if defined(_MSC_VER) && _MSC_VER <= 1800
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // StringStream
//|
//| //! Read-only string stream.
//| /*! \note implements Stream concept
//| */
//| template <typename Encoding>
//| struct GenericStringStream {
//|     typedef typename Encoding::Ch Ch;
//|
//|     GenericStringStream(const Ch *src) : src_(src), head_(src) {}
//|
//|     Ch Peek() const { return *src_; }
//|     Ch Take() { return *src_++; }
//|     size_t Tell() const { return static_cast<size_t>(src_ - head_); }
//|
//|     Ch* PutBegin() { RAPIDJSON_ASSERT(false); return 0; }
//|     void Put(Ch) { RAPIDJSON_ASSERT(false); }
//|     void Flush() { RAPIDJSON_ASSERT(false); }
//|     size_t PutEnd(Ch*) { RAPIDJSON_ASSERT(false); return 0; }
//|
//|     const Ch* src_;     //!< Current read position.
//|     const Ch* head_;    //!< Original head of the string.
//| };
//|
//| template <typename Encoding>
//| struct StreamTraits<GenericStringStream<Encoding> > {
//|     enum { copyOptimization = 1 };
//| };
//|
//| //! String stream with UTF8 encoding.
//| typedef GenericStringStream<UTF8<> > StringStream;
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // InsituStringStream
//|
//| //! A read-write string stream.
//| /*! This string stream is particularly designed for in-situ parsing.
//|     \note implements Stream concept
//| */
//| template <typename Encoding>
//| struct GenericInsituStringStream {
//|     typedef typename Encoding::Ch Ch;
//|
//|     GenericInsituStringStream(Ch *src) : src_(src), dst_(0), head_(src) {}
//|
//|     // Read
//|     Ch Peek() { return *src_; }
//|     Ch Take() { return *src_++; }
//|     size_t Tell() { return static_cast<size_t>(src_ - head_); }
//|
//|     // Write
//|     void Put(Ch c) { RAPIDJSON_ASSERT(dst_ != 0); *dst_++ = c; }
//|
//|     Ch* PutBegin() { return dst_ = src_; }
//|     size_t PutEnd(Ch* begin) { return static_cast<size_t>(dst_ - begin); }
//|     void Flush() {}
//|
//|     Ch* Push(size_t count) { Ch* begin = dst_; dst_ += count; return begin; }
//|     void Pop(size_t count) { dst_ -= count; }
//|
//|     Ch* src_;
//|     Ch* dst_;
//|     Ch* head_;
//| };
//|
//| template <typename Encoding>
//| struct StreamTraits<GenericInsituStringStream<Encoding> > {
//|     enum { copyOptimization = 1 };
//| };
//|
//| //! Insitu string stream with UTF8 encoding.
//| typedef GenericInsituStringStream<UTF8<> > InsituStringStream;
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #endif // RAPIDJSON_STREAM_H_
// [no-equivalent: StreamTraits, PutReserve, PutUnsafe, PutN, GenericStreamWrapper, GenericStringStream, GenericInsituStringStream: not ported (the reader takes &[u8], the writers call Put)]

//@ upstream: third-party/rapidjson/include/rapidjson/stringbuffer.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_STRINGBUFFER_H_
//| #define RAPIDJSON_STRINGBUFFER_H_
//|
//| #include "stream.h"
//| #include "internal/stack.h"
//|
//| #if RAPIDJSON_HAS_CXX11_RVALUE_REFS
//| #include <utility> // std::move
//| #endif
//|
//| #include "internal/stack.h"
//|
//| #if defined(__clang__)
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(c++98-compat)
//| #endif
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| //! Represents an in-memory output stream.
//| /*!
//|     \tparam Encoding Encoding of the stream.
//|     \tparam Allocator type for allocating memory buffer.
//|     \note implements Stream concept
//| */
//| template <typename Encoding, typename Allocator = CrtAllocator>
// [no-equivalent: licence, guards, includes, diagnostics, class documentation]
//| class GenericStringBuffer {
impl OutputStream for Vec<u8> {
    //| public:
    //|     typedef typename Encoding::Ch Ch;
    //|
    //|     GenericStringBuffer(Allocator* allocator = 0, size_t capacity = kDefaultCapacity) : stack_(allocator, capacity) {}
    //|
    //| #if RAPIDJSON_HAS_CXX11_RVALUE_REFS
    //|     GenericStringBuffer(GenericStringBuffer&& rhs) : stack_(std::move(rhs.stack_)) {}
    //|     GenericStringBuffer& operator=(GenericStringBuffer&& rhs) {
    //|         if (&rhs != this)
    //|             stack_ = std::move(rhs.stack_);
    //|         return *this;
    //|     }
    //| #endif
    //|
    // [no-equivalent: Ch typedef, constructor, move constructor and assignment]
    //|     void Put(Ch c) { *stack_.template Push<Ch>() = c; }
    fn Put(&mut self, ch: u8) {
        self.push(ch);
    }
    //|     void PutUnsafe(Ch c) { *stack_.template PushUnsafe<Ch>() = c; }
    // [no-equivalent: PutUnsafe: Put is used (the Vec push has no unchecked variant)]
    //|     void Flush() {}
    fn Flush(&mut self) {}
    //|
    //|     void Clear() { stack_.Clear(); }
    //|     void ShrinkToFit() {
    //|         // Push and pop a null terminator. This is safe.
    //|         *stack_.template Push<Ch>() = '\0';
    //|         stack_.ShrinkToFit();
    //|         stack_.template Pop<Ch>(1);
    //|     }
    //|
    //|     void Reserve(size_t count) { stack_.template Reserve<Ch>(count); }
    //|     Ch* Push(size_t count) { return stack_.template Push<Ch>(count); }
    //|     Ch* PushUnsafe(size_t count) { return stack_.template PushUnsafe<Ch>(count); }
    //|     void Pop(size_t count) { stack_.template Pop<Ch>(count); }
    //|
    //|     const Ch* GetString() const {
    //|         // Push and pop a null terminator. This is safe.
    //|         *stack_.template Push<Ch>() = '\0';
    //|         stack_.template Pop<Ch>(1);
    //|
    //|         return stack_.template Bottom<Ch>();
    //|     }
    //|
    //|     //! Get the size of string in bytes in the string buffer.
    //|     size_t GetSize() const { return stack_.GetSize(); }
    //|
    //|     //! Get the length of string in Ch in the string buffer.
    //|     size_t GetLength() const { return stack_.GetSize() / sizeof(Ch); }
    //|
    //|     static const size_t kDefaultCapacity = 256;
    //|     mutable internal::Stack<Allocator> stack_;
    //|
    //| private:
    //|     // Prohibit copy constructor & assignment operator.
    //|     GenericStringBuffer(const GenericStringBuffer&);
    //|     GenericStringBuffer& operator=(const GenericStringBuffer&);
    // [no-equivalent: Clear, ShrinkToFit, Reserve, Push, Pop, GetString, GetSize, GetLength, kDefaultCapacity, stack_, private copy: the buffer is the Vec<u8> itself]
    //| };
}

//|
//| //! String buffer with UTF8 encoding
//| typedef GenericStringBuffer<UTF8<> > StringBuffer;
//|
//| template<typename Encoding, typename Allocator>
//| inline void PutReserve(GenericStringBuffer<Encoding, Allocator>& stream, size_t count) {
//|     stream.Reserve(count);
//| }
//|
//| template<typename Encoding, typename Allocator>
//| inline void PutUnsafe(GenericStringBuffer<Encoding, Allocator>& stream, typename Encoding::Ch c) {
//|     stream.PutUnsafe(c);
//| }
//|
//| //! Implement specialized version of PutN() with memset() for better performance.
//| template<>
//| inline void PutN(GenericStringBuffer<UTF8<> >& stream, char c, size_t n) {
//|     std::memset(stream.stack_.Push<char>(n), c, n * sizeof(c));
//| }
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #if defined(__clang__)
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #endif // RAPIDJSON_STRINGBUFFER_H_
// [no-equivalent: StringBuffer typedef, PutReserve, PutUnsafe and PutN overloads, closing namespace and diagnostics: the Vec<u8> push is Put]

//@ upstream: third-party/rapidjson/include/rapidjson/writer.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_WRITER_H_
//| #define RAPIDJSON_WRITER_H_
//|
//| #include "stream.h"
//| #include "internal/clzll.h"
//| #include "internal/meta.h"
//| #include "internal/stack.h"
//| #include "internal/strfunc.h"
//| #include "internal/dtoa.h"
//| #include "internal/itoa.h"
//| #include "stringbuffer.h"
//| #include <new>      // placement new
//|
//| #if defined(RAPIDJSON_SIMD) && defined(_MSC_VER)
//| #include <intrin.h>
//| #pragma intrinsic(_BitScanForward)
//| #endif
//| #ifdef RAPIDJSON_SSE42
//| #include <nmmintrin.h>
//| #elif defined(RAPIDJSON_SSE2)
//| #include <emmintrin.h>
//| #elif defined(RAPIDJSON_NEON)
//| #include <arm_neon.h>
//| #endif
//|
//| #ifdef __clang__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(padded)
//| RAPIDJSON_DIAG_OFF(unreachable-code)
//| RAPIDJSON_DIAG_OFF(c++98-compat)
//| #elif defined(_MSC_VER)
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(4127) // conditional expression is constant
//| #endif
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| ///////////////////////////////////////////////////////////////////////////////
//| // WriteFlag
//|
//| /*! \def RAPIDJSON_WRITE_DEFAULT_FLAGS
//|     \ingroup RAPIDJSON_CONFIG
//|     \brief User-defined kWriteDefaultFlags definition.
//|
//|     User can define this as any \c WriteFlag combinations.
//| */
//| #ifndef RAPIDJSON_WRITE_DEFAULT_FLAGS
//| #define RAPIDJSON_WRITE_DEFAULT_FLAGS kWriteNoFlags
//| #endif
//|
//| //! Combination of writeFlags
//| enum WriteFlag {
//|     kWriteNoFlags = 0,              //!< No flags are set.
//|     kWriteValidateEncodingFlag = 1, //!< Validate encoding of JSON strings.
//|     kWriteNanAndInfFlag = 2,        //!< Allow writing of Infinity, -Infinity and NaN.
//|     kWriteNanAndInfNullFlag = 4,    //!< Allow writing of Infinity, -Infinity and NaN as null.
//|     kWriteDefaultFlags = RAPIDJSON_WRITE_DEFAULT_FLAGS  //!< Default write flags. Can be customized by defining RAPIDJSON_WRITE_DEFAULT_FLAGS
//| };
//|
//| //! JSON writer
//| /*! Writer implements the concept Handler.
//|     It generates JSON text by events to an output os.
//|
//|     User may programmatically calls the functions of a writer to generate JSON text.
//|
//|     On the other side, a writer can also be passed to objects that generates events,
//|
//|     for example Reader::Parse() and Document::Accept().
//|
//|     \tparam OutputStream Type of output stream.
//|     \tparam SourceEncoding Encoding of source string.
//|     \tparam TargetEncoding Encoding of output stream.
//|     \tparam StackAllocator Type of allocator for allocating memory of stack.
//|     \note implements Handler concept
//| */
// [no-equivalent: licence, guards, includes, SIMD includes, diagnostics, WriteFlag and RAPIDJSON_WRITE_DEFAULT_FLAGS (the Rust writers have the default flags only: no encoding validation, no NaN or Infinity output), class documentation]
//| template<typename OutputStream, typename SourceEncoding = UTF8<>, typename TargetEncoding = UTF8<>, typename StackAllocator = CrtAllocator, unsigned writeFlags = kWriteDefaultFlags>
//| class Writer {
//| public:
//|     typedef typename SourceEncoding::Ch Ch;
//|
/// `rapidjson::Writer<OS>` (UTF-8 to UTF-8, default flags).
pub struct Writer<'a, OS: OutputStream> {
    base: WriterBase<'a, OS>,
}

//|     static const int kDefaultMaxDecimalPlaces = 324;
const K_DEFAULT_MAX_DECIMAL_PLACES: i32 = 324;

//|
//|     //! Constructor
//|     /*! \param os Output stream.
//|         \param stackAllocator User supplied allocator. If it is null, it will create a private one.
//|         \param levelDepth Initial capacity of stack.
//|     */
//|     explicit
//|     Writer(OutputStream& os, StackAllocator* stackAllocator = 0, size_t levelDepth = kDefaultLevelDepth) :
//|         os_(&os), level_stack_(stackAllocator, levelDepth * sizeof(Level)), maxDecimalPlaces_(kDefaultMaxDecimalPlaces), hasRoot_(false) {}
impl<'a, OS: OutputStream> Writer<'a, OS> {
    pub fn new(os: &'a mut OS) -> Self {
        Self {
            base: WriterBase::new(os, None),
        }
    }
}
//|
//|     explicit
//|     Writer(StackAllocator* allocator = 0, size_t levelDepth = kDefaultLevelDepth) :
//|         os_(0), level_stack_(allocator, levelDepth * sizeof(Level)), maxDecimalPlaces_(kDefaultMaxDecimalPlaces), hasRoot_(false) {}
//|
//| #if RAPIDJSON_HAS_CXX11_RVALUE_REFS
//|     Writer(Writer&& rhs) :
//|         os_(rhs.os_), level_stack_(std::move(rhs.level_stack_)), maxDecimalPlaces_(rhs.maxDecimalPlaces_), hasRoot_(rhs.hasRoot_) {
//|         rhs.os_ = 0;
//|     }
//| #endif
// [no-equivalent: constructor without a stream, move constructor]
//|
//|     //! Reset the writer with a new stream.
//|     /*!
//|         This function reset the writer with a new stream and default settings,
//|         in order to make a Writer object reusable for output multiple JSONs.
//|
//|         \param os New output stream.
//|         \code
//|         Writer<OutputStream> writer(os1);
//|         writer.StartObject();
//|         // ...
//|         writer.EndObject();
//|
//|         writer.Reset(os2);
//|         writer.StartObject();
//|         // ...
//|         writer.EndObject();
//|         \endcode
//|     */
//|     void Reset(OutputStream& os) {
//|         os_ = &os;
//|         hasRoot_ = false;
//|         level_stack_.Clear();
//|     }
// [no-equivalent: Reset: not ported (a Rust writer borrows its stream and is dropped after use)]
// [gap: Rust-only] JsonOut: the Handler calls of Writer and PrettyWriter as one trait; writer_impl! implements it for both
/// The writer calls of rapidjson's `Writer` and `PrettyWriter`, as one trait: both writers
/// get it from `writer_impl!`, and `write_value` in variant_json.rs is generic over it.
pub trait JsonOut {
    fn Null(&mut self) -> bool;
    fn Bool(&mut self, b: bool) -> bool;
    fn Int(&mut self, i: i32) -> bool;
    fn Uint(&mut self, u: u32) -> bool;
    fn Int64(&mut self, i: i64) -> bool;
    fn Uint64(&mut self, u: u64) -> bool;
    /// false (nothing written, separator already emitted) for NaN and infinities.
    fn Double(&mut self, d: f64) -> bool;
    fn String(&mut self, str: &[u8]) -> bool;
    fn Key(&mut self, str: &[u8]) -> bool;
    fn StartObject(&mut self) -> bool;
    fn EndObject(&mut self) -> bool;
    fn StartArray(&mut self) -> bool;
    fn EndArray(&mut self) -> bool;
    fn SetMaxDecimalPlaces(&mut self, n: i32);
    fn GetMaxDecimalPlaces(&self) -> i32;
    fn IsComplete(&self) -> bool;
    fn Flush(&mut self);
}

macro_rules! writer_impl {
    ($ty:ident) => {
        impl<OS: OutputStream> JsonOut for $ty<'_, OS> {
            //|
            //|     //! Checks whether the output is a complete JSON.
            //|     /*!
            //|         A complete JSON has a complete root object or array.
            //|     */
            //|     bool IsComplete() const {
            //|         return hasRoot_ && level_stack_.Empty();
            //|     }
            fn IsComplete(&self) -> bool {
                self.base.has_root && self.base.level_stack.is_empty()
            }
            //|
            //|     int GetMaxDecimalPlaces() const {
            //|         return maxDecimalPlaces_;
            //|     }
            fn GetMaxDecimalPlaces(&self) -> i32 {
                self.base.max_decimal_places
            }
            //|
            //|     //! Sets the maximum number of decimal places for double output.
            //|     /*!
            //|         This setting truncates the output with specified number of decimal places.
            //|
            //|         For example,
            //|
            //|         \code
            //|         writer.SetMaxDecimalPlaces(3);
            //|         writer.StartArray();
            //|         writer.Double(0.12345);                 // "0.123"
            //|         writer.Double(0.0001);                  // "0.0"
            //|         writer.Double(1.234567890123456e30);    // "1.234567890123456e30" (do not truncate significand for positive exponent)
            //|         writer.Double(1.23e-4);                 // "0.0"                  (do truncate significand for negative exponent)
            //|         writer.EndArray();
            //|         \endcode
            //|
            //|         The default setting does not truncate any decimal places. You can restore to this setting by calling
            //|         \code
            //|         writer.SetMaxDecimalPlaces(Writer::kDefaultMaxDecimalPlaces);
            //|         \endcode
            //|     */
            //|     void SetMaxDecimalPlaces(int maxDecimalPlaces) {
            //|         maxDecimalPlaces_ = maxDecimalPlaces;
            //|     }
            fn SetMaxDecimalPlaces(&mut self, n: i32) {
                self.base.max_decimal_places = n;
            }
            //|
            //|     /*!@name Implementation of Handler
            //|         \see Handler
            //|     */
            //|     //@{
            //|
            //|     bool Null()                 { Prefix(kNullType);   return EndValue(WriteNull()); }
            fn Null(&mut self) -> bool {
                self.base.scalar(b"null")
            }
            //|     bool Bool(bool b)           { Prefix(b ? kTrueType : kFalseType); return EndValue(WriteBool(b)); }
            fn Bool(&mut self, b: bool) -> bool {
                self.base.scalar(if b { b"true" } else { b"false" })
            }
            //|     bool Int(int i)             { Prefix(kNumberType); return EndValue(WriteInt(i)); }
            fn Int(&mut self, i: i32) -> bool {
                self.base.write_int(i as i128)
            }
            //|     bool Uint(unsigned u)       { Prefix(kNumberType); return EndValue(WriteUint(u)); }
            fn Uint(&mut self, u: u32) -> bool {
                self.base.write_int(u as i128)
            }
            //|     bool Int64(int64_t i64)     { Prefix(kNumberType); return EndValue(WriteInt64(i64)); }
            fn Int64(&mut self, i: i64) -> bool {
                self.base.write_int(i as i128)
            }
            //|     bool Uint64(uint64_t u64)   { Prefix(kNumberType); return EndValue(WriteUint64(u64)); }
            fn Uint64(&mut self, u: u64) -> bool {
                self.base.write_int(u as i128)
            }
            //|
            //|     //! Writes the given \c double value to the stream
            //|     /*!
            //|         \param d The value to be written.
            //|         \return Whether it is succeed.
            //|     */
            //|     bool Double(double d)       { Prefix(kNumberType); return EndValue(WriteDouble(d)); }
            fn Double(&mut self, d: f64) -> bool {
                self.base.write_double(d)
            }
            //|
            //|     bool RawNumber(const Ch* str, SizeType length, bool copy = false) {
            //|         RAPIDJSON_ASSERT(str != 0);
            //|         (void)copy;
            //|         Prefix(kNumberType);
            //|         return EndValue(WriteString(str, length));
            //|     }
            // [no-equivalent: RawNumber: only used with kParseNumbersAsStringsFlag]
            //|
            //|     bool String(const Ch* str, SizeType length, bool copy = false) {
            //|         RAPIDJSON_ASSERT(str != 0);
            //|         (void)copy;
            //|         Prefix(kStringType);
            //|         return EndValue(WriteString(str, length));
            //|     }
            fn String(&mut self, str: &[u8]) -> bool {
                self.base.write_string(str)
            }
            //|
            //| #if RAPIDJSON_HAS_STDSTRING
            //|     bool String(const std::basic_string<Ch>& str) {
            //|         return String(str.data(), SizeType(str.size()));
            //|     }
            //| #endif
            // [no-equivalent: String(std::basic_string): the Rust String takes &[u8]]
            //|
            //|     bool StartObject() {
            //|         Prefix(kObjectType);
            //|         new (level_stack_.template Push<Level>()) Level(false);
            //|         return WriteStartObject();
            //|     }
            fn StartObject(&mut self) -> bool {
                self.base.start(false)
            }
            //|
            //|     bool Key(const Ch* str, SizeType length, bool copy = false) { return String(str, length, copy); }
            fn Key(&mut self, str: &[u8]) -> bool {
                self.base.write_string(str)
            }
            //|
            //| #if RAPIDJSON_HAS_STDSTRING
            //|     bool Key(const std::basic_string<Ch>& str)
            //|     {
            //|       return Key(str.data(), SizeType(str.size()));
            //|     }
            //| #endif
            // [no-equivalent: Key(std::basic_string)]
            //|
            //|     bool EndObject(SizeType memberCount = 0) {
            //|         (void)memberCount;
            //|         RAPIDJSON_ASSERT(level_stack_.GetSize() >= sizeof(Level)); // not inside an Object
            //|         RAPIDJSON_ASSERT(!level_stack_.template Top<Level>()->inArray); // currently inside an Array, not Object
            //|         RAPIDJSON_ASSERT(0 == level_stack_.template Top<Level>()->valueCount % 2); // Object has a Key without a Value
            //|         level_stack_.template Pop<Level>(1);
            //|         return EndValue(WriteEndObject());
            //|     }
            fn EndObject(&mut self) -> bool {
                self.base.end(false)
            }
            //|
            //|     bool StartArray() {
            //|         Prefix(kArrayType);
            //|         new (level_stack_.template Push<Level>()) Level(true);
            //|         return WriteStartArray();
            //|     }
            fn StartArray(&mut self) -> bool {
                self.base.start(true)
            }
            //|
            //|     bool EndArray(SizeType elementCount = 0) {
            //|         (void)elementCount;
            //|         RAPIDJSON_ASSERT(level_stack_.GetSize() >= sizeof(Level));
            //|         RAPIDJSON_ASSERT(level_stack_.template Top<Level>()->inArray);
            //|         level_stack_.template Pop<Level>(1);
            //|         return EndValue(WriteEndArray());
            //|     }
            fn EndArray(&mut self) -> bool {
                self.base.end(true)
            }
            //|     //@}
            //|
            //|     /*! @name Convenience extensions */
            //|     //@{
            //|
            //|     //! Simpler but slower overload.
            //|     bool String(const Ch* const& str) { return String(str, internal::StrLen(str)); }
            //|     bool Key(const Ch* const& str) { return Key(str, internal::StrLen(str)); }
            //|
            //|     //@}
            //|
            //|     //! Write a raw JSON value.
            //|     /*!
            //|         For user to write a stringified JSON as a value.
            //|
            //|         \param json A well-formed JSON value. It should not contain null character within [0, length - 1] range.
            //|         \param length Length of the json.
            //|         \param type Type of the root of json.
            //|     */
            //|     bool RawValue(const Ch* json, size_t length, Type type) {
            //|         RAPIDJSON_ASSERT(json != 0);
            //|         Prefix(type);
            //|         return EndValue(WriteRawValue(json, length));
            //|     }
            //|
            //|     //! Flush the output stream.
            //|     /*!
            //|         Allows the user to flush the output stream immediately.
            //|      */
            // [no-equivalent: convenience overloads (const Ch* const&), RawValue: not ported]
            //|     void Flush() {
            //|         os_->Flush();
            //|     }
            fn Flush(&mut self) {
                self.base.os.Flush();
            }
        }
    };
}

writer_impl!(Writer);

//|
//|     static const size_t kDefaultLevelDepth = 32;
//|
//| protected:
//|     //! Information for each nested level
// [no-equivalent: kDefaultLevelDepth (the level stack is a Vec), protected:]
//|     struct Level {
//|         Level(bool inArray_) : valueCount(0), inArray(inArray_) {}
//|         size_t valueCount;  //!< number of values in this level
//|         bool inArray;       //!< true if in array, otherwise in object
//|     };
#[derive(Clone, Copy)]
struct Level {
    value_count: usize,
    in_array: bool,
}

// [gap: Rust-only] WriterBase: the protected part of Writer (Level stack, Write* functions, Prefix, EndValue) as one struct shared with PrettyWriter
impl<'a, OS: OutputStream> WriterBase<'a, OS> {
    // [gap: new ports the member initialisers of the constructors (writer.h 104, above in Writer::new; prettywriter.h 59, indentChar_ and indentCharCount_): os_, level_stack_, maxDecimalPlaces_, hasRoot_, indent]
    fn new(os: &'a mut OS, indent: Option<(u8, u32)>) -> Self {
        Self {
            os,
            level_stack: Vec::new(),
            max_decimal_places: K_DEFAULT_MAX_DECIMAL_PLACES,
            has_root: false,
            indent,
        }
    }

    // [gap: Rust-only] put_all: PutUnsafe in a loop, used by the scalar writers
    fn put_all(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.os.Put(b);
        }
    }

    // [gap: write_indent ports PrettyWriter::WriteIndent (prettywriter.h 252-255)]
    fn write_indent(&mut self) {
        if let Some((ch, n)) = self.indent {
            for _ in 0..self.level_stack.len() * n as usize {
                self.os.Put(ch);
            }
        }
    }

    // scalar is Prefix, WriteNull or WriteBool and EndValue as called by Null and Bool (C 183-184)
    //|
    //|     bool WriteNull()  {
    //|         PutReserve(*os_, 4);
    //|         PutUnsafe(*os_, 'n'); PutUnsafe(*os_, 'u'); PutUnsafe(*os_, 'l'); PutUnsafe(*os_, 'l'); return true;
    //|     }
    //|
    //|     bool WriteBool(bool b)  {
    //|         if (b) {
    //|             PutReserve(*os_, 4);
    //|             PutUnsafe(*os_, 't'); PutUnsafe(*os_, 'r'); PutUnsafe(*os_, 'u'); PutUnsafe(*os_, 'e');
    //|         }
    //|         else {
    //|             PutReserve(*os_, 5);
    //|             PutUnsafe(*os_, 'f'); PutUnsafe(*os_, 'a'); PutUnsafe(*os_, 'l'); PutUnsafe(*os_, 's'); PutUnsafe(*os_, 'e');
    //|         }
    //|         return true;
    //|     }
    fn scalar(&mut self, bytes: &[u8]) -> bool {
        self.prefix(false);
        self.put_all(bytes);
        self.end_value(true)
    }

    // write_int is WriteInt, WriteUint, WriteInt64 and WriteUint64: itoa.h is not ported, to_string gives the digits
    //|
    //|     bool WriteInt(int i) {
    //|         char buffer[11];
    //|         const char* end = internal::i32toa(i, buffer);
    //|         PutReserve(*os_, static_cast<size_t>(end - buffer));
    //|         for (const char* p = buffer; p != end; ++p)
    //|             PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p));
    //|         return true;
    //|     }
    //|
    //|     bool WriteUint(unsigned u) {
    //|         char buffer[10];
    //|         const char* end = internal::u32toa(u, buffer);
    //|         PutReserve(*os_, static_cast<size_t>(end - buffer));
    //|         for (const char* p = buffer; p != end; ++p)
    //|             PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p));
    //|         return true;
    //|     }
    //|
    //|     bool WriteInt64(int64_t i64) {
    //|         char buffer[21];
    //|         const char* end = internal::i64toa(i64, buffer);
    //|         PutReserve(*os_, static_cast<size_t>(end - buffer));
    //|         for (const char* p = buffer; p != end; ++p)
    //|             PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p));
    //|         return true;
    //|     }
    //|
    //|     bool WriteUint64(uint64_t u64) {
    //|         char buffer[20];
    //|         char* end = internal::u64toa(u64, buffer);
    //|         PutReserve(*os_, static_cast<size_t>(end - buffer));
    //|         for (char* p = buffer; p != end; ++p)
    //|             PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p));
    //|         return true;
    //|     }
    fn write_int(&mut self, v: i128) -> bool {
        self.scalar(v.to_string().as_bytes())
    }

    //|
    //|     bool WriteDouble(double d) {
    //|         if (internal::Double(d).IsNanOrInf()) {
    //|             if (!(writeFlags & kWriteNanAndInfFlag) && !(writeFlags & kWriteNanAndInfNullFlag))
    //|                 return false;
    //|             if (writeFlags & kWriteNanAndInfNullFlag) {
    //|                 PutReserve(*os_, 4);
    //|                 PutUnsafe(*os_, 'n'); PutUnsafe(*os_, 'u'); PutUnsafe(*os_, 'l'); PutUnsafe(*os_, 'l');
    //|                 return true;
    //|             }
    //|             if (internal::Double(d).IsNan()) {
    //|                 PutReserve(*os_, 3);
    //|                 PutUnsafe(*os_, 'N'); PutUnsafe(*os_, 'a'); PutUnsafe(*os_, 'N');
    //|                 return true;
    //|             }
    //|             if (internal::Double(d).Sign()) {
    //|                 PutReserve(*os_, 9);
    //|                 PutUnsafe(*os_, '-');
    //|             }
    //|             else
    //|                 PutReserve(*os_, 8);
    //|             PutUnsafe(*os_, 'I'); PutUnsafe(*os_, 'n'); PutUnsafe(*os_, 'f');
    //|             PutUnsafe(*os_, 'i'); PutUnsafe(*os_, 'n'); PutUnsafe(*os_, 'i'); PutUnsafe(*os_, 't'); PutUnsafe(*os_, 'y');
    //|             return true;
    //|         }
    //|
    //|         char buffer[25];
    //|         char* end = internal::dtoa(d, buffer, maxDecimalPlaces_);
    //|         PutReserve(*os_, static_cast<size_t>(end - buffer));
    //|         for (char* p = buffer; p != end; ++p)
    //|             PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(*p));
    //|         return true;
    //|     }
    /// false (nothing written, separator already emitted) for NaN and infinities.
    fn write_double(&mut self, d: f64) -> bool {
        self.prefix(false);
        if !d.is_finite() {
            return self.end_value(false);
        }
        let mut out = Vec::with_capacity(25);
        dtoa(d, self.max_decimal_places, &mut out);
        self.put_all(&out);
        self.end_value(true)
    }

    //|
    //|     bool WriteString(const Ch* str, SizeType length)  {
    //|         static const typename OutputStream::Ch hexDigits[16] = { '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F' };
    //|         static const char escape[256] = {
    //| #define Z16 0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0
    //|             //0    1    2    3    4    5    6    7    8    9    A    B    C    D    E    F
    //|             'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'b', 't', 'n', 'u', 'f', 'r', 'u', 'u', // 00
    //|             'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', 'u', // 10
    //|               0,   0, '"',   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0, // 20
    //|             Z16, Z16,                                                                       // 30~4F
    //|               0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,   0,'\\',   0,   0,   0, // 50
    //|             Z16, Z16, Z16, Z16, Z16, Z16, Z16, Z16, Z16, Z16                                // 60~FF
    //| #undef Z16
    //|         };
    //|
    //|         if (TargetEncoding::supportUnicode)
    //|             PutReserve(*os_, 2 + length * 6); // "\uxxxx..."
    //|         else
    //|             PutReserve(*os_, 2 + length * 12);  // "\uxxxx\uyyyy..."
    //|
    //|         PutUnsafe(*os_, '\"');
    //|         GenericStringStream<SourceEncoding> is(str);
    //|         while (ScanWriteUnescapedString(is, length)) {
    //|             const Ch c = is.Peek();
    //|             if (!TargetEncoding::supportUnicode && static_cast<unsigned>(c) >= 0x80) {
    //|                 // Unicode escaping
    //|                 unsigned codepoint;
    //|                 if (RAPIDJSON_UNLIKELY(!SourceEncoding::Decode(is, &codepoint)))
    //|                     return false;
    //|                 PutUnsafe(*os_, '\\');
    //|                 PutUnsafe(*os_, 'u');
    //|                 if (codepoint <= 0xD7FF || (codepoint >= 0xE000 && codepoint <= 0xFFFF)) {
    //|                     PutUnsafe(*os_, hexDigits[(codepoint >> 12) & 15]);
    //|                     PutUnsafe(*os_, hexDigits[(codepoint >>  8) & 15]);
    //|                     PutUnsafe(*os_, hexDigits[(codepoint >>  4) & 15]);
    //|                     PutUnsafe(*os_, hexDigits[(codepoint      ) & 15]);
    //|                 }
    //|                 else {
    //|                     RAPIDJSON_ASSERT(codepoint >= 0x010000 && codepoint <= 0x10FFFF);
    //|                     // Surrogate pair
    //|                     unsigned s = codepoint - 0x010000;
    //|                     unsigned lead = (s >> 10) + 0xD800;
    //|                     unsigned trail = (s & 0x3FF) + 0xDC00;
    //|                     PutUnsafe(*os_, hexDigits[(lead >> 12) & 15]);
    //|                     PutUnsafe(*os_, hexDigits[(lead >>  8) & 15]);
    //|                     PutUnsafe(*os_, hexDigits[(lead >>  4) & 15]);
    //|                     PutUnsafe(*os_, hexDigits[(lead      ) & 15]);
    //|                     PutUnsafe(*os_, '\\');
    //|                     PutUnsafe(*os_, 'u');
    //|                     PutUnsafe(*os_, hexDigits[(trail >> 12) & 15]);
    //|                     PutUnsafe(*os_, hexDigits[(trail >>  8) & 15]);
    //|                     PutUnsafe(*os_, hexDigits[(trail >>  4) & 15]);
    //|                     PutUnsafe(*os_, hexDigits[(trail      ) & 15]);
    //|                 }
    //|             }
    //|             else if ((sizeof(Ch) == 1 || static_cast<unsigned>(c) < 256) && RAPIDJSON_UNLIKELY(escape[static_cast<unsigned char>(c)]))  {
    //|                 is.Take();
    //|                 PutUnsafe(*os_, '\\');
    //|                 PutUnsafe(*os_, static_cast<typename OutputStream::Ch>(escape[static_cast<unsigned char>(c)]));
    //|                 if (escape[static_cast<unsigned char>(c)] == 'u') {
    //|                     PutUnsafe(*os_, '0');
    //|                     PutUnsafe(*os_, '0');
    //|                     PutUnsafe(*os_, hexDigits[static_cast<unsigned char>(c) >> 4]);
    //|                     PutUnsafe(*os_, hexDigits[static_cast<unsigned char>(c) & 0xF]);
    //|                 }
    //|             }
    //|             else if (RAPIDJSON_UNLIKELY(!(writeFlags & kWriteValidateEncodingFlag ?
    //|                 Transcoder<SourceEncoding, TargetEncoding>::Validate(is, *os_) :
    //|                 Transcoder<SourceEncoding, TargetEncoding>::TranscodeUnsafe(is, *os_))))
    //|                 return false;
    //|         }
    //|         PutUnsafe(*os_, '\"');
    //|         return true;
    //|     }
    fn write_string(&mut self, s: &[u8]) -> bool {
        const HEX: &[u8; 16] = b"0123456789ABCDEF";
        self.prefix(true);
        self.os.Put(b'"');
        for &c in s {
            let esc = match c {
                0x08 => b'b',
                0x09 => b't',
                0x0A => b'n',
                0x0C => b'f',
                0x0D => b'r',
                0x22 => b'"',
                0x5C => b'\\',
                0x00..=0x1F => b'u',
                _ => 0,
            };
            if esc != 0 {
                self.os.Put(b'\\');
                self.os.Put(esc);
                if esc == b'u' {
                    self.os.Put(b'0');
                    self.os.Put(b'0');
                    self.os.Put(HEX[(c >> 4) as usize]);
                    self.os.Put(HEX[(c & 0xF) as usize]);
                }
            } else {
                self.os.Put(c);
            }
        }
        self.os.Put(b'"');
        self.end_value(true)
    }

    //|
    //|     bool ScanWriteUnescapedString(GenericStringStream<SourceEncoding>& is, size_t length) {
    //|         return RAPIDJSON_LIKELY(is.Tell() < length);
    //|     }
    // [no-equivalent: ScanWriteUnescapedString: the Rust loop in write_string walks the bytes]
    // start and end are Prefix, the Level push or pop and WriteStartObject, WriteEndObject, WriteStartArray, WriteEndArray (C 217-221, 232-239, 241-253, 461-464); end also holds the pretty line break of prettywriter.h 137-179
    //|
    //|     bool WriteStartObject() { os_->Put('{'); return true; }
    //|     bool WriteEndObject()   { os_->Put('}'); return true; }
    //|     bool WriteStartArray()  { os_->Put('['); return true; }
    //|     bool WriteEndArray()    { os_->Put(']'); return true; }
    fn start(&mut self, in_array: bool) -> bool {
        self.prefix(false);
        self.level_stack.push(Level {
            value_count: 0,
            in_array,
        });
        self.os.Put(if in_array { b'[' } else { b'{' });
        true
    }

    fn end(&mut self, in_array: bool) -> bool {
        debug_assert!(matches!(
            self.level_stack.last(),
            Some(l) if l.in_array == in_array && (in_array || l.value_count % 2 == 0)
        ));
        let empty = self
            .level_stack
            .pop()
            .map(|l| l.value_count == 0)
            .unwrap_or(true);
        // [gap: EndObject and EndArray, prettywriter.h 145-148 and 169-172: the line break and indent before the closing bracket of a non-empty container]
        if self.indent.is_some() && !empty {
            self.os.Put(b'\n');
            self.write_indent();
        }
        self.os.Put(if in_array { b']' } else { b'}' });
        self.end_value(true)
    }

    //|
    //|     bool WriteRawValue(const Ch* json, size_t length) {
    //|         PutReserve(*os_, length);
    //|         GenericStringStream<SourceEncoding> is(json);
    //|         while (RAPIDJSON_LIKELY(is.Tell() < length)) {
    //|             RAPIDJSON_ASSERT(is.Peek() != '\0');
    //|             if (RAPIDJSON_UNLIKELY(!(writeFlags & kWriteValidateEncodingFlag ?
    //|                 Transcoder<SourceEncoding, TargetEncoding>::Validate(is, *os_) :
    //|                 Transcoder<SourceEncoding, TargetEncoding>::TranscodeUnsafe(is, *os_))))
    //|                 return false;
    //|         }
    //|         return true;
    //|     }
    // [no-equivalent: WriteRawValue: RawValue is not ported]
    //|
    //|     void Prefix(Type type) {
    //|         (void)type;
    //|         if (RAPIDJSON_LIKELY(level_stack_.GetSize() != 0)) { // this value is not at root
    //|             Level* level = level_stack_.template Top<Level>();
    //|             if (level->valueCount > 0) {
    //|                 if (level->inArray)
    //|                     os_->Put(','); // add comma if it is not the first element in array
    //|                 else  // in object
    //|                     os_->Put((level->valueCount % 2 == 0) ? ',' : ':');
    //|             }
    //|             if (!level->inArray && level->valueCount % 2 == 0)
    //|                 RAPIDJSON_ASSERT(type == kStringType);  // if it's in object, then even number should be a name
    //|             level->valueCount++;
    //|         }
    //|         else {
    //|             RAPIDJSON_ASSERT(!hasRoot_);    // Should only has one and only one root.
    //|             hasRoot_ = true;
    //|         }
    //|     }
    /// Separator (and, when pretty, line break and indent) before a value or key.
    fn prefix(&mut self, is_string: bool) {
        // [gap: pretty selects the PrettyWriter branches of this function: PrettyPrefix, prettywriter.h 208-249]
        let pretty = self.indent.is_some();
        let Some(&level) = self.level_stack.last() else {
            debug_assert!(!self.has_root, "only one root allowed");
            self.has_root = true;
            return;
        };
        let is_name = !level.in_array && level.value_count % 2 == 0;
        if level.value_count > 0 {
            if level.in_array || is_name {
                self.os.Put(b',');
            } else {
                self.os.Put(b':');
                // [gap: PrettyPrefix, prettywriter.h 233: Put(' ') after the colon; 217, the space after the comma of kFormatSingleLineArray, is not ported]
                if pretty {
                    self.os.Put(b' ');
                }
            }
        }
        // [gap: PrettyPrefix, prettywriter.h 221-222, 229 and 237-240: Put('\n') and WriteIndent before an array element or an object name]
        if pretty && (level.in_array || is_name) {
            self.os.Put(b'\n');
            self.write_indent();
        }
        if is_name {
            debug_assert!(is_string, "object member name must be a string");
        }
        if let Some(l) = self.level_stack.last_mut() {
            l.value_count += 1;
        }
    }

    //|
    //|     // Flush the value if it is the top level one.
    //|     bool EndValue(bool ret) {
    //|         if (RAPIDJSON_UNLIKELY(level_stack_.Empty()))   // end of json text
    //|             Flush();
    //|         return ret;
    //|     }
    fn end_value(&mut self, ret: bool) -> bool {
        if self.level_stack.is_empty() {
            self.os.Flush();
        }
        ret
    }
}

//|
//|     OutputStream* os_;
//|     internal::Stack<StackAllocator> level_stack_;
//|     int maxDecimalPlaces_;
//|     bool hasRoot_;
/// Everything `Writer` and `PrettyWriter` share; `indent` is `None` for the compact form
/// and `(char, count)` per level for the pretty form.
struct WriterBase<'a, OS: OutputStream> {
    os: &'a mut OS,
    level_stack: Vec<Level>,
    max_decimal_places: i32,
    has_root: bool,
    indent: Option<(u8, u32)>,
}
//|
//| private:
//|     // Prohibit copy constructor & assignment operator.
//|     Writer(const Writer&);
//|     Writer& operator=(const Writer&);
//| };
// [no-equivalent: private copy constructor and assignment: the Rust writers are not Clone; end of class]
//|
//| // Full specialization for StringStream to prevent memory copying
//|
//| template<>
//| inline bool Writer<StringBuffer>::WriteInt(int i) {
//|     char *buffer = os_->Push(11);
//|     const char* end = internal::i32toa(i, buffer);
//|     os_->Pop(static_cast<size_t>(11 - (end - buffer)));
//|     return true;
//| }
//|
//| template<>
//| inline bool Writer<StringBuffer>::WriteUint(unsigned u) {
//|     char *buffer = os_->Push(10);
//|     const char* end = internal::u32toa(u, buffer);
//|     os_->Pop(static_cast<size_t>(10 - (end - buffer)));
//|     return true;
//| }
//|
//| template<>
//| inline bool Writer<StringBuffer>::WriteInt64(int64_t i64) {
//|     char *buffer = os_->Push(21);
//|     const char* end = internal::i64toa(i64, buffer);
//|     os_->Pop(static_cast<size_t>(21 - (end - buffer)));
//|     return true;
//| }
//|
//| template<>
//| inline bool Writer<StringBuffer>::WriteUint64(uint64_t u) {
//|     char *buffer = os_->Push(20);
//|     const char* end = internal::u64toa(u, buffer);
//|     os_->Pop(static_cast<size_t>(20 - (end - buffer)));
//|     return true;
//| }
//|
//| template<>
//| inline bool Writer<StringBuffer>::WriteDouble(double d) {
//|     if (internal::Double(d).IsNanOrInf()) {
//|         // Note: This code path can only be reached if (RAPIDJSON_WRITE_DEFAULT_FLAGS & kWriteNanAndInfFlag).
//|         if (!(kWriteDefaultFlags & kWriteNanAndInfFlag))
//|             return false;
//|         if (kWriteDefaultFlags & kWriteNanAndInfNullFlag) {
//|             PutReserve(*os_, 4);
//|             PutUnsafe(*os_, 'n'); PutUnsafe(*os_, 'u'); PutUnsafe(*os_, 'l'); PutUnsafe(*os_, 'l');
//|             return true;
//|         }
//|         if (internal::Double(d).IsNan()) {
//|             PutReserve(*os_, 3);
//|             PutUnsafe(*os_, 'N'); PutUnsafe(*os_, 'a'); PutUnsafe(*os_, 'N');
//|             return true;
//|         }
//|         if (internal::Double(d).Sign()) {
//|             PutReserve(*os_, 9);
//|             PutUnsafe(*os_, '-');
//|         }
//|         else
//|             PutReserve(*os_, 8);
//|         PutUnsafe(*os_, 'I'); PutUnsafe(*os_, 'n'); PutUnsafe(*os_, 'f');
//|         PutUnsafe(*os_, 'i'); PutUnsafe(*os_, 'n'); PutUnsafe(*os_, 'i'); PutUnsafe(*os_, 't'); PutUnsafe(*os_, 'y');
//|         return true;
//|     }
//|
//|     char *buffer = os_->Push(25);
//|     char* end = internal::dtoa(d, buffer, maxDecimalPlaces_);
//|     os_->Pop(static_cast<size_t>(25 - (end - buffer)));
//|     return true;
//| }
//|
//| #if defined(RAPIDJSON_SSE2) || defined(RAPIDJSON_SSE42)
//| template<>
//| inline bool Writer<StringBuffer>::ScanWriteUnescapedString(StringStream& is, size_t length) {
//|     if (length < 16)
//|         return RAPIDJSON_LIKELY(is.Tell() < length);
//|
//|     if (!RAPIDJSON_LIKELY(is.Tell() < length))
//|         return false;
//|
//|     const char* p = is.src_;
//|     const char* end = is.head_ + length;
//|     const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
//|     const char* endAligned = reinterpret_cast<const char*>(reinterpret_cast<size_t>(end) & static_cast<size_t>(~15));
//|     if (nextAligned > end)
//|         return true;
//|
//|     while (p != nextAligned)
//|         if (*p < 0x20 || *p == '\"' || *p == '\\') {
//|             is.src_ = p;
//|             return RAPIDJSON_LIKELY(is.Tell() < length);
//|         }
//|         else
//|             os_->PutUnsafe(*p++);
//|
//|     // The rest of string using SIMD
//|     static const char dquote[16] = { '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"', '\"' };
//|     static const char bslash[16] = { '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\', '\\' };
//|     static const char space[16]  = { 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F, 0x1F };
//|     const __m128i dq = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&dquote[0]));
//|     const __m128i bs = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&bslash[0]));
//|     const __m128i sp = _mm_loadu_si128(reinterpret_cast<const __m128i *>(&space[0]));
//|
//|     for (; p != endAligned; p += 16) {
//|         const __m128i s = _mm_load_si128(reinterpret_cast<const __m128i *>(p));
//|         const __m128i t1 = _mm_cmpeq_epi8(s, dq);
//|         const __m128i t2 = _mm_cmpeq_epi8(s, bs);
//|         const __m128i t3 = _mm_cmpeq_epi8(_mm_max_epu8(s, sp), sp); // s < 0x20 <=> max(s, 0x1F) == 0x1F
//|         const __m128i x = _mm_or_si128(_mm_or_si128(t1, t2), t3);
//|         unsigned short r = static_cast<unsigned short>(_mm_movemask_epi8(x));
//|         if (RAPIDJSON_UNLIKELY(r != 0)) {   // some of characters is escaped
//|             SizeType len;
//| #ifdef _MSC_VER         // Find the index of first escaped
//|             unsigned long offset;
//|             _BitScanForward(&offset, r);
//|             len = offset;
//| #else
//|             len = static_cast<SizeType>(__builtin_ffs(r) - 1);
//| #endif
//|             char* q = reinterpret_cast<char*>(os_->PushUnsafe(len));
//|             for (size_t i = 0; i < len; i++)
//|                 q[i] = p[i];
//|
//|             p += len;
//|             break;
//|         }
//|         _mm_storeu_si128(reinterpret_cast<__m128i *>(os_->PushUnsafe(16)), s);
//|     }
//|
//|     is.src_ = p;
//|     return RAPIDJSON_LIKELY(is.Tell() < length);
//| }
//| #elif defined(RAPIDJSON_NEON)
//| template<>
//| inline bool Writer<StringBuffer>::ScanWriteUnescapedString(StringStream& is, size_t length) {
//|     if (length < 16)
//|         return RAPIDJSON_LIKELY(is.Tell() < length);
//|
//|     if (!RAPIDJSON_LIKELY(is.Tell() < length))
//|         return false;
//|
//|     const char* p = is.src_;
//|     const char* end = is.head_ + length;
//|     const char* nextAligned = reinterpret_cast<const char*>((reinterpret_cast<size_t>(p) + 15) & static_cast<size_t>(~15));
//|     const char* endAligned = reinterpret_cast<const char*>(reinterpret_cast<size_t>(end) & static_cast<size_t>(~15));
//|     if (nextAligned > end)
//|         return true;
//|
//|     while (p != nextAligned)
//|         if (*p < 0x20 || *p == '\"' || *p == '\\') {
//|             is.src_ = p;
//|             return RAPIDJSON_LIKELY(is.Tell() < length);
//|         }
//|         else
//|             os_->PutUnsafe(*p++);
//|
//|     // The rest of string using SIMD
//|     const uint8x16_t s0 = vmovq_n_u8('"');
//|     const uint8x16_t s1 = vmovq_n_u8('\\');
//|     const uint8x16_t s2 = vmovq_n_u8('\b');
//|     const uint8x16_t s3 = vmovq_n_u8(32);
//|
//|     for (; p != endAligned; p += 16) {
//|         const uint8x16_t s = vld1q_u8(reinterpret_cast<const uint8_t *>(p));
//|         uint8x16_t x = vceqq_u8(s, s0);
//|         x = vorrq_u8(x, vceqq_u8(s, s1));
//|         x = vorrq_u8(x, vceqq_u8(s, s2));
//|         x = vorrq_u8(x, vcltq_u8(s, s3));
//|
//|         x = vrev64q_u8(x);                     // Rev in 64
//|         uint64_t low = vgetq_lane_u64(vreinterpretq_u64_u8(x), 0);   // extract
//|         uint64_t high = vgetq_lane_u64(vreinterpretq_u64_u8(x), 1);  // extract
//|
//|         SizeType len = 0;
//|         bool escaped = false;
//|         if (low == 0) {
//|             if (high != 0) {
//|                 uint32_t lz = internal::clzll(high);
//|                 len = 8 + (lz >> 3);
//|                 escaped = true;
//|             }
//|         } else {
//|             uint32_t lz = internal::clzll(low);
//|             len = lz >> 3;
//|             escaped = true;
//|         }
//|         if (RAPIDJSON_UNLIKELY(escaped)) {   // some of characters is escaped
//|             char* q = reinterpret_cast<char*>(os_->PushUnsafe(len));
//|             for (size_t i = 0; i < len; i++)
//|                 q[i] = p[i];
//|
//|             p += len;
//|             break;
//|         }
//|         vst1q_u8(reinterpret_cast<uint8_t *>(os_->PushUnsafe(16)), s);
//|     }
//|
//|     is.src_ = p;
//|     return RAPIDJSON_LIKELY(is.Tell() < length);
//| }
//| #endif // RAPIDJSON_NEON
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #if defined(_MSC_VER) || defined(__clang__)
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #endif // RAPIDJSON_RAPIDJSON_H_
// [no-equivalent: full specialisations for StringBuffer (WriteInt, WriteUint, WriteInt64, WriteUint64, WriteDouble, ScanWriteUnescapedString with SSE2, SSE4.2 and NEON): the Rust writes through OutputStream::Put; closing namespace, diagnostics and guard]

//@ upstream: third-party/rapidjson/include/rapidjson/prettywriter.h
//| // Tencent is pleased to support the open source community by making RapidJSON available.
//| //
//| // Copyright (C) 2015 THL A29 Limited, a Tencent company, and Milo Yip.
//| //
//| // Licensed under the MIT License (the "License"); you may not use this file except
//| // in compliance with the License. You may obtain a copy of the License at
//| //
//| // http://opensource.org/licenses/MIT
//| //
//| // Unless required by applicable law or agreed to in writing, software distributed
//| // under the License is distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR
//| // CONDITIONS OF ANY KIND, either express or implied. See the License for the
//| // specific language governing permissions and limitations under the License.
//|
//| #ifndef RAPIDJSON_PRETTYWRITER_H_
//| #define RAPIDJSON_PRETTYWRITER_H_
//|
//| #include "writer.h"
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(effc++)
//| #endif
//|
//| #if defined(__clang__)
//| RAPIDJSON_DIAG_PUSH
//| RAPIDJSON_DIAG_OFF(c++98-compat)
//| #endif
//|
//| RAPIDJSON_NAMESPACE_BEGIN
//|
//| //! Combination of PrettyWriter format flags.
//| /*! \see PrettyWriter::SetFormatOptions
//|  */
//| enum PrettyFormatOptions {
//|     kFormatDefault = 0,         //!< Default pretty formatting.
//|     kFormatSingleLineArray = 1  //!< Format arrays on a single line.
//| };
// [no-equivalent: licence, guards, includes, diagnostics, PrettyFormatOptions (the Rust has the default format only)]
//|
//| //! Writer with indentation and spacing.
//| /*!
//|     \tparam OutputStream Type of output os.
//|     \tparam SourceEncoding Encoding of source string.
//|     \tparam TargetEncoding Encoding of output stream.
//|     \tparam StackAllocator Type of allocator for allocating memory of stack.
//| */
//| template<typename OutputStream, typename SourceEncoding = UTF8<>, typename TargetEncoding = UTF8<>, typename StackAllocator = CrtAllocator, unsigned writeFlags = kWriteDefaultFlags>
//| class PrettyWriter : public Writer<OutputStream, SourceEncoding, TargetEncoding, StackAllocator, writeFlags> {
//| public:
//|     typedef Writer<OutputStream, SourceEncoding, TargetEncoding, StackAllocator, writeFlags> Base;
//|     typedef typename Base::Ch Ch;
/// `rapidjson::PrettyWriter<OS>`: 4-space indent, default format (arrays multi-line).
pub struct PrettyWriter<'a, OS: OutputStream> {
    base: WriterBase<'a, OS>,
}

//|
//|     //! Constructor
//|     /*! \param os Output stream.
//|         \param allocator User supplied allocator. If it is null, it will create a private one.
//|         \param levelDepth Initial capacity of stack.
//|     */
//|     explicit PrettyWriter(OutputStream& os, StackAllocator* allocator = 0, size_t levelDepth = Base::kDefaultLevelDepth) :
//|         Base(os, allocator, levelDepth), indentChar_(' '), indentCharCount_(4), formatOptions_(kFormatDefault) {}
impl<'a, OS: OutputStream> PrettyWriter<'a, OS> {
    pub fn new(os: &'a mut OS) -> Self {
        Self {
            base: WriterBase::new(os, Some((b' ', 4))),
        }
    }
    //|
    //|
    //|     explicit PrettyWriter(StackAllocator* allocator = 0, size_t levelDepth = Base::kDefaultLevelDepth) :
    //|         Base(allocator, levelDepth), indentChar_(' '), indentCharCount_(4), formatOptions_(kFormatDefault) {}
    //|
    //| #if RAPIDJSON_HAS_CXX11_RVALUE_REFS
    //|     PrettyWriter(PrettyWriter&& rhs) :
    //|         Base(std::forward<PrettyWriter>(rhs)), indentChar_(rhs.indentChar_), indentCharCount_(rhs.indentCharCount_), formatOptions_(rhs.formatOptions_) {}
    //| #endif
    //|
    //|     //! Set custom indentation.
    //|     /*! \param indentChar       Character for indentation. Must be whitespace character (' ', '\\t', '\\n', '\\r').
    //|         \param indentCharCount  Number of indent characters for each indentation level.
    //|         \note The default indentation is 4 spaces.
    //|     */
    // [no-equivalent: constructor without a stream, move constructor]
    //|     PrettyWriter& SetIndent(Ch indentChar, unsigned indentCharCount) {
    //|         RAPIDJSON_ASSERT(indentChar == ' ' || indentChar == '\t' || indentChar == '\n' || indentChar == '\r');
    //|         indentChar_ = indentChar;
    //|         indentCharCount_ = indentCharCount;
    //|         return *this;
    //|     }

    pub fn SetIndent(&mut self, indent_char: u8, indent_char_count: u32) -> &mut Self {
        debug_assert!(matches!(indent_char, b' ' | b'\t' | b'\n' | b'\r'));
        self.base.indent = Some((indent_char, indent_char_count));
        self
    }
    //|
    //|     //! Set pretty writer formatting options.
    //|     /*! \param options Formatting options.
    //|     */
    //|     PrettyWriter& SetFormatOptions(PrettyFormatOptions options) {
    //|         formatOptions_ = options;
    //|         return *this;
    //|     }
    // [no-equivalent: SetFormatOptions: not ported]
    //|
    //|     /*! @name Implementation of Handler
    //|         \see Handler
    //|     */
    //|     //@{
    //|
    //|     bool Null()                 { PrettyPrefix(kNullType);   return Base::EndValue(Base::WriteNull()); }
    //|     bool Bool(bool b)           { PrettyPrefix(b ? kTrueType : kFalseType); return Base::EndValue(Base::WriteBool(b)); }
    //|     bool Int(int i)             { PrettyPrefix(kNumberType); return Base::EndValue(Base::WriteInt(i)); }
    //|     bool Uint(unsigned u)       { PrettyPrefix(kNumberType); return Base::EndValue(Base::WriteUint(u)); }
    //|     bool Int64(int64_t i64)     { PrettyPrefix(kNumberType); return Base::EndValue(Base::WriteInt64(i64)); }
    //|     bool Uint64(uint64_t u64)   { PrettyPrefix(kNumberType); return Base::EndValue(Base::WriteUint64(u64));  }
    //|     bool Double(double d)       { PrettyPrefix(kNumberType); return Base::EndValue(Base::WriteDouble(d)); }
    //|
    //|     bool RawNumber(const Ch* str, SizeType length, bool copy = false) {
    //|         RAPIDJSON_ASSERT(str != 0);
    //|         (void)copy;
    //|         PrettyPrefix(kNumberType);
    //|         return Base::EndValue(Base::WriteString(str, length));
    //|     }
    //|
    //|     bool String(const Ch* str, SizeType length, bool copy = false) {
    //|         RAPIDJSON_ASSERT(str != 0);
    //|         (void)copy;
    //|         PrettyPrefix(kStringType);
    //|         return Base::EndValue(Base::WriteString(str, length));
    //|     }
    //|
    //| #if RAPIDJSON_HAS_STDSTRING
    //|     bool String(const std::basic_string<Ch>& str) {
    //|         return String(str.data(), SizeType(str.size()));
    //|     }
    //| #endif
    //|
    //|     bool StartObject() {
    //|         PrettyPrefix(kObjectType);
    //|         new (Base::level_stack_.template Push<typename Base::Level>()) typename Base::Level(false);
    //|         return Base::WriteStartObject();
    //|     }
    //|
    //|     bool Key(const Ch* str, SizeType length, bool copy = false) { return String(str, length, copy); }
    //|
    //| #if RAPIDJSON_HAS_STDSTRING
    //|     bool Key(const std::basic_string<Ch>& str) {
    //|         return Key(str.data(), SizeType(str.size()));
    //|     }
    //| #endif
    //|
    //|     bool EndObject(SizeType memberCount = 0) {
    //|         (void)memberCount;
    //|         RAPIDJSON_ASSERT(Base::level_stack_.GetSize() >= sizeof(typename Base::Level)); // not inside an Object
    //|         RAPIDJSON_ASSERT(!Base::level_stack_.template Top<typename Base::Level>()->inArray); // currently inside an Array, not Object
    //|         RAPIDJSON_ASSERT(0 == Base::level_stack_.template Top<typename Base::Level>()->valueCount % 2); // Object has a Key without a Value
    //|
    //|         bool empty = Base::level_stack_.template Pop<typename Base::Level>(1)->valueCount == 0;
    //|
    //|         if (!empty) {
    //|             Base::os_->Put('\n');
    //|             WriteIndent();
    //|         }
    //|         bool ret = Base::EndValue(Base::WriteEndObject());
    //|         (void)ret;
    //|         RAPIDJSON_ASSERT(ret == true);
    //|         if (Base::level_stack_.Empty()) // end of json text
    //|             Base::Flush();
    //|         return true;
    //|     }
    //|
    //|     bool StartArray() {
    //|         PrettyPrefix(kArrayType);
    //|         new (Base::level_stack_.template Push<typename Base::Level>()) typename Base::Level(true);
    //|         return Base::WriteStartArray();
    //|     }
    //|
    //|     bool EndArray(SizeType memberCount = 0) {
    //|         (void)memberCount;
    //|         RAPIDJSON_ASSERT(Base::level_stack_.GetSize() >= sizeof(typename Base::Level));
    //|         RAPIDJSON_ASSERT(Base::level_stack_.template Top<typename Base::Level>()->inArray);
    //|         bool empty = Base::level_stack_.template Pop<typename Base::Level>(1)->valueCount == 0;
    //|
    //|         if (!empty && !(formatOptions_ & kFormatSingleLineArray)) {
    //|             Base::os_->Put('\n');
    //|             WriteIndent();
    //|         }
    //|         bool ret = Base::EndValue(Base::WriteEndArray());
    //|         (void)ret;
    //|         RAPIDJSON_ASSERT(ret == true);
    //|         if (Base::level_stack_.Empty()) // end of json text
    //|             Base::Flush();
    //|         return true;
    //|     }
    //|
    //|     //@}
    //|
    //|     /*! @name Convenience extensions */
    //|     //@{
    //|
    //|     //! Simpler but slower overload.
    //|     bool String(const Ch* str) { return String(str, internal::StrLen(str)); }
    //|     bool Key(const Ch* str) { return Key(str, internal::StrLen(str)); }
    //|
    //|     //@}
    //|
    //|     //! Write a raw JSON value.
    //|     /*!
    //|         For user to write a stringified JSON as a value.
    //|
    //|         \param json A well-formed JSON value. It should not contain null character within [0, length - 1] range.
    //|         \param length Length of the json.
    //|         \param type Type of the root of json.
    //|         \note When using PrettyWriter::RawValue(), the result json may not be indented correctly.
    //|     */
    //|     bool RawValue(const Ch* json, size_t length, Type type) {
    //|         RAPIDJSON_ASSERT(json != 0);
    //|         PrettyPrefix(type);
    //|         return Base::EndValue(Base::WriteRawValue(json, length));
    //|     }
    // [no-equivalent: the Handler methods of PrettyWriter (Null to EndArray, RawValue): Rust in the writer_impl! macro of the writer.h section, one set for both writers; PrettyPrefix and the line breaks of EndObject and EndArray are in WriterBase::prefix and end]
}
writer_impl!(PrettyWriter);
//|
//| protected:
//|     void PrettyPrefix(Type type) {
//|         (void)type;
//|         if (Base::level_stack_.GetSize() != 0) { // this value is not at root
//|             typename Base::Level* level = Base::level_stack_.template Top<typename Base::Level>();
//|
//|             if (level->inArray) {
//|                 if (level->valueCount > 0) {
//|                     Base::os_->Put(','); // add comma if it is not the first element in array
//|                     if (formatOptions_ & kFormatSingleLineArray)
//|                         Base::os_->Put(' ');
//|                 }
//|
//|                 if (!(formatOptions_ & kFormatSingleLineArray)) {
//|                     Base::os_->Put('\n');
//|                     WriteIndent();
//|                 }
//|             }
//|             else {  // in object
//|                 if (level->valueCount > 0) {
//|                     if (level->valueCount % 2 == 0) {
//|                         Base::os_->Put(',');
//|                         Base::os_->Put('\n');
//|                     }
//|                     else {
//|                         Base::os_->Put(':');
//|                         Base::os_->Put(' ');
//|                     }
//|                 }
//|                 else
//|                     Base::os_->Put('\n');
//|
//|                 if (level->valueCount % 2 == 0)
//|                     WriteIndent();
//|             }
//|             if (!level->inArray && level->valueCount % 2 == 0)
//|                 RAPIDJSON_ASSERT(type == kStringType);  // if it's in object, then even number should be a name
//|             level->valueCount++;
//|         }
//|         else {
//|             RAPIDJSON_ASSERT(!Base::hasRoot_);  // Should only has one and only one root.
//|             Base::hasRoot_ = true;
//|         }
//|     }
//|
//|     void WriteIndent()  {
//|         size_t count = (Base::level_stack_.GetSize() / sizeof(typename Base::Level)) * indentCharCount_;
//|         PutN(*Base::os_, static_cast<typename OutputStream::Ch>(indentChar_), count);
//|     }
//|
//|     Ch indentChar_;
//|     unsigned indentCharCount_;
//|     PrettyFormatOptions formatOptions_;
//|
//| private:
//|     // Prohibit copy constructor & assignment operator.
//|     PrettyWriter(const PrettyWriter&);
//|     PrettyWriter& operator=(const PrettyWriter&);
//| };
//|
//| RAPIDJSON_NAMESPACE_END
//|
//| #if defined(__clang__)
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #ifdef __GNUC__
//| RAPIDJSON_DIAG_POP
//| #endif
//|
//| #endif // RAPIDJSON_RAPIDJSON_H_
// [no-equivalent: PrettyPrefix and WriteIndent: Rust in WriterBase::prefix and write_indent (writer.h section); indentChar_ and indentCharCount_: the `indent` field of WriterBase; formatOptions_, private copy constructor and assignment, closing class, namespace, diagnostics and guard]

// ---------------------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------
// Input streams
// ---------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------
// Reader
// ---------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------
// dtoa (Grisu2), port of rapidjson/internal/{diyfp,dtoa}.h
// ---------------------------------------------------------------------------------------

// ---------------------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pow10_table_equals_parsed_strings() {
        for i in 0..=308 {
            let want = format!("1e{i}").parse::<f64>().unwrap();
            assert_eq!(pow10(i).to_bits(), want.to_bits(), "1e{i}");
        }
        assert_eq!(POW10.len(), 309);
    }

    #[derive(Default)]
    struct Rec {
        ev: Vec<String>,
        stop_at: Option<usize>,
    }
    impl Rec {
        fn push(&mut self, s: String) -> bool {
            self.ev.push(s);
            Some(self.ev.len()) != self.stop_at
        }
    }
    impl Handler for Rec {
        fn Null(&mut self) -> bool {
            self.push("null".into())
        }
        fn Bool(&mut self, b: bool) -> bool {
            self.push(format!("bool {b}"))
        }
        fn Int(&mut self, i: i32) -> bool {
            self.push(format!("int {i}"))
        }
        fn Uint(&mut self, i: u32) -> bool {
            self.push(format!("uint {i}"))
        }
        fn Int64(&mut self, i: i64) -> bool {
            self.push(format!("int64 {i}"))
        }
        fn Uint64(&mut self, i: u64) -> bool {
            self.push(format!("uint64 {i}"))
        }
        fn Double(&mut self, d: f64) -> bool {
            self.push(format!("double {d:?}"))
        }
        fn String(&mut self, s: &[u8], copy: bool) -> bool {
            self.push(format!("str {:?} {copy}", String::from_utf8_lossy(s)))
        }
        fn Key(&mut self, s: &[u8], _copy: bool) -> bool {
            self.push(format!("key {:?}", String::from_utf8_lossy(s)))
        }
        fn StartObject(&mut self) -> bool {
            self.push("{".into())
        }
        fn EndObject(&mut self, n: SizeType) -> bool {
            self.push(format!("}} {n}"))
        }
        fn StartArray(&mut self) -> bool {
            self.push("[".into())
        }
        fn EndArray(&mut self, n: SizeType) -> bool {
            self.push(format!("] {n}"))
        }
    }

    /// Mirrors `parse_json`: returns (events, code, error offset, pos).
    fn run(input: &[u8], stop_at: Option<usize>) -> (Vec<String>, ParseErrorCode, usize, usize) {
        let ms = MemoryStream::new(input);
        let mut eis = AutoUTFInputStream::new(ms);
        let mut h = Rec {
            ev: vec![],
            stop_at,
        };
        let mut r = Reader::new();
        r.parse(&mut eis, &mut h, ParseFlags::StopWhenDone);
        let pos = if eis.Peek() == 0 {
            eis.Tell()
        } else {
            eis.Tell() - 1
        };
        (h.ev, r.GetParseErrorCode(), r.GetErrorOffset(), pos)
    }

    #[test]
    fn parses_events_in_order() {
        let inp = br#"{"a":[1,-2,3.5,true,null],"b":"x\n\u00e9"}"#;
        let (ev, code, _, pos) = run(inp, None);
        assert_eq!(code, kParseErrorNone);
        assert_eq!(
            ev,
            vec![
                "{",
                "key \"a\"",
                "[",
                "uint 1",
                "int -2",
                "double 3.5",
                "bool true",
                "null",
                "] 5",
                "key \"b\"",
                "str \"x\\n\u{e9}\" true",
                "} 2"
            ]
        );
        assert_eq!(pos, inp.len());
    }

    #[test]
    fn number_classification() {
        let (ev, ..) = run(b"[0,-0,4294967295,4294967296,-2147483648,-2147483649,9223372036854775807,18446744073709551615,18446744073709551616,-9223372036854775808,-9223372036854775809,1e2,1E-2,0.1,-0.0]", None);
        assert_eq!(
            ev,
            vec![
                "[",
                "uint 0",
                "int 0",
                "uint 4294967295",
                "uint64 4294967296",
                "int -2147483648",
                "int64 -2147483649",
                "uint64 9223372036854775807",
                "uint64 18446744073709551615",
                "double 1.8446744073709552e19",
                "int64 -9223372036854775808",
                "double -9.223372036854776e18",
                "double 100.0",
                "double 0.01",
                "double 0.1",
                "double -0.0",
                "] 15"
            ]
        );
    }

    #[test]
    fn stop_when_done_leaves_trailing_data() {
        let (_, code, _, pos) = run(b"[1] trailing", None);
        assert_eq!(code, kParseErrorNone);
        assert_eq!(pos, 3);
        let (ev, code, _, pos) = run(b"1", None);
        assert_eq!(
            (ev, code, pos),
            (vec!["uint 1".to_string()], kParseErrorNone, 1)
        );
    }

    #[test]
    fn errors_and_offsets() {
        // (input, code, error offset (Tell semantics: one ahead of the char), pos used by parse_json)
        let cases: &[(&[u8], ParseErrorCode, usize, usize)] = &[
            (b"", kParseErrorDocumentEmpty, 0, 0),
            (b"   ", kParseErrorDocumentEmpty, 3, 3),
            (b"x", kParseErrorValueInvalid, 1, 0),
            (b"[1,]", kParseErrorValueInvalid, 4, 3),
            (b"[1 2]", kParseErrorArrayMissCommaOrSquareBracket, 4, 3),
            (b"{1:2}", kParseErrorObjectMissName, 2, 1),
            (b"{\"a\" 2}", kParseErrorObjectMissColon, 6, 5),
            (
                b"{\"a\":1 \"b\"}",
                kParseErrorObjectMissCommaOrCurlyBracket,
                8,
                7,
            ),
            (b"\"abc", kParseErrorStringMissQuotationMark, 4, 4),
            (b"\"a\\qb\"", kParseErrorStringEscapeInvalid, 3, 3),
            (
                b"\"\\u12G4\"",
                kParseErrorStringUnicodeEscapeInvalidHex,
                2,
                5,
            ),
            (
                b"\"\\ud800x\"",
                kParseErrorStringUnicodeSurrogateInvalid,
                2,
                7,
            ),
            (
                b"\"\\udc00\"",
                kParseErrorStringUnicodeSurrogateInvalid,
                2,
                7,
            ),
            (b"\"a\x01\"", kParseErrorStringInvalidEncoding, 3, 2),
            (b"\"\xff\"", kParseErrorStringInvalidEncoding, 2, 2),
            (b"1.", kParseErrorNumberMissFraction, 2, 2),
            (b"1e", kParseErrorNumberMissExponent, 2, 2),
            (b"1e999", kParseErrorNumberTooBig, 1, 5),
            (b"tru", kParseErrorValueInvalid, 3, 3),
            (b"-", kParseErrorValueInvalid, 1, 1),
        ];
        for (inp, code, off, pos) in cases {
            let (_, c, o, p) = run(inp, None);
            assert_eq!(
                (c, o, p),
                (*code, *off, *pos),
                "input {:?}",
                String::from_utf8_lossy(inp)
            );
        }
    }

    #[test]
    fn termination() {
        let (ev, code, off, _) = run(b"[1,2,3]", Some(3));
        assert_eq!(code, kParseErrorTermination);
        assert_eq!(ev.len(), 3);
        assert_eq!(off, 4);
        let (_, code, _, _) = run(b"[[", Some(2));
        assert_eq!(code, kParseErrorTermination);
    }

    /// `variant-test.cc` serdeEnd: `pos` after parsing the first of two documents.
    #[test]
    fn serde_end_positions() {
        for (inp, c, pos) in [
            (&br#"{ "json1": 1 }{ "json2": 2 }"#[..], b'{', 14usize),
            (&br#"{ "json1": 1 }"#[..], 0u8, 14),
        ] {
            let (_, code, _, p) = run(inp, None);
            assert_eq!(code, kParseErrorNone);
            assert_eq!(p, pos);
            assert_eq!(inp.get(p).copied().unwrap_or(0), c);
        }
    }

    /// `json-test.cc` testElements: compact output with sorted keys and escapes.
    #[test]
    fn json_test_elements_output() {
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartObject();
            w.Key(b"escaped");
            w.String(b"bell \x08 formfeed \x0c linefeed \n carriage return \r tab \t");
            w.Key(b"false");
            w.Bool(false);
            w.Key(b"float");
            w.Double(6.5);
            w.Key(b"int");
            w.Int64(5);
            w.Key(b"null");
            w.Null();
            w.Key(b"string");
            w.String(b"hello world");
            w.Key(b"true");
            w.Bool(true);
            w.EndObject();
        }
        assert_eq!(
            to_s(out),
            "{\"escaped\":\"bell \\b formfeed \\f linefeed \\n carriage return \\r tab \\t\",\"false\":false,\"float\":6.5,\"int\":5,\"null\":null,\"string\":\"hello world\",\"true\":true}"
        );
        // non-ASCII is written verbatim (json-test.cc: {"key":"Letöltések"})
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartObject();
            w.Key(b"key");
            w.String("Let\u{f6}lt\u{e9}sek".as_bytes());
            w.EndObject();
        }
        assert_eq!(to_s(out), "{\"key\":\"Let\u{f6}lt\u{e9}sek\"}");
    }

    #[test]
    fn error_messages() {
        assert_eq!(GetParseError_En(kParseErrorNone), "No error.");
        assert_eq!(
            GetParseError_En(kParseErrorDocumentEmpty),
            "The document is empty."
        );
        assert_eq!(GetParseError_En(kParseErrorValueInvalid), "Invalid value.");
        assert_eq!(
            GetParseError_En(kParseErrorStringUnicodeEscapeInvalidHex),
            "Incorrect hex digit after \\u escape in string."
        );
        assert_eq!(
            GetParseError_En(kParseErrorTermination),
            "Terminate parsing due to Handler error."
        );
        assert_eq!(kParseErrorStringInvalidEncoding as i32, 12);
        assert_eq!(kParseErrorValueInvalid as i32, 3);
    }

    #[test]
    fn bom_and_utf16() {
        let (ev, code, _, _) = run(b"\xEF\xBB\xBF[1]", None);
        assert_eq!(code, kParseErrorNone);
        assert_eq!(ev, vec!["[", "uint 1", "] 1"]);
        // UTF-16LE with BOM
        let mut v = vec![0xFF, 0xFE];
        for u in "[\"h\u{e9}\u{1F600}\"]".encode_utf16() {
            v.extend_from_slice(&u.to_le_bytes());
        }
        let (ev, code, _, _) = run(&v, None);
        assert_eq!(code, kParseErrorNone);
        assert_eq!(ev[1], "str \"h\u{e9}\u{1F600}\" true");
        // UTF-16BE without BOM (detected by the zero-byte pattern)
        let mut v = vec![];
        for u in "[1]".encode_utf16() {
            v.extend_from_slice(&u.to_be_bytes());
        }
        let (ev, code, _, _) = run(&v, None);
        assert_eq!((code, ev.len()), (kParseErrorNone, 3));
    }

    #[test]
    fn strings_utf8_validation() {
        // overlong, surrogate and truncated sequences are rejected, valid 4-byte accepted
        for bad in [
            &b"\"\xC0\x80\""[..],
            b"\"\xED\xA0\x80\"",
            b"\"\xE2\x82\"",
            b"\"\xF4\x90\x80\x80\"",
        ] {
            assert_eq!(
                run(bad, None).1,
                kParseErrorStringInvalidEncoding,
                "{bad:?}"
            );
        }
        let (ev, code, ..) = run("\"\u{1F600}\"".as_bytes(), None);
        assert_eq!(
            (code, ev[0].as_str()),
            (kParseErrorNone, "str \"\u{1F600}\" true")
        );
    }

    fn to_s(v: Vec<u8>) -> String {
        String::from_utf8(v).unwrap()
    }

    #[test]
    fn writer_compact() {
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartObject();
            w.Key(b"a");
            w.Int64(1);
            w.Key(b"b");
            w.StartArray();
            w.Null();
            w.Bool(true);
            w.Bool(false);
            w.Double(1.5);
            w.String(b"x/\"\\\n\t\x01\x7f");
            w.EndArray();
            w.Key(b"c");
            w.StartObject();
            w.EndObject();
            w.EndObject();
        }
        assert_eq!(
            to_s(out),
            "{\"a\":1,\"b\":[null,true,false,1.5,\"x/\\\"\\\\\\n\\t\\u0001\x7f\"],\"c\":{}}"
        );
    }

    #[test]
    fn writer_pretty() {
        let mut out = Vec::new();
        {
            let mut w = PrettyWriter::new(&mut out);
            w.StartObject();
            w.Key(b"a");
            w.StartArray();
            w.Int64(1);
            w.Int64(-2);
            w.EndArray();
            w.Key(b"e");
            w.StartArray();
            w.EndArray();
            w.Key(b"o");
            w.StartObject();
            w.EndObject();
            w.Key(b"s");
            w.String(b"v");
            w.EndObject();
        }
        assert_eq!(
            to_s(out),
            "{\n    \"a\": [\n        1,\n        -2\n    ],\n    \"e\": [],\n    \"o\": {},\n    \"s\": \"v\"\n}"
        );
    }

    fn dbl(d: f64) -> String {
        let mut out = Vec::new();
        Writer::new(&mut out).Double(d);
        to_s(out)
    }

    #[test]
    #[allow(clippy::approx_constant)] // RS-18: the pi digits are a formatting-test input, not a use of pi
    fn double_formatting() {
        assert_eq!(dbl(0.0), "0.0");
        assert_eq!(dbl(-0.0), "-0.0");
        assert_eq!(dbl(1.0), "1.0");
        assert_eq!(dbl(-1.0), "-1.0");
        assert_eq!(dbl(1.5), "1.5");
        assert_eq!(dbl(0.1), "0.1");
        assert_eq!(dbl(123456789.0), "123456789.0");
        assert_eq!(dbl(1.0e21), "1e21");
        assert_eq!(dbl(1.0e20), "100000000000000000000.0");
        assert_eq!(dbl(1.234e25), "1.234e25");
        assert_eq!(dbl(0.000001), "0.000001");
        assert_eq!(dbl(1e-7), "1e-7");
        assert_eq!(dbl(1.5e-10), "1.5e-10");
        assert_eq!(dbl(3.141592653589793), "3.141592653589793");
        assert_eq!(dbl(1.7976931348623157e308), "1.7976931348623157e308");
        assert_eq!(dbl(5e-324), "5e-324");
        assert_eq!(dbl(2.2250738585072014e-308), "2.2250738585072014e-308");
        assert_eq!(dbl(0.5), "0.5");
        assert_eq!(dbl(100.0), "100.0");
        assert_eq!(dbl(0.30000000000000004), "0.30000000000000004");
        assert_eq!(dbl(f64::NAN), "");
        assert_eq!(dbl(f64::INFINITY), "");
    }

    #[test]
    fn nonfinite_emits_separator_only() {
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartArray();
            w.Int(1);
            assert!(!w.Double(f64::NAN));
            w.Int(2);
            w.EndArray();
        }
        assert_eq!(to_s(out), "[1,,2]");
    }

    #[test]
    fn integer_writes() {
        let mut out = Vec::new();
        {
            let mut w = Writer::new(&mut out);
            w.StartArray();
            w.Int(i32::MIN);
            w.Uint(u32::MAX);
            w.Int64(i64::MIN);
            w.Uint64(u64::MAX);
            w.EndArray();
        }
        assert_eq!(
            to_s(out),
            "[-2147483648,4294967295,-9223372036854775808,18446744073709551615]"
        );
    }

    /// Round trip of many doubles: Grisu2 output must parse back (it is not always the
    /// shortest, but it is always exact).
    #[test]
    fn double_roundtrip() {
        let mut x: u64 = 0x9E3779B97F4A7C15;
        for _ in 0..20000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            let d = f64::from_bits(x);
            if !d.is_finite() {
                continue;
            }
            let s = dbl(d);
            let back: f64 = s.parse().unwrap();
            assert_eq!(back.to_bits(), d.to_bits(), "{s}");
        }
    }

    #[test]
    fn reader_max_depth_terminates() {
        let run_depth = |input: &[u8]| {
            let ms = MemoryStream::new(input);
            let mut eis = AutoUTFInputStream::new(ms);
            let mut r = Reader::with_max_depth(3);
            r.parse(
                &mut eis,
                &mut Rec {
                    ev: vec![],
                    stop_at: None,
                },
                ParseFlags::StopWhenDone,
            );
            r.GetParseErrorCode()
        };
        assert_eq!(run_depth(b"[[1]]"), kParseErrorNone);
        assert_eq!(run_depth(br#"[{"a":1},[]]"#), kParseErrorNone);
        assert_eq!(run_depth(b"[[[1]]]"), kParseErrorTermination);
        assert_eq!(run_depth(br#"{"a":{"b":[0]}}"#), kParseErrorTermination);
        // the default reader has no cap
        assert_eq!(
            run(&[vec![b'['; 500], vec![b']'; 500]].concat(), None).1,
            kParseErrorNone
        );
    }
}
