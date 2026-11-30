use crate::bencode::{self, BencValue};
use crate::crypto::{Xoshiro256, sha1_digest, sha256_digest};
use crate::metainfo::magnet::get_metadata_piece;
use crate::metainfo::{
    AnnounceList, MagnetMetainfo, MakemetaInput, MetadataDownload, TorrentMetainfo,
    default_piece_size, is_legal_piece_size, is_subpath_sanitized, makemeta,
    mime_type_for_filename, parse_magnet, parse_torrent, sanitize_subpath,
};
use crate::wire::{MAX_METADATA_SIZE, METADATA_PIECE_SIZE};
use crate::{CodecError, InfoHash, InfoHashV2};

fn err_str(e: CodecError) -> String {
    e.to_string()
}
fn parse(b: &[u8]) -> Result<TorrentMetainfo, String> {
    parse_torrent(b).map_err(err_str)
}
fn mag(s: &str) -> Result<MagnetMetainfo, String> {
    parse_magnet(s).map_err(err_str)
}
fn bv(s: &[u8]) -> BencValue {
    BencValue::Bytes(s.to_vec())
}
fn bdict<const N: usize>(entries: [(&[u8], BencValue); N]) -> BencValue {
    BencValue::Dict(entries.into_iter().map(|(k, v)| (k.to_vec(), v)).collect())
}
fn single_raw(length: i64, piece_len: i64, pieces: &[u8]) -> Vec<u8> {
    let info = bdict([
        (b"length", BencValue::Int(length)),
        (b"name", bv(b"item.bin")),
        (b"piece length", BencValue::Int(piece_len)),
        (b"pieces", bv(pieces)),
    ]);
    bencode::encode(&bdict([(b"info", info)]))
}

