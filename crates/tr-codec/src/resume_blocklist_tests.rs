use std::error::Error;

use crate::IpAddr::{V4, V6};
use crate::bencode::{self, BencValue};
use crate::bitfield::Bitfield;
use crate::blocklist::*;
use crate::resume::*;
use crate::{CodecError, InfoHash, SocketAddr4, SocketAddr6, Style};

fn rng(first: crate::IpAddr, second: crate::IpAddr) -> Range {
    Range { first, second }
}

fn shp(f: &[u64], p: u32, b: u32) -> ResumeShape<'_> {
    ResumeShape {
        file_sizes: f,
        piece_count: p,
        block_count: b,
    }
}

fn mk_bf(n: usize, all: Option<bool>, bits: &[usize]) -> Bitfield {
    let mut bf = Bitfield::new(n);
    match all {
        Some(true) => bf.set_has_all(),
        Some(false) => bf.set_has_none(),
        None => bits.iter().for_each(|&i| bf.set(i, true)),
    }
    bf
}

fn set_b(buf: &mut [u8], idx: usize, val: u8) {
    if let Some(s) = buf.get_mut(idx) {
        *s = val;
    }
}

fn patch_key(v: &mut BencValue, k: &[u8], ren: Option<&[u8]>, val: BencValue) -> bool {
    let Some(d) = v.as_dict_mut() else {
        return false;
    };
    if d.remove(k).is_some() {
        d.insert(ren.unwrap_or(k).to_vec(), val);
        return true;
    }
    d.values_mut().any(|c| patch_key(c, k, ren, val.clone()))
}

#[test]
fn blocklist_v3_roundtrip_and_rejects() -> Result<(), Box<dyn Error>> {
    let r4 = rng(V4([1, 2, 3, 4]), V4([1, 2, 3, 10]));
    let r6 = rng(V6([0x20; 16]), V6([0x30; 16]));
    let bin = encode_v3(&[r4, r6]);
    assert_eq!((bin.len(), bin.get(..29)), (109, Some(BIN_V3_PREFIX)));
    assert_eq!(parse_v3(&bin)?, vec![r4, r6]);
    assert_eq!(encode_v3(&[]), BIN_V3_PREFIX);
    assert!(parse_v3(BIN_V3_PREFIX)?.is_empty());

    let mut dirty = encode_v3(&[r6]);
    for i in [1, 2, 3, 21, 22, 23] {
        assert_eq!(bin.get(29 + i), Some(&0));
        set_b(&mut dirty, 29 + i, 0xAA);
    }
    assert_eq!(parse_v3(&dirty)?, vec![r6]);

    let (mut bf, mut bh, mut bl) = (dirty, BIN_V3_PREFIX.to_vec(), BIN_V3_PREFIX.to_vec());
    set_b(&mut bf, 29, 2);
    set_b(&mut bh, 28, b'x');
    bl.push(0);
    let short = bh.get(..28).ok_or("s")?;
    assert!(matches!(parse_v3(short), Err(CodecError::Truncated(_))));
    for b in [&bh, &bl, &bf] {
        assert!(matches!(parse_v3(b), Err(CodecError::Invalid(_))));
    }
    Ok(())
}

#[test]
fn blocklist_text_parsers_and_merge() {
    let v6 = |x| [0x20, 0x01, 0x0d, 0xb8, x, x, x, x, x, x, x, x, x, x, x, x];
    let v6r = Some(rng(V6(v6(0)), V6(v6(0xff))));
    let pg6 = "IPv6 example:2001:db8::-2001:db8:ffff:ffff:ffff:ffff:ffff:ffff";
    assert_eq!(parse_text_line(pg6), v6r);
    assert_eq!(parse_text_line("2001:db8::/32"), v6r);
    for (line, a, b) in [
        ("comment:1.2.3.4-1.2.3.10", [1, 2, 3, 4], [1, 2, 3, 10]),
        ("10.0.0.1 - 10.0.0.5 , 0 , d", [10, 0, 0, 1], [10, 0, 0, 5]),
        ("10.5.6.7/8", [10, 0, 0, 0], [10, 255, 255, 255]),
        ("1.2.3.4/0", [0, 0, 0, 0], [255, 255, 255, 255]),
        ("10.5.6.7/32", [10, 5, 6, 7], [10, 5, 6, 7]),
        ("swap:10.0.0.9-10.0.0.1", [10, 0, 0, 1], [10, 0, 0, 9]),
    ] {
        assert_eq!(parse_text_line(line), Some(rng(V4(a), V4(b))), "{line}");
    }
    let bad = " |# c|10.0.0.1/33|2001:db8::/129|10.0.0.1|mix:1.2.3.4-::1|lz:01.2.3.4-1.2.3.5";
    assert!(bad.split('|').all(|s| parse_text_line(s.trim()).is_none()));
    let r = |a, b| rng(V4([10, 0, 0, a]), V4([10, 0, 0, b]));
    let mut rs = vec![r(6, 8), r(3, 5), r(1, 4)];
    merge_ranges(&mut rs);
    assert_eq!(rs, vec![r(1, 5), r(6, 8)]);
    let parsed = parse_text("a:10.0.0.1-10.0.0.5\nb:10.0.0.6-10.0.0.8\n2001:db8::/32\nbad\n");
    assert_eq!(parsed.len(), 3);
    let lk = |d| lookup(&parsed, V4([10, 0, 0, d]));
    assert!([1, 4, 5, 6, 8].into_iter().all(lk) && ![0, 9].into_iter().any(lk));
    let out6 = V6([0x20, 0x01, 0x0d, 0xb9, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]);
    assert!(lookup(&parsed, V6(v6(0))) && !lookup(&parsed, out6));
}

