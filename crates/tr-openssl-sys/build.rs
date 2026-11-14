//! Links system OpenSSL libcrypto and libssl via pkg-config (D-009) and generates bindings
//! for what `crypto-utils-openssl.cc` and `crypto_utils_openssl.rs` use.
//!
//! Macro notes: in OpenSSL 3, `EVP_MD_CTX_create`/`EVP_MD_CTX_destroy` are macros for
//! `EVP_MD_CTX_new`/`EVP_MD_CTX_free`; bindgen cannot wrap function-like macros, so the
//! underlying functions are allowlisted instead. `OPENSSL_VERSION_NUMBER` and
//! `OPENSSL_INIT_LOAD_CRYPTO_STRINGS` are object-like macros and come through as consts.
//! `ERR_load_crypto_strings` is a macro for `OPENSSL_init_crypto(...)`, also allowlisted.
use std::env;
use std::path::PathBuf;

fn main() {
    let crypto = pkg_config::Config::new()
        .atleast_version("3.0")
        .probe("libcrypto")
        .expect("libcrypto not found via pkg-config");
    let ssl = pkg_config::Config::new()
        .atleast_version("3.0")
        .probe("libssl")
        .expect("libssl not found via pkg-config");

    let wrapper = "#include <openssl/crypto.h>\n#include <openssl/err.h>\n\
        #include <openssl/evp.h>\n#include <openssl/rand.h>\n#include <openssl/opensslv.h>\n\
        #include <openssl/ssl.h>\n#include <openssl/x509.h>\n#include <openssl/x509_vfy.h>\n";
    let mut b = bindgen::Builder::default()
        .header_contents("wrapper.h", wrapper)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));
    for p in crypto.include_paths.iter().chain(ssl.include_paths.iter()) {
        b = b.clang_arg(format!("-I{}", p.display()));
    }
    for f in [
        "EVP_sha1",
        "EVP_sha256",
        "EVP_MD_CTX_new",
        "EVP_MD_CTX_free",
        "EVP_DigestInit_ex",
        "EVP_DigestUpdate",
        "EVP_DigestFinal_ex",
        "RAND_bytes",
        "ERR_get_error",
        "ERR_error_string_n",
        "OPENSSL_init_crypto",
        "SSL_CTX_get_cert_store",
        "X509_STORE_add_cert",
        "d2i_X509",
        "X509_free",
    ] {
        b = b.allowlist_function(f);
    }
    for t in ["EVP_MD", "EVP_MD_CTX", "SSL_CTX", "X509_STORE", "X509"] {
        b = b.allowlist_type(t);
    }
    for v in [
        "OPENSSL_VERSION_NUMBER",
        "OPENSSL_INIT_LOAD_CRYPTO_STRINGS",
        "EVP_MAX_MD_SIZE",
    ] {
        b = b.allowlist_var(v);
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    b.generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
