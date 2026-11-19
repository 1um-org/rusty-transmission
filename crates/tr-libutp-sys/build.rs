//! Builds vendored libutp (C++17, C API) from `upstream/third-party/libutp` into OUT_DIR
//! with the sources and defines of upstream's CMake target (POSIX), and generates bindings.
use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../upstream/third-party/libutp");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());
    let windows = env::var("CARGO_CFG_WINDOWS").is_ok();

    let mut sources = vec![
        "utp_api.cpp",
        "utp_callbacks.cpp",
        "utp_hash.cpp",
        "utp_internal.cpp",
        "utp_packedsockaddr.cpp",
        "utp_utils.cpp",
    ];
    if windows {
        sources.push("libutp_inet_ntop.cpp");
    }

    // the platform define is written once: cc gets the macro, bindgen the matching -D flag
    let platform = if windows { "WIN32" } else { "POSIX" };
    let mut build = cc::Build::new();
    build
        .cpp(true)
        .std("c++17")
        .include(root.join("include/libutp"))
        .include(root.join("include"))
        .warnings(false);
    build.define(platform, None);
    if windows {
        build.define("_WINSOCK_DEPRECATED_NO_WARNINGS", None);
    }
    for s in &sources {
        build.file(root.join(s));
        println!("cargo:rerun-if-changed={}", root.join(s).display());
    }
    // C++ runtime is linked by cc (cpp(true) => libstdc++ / libc++).
    build.compile("utp");

    let header = root.join("include/libutp/utp.h");
    println!("cargo:rerun-if-changed={}", header.display());

    let mut b = bindgen::Builder::default()
        .header_contents("wrapper.h", &format!("#include \"{}\"\n", header.display()))
        .clang_arg(format!("-I{}", root.join("include").display()))
        .clang_arg(format!("-I{}", root.join("include/libutp").display()))
        .clang_arg(format!("-D{platform}"));
    for f in [
        "utp_init",
        "utp_destroy",
        "utp_set_callback",
        "utp_context_set_option",
        "utp_context_set_userdata",
        "utp_context_get_userdata",
        "utp_set_userdata",
        "utp_get_userdata",
        "utp_create_socket",
        "utp_connect",
        "utp_write",
        "utp_read_drained",
        "utp_close",
        "utp_getpeername",
        "utp_process_udp",
        "utp_check_timeouts",
        "utp_issue_deferred_acks",
    ] {
        b = b.allowlist_function(f);
    }
    b.allowlist_type("utp_context")
        .allowlist_type("utp_socket")
        .allowlist_type("utp_callback_arguments")
        .allowlist_type("utp_callback_t")
        .allowlist_var("UTP_.*")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
