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

/* Declared by hand: <stdlib.h> and <unistd.h> declare shimmed names (mkdtemp, access, sync). */
extern long write(int fd, const void *buf, unsigned long n);
extern void abort(void) __attribute__((noreturn));

typedef uint64_t u64;
typedef u64 (*fn8)(u64, u64, u64, u64, u64, u64, u64, u64);

/* Writes to stderr without stdio (stdio.h declares `remove`, one of the shimmed names). */
static void say(const char *a, const char *b, const char *c) {
  const char *parts[3] = {a, b, c};
  for (int i = 0; i < 3; i++)
    for (const char *p = parts[i]; *p; p++) (void)!write(2, p, 1);
}

/* A failed dlopen or dlsym is fatal: a NULL handle would make dlsym search the global scope,
 * where the shim itself can resolve (infinite recursion), and a NULL symbol would be called. */
static void *find(const char *so, const char *name) {
  void *h = so ? dlopen(so, RTLD_NOW | RTLD_GLOBAL) : RTLD_NEXT;
  if (so && !h) {
    say("miri shim: dlopen(", so, ") failed\n");
    abort();
  }
  void *p = dlsym(h, name);
  if (!p) {
    say("miri shim: dlsym(", name, ") failed\n");
    abort();
  }
  return p;
}
/* The lookup is idempotent, so a race only resolves the same pointer twice; the atomics make it data-race free. */
#define SHIM(so, name)                                                              \
  static fn8 name##_real;                                                           \
  u64 name(u64 a, u64 b, u64 c, u64 d, u64 e, u64 f, u64 g, u64 h) {               \
    fn8 real = __atomic_load_n(&name##_real, __ATOMIC_ACQUIRE);                     \
    if (!real) {                                                                    \
      real = (fn8)find(so, #name);                                                  \
      __atomic_store_n(&name##_real, real, __ATOMIC_RELEASE);                       \
    }                                                                               \
    return real(a, b, c, d, e, f, g, h);                                            \
  }

/* libcurl (init and slist: the calls tr_lib_init and the fixtures make). curl_version, curl_version_info
 * and curl_easy_strerror are not shimmed: they return native pointers that Rust dereferences, which the
 * shim cannot support, so Miri reports them as an unsupported ffi call. */
#define CURL "libcurl.so.4"
SHIM(CURL, curl_global_init)
SHIM(CURL, curl_global_cleanup)
SHIM(CURL, curl_slist_append)
SHIM(CURL, curl_slist_free_all)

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
/* UNS-25: the openssl crate's openssl::init (called by sha and rand) runs OPENSSL_init_ssl, which lives in libssl */
#define SSL "libssl.so.3"
SHIM(SSL, OPENSSL_init_ssl)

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
