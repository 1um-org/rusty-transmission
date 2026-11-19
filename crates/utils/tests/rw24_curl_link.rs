// RW-24: re-homed from crates/tr-curl-sys/tests/link.rs (the crate was removed); same assertions, on the curl-sys bindings.
use curl_sys::*;
use std::ffi::CStr;

#[test]
fn global_init_easy_init_and_version() {
    unsafe {
        assert_eq!(curl_global_init(CURL_GLOBAL_ALL as _), CURLE_OK);
        let easy = curl_easy_init();
        assert!(!easy.is_null());
        // variadic setopt: no network, just set an option
        assert_eq!(
            curl_easy_setopt(easy, CURLOPT_URL as _, c"http://localhost/".as_ptr()),
            CURLE_OK
        );
        curl_easy_cleanup(easy);
        let ver = CStr::from_ptr(curl_version()).to_str().unwrap();
        assert!(ver.contains("OpenSSL"), "curl_version = {ver}");
        curl_global_cleanup();
    }
}