#[test]
fn torrent_decode_bucket_and_errors() -> Result<(), String> {
    const BEFORE: &[u8] = b"d4:infod5:filesld6:lengthi1e4:pathl";
    const AFTER: &[u8] = b"eee4:name3:foo12:piece lengthi16384e6:pieces20:01234567890123456789ee";
    for mid in ["5:a.txt", "0:5:a.txt", "7:a/a.txt", "1:.5:a.txt"] {
        assert!(parse_torrent(&[BEFORE, mid.as_bytes(), AFTER].concat()).is_ok());
    }
    for mid in ["5:a.txt1:.", "2:..5:a.txt", "5:a.txt2:.."] {
        assert!(parse_torrent(&[BEFORE, mid.as_bytes(), AFTER].concat()).is_ok());
    }
    assert!(parse_torrent(&[BEFORE, b"0:0:", AFTER].concat()).is_err());
    for bad in [b"dhe".as_slice(), b"d10:short", b""] {
        assert!(parse_torrent(bad).is_err());
    }
    assert!(parse_torrent(b"d10:longer than 10 characterse").is_err());
    let dup_p = b"d4:infod6:lengthi10e4:name1:a12:piece lengthi16384e\
        6:pieces20:012345678901234567896:pieces20:01234567890123456789ee";
    assert!(matches!(
        parse_torrent(dup_p),
        Err(CodecError::Invalid(ref m)) if m.contains("invalid duplicate 'pieces'")
    ));
    assert!(matches!(
        parse_torrent(&single_raw(10, 16_384, &[0u8; 19])),
        Err(CodecError::Invalid(ref m)) if m.contains("invalid 'pieces' size")
    ));
    for (len, n_bytes) in [(20_000, 20), (10, 40)] {
        assert!(matches!(
            parse_torrent(&single_raw(len, 16_384, &vec![0u8; n_bytes])),
            Err(CodecError::Invalid(ref m)) if m.contains("'pieces' and torrent size mismatch")
        ));
    }
    let dup_f = b"d4:infod5:filesld6:lengthi1e4:pathl5:a.txteed6:lengthi2e\
        4:pathl5:a.txteee4:name3:foo12:piece lengthi16384e6:pieces20:01234567890123456789ee";
    assert!(matches!(parse_torrent(dup_f), Err(CodecError::Invalid(_))));

    let info = bdict([
        (b"length", BencValue::Int(10)),
        (b"name", bv(b"item.bin")),
        (b"piece length", BencValue::Int(16_384)),
        (b"pieces", bv(&[0xaa; 20])),
        (b"private", BencValue::Int(1)),
        (b"source", bv(b"SRC")),
    ]);
    let bl = |s: &[u8]| BencValue::List(vec![bv(s)]);
    let ws_d = bdict([
        (b"info", info.clone()),
        (b"url-list", bv(b"https://c.ex/a")),
    ]);
    assert_eq!(
        parse(&bencode::encode(&ws_d))?.webseeds,
        vec!["https://c.ex/a"]
    );

    let (t0, t1) = (
        bl(b"https://t0.ex.com/announce"),
        bl(b"udp://t1.ex.com:6969/announce"),
    );
    let tiers = BencValue::List(vec![t0, t1]);
    let raw = bencode::encode(&bdict([
        (b"announce", bv(b"https://t0.ex.com/announce")),
        (b"announce-list", tiers),
        (b"comment", bv(b"hello")),
        (b"created by", bv(b"tr-test")),
        (b"creation date", BencValue::Int(1_700_000_000)),
        (b"httpseeds", bl(b"https://hs1.ex.com/s")),
        (b"info", info),
        (b"url-list", bl(b"https://ws1.ex.com/")),
    ]));
    let tm = parse(&raw)?;
    let (off, sz) = (tm.info_dict_offset, tm.info_dict_size);
    let s = raw.get(off..off + sz).ok_or("span")?;
    assert_eq!(tm.info_hash, Some(InfoHash::from_bytes(sha1_digest(s))));
    assert_eq!(tm.info_hash_v2, Some(InfoHashV2(sha256_digest(s))));
    assert_eq!(
        tm.webseeds,
        vec!["https://hs1.ex.com/s", "https://ws1.ex.com/"]
    );
    let es = tm.announce_list.entries();
    let (Some(e0), Some(e1)) = (es.first(), es.get(1)) else {
        return Err("tiers".into());
    };
    assert!(e0.tier == 0 && e0.scrape.as_deref() == Some("https://t0.ex.com/scrape"));
    assert!(e1.tier == 1 && e1.scrape.as_deref() == Some("udp://t1.ex.com:6969/scrape"));
    assert!(&tm.comment == "hello" && &tm.creator == "tr-test" && &tm.source == "SRC");
    assert!(tm.is_private && tm.date_created == 1_700_000_000);
    let (mut rng, mut buf) = (Xoshiro256::from_seed(0x5eed_cafe_0001), vec![0u8; 512]);
    for _ in 0..2000 {
        if let Some(sl) = buf.get_mut(..(rng.next_u64() % 512) as usize) {
            rng.fill_bytes(sl);
            let _ = parse_torrent(sl);
        }
    }
    Ok(())
}

#[test]
fn subpath_sanitization_and_mime() -> Result<(), String> {
    assert!(!is_subpath_sanitized(".", true) && !is_subpath_sanitized("..", true));
    for ok in ["foo.", " foo ", "COM1", "hell:o.txt", ".foo", "com99.txt"] {
        assert!(is_subpath_sanitized(ok, true), "os_specific=true {ok}");
    }
    for bad in ["foo.", " foo ", "COM1", "hell:o.txt"] {
        assert!(!is_subpath_sanitized(bad, false), "os_specific=false {bad}");
    }
    assert!(is_subpath_sanitized(".foo", false) && is_subpath_sanitized("com99.txt", false));
    assert_eq!(sanitize_subpath("COM1", false), "_COM1");
    assert_eq!(mime_type_for_filename("dir/MOVIE.MKV"), "video/x-matroska");
    assert_eq!(mime_type_for_filename("plain"), "application/octet-stream");

    let bad_utf8 = b"d4:infod5:filesld6:lengthi1e4:pathl9:bad\xff.nameeee\
        4:name3:foo12:piece lengthi16384e6:pieces20:01234567890123456789ee";
    let utf8_ov = b"d4:infod5:filesld6:lengthi1e4:pathl9:bad\xff.namee10:path.utf-8l\
        8:good.txteee4:name3:foo12:piece lengthi16384e6:pieces20:01234567890123456789ee";
    for (raw, exp) in [
        (bad_utf8.as_slice(), "foo/bad\u{FFFD}.name"),
        (utf8_ov, "foo/good.txt"),
    ] {
        assert_eq!(parse(raw)?.files.first().map(|f| &*f.path), Some(exp));
    }
    Ok(())
}