#[test]
fn resume_roundtrip_tr4_and_tr5() -> Result<(), Box<dyn Error>> {
    let shape = shp(&[1024, 2048], 8, 16);
    let sl = |bps, u, g| SpeedLimitResume {
        speed_bps: Some(bps),
        use_speed_limit: Some(u),
        use_global_speed_limit: Some(g),
    };
    let ip6 = [0x20, 0x01, 0x0d, 0xb8, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1];
    let p4 = ResumePeer4 {
        addr: SocketAddr4 {
            ip: [127, 0, 0, 1],
            port: 51413,
        },
        flags: 3,
    };
    let p6 = ResumePeer6 {
        addr: SocketAddr6 {
            ip: ip6,
            port: 6881,
        },
        flags: 7,
    };
    let mut d = ResumeData {
        downloaded: Some(123),
        ..Default::default()
    };
    (d.uploaded, d.corrupt, d.paused) = (Some(456), Some(12), Some(true));
    (d.bandwidth_priority, d.max_peers) = (Some(1), Some(80));
    (d.pieces, d.blocks) = (
        Some(mk_bf(8, None, &[0, 5])),
        Some(mk_bf(16, None, &[1, 10])),
    );
    (d.mtimes, d.dnd, d.file_priorities) = (vec![100, 200], vec![false, true], vec![-1, 1]);
    (d.download_dir, d.incomplete_dir) = (Some("/dl".into()), Some("/inc".into()));
    (d.name, d.group) = (Some("  ubuntu \t ".into()), Some("linux".into()));
    (d.labels, d.filenames) = (vec!["iso".into()], vec!["a.iso".into(), "b.txt".into()]);
    (d.added_date, d.done_date, d.activity_date) = (Some(10), Some(20), Some(30));
    (d.seconds_downloading, d.seconds_seeding) = (Some(300), Some(900));
    (d.sequential_download, d.sequential_download_from_piece) = (Some(true), Some(2));
    (d.speed_limit_up, d.speed_limit_down) =
        (Some(sl(50, true, false)), Some(sl(200, false, true)));
    d.ratio_limit = Some(RatioLimitResume {
        ratio_limit: Some(2.5),
        ratio_mode: Some(1),
    });
    d.idle_limit = Some(IdleLimitResume {
        idle_limit: Some(30),
        idle_mode: Some(2),
    });
    (d.peers_v4, d.peers_v6) = (vec![p4], vec![p6]);

    let (b4, b5) = (encode(&d, Style::Tr4), encode(&d, Style::Tr5));
    let doc4 = bencode::decode(&b4, bencode::MAX_DEPTH_DEFAULT)?;
    assert!(doc4.get(b"peers2-6").is_some() && doc4.get(b"activity-date").is_some());
    assert!(doc4.get(b"speed-limit-up").is_some());
    let (d4, d5) = (decode(&b4, Some(shape))?, decode(&b5, Some(shape))?);
    assert_eq!(d4, d5);
    (d.name, d.fields_loaded) = (Some("ubuntu".into()), d4.fields_loaded);
    assert_eq!(d4, d);
    assert_ne!(d4.fields_loaded & fields::SPEEDLIMIT, 0);

    for (pa, ba) in [(false, true), (true, false)] {
        let t = ResumeData {
            pieces: Some(mk_bf(8, Some(pa), &[])),
            blocks: Some(mk_bf(16, Some(ba), &[])),
            ..Default::default()
        };
        for st in [Style::Tr4, Style::Tr5] {
            let dec = decode(&encode(&t, st), Some(shape))?;
            assert_eq!(
                (dec.pieces, dec.blocks),
                (t.pieces.clone(), t.blocks.clone())
            );
        }
    }
    Ok(())
}

