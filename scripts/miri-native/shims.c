/* Phase 4 U2: forwarding shims for `-Zmiri-native-lib`.
 *
 * Miri accepts ONE native library and only finds symbols defined in that library itself (not in its
 * dependencies), and it has no implementation for many libc functions. Each shim below defines the
 * symbol and forwards to the real system function (found with dlsym). Arguments and result travel as
 * eight 64-bit integer registers (aarch64 AAPCS: x0..x7 / x0), which is exact for functions taking
 * only integers and pointers (no floating point, no struct by value). Miri passes pointers to its own
 * allocations to native code, so these work for plain data; they cannot work when native code calls
 * back into Rust (libevent/libcurl callbacks, libutp, libdht) or returns a pointer to native memory
 * that Rust then dereferences (e.g. localtime).
 */
#define _GNU_SOURCE
#include <dlfcn.h>
#include <stdint.h>

typedef uint64_t u64;
typedef u64 (*fn8)(u64, u64, u64, u64, u64, u64, u64, u64);

static fn8 find(const char *so, const char *name) {
  void *h = so ? dlopen(so, RTLD_NOW | RTLD_GLOBAL) : RTLD_NEXT;
  return (fn8)dlsym(h, name);
}
#define SHIM(so, name)                                                              \
  u64 name(u64 a, u64 b, u64 c, u64 d, u64 e, u64 f, u64 g, u64 h) {               \
    static fn8 real;                                                                \
    if (!real) real = find(so, #name);                                              \
    return real(a, b, c, d, e, f, g, h);                                            \
  }

/* libcurl (init, version, slist: the calls tr_lib_init and the fixtures make) */
#define CURL "libcurl.so.4"
SHIM(CURL, curl_global_init)
SHIM(CURL, curl_global_cleanup)
SHIM(CURL, curl_version)
SHIM(CURL, curl_version_info)
SHIM(CURL, curl_slist_append)
SHIM(CURL, curl_slist_free_all)
SHIM(CURL, curl_easy_strerror)

/* OpenSSL libcrypto (the calls crypto_utils_openssl.rs makes) */
#define CRYPTO "libcrypto.so.3"
SHIM(CRYPTO, OPENSSL_init_crypto)
SHIM(CRYPTO, ERR_get_error)
SHIM(CRYPTO, ERR_error_string_n)
SHIM(CRYPTO, EVP_MD_CTX_new)
SHIM(CRYPTO, EVP_MD_CTX_free)
SHIM(CRYPTO, EVP_DigestInit_ex)
SHIM(CRYPTO, EVP_DigestUpdate)
SHIM(CRYPTO, EVP_DigestFinal_ex)
SHIM(CRYPTO, EVP_sha1)
SHIM(CRYPTO, EVP_sha256)
SHIM(CRYPTO, RAND_bytes)

/* libc functions Miri does not implement */
SHIM(0, mktime)
SHIM(0, mkdtemp)
SHIM(0, time)
SHIM(0, sync)
SHIM(0, access)
SHIM(0, remove)
SHIM(0, isdigit)
SHIM(0, isalpha)
SHIM(0, isalnum)
SHIM(0, isspace)
SHIM(0, isxdigit)
SHIM(0, isupper)
SHIM(0, islower)
SHIM(0, isprint)
SHIM(0, tolower)
SHIM(0, toupper)
