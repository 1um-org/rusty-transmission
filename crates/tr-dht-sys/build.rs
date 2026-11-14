//! Builds vendored `dht.c` from `upstream/third-party/dht` into OUT_DIR (C11, as upstream's
//! CMake target) and generates bindings. The embedding program must provide
//! `dht_hash`, `dht_random_bytes`, `dht_sendto`, `dht_blacklisted` (and `dht_gettimeofday` on
//! Windows/MSVC); this crate implements none of them.
use std::env;
use std::path::PathBuf;

fn main() {
    let manifest = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.join("../../upstream/third-party/dht");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    let src = root.join("dht.c");
    let header = root.join("dht.h");
    println!("cargo:rerun-if-changed={}", src.display());
    println!("cargo:rerun-if-changed={}", header.display());

    cc::Build::new()
        .std("c11")
        .include(&root)
        .file(&src)
        .warnings(false)
        .compile("dht");

    let mut b = bindgen::Builder::default()
        // dht.h relies on the includer for these (tr-dht.cc includes them first).
        .header_contents(
            "wrapper.h",
            &format!(
                "#include <stdio.h>\n#include <time.h>\n#include <sys/types.h>\n#include <sys/socket.h>\n#include <netinet/in.h>\n#include \"{}\"\n",
                header.display()
            ),
        )
        .clang_arg(format!("-I{}", root.display()))
        .clang_arg("-std=c11");
    for f in [
        "dht_init",
        "dht_uninit",
        "dht_periodic",
        "dht_ping_node",
        "dht_search",
        "dht_nodes",
        "dht_get_nodes",
        // Callbacks the embedder implements; declared so Rust can define them with a checked signature.
        "dht_hash",
        "dht_random_bytes",
        "dht_sendto",
        "dht_blacklisted",
    ] {
        b = b.allowlist_function(f);
    }
    b.allowlist_type("dht_callback_t")
        .allowlist_var("DHT_EVENT_.*")
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .generate()
        .expect("bindgen failed")
        .write_to_file(out.join("bindings.rs"))
        .expect("cannot write bindings.rs");
}
