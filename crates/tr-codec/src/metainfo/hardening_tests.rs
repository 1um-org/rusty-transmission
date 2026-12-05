use super::*;

fn tf(path: &str) -> TorrentFile {
    TorrentFile {
        path: path.into(),
        length: 1,
        begin_piece: 0,
        end_piece: 0,
    }
}

#[test]
fn webseed_cap_and_dedupe() {
    let mut t = TorrentMetainfo::default();
    assert!(t.add_webseed("http://a.example/x"));
    assert!(!t.add_webseed("http://a.example/x"));
    for i in 0..400 {
        t.add_webseed(&format!("http://h{i}.example/"));
    }
    assert_eq!(t.webseeds.len(), 256);
    let mut set = webseed::WebseedSet::default();
    let mut u = TorrentMetainfo::default();
    assert!(set.add(&mut u, "http://a.example/x"));
    assert!(!set.add(&mut u, "http://a.example/x"));
}

#[test]
fn sanitize_strips_leading_slash() {
    assert_eq!(sanitize_subpath("/etc/passwd", true), "etc/passwd");
    assert_eq!(sanitize_subpath("//a", true), "a");
    assert_eq!(sanitize_subpath("/../a", true), "_../a");
    assert_eq!(sanitize_subpath("/../a", false), "_../a");
    for raw in [
        "",
        "/",
        "///",
        "/\u{fffd}1",
        "/../a",
        "a/ ",
        " /a",
        " / ",
        "a/ /b",
    ] {
        for os_specific in [false, true] {
            let out = sanitize_subpath(raw, os_specific);
            assert!(!out.starts_with('/') && !out.ends_with('/'), "{raw:?}");
            assert!(!out.split('/').any(|p| matches!(p, "." | "..")), "{raw:?}");
            if os_specific {
                assert_eq!(sanitize_subpath(&out, os_specific), out, "{raw:?}");
            }
        }
    }
}

#[test]
fn case_folded_duplicates_rejected() {
    assert!(ensure_unique_paths(&[tf("Foo.txt"), tf("foo.txt")]).is_err());
    assert!(ensure_unique_paths(&[tf("a"), tf("b")]).is_ok());
}

#[test]
fn magnet_info_only_accepted_and_bad_info_rejected() {
    let m = b"d11:magnet-infod12:display-name1:x9:info_hash20:aaaaaaaaaaaaaaaaaaaaee";
    assert!(parse_torrent(m).is_ok_and(|t| t.info_dict_size == 0 && t.info_hash.is_some()));
    assert!(parse_torrent(b"d3:fooi1ee").is_err());
    assert!(parse_torrent(b"d4:infodee").is_err());
    let one = b"d4:infod6:lengthi1e4:name1:a12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaae";
    let mut dup = one.to_vec();
    dup.extend_from_slice(one.get(1..).unwrap_or_default());
    dup.push(b'e');
    assert!(parse_torrent(&dup).is_err());
}
