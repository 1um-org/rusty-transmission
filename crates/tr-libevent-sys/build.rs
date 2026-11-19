//! Builds the vendored libevent (`upstream/third-party/libevent`) with CMake into
//! OUT_DIR, using the same options as upstream's `tr_add_external_auto_library(EVENT2 ...)`,
//! links the static `event` library (core + extra, incl. evhttp) and generates bindings.
use std::env;
use std::path::PathBuf;

const FUNCTIONS: &[&str] = &[
    "event_active",
    "event_add",
    "event_assign",
    "event_base_dispatch",
    "event_base_free",
    "event_base_loop",
    "event_base_loopexit",
    "event_base_new",
    "event_base_once",
    "event_del",
    "event_del_noblock",
    "event_free",
    "event_get_events",
    "event_new",
    "evbuffer_add",
    "evbuffer_add_printf",
    "evbuffer_commit_space",
    "evbuffer_free",
    "evbuffer_get_length",
    "evbuffer_new",
    "evbuffer_pullup",
    "evbuffer_remove",
    "evbuffer_reserve_space",
    "bufferevent_disable",
    "bufferevent_enable",
    "bufferevent_free",
    "bufferevent_read",
    "bufferevent_setcb",
    "bufferevent_setwatermark",
    "bufferevent_socket_new",
    "evconnlistener_new_bind",
    "evhttp_accept_socket",
    "evhttp_add_header",
    "evhttp_bind_listener",
    "evhttp_bind_socket",
    "evhttp_connection_get_peer",
    "evhttp_find_header",
    "evhttp_free",
    "evhttp_new",
    "evhttp_request_get_command",
    "evhttp_request_get_connection",
    "evhttp_request_get_host",
    "evhttp_request_get_input_buffer",
    "evhttp_request_get_input_headers",
    "evhttp_request_get_output_headers",
    "evhttp_request_get_uri",
    "evhttp_send_reply",
    "evhttp_set_allowed_methods",
    "evhttp_set_gencb",
    "evthread_set_condition_callbacks",
    "evthread_set_id_callback",
    "evthread_set_lock_callbacks",
    "evutil_closesocket",
    "evutil_inet_ntop",
    "evutil_make_listen_socket_reuseable",
    "evutil_make_socket_nonblocking",
    "evutil_parse_sockaddr_port",
    "evutil_socketpair",
];
const TYPES: &[&str] = &[
    "event",
    "event_base",
    "event_callback_fn",
    "evbuffer",
    "evbuffer_iovec",
    "bufferevent",
    "evconnlistener",
    "evhttp",
    "evhttp_request",
    "evhttp_connection",
    "evhttp_cmd_type",
    "evkeyvalq",
    "evkeyval",
    "evthread_lock_callbacks",
    "evthread_condition_callbacks",
    "ev_uint16_t",
    "evutil_socket_t",
];
const VARS: &[&str] = &[
    "EV_READ",
    "EV_WRITE",
    "EV_TIMEOUT",
    "EV_PERSIST",
    "EV_ET",
    "EV_CLEAR",
    "EV_SIGNAL",
    "EVLOOP_.*",
    "EVHTTP_REQ_.*",
    "LEV_OPT_.*",
    "BEV_.*",
    "EVTHREAD_.*",
    "EVENT_BASE_.*",
];

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let src = manifest.join("../../upstream/third-party/libevent");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    let dst = cmake::Config::new(&src)
        .profile("Release")
        .define("EVENT__DISABLE_OPENSSL", "ON")
        .define("EVENT__DISABLE_MBEDTLS", "ON")
        .define("EVENT__DISABLE_BENCHMARK", "ON")
        .define("EVENT__DISABLE_TESTS", "ON")
        .define("EVENT__DISABLE_REGRESS", "ON")
        .define("EVENT__DISABLE_SAMPLES", "ON")
        .define("EVENT__LIBRARY_TYPE", "STATIC")
        .build();
    println!("cargo:rustc-link-search=native={}/lib", dst.display());
    println!("cargo:rustc-link-search=native={}/lib64", dst.display());
    println!("cargo:rustc-link-lib=static=event");
    // Static libevent on Windows also needs these system libraries (not only ws2_32, which sibling sys
    // crates happen to emit).
    if env::var("CARGO_CFG_WINDOWS").is_ok() {
        for lib in ["ws2_32", "shell32", "advapi32", "iphlpapi"] {
            println!("cargo:rustc-link-lib={lib}");
        }
    }
    println!("cargo:rerun-if-changed={}", src.display());

    let include = dst.join("include");
    let wrapper = "#include <event2/event.h>\n#include <event2/buffer.h>\n\
        #include <event2/bufferevent.h>\n#include <event2/http.h>\n\
        #include <event2/keyvalq_struct.h>\n#include <event2/listener.h>\n\
        #include <event2/thread.h>\n#include <event2/util.h>\n";
    let mut b = bindgen::Builder::default()
        .header_contents("wrapper.h", wrapper)
        .clang_arg(format!("-I{}", include.display()))
        .clang_arg("-std=c11")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()));
    for f in FUNCTIONS {
        b = b.allowlist_function(f);
    }
    for t in TYPES {
        b = b.allowlist_type(t);
    }
    for v in VARS {
        b = b.allowlist_var(v);
    }
    b.generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
