// RW-31d phase 1: the cfg that marks the old evhttp server build. RW-31d phase 2 removes the cfg emit (W22 then runs).
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rustc-check-cfg=cfg(rw31d_evhttp)");
    println!("cargo:rustc-cfg=rw31d_evhttp");
}