#[test]
fn makemeta_builder_roundtrip() -> Result<(), String> {
    assert!(is_legal_piece_size(16_384) && is_legal_piece_size(32_768));
    assert!(!is_legal_piece_size(8_192) && !is_legal_piece_size(20_000));
    assert!(is_legal_piece_size(default_piece_size(100 * 1024 * 1024)));

    let mut single_tr = AnnounceList::new();
    single_tr.add("https://t.ex.com/announce", 0);
    let ws = vec!["https://ws.ex.com/solo.bin".to_owned()];
    let mut input = MakemetaInput {
        name: "solo.bin",
        files: &[("solo.bin", 1024)],
        piece_size: 16_384,
        piece_hashes: &[[0x11; 20]],
        announce_list: Some(&single_tr),
        webseeds: &ws,
        comment: "note",
        source: "SRC",
        now_unix: 1_700_000_123,
        created_by: "tr-mk",
        ..MakemetaInput::default()
    };
    let b_pub = makemeta(&input).map_err(err_str)?;
    let tm_pub = parse(&b_pub)?;
    assert_eq!((&*tm_pub.name, tm_pub.total_size), ("solo.bin", 1024));
    assert_eq!((&*tm_pub.comment, &*tm_pub.source), ("note", "SRC"));
    assert!(&tm_pub.creator == "tr-mk" && tm_pub.date_created == 1_700_000_123);
    assert_eq!(tm_pub.webseeds, ws);
    let dec_s = bencode::decode(&b_pub, 32).map_err(err_str)?;
    assert!(dec_s.get(b"announce").is_some() && dec_s.get(b"announce-list").is_none());

    (input.is_private, input.anonymize) = (true, true);
    let tm_priv = parse(&makemeta(&input).map_err(err_str)?)?;
    assert_ne!(tm_pub.info_hash, tm_priv.info_hash);
    assert!(tm_priv.is_private && tm_priv.creator.is_empty() && tm_priv.date_created == 0);

    let mut multi_tr = AnnounceList::new();
    multi_tr.add("https://t0.ex.com/announce", 0);
    multi_tr.add("udp://t1.ex.com:6969/announce", 1);
    let multi_in = MakemetaInput {
        name: "pkg",
        files: &[("pkg/sub/a.txt", 10_000), ("pkg/b.txt", 10_000)],
        piece_size: 16_384,
        piece_hashes: &[[0x22; 20], [0x33; 20]],
        announce_list: Some(&multi_tr),
        ..MakemetaInput::default()
    };
    let b_multi = makemeta(&multi_in).map_err(err_str)?;
    let tm_multi = parse(&b_multi)?;
    fn fpath(tm: &TorrentMetainfo, i: usize) -> Option<&str> {
        tm.files.get(i).map(|f| f.path.as_str())
    }
    assert_eq!(fpath(&tm_multi, 0), Some("pkg/sub/a.txt"));
    assert_eq!(fpath(&tm_multi, 1), Some("pkg/b.txt"));
    let dec_m = bencode::decode(&b_multi, 32).map_err(err_str)?;
    assert!(dec_m.get(b"announce").is_some() && dec_m.get(b"announce-list").is_some());
    Ok(())
}

