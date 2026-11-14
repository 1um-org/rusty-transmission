//! Links system libcurl via pkg-config (D-009) and generates bindings for what
//! `web.cc` and friends use.
//!
//! Macro notes: `curl_easy_setopt` / `curl_easy_getinfo` are variadic C functions; bindgen
//! emits them as `unsafe extern "C" fn(.., ...)` which Rust can call directly. The
//! `CURLOPT_*` / `CURLINFO_*` names are enum constants (`CURLoption`, `CURLINFO`), not
//! macros, in libcurl 8 and come through as constants. `CURLOPT_ENCODING` etc. are
//! `#define`d aliases and are picked up as consts too.
use std::env;
use std::path::PathBuf;

fn main() {
    let lib = pkg_config::Config::new()
        .probe("libcurl")
        .expect("libcurl not found via pkg-config");

    let mut b = bindgen::Builder::default()
        .header_contents("wrapper.h", "#include <curl/curl.h>\n")
        .default_enum_style(bindgen::EnumVariation::Consts)
        .prepend_enum_name(false)
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));
    for p in &lib.include_paths {
        b = b.clang_arg(format!("-I{}", p.display()));
    }
    for f in [
        "curl_easy_cleanup",
        "curl_easy_getinfo",
        "curl_easy_init",
        "curl_easy_pause",
        "curl_easy_perform",
        "curl_easy_reset",
        "curl_easy_setopt",
        "curl_easy_strerror",
        "curl_global_cleanup",
        "curl_global_init",
        "curl_multi_add_handle",
        "curl_multi_cleanup",
        "curl_multi_info_read",
        "curl_multi_init",
        "curl_multi_perform",
        "curl_multi_remove_handle",
        "curl_multi_wait",
        "curl_share_cleanup",
        "curl_share_init",
        "curl_share_setopt",
        "curl_slist_append",
        "curl_slist_free_all",
        "curl_version",
        "curl_version_info",
    ] {
        b = b.allowlist_function(f);
    }
    for t in [
        "CURL",
        "CURLM",
        "CURLSH",
        "CURLcode",
        "CURLMcode",
        "CURLSHcode",
        "CURLoption",
        "CURLINFO",
        "CURLMsg",
        "curl_slist",
        "curl_socket_t",
        "curl_version_info_data",
        "curl_lock_data",
        "curl_sockopt_callback",
        "curl_write_callback",
    ] {
        b = b.allowlist_type(t);
    }
    for v in [
        "CURLAUTH_ANY",
        "CURLE_.*",
        "CURLINFO_.*",
        "CURLM_OK",
        "CURLMSG_DONE",
        "CURLOPT_.*",
        "CURLPAUSE_CONT",
        "CURLSHE_OK",
        "CURLSHOPT_SHARE",
        "CURLVERSION_NOW",
        "CURL_GLOBAL_.*",
        "CURL_HTTP_VERSION_1_1",
        "CURL_IPRESOLVE_.*",
        "CURL_LOCK_DATA_.*",
        "CURL_NETRC_OPTIONAL",
        "CURL_WRITEFUNC_PAUSE",
        "CURL_SOCKET_BAD",
    ] {
        b = b.allowlist_var(v);
    }
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    b.generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