#[test]
fn resume_zero_length_realignment() -> Result<(), Box<dyn Error>> {
    let shape = shp(&[0, 100, 0, 200], 4, 8);
    let dec_m = |fs: &[&str], dnd: &[bool], fp: &[i8], mt: &[i64], st| {
        let f = fs.iter().map(|&s| s.into()).collect();
        let (d, p, m) = (dnd.into(), fp.into(), mt.into());
        let r = ResumeData {
            filenames: f,
            dnd: d,
            file_priorities: p,
            mtimes: m,
            ..Default::default()
        };
        decode(&encode(&r, st), Some(shape))
    };
    let dec = dec_m(
        &["a.bin", "b.bin"],
        &[true, false],
        &[1, -1],
        &[111, 222],
        Style::Tr4,
    )?;
    assert_eq!(dec.filenames, vec!["", "a.bin", "", "b.bin"]);
    assert_eq!(dec.dnd, vec![false, true, false, false]);
    assert_eq!(
        (dec.file_priorities, dec.mtimes),
        (vec![0, 1, 0, -1], vec![0, 111, 0, 222])
    );
    let db = dec_m(
        &["a", "b", "c"],
        &[true, false, true],
        &[1, 0, -1],
        &[1, 2, 3],
        Style::Tr5,
    )?;
    assert!(db.filenames.is_empty() && db.dnd.is_empty() && db.file_priorities.is_empty());
    assert_eq!(db.mtimes, vec![1, 2, 3, 0]);
    let dup = dec_m(&["x", "dup.bin", "y", "dup.bin"], &[], &[], &[], Style::Tr4)?;
    assert!(dup.filenames.is_empty());
    Ok(())
}

#[test]
fn resume_corrupt_guards_and_legacy() -> Result<(), Box<dyn Error>> {
    let shape = shp(&[100], 4, 16);
    let inv = |r: Result<ResumeData, CodecError>| matches!(r, Err(CodecError::Invalid(_)));
    let rl = Some(RatioLimitResume {
        ratio_limit: Some(1.5),
        ratio_mode: Some(1),
    });
    let b = Some(mk_bf(16, None, &[0]));
    let base = ResumeData {
        mtimes: vec![10],
        blocks: b,
        max_peers: Some(50),
        bandwidth_priority: Some(1),
        ratio_limit: rl,
        ..Default::default()
    };
    let doc = bencode::decode(&encode(&base, Style::Tr4), bencode::MAX_DEPTH_DEFAULT)?;
    let pd = |k, ren, val| {
        let mut d = doc.clone();
        patch_key(&mut d, k, ren, val);
        decode(&bencode::encode(&d), Some(shape))
    };
    let (tc, ren) = (
        |xs| BencValue::List(vec![BencValue::List(xs)]),
        Some(b"time-checked".as_slice()),
    );
    let _ = pd(b"mtimes", ren, tc(vec![]))?;
    assert!(inv(pd(
        b"mtimes",
        ren,
        tc(vec![BencValue::Int(i64::MAX), BencValue::Int(1)])
    )));
    for r in [None, Some(b"bitfield".as_slice())] {
        assert!(inv(pd(b"blocks", r, BencValue::Bytes(vec![0xff; 5]))));
    }
    let mut dn = doc;
    for (k, v) in [
        (b"max-peers".as_slice(), -1),
        (b"bandwidth-priority", 99),
        (b"ratio-mode", 9),
    ] {
        patch_key(&mut dn, k, None, BencValue::Int(v));
    }
    let d = decode(&bencode::encode(&dn), Some(shape))?;
    let rm = d.ratio_limit.and_then(|r| r.ratio_mode);
    assert_eq!((d.max_peers, d.bandwidth_priority, rm), (None, None, None));

    let p = ResumeData {
        paused: Some(true),
        ..Default::default()
    };
    let dp = decode_fields(&encode(&p, Style::Tr4), Some(shape), fields::RUN)?;
    assert_eq!((dp.paused, dp.blocks), (Some(true), None));
    assert!(inv(decode(b"i42e", None)));
    let h = InfoHash::from_bytes([0xab; 20]);
    assert_eq!(
        resume_filename(&h),
        "abababababababababababababababababababab.resume"
    );
    assert_eq!(
        legacy_resume_filename("iso", &h),
        "iso.abababababababab.resume"
    );
    Ok(())
}