#[test]
fn magnet_uri_and_bep9_metadata() -> Result<(), String> {
    let hex = "d2354010a3ca4ade5b7427bb093a62a3899ff381";
    let uri = format!(
        "magnet:?xt=urn:btih:{hex}&dn=My%20File&&junk=1&=2\
        &tr=https%3A%2F%2Ft.ex.com%2Fannounce&ws=https%3A%2F%2Fws.ex.com%2Ff"
    );
    let m = mag(&uri)?;
    assert_eq!(m.info_hash.map(|h| h.to_hex()), Some(hex.to_owned()));
    assert_eq!(m.name, "My File");
    assert_eq!(m.webseeds, vec!["https://ws.ex.com/f"]);
    assert_eq!(mag(&m.to_magnet().ok_or("no magnet")?)?, m);

    let ih_hex = |s| mag(s).map(|x| x.info_hash.map(|h| h.to_hex()));
    let b32 = "magnet:?xt=urn:btih:2I2UAEFDZJFN4W3UE65QSOTCUOEZ744B";
    assert_eq!(ih_hex(b32)?, Some(hex.into()));
    assert_eq!(ih_hex(hex)?, Some(hex.into()));
    assert!(mag(&format!("magnet:?xt=urn:btih:\u{00ff}{}", "A".repeat(30))).is_err());

    let v2_hex = "ab".repeat(32);
    let m_v2 = mag(&format!("magnet:?xt=urn:btmh:1220{v2_hex}"))?;
    assert!(m_v2.info_hash.is_none());
    assert_eq!(m_v2.info_hash_v2.map(|h| h.to_hex()), Some(v2_hex));

    let (mut rng, mut buf) = (Xoshiro256::from_seed(0x9e37_79b9_0002), vec![0u8; 96]);
    for _ in 0..2000 {
        if let Some(s) = buf.get_mut(..1 + (rng.next_u64() % 95) as usize) {
            rng.fill_bytes(s);
            assert!(parse_magnet(&String::from_utf8_lossy(s)).is_err());
        }
    }
    let max = MAX_METADATA_SIZE;
    assert!(MetadataDownload::new(0).is_err());
    let too_big = MetadataDownload::new(max + 1);
    assert!(matches!(too_big, Err(CodecError::TooLarge { max: m }) if m == max));
    let big_raw = single_raw(1000 * 16_384, 16_384, &vec![0x55; 1000 * 20]);
    let big_tm = parse(&big_raw)?;
    let ih = big_tm.info_hash.ok_or("missing info_hash")?;
    let p0 = get_metadata_piece(&big_raw, &big_tm, 0).ok_or("p0")?;
    let p1 = get_metadata_piece(&big_raw, &big_tm, 1).ok_or("p1")?;
    assert!(p0.len() == METADATA_PIECE_SIZE && get_metadata_piece(&big_raw, &big_tm, 2).is_none());

    let mut dl = MetadataDownload::new(big_tm.info_dict_size).map_err(err_str)?;
    let reqs = (
        dl.next_request(10),
        dl.next_request(10),
        dl.next_request(10),
    );
    assert_eq!(reqs, (Some(0), Some(1), None));
    assert_eq!((dl.next_request(13), dl.next_request(14)), (None, Some(0)));
    assert!(dl.set_metadata_piece(0, &[0u8; 3]).is_err());
    assert!(!dl.set_metadata_piece(0, p0).map_err(err_str)?);
    assert!(!dl.set_metadata_piece(0, p0).map_err(err_str)?);
    assert!(dl.set_metadata_piece(1, p1).map_err(err_str)? && dl.is_complete());
    let zero = InfoHash::from_bytes([0u8; 20]);
    assert!(dl.finalize_torrent(&zero, &m).is_err());
    let (fin_bytes, fin_tm) = dl.finalize_torrent(&ih, &m).map_err(err_str)?;
    assert_eq!(fin_tm.info_hash, Some(ih));
    assert_eq!(fin_tm.webseeds, m.webseeds);
    assert_eq!(parse(&fin_bytes)?.info_hash, Some(ih));
    Ok(())
}
