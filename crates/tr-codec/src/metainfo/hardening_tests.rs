use super::*;

fn tf(path: &str) -> TorrentFile {
    TorrentFile {
        path: path.into(),
        length: 1,
        begin_piece: 0,
        end_piece: 0,
        is_pad: false,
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
    assert!(matches!(
        parse_torrent(&dup),
        Err(CodecError::Invalid(ref msg)) if msg.contains("duplicate 'info' key")
    ));
    let mut dup_no_pieces = one.to_vec();
    dup_no_pieces.extend_from_slice(b"4:infod4:name1:bee");
    assert!(matches!(
        parse_torrent(&dup_no_pieces),
        Err(CodecError::Invalid(ref msg)) if msg.contains("duplicate 'info' key")
    ));
}

#[test]
fn top_level_piece_length_and_magnet_info_cannot_override_info() {
    let valid =
        b"d4:infod6:lengthi1e4:name1:a12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaaee";
    let expected_hash = parse_torrent(valid).ok().and_then(|t| t.info_hash);
    assert!(expected_hash.is_some());

    // Top-level `piece length` after `info` must NOT override `info["piece length"]`.
    let with_top_pl = b"d4:infod6:lengthi1e4:name1:a12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaae12:piece lengthi65536ee";
    let parsed_pl = parse_torrent(with_top_pl);
    assert!(parsed_pl.as_ref().is_ok_and(|t| t.piece_size == 16_384));

    // `magnet-info.info_hash` after `info` must NOT spoof the SHA-1 `info_hash`.
    let spoofed = b"d4:infod6:lengthi1e4:name1:a12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaae11:magnet-infod9:info_hash20:bbbbbbbbbbbbbbbbbbbbee";
    let parsed_spoof = parse_torrent(spoofed);
    assert!(
        parsed_spoof
            .as_ref()
            .is_ok_and(|t| { t.info_dict_size > 0 && t.info_hash == expected_hash })
    );
}

#[test]
fn non_canonical_utf8_path_and_name_do_not_concatenate() {
    let raw = b"d4:infod5:filesld6:lengthi1e10:path.utf-8l3:dir5:a.txte4:pathl3:dir5:a.txteed6:lengthi1e4:pathl3:old5:b.txte4:pathl3:new5:b.txteee10:name.utf-84:root4:name3:bad12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaaee";
    let parsed = parse_torrent(raw);
    assert!(parsed.is_ok(), "{parsed:?}");
    if let Ok(t) = parsed {
        assert_eq!(t.name, "root");
        let paths: Vec<&str> = t.files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["root/dir/a.txt", "root/new/b.txt"]);
    }
}

#[test]
fn sanitize_collapses_empty_segments_and_blocks_double_slash_alias() {
    assert_eq!(sanitize_subpath("a//b///c", true), "a/b/c");
    assert_eq!(sanitize_subpath("a/ /b", false), "a/b");
    assert!(!is_subpath_sanitized("a//b", true));
    assert!(ensure_unique_paths(&[tf("a//b"), tf("a/b")]).is_err());

    let alias = b"d4:infod5:filesld6:lengthi1e4:pathl4:a//beed6:lengthi1e4:pathl1:a1:beee4:name3:foo12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaaee";
    assert!(parse_torrent(alias).is_err());
}

#[test]
fn bep47_pad_files_allow_duplicate_paths_and_mark_is_pad() {
    let hybrid = b"d4:infod5:filesld6:lengthi16388e4:pathl5:a.mp4eed4:attr1:p6:lengthi16380e4:pathl4:.pad5:16380eed6:lengthi4e4:pathl5:b.txt\
        eed4:attr2:ph6:lengthi16380e4:pathl4:.pad5:16380eee4:name3:pkg12:piece lengthi16384e6:pieces60:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaee";
    let parsed = parse_torrent(hybrid);
    assert!(parsed.is_ok(), "{parsed:?}");
    if let Ok(t) = parsed {
        assert_eq!(t.files.len(), 4);
        let flags: Vec<bool> = t.files.iter().map(|f| f.is_pad).collect();
        assert_eq!(flags, [false, true, false, true]);
        assert_eq!(t.primary_mime_type(), "video/mp4");
    }

    // Identical `.pad` paths WITHOUT `attr` containing `'p'` must still be rejected.
    let fake_pad = b"d4:infod5:filesld4:attr1:h6:lengthi1e4:pathl4:.pad1:1eed6:lengthi1e4:pathl4:.pad1:1eee4:name3:pkg12:piece lengthi16384e6:pieces20:aaaaaaaaaaaaaaaaaaaaee";
    assert!(parse_torrent(fake_pad).is_err());
}

#[test]
fn magnet_preserves_btmh_percent_xt_indexed_hash_and_uppercase() {
    let v1 = "d2354010a3ca4ade5b7427bb093a62a3899ff381";
    let v2 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let uri = format!(
        "MAGNET:?xt.1=URN%3ABTIH%3A{v1}&xt.2=Urn%3ABtmh%3A1220{v2}\
         &dn=Test&tr=HTTPS%3A%2F%2Ftracker.example.com%2Fannounce\
         &ws.1=HTTP%3A%2F%2Fws.example.com%2Ffile#frag"
    );
    let parsed = parse_magnet(&uri);
    assert!(parsed.is_ok(), "{parsed:?}");
    if let Ok(mm) = parsed {
        assert_eq!(mm.info_hash.map(|h| h.to_hex()).as_deref(), Some(v1));
        assert_eq!(mm.info_hash_v2.map(|h| h.to_hex()).as_deref(), Some(v2));
        assert_eq!(mm.name, "Test");
        assert_eq!(mm.announce_list.len(), 1);
        assert_eq!(mm.webseeds, ["HTTP://ws.example.com/file#frag"]);
        let round = mm.to_magnet();
        assert!(
            round
                .as_deref()
                .is_some_and(|s| s.contains("xt=urn:btmh:1220"))
        );
        if let Some(s) = round {
            assert_eq!(parse_magnet(&s).ok(), Some(mm));
        }
    }

    // V2-only magnet preserves literal `#` in `dn` and roundtrips `btmh` instead of `None`.
    let v2_only = format!("magnet:?xt=urn:btmh:1220{v2}&dn=OnlyV2#tail");
    let parsed_v2 = parse_magnet(&v2_only);
    assert!(parsed_v2.is_ok(), "{parsed_v2:?}");
    if let Ok(mm2) = parsed_v2 {
        assert!(mm2.info_hash.is_none());
        assert_eq!(mm2.name, "OnlyV2#tail");
        let formatted = mm2.to_magnet();
        let want = format!("magnet:?xt=urn:btmh:1220{v2}&dn=OnlyV2%23tail");
        assert_eq!(formatted.as_deref(), Some(want.as_str()));
        assert_eq!(parse_magnet(&want).ok(), Some(mm2));
    }
}

#[test]
fn magnet_unencoded_hash_in_dn_preserves_following_params() {
    let v1 = "d2354010a3ca4ade5b7427bb093a62a3899ff381";
    let uri = format!(
        "magnet:?dn=Track #1&xt=urn:btih:{v1}&tr=https%3A%2F%2Ftracker.example.com%2Fannounce"
    );
    let parsed = parse_magnet(&uri);
    assert!(parsed.is_ok(), "{parsed:?}");
    if let Ok(mm) = parsed {
        assert_eq!(mm.name, "Track #1");
        assert_eq!(mm.info_hash.map(|h| h.to_hex()).as_deref(), Some(v1));
        assert_eq!(mm.announce_list.len(), 1);
    }
}
