// UNS-19: transmission-create parses its options through the safe getopt path (owned args, no raw optarg pointers).
use std::process::Command;

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

#[test]
fn uns19_create_options_reach_the_metainfo() {
    let base = std::env::temp_dir().join(format!("uns19-create-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let dir = base.join("data");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("f.bin"), vec![7u8; 4096]).unwrap();
    let out = base.join("out.torrent");
    let st = Command::new(env!("CARGO_BIN_EXE_transmission-create"))
        .args([
            "-o",
            out.to_str().unwrap(),
            "-c",
            "cmt",
            "-t",
            "http://t.invalid/a",
            "-s",
            "256",
            "-p",
            "-r",
            "src",
            "-w",
            "http://w.invalid/",
            dir.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(
        st.status.code(),
        Some(0),
        "stderr {}",
        String::from_utf8_lossy(&st.stderr)
    );
    let t = std::fs::read(&out).unwrap();
    assert!(contains(&t, b"7:comment3:cmt"));
    assert!(contains(&t, b"6:source3:src"));
    assert!(contains(&t, b"12:piece lengthi262144e"));
    assert!(contains(&t, b"7:privatei1e"));
    assert!(contains(&t, b"http://t.invalid/a"));
    assert!(contains(&t, b"http://w.invalid/"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn uns19_create_unknown_option_exits_1() {
    let st = Command::new(env!("CARGO_BIN_EXE_transmission-create"))
        .arg("--no-such-option")
        .output()
        .unwrap();
    assert_eq!(st.status.code(), Some(1));
}
