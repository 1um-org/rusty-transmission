//! Raw FFI bindings to libutp (uTP); generated at build time. No logic.
#![allow(non_upper_case_globals, non_camel_case_types, non_snake_case)]
#![allow(clippy::all, dead_code, unsafe_op_in_unsafe_fn)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

// `extern const char *utp_error_code_names[];` has no length in utp.h, so bindgen would emit a
// length-0 array and every indexed read would be out of bounds in Rust's model. libutp defines it
// with three entries (utp_api.cpp: UTP_ECONNREFUSED, UTP_ECONNRESET, UTP_ETIMEDOUT), so it is
// declared here by hand with that length (R-P3, D-080); the C definition is the source of truth.
extern "C" {
    pub static utp_error_code_names: [*const ::std::os::raw::c_char; 3];
}
