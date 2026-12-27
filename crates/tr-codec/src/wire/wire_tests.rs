use super::bt_msg::{self, BLOCK_SIZE, BtMsg};
use super::{handshake_frame::*, ltep::*, *};
use crate::bencode::{
    self,
    BencValue::{self, Bytes as B, Dict as D},
};
use crate::*;

fn bdict(p: &[(&[u8], BencValue)]) -> Vec<u8> {
    bencode::encode(&D(p.iter().map(|(k, v)| (k.to_vec(), v.clone())).collect()))
}
fn err(s: &str) -> CodecError {
    CodecError::Invalid(s.into())
}
fn tl(max: usize) -> CodecError {
    CodecError::TooLarge { max }
}
fn rt(msg: BtMsg<'_>) -> Result<Vec<u8>, CodecError> {
    let mut b = Vec::new();
    bt_msg::encode(&msg, &mut b)?;
    assert_eq!(bt_msg::decode_frame(&b, None)?, Some((msg, b.len())));
    Ok(b)
}
fn p4(ip: [u8; 4], port: u16, flags: u8) -> PexPeer4 {
    PexPeer4 {
        addr: SocketAddr4 { ip, port },
        flags,
    }
}
fn p6(ip: [u8; 16], port: u16, flags: u8) -> PexPeer6 {
    PexPeer6 {
        addr: SocketAddr6 { ip, port },
        flags,
    }
}
fn md(piece: u32, total_size: usize, data: &[u8]) -> UtMetadata<'_> {
    UtMetadata::Data {
        piece,
        total_size,
        data,
    }
}
fn sub(b: &[u8], n: usize) -> Result<&[u8], CodecError> {
    b.get(..n).ok_or_else(|| err("sub"))
}
fn trunc<T>(r: Result<T, CodecError>) -> bool {
    matches!(r, Err(CodecError::Truncated(_)))
}

#[test]
#[expect(
    clippy::too_many_lines,
    reason = "one scenario test covers peer-wire and LTEP codecs"
)]
fn bt_and_ltep_codecs() -> Result<(), CodecError> {
    {
        use BtMsgId::*;
        let v = bt_msg::validate_len;
        let m = u32::try_from(MAX_LTEP_FRAME_LEN).map_err(|_| err("cap"))?;
        for (id, ok, bad) in [
            (Choke, 1, 2),
            (Unchoke, 1, 2),
            (Interested, 1, 2),
            (NotInterested, 1, 2),
            (FextHaveAll, 1, 2),
            (FextHaveNone, 1, 2),
            (Have, 5, 4),
            (FextSuggest, 5, 6),
            (FextAllowedFast, 5, 4),
            (Request, 13, 12),
            (Cancel, 13, 14),
            (FextReject, 13, 12),
            (DhtPort, 3, 2),
        ] {
            v(id, ok, None)?;
            assert!(v(id, bad, None).is_err());
        }
        v(Bitfield, 3, Some(10))?;
        assert!(v(Bitfield, 2, Some(10)).is_err() && v(Bitfield, 0, None).is_err());
        assert!(v(Bitfield, 99, None).is_ok() && v(Piece, 8, None).is_err());
        assert!(v(Piece, 9, None).is_ok() && v(Piece, 16_393, None).is_ok());
        assert_eq!(v(Piece, 16_394, None), Err(tl(BLOCK_SIZE)));
        assert!(v(Ltep, 1, None).is_err() && v(Ltep, 2, None).is_ok() && v(Ltep, m, None).is_ok());
        assert_eq!(v(Ltep, m + 1, None), Err(tl(MAX_LTEP_FRAME_LEN)));
        assert!(
            [10u8, 12, 18, 21]
                .into_iter()
                .all(|r| BtMsgId::try_from(r).is_err())
        );
    }
    {
        use BtMsg::*;
        for m in [
            KeepAlive,
            Choke,
            Unchoke,
            Interested,
            NotInterested,
            FextHaveAll,
            FextHaveNone,
            Have(7),
            DhtPort(6881),
            FextSuggest(9),
            FextAllowedFast(11),
            Bitfield(&[0xaa, 0x80]),
            Ltep {
                ext_id: 3,
                payload: b"de",
            },
            Request {
                index: 1,
                offset: 2,
                length: 16_384,
            },
            Cancel {
                index: 1,
                offset: 2,
                length: 3,
            },
            FextReject {
                index: 4,
                offset: 0,
                length: 512,
            },
        ] {
            rt(m)?;
        }
        let pb = rt(Piece {
            index: 3,
            offset: 4096,
            block: b"hello",
        })?;
        let cut = sub(&pb, pb.len().saturating_sub(1))?;
        for p in [b"".as_slice(), &[0, 0, 0], &[0, 0, 0, 5], cut] {
            assert_eq!(bt_msg::decode_frame(p, None)?, None);
        }
        let Some((Piece { block, .. }, _)) = bt_msg::decode_frame(&pb, None)? else {
            return Err(err("piece"));
        };
        assert!(core::ptr::eq(block.as_ptr(), pb.get(13).ok_or(err("13"))?));
    }
    let mut hs = LtepHandshake {
        encrypt_preferred: Some(true),
        metadata_size: Some(123),
        listen_port: Some(51413),
        reqq: Some(2000),
        client_version: Some("Transmission 4.1.4".into()),
        upload_only: Some(false),
        ..Default::default()
    };
    let tail = "1:pi51413e4:reqqi2000e11:upload_onlyi0e1:v18:Transmission 4.1.4e";
    let mid = "1:md11:ut_metadatai3e6:ut_pexi1ee13:metadata_sizei123e";
    let (h0, h1) = (hs.encode(false, false)?, hs.encode(false, true)?);
    assert_eq!(h0, format!("d1:ei1e{tail}").as_bytes());
    assert_eq!(h1, format!("d1:ei1e1:md6:ut_pexi1ee{tail}").as_bytes());
    let full = hs.encode(true, true)?;
    assert_eq!(full, format!("d1:ei1e{mid}{tail}").as_bytes());
    let d = LtepHandshake::decode(&full)?;
    assert!(d.extensions.ut_pex == Some(1) && d.extensions.ut_metadata == Some(3));
    assert!(d.metadata_size == Some(123) && d.listen_port == Some(51413) && d.reqq == Some(2000));
    (hs.ipv4, hs.ipv6, hs.yourip) = (Some([1; 4]), Some([0x20; 16]), Some(IpAddr::V4([5; 4])));
    let di = LtepHandshake::decode(&hs.encode(true, false)?)?;
    assert_eq!((di.ipv4, di.ipv6, di.yourip), (hs.ipv4, hs.ipv6, hs.yourip));
    for s in [
        "d1:md6:ut_pexi256eee",
        "d1:md11:ut_metadatai-1eee",
        "d13:metadata_sizei0ee",
    ] {
        assert!(LtepHandshake::decode(s.as_bytes()).is_err());
    }
    let ov = format!(
        "d13:metadata_sizei{}ee",
        MAX_METADATA_SIZE.saturating_add(1)
    );
    assert!(LtepHandshake::decode(ov.as_bytes()) == Err(tl(MAX_METADATA_SIZE)));
    let pex = UtPex {
        added: (0u8..55)
            .map(|i| p4([10, 0, 0, i], 6881 + u16::from(i), i))
            .collect(),
        dropped: vec![p4([1; 4], 80, 0).addr],
        added6: (0u8..55)
            .map(|i| p6([i; 16], 7000 + u16::from(i), i))
            .collect(),
        dropped6: vec![p6([2; 16], 81, 0).addr],
    };
    let q = UtPex::decode(&pex.encode())?;
    assert_eq!((q.added.len(), q.added6.len()), (50, 50));
    assert!(q.dropped.is_empty() && q.dropped6.is_empty());
    let raw4: Vec<u8> = (0u8..55).flat_map(|i| [10, 0, 1, i, 0x1a, 0xe1]).collect();
    let p2 = vec![1, 2, 3, 4, 0, 80, 5, 6, 7, 8, 0, 81];
    let r55 = bdict(&[(b"added", B(raw4)), (b"added.f", B(vec![3; 55]))]);
    assert_eq!(UtPex::decode(&r55)?.added.len(), 50);
    let mis = bdict(&[(b"added", B(p2.clone())), (b"added.f", B(vec![0x0f]))]);
    assert!(UtPex::decode(&mis)?.added.iter().all(|p| p.flags == 0));
    let a6_raw = [vec![7; 16], vec![0, 99, 1, 2, 3, 4, 5]].concat();
    let pd = UtPex::decode(&bdict(&[
        (b"added", B([p2, vec![9, 9, 9]].concat())),
        (b"added.f", B(vec![1, 3])),
        (b"added6", B(a6_raw)),
        (b"added6.f", B(vec![7])),
    ]))?;
    assert_eq!((pd.added.len(), pd.added6.len()), (2, 1));
    assert_eq!(pd.added.get(1).map(|p| p.flags), Some(3));
    assert_eq!(pd.added6.first().map(|p| p.flags), Some(7));
    for m in [
        UtMetadata::Request { piece: 2 },
        UtMetadata::Reject { piece: 2 },
    ] {
        let mut b = Vec::new();
        m.encode(&mut b)?;
        assert_eq!(UtMetadata::decode(&b)?, m);
        b.push(0x99);
        assert!(matches!(
            UtMetadata::decode(&b),
            Err(CodecError::TrailingBytes { count: 1 })
        ));
    }
    let mut dbuf = Vec::new();
    md(1, 20_000, b"meta-block").encode(&mut dbuf)?;
    let Ok(UtMetadata::Data {
        piece,
        total_size,
        data,
    }) = UtMetadata::decode(&dbuf)
    else {
        return Err(err("data"));
    };
    assert!(piece == 1 && total_size == 20_000 && data == b"meta-block");
    let dptr = dbuf.get(dbuf.len().saturating_sub(10)).ok_or(err("ptr"))?;
    assert!(core::ptr::eq(data.as_ptr(), dptr));
    for (p, t) in [(0, 0), (0, -1), (0, 33_554_433), (1, 16_384)] {
        let s = format!("d8:msg_typei1e5:piecei{p}e10:total_sizei{t}eex");
        assert!(UtMetadata::decode(s.as_bytes()).is_err());
    }
    assert!(UtMetadata::decode(b"d8:msg_typei0e5:piecei-1ee").is_err());
    let ov_dec = b"d8:msg_typei1e5:piecei4294967295e10:total_sizei33554432eex";
    assert!(UtMetadata::decode(ov_dec).is_err());
    assert!(
        md(u32::MAX, MAX_METADATA_SIZE, b"x")
            .encode(&mut dbuf)
            .is_err()
    );
    Ok(())
}

#[test]
fn handshake_and_mse_codecs() -> Result<(), CodecError> {
    use EncryptionMode::*;
    let ih = InfoHash::from_bytes([0xab; 20]);
    let pid = PeerId::from_bytes(*b"-TR4140-000000000000");
    let nh = encode_bt_handshake(BtHandshakeFlags::for_dht(false), &ih, &pid);
    assert_eq!(nh.get(..20), Some(BT_PROTOCOL_HEADER.as_slice()));
    assert_eq!((nh.get(25), nh.get(27)), (Some(&0x10), Some(&0x04)));
    let f = BtHandshakeFlags::for_dht(true);
    let mut hb = encode_bt_handshake(f, &ih, &pid);
    assert_eq!((hb.get(25), hb.get(27)), (Some(&0x10), Some(&0x05)));
    let dec = decode_bt_handshake(&hb)?;
    assert_eq!((dec.flags, dec.info_hash, dec.peer_id), (f, ih, pid));
    assert_eq!(decode_bt_handshake_prefix(sub(&hb, 48)?)?, (f, ih));
    assert!(trunc(decode_bt_handshake_prefix(sub(&hb, 47)?)));
    assert!(trunc(decode_bt_handshake(sub(&hb, 67)?)));
    *hb.get_mut(0).ok_or(err("hb"))? = b'X';
    assert!(matches!(
        decode_bt_handshake_prefix(&hb),
        Err(CodecError::Invalid(_))
    ));
    let (rc4, pl) = (CRYPTO_PROVIDE_RC4, CRYPTO_PROVIDE_PLAINTEXT);
    let (req, pref, clr) = (EncryptionRequired, EncryptionPreferred, ClearPreferred);
    assert_eq!(crypto_provide(clr), pl | rc4);
    assert!(crypto_provide(pref) == rc4 && crypto_provide(req) == rc4);
    let (cs, vcs) = (crypto_select, validate_crypto_select);
    assert_eq!((cs(req, 3)?, cs(pref, 3)?, cs(pref, 1)?), (2, 2, 1));
    assert_eq!((cs(clr, 3)?, cs(clr, 2)?), (1, 2));
    assert!(cs(req, 1).is_err() && cs(pref, 0).is_err() && cs(clr, 0).is_err());
    assert_eq!((vcs(3, 1)?, vcs(3, 2)?), (1, 2));
    for (a, b) in [(3, 0), (3, 3), (3, 4), (2, 1)] {
        assert!(vcs(a, b).is_err());
    }
    let sec = [0x33u8; 96];
    assert_ne!(req1_hash(&sec), req2_hash(&ih));
    assert!(recover_req2_hash(&req3_xor_hash(&sec, &ih), &sec) == req2_hash(&ih));
    let (pm, im) = (MSE_MAX_PAD_LEN, MSE_MAX_IA_LEN);
    assert_eq!((validate_pad_len(pm)?, validate_ia_len(im)?), (512, 4096));
    assert!(validate_pad_len(513) == Err(tl(pm)) && validate_pad_len(65_546) == Err(tl(pm)));
    assert_eq!(validate_ia_len(4097), Err(tl(im)));
    let (mut s3, mut s4) = (Vec::new(), Vec::new());
    encode_mse_step3_payload(3, &[0xaa; 10], b"init-ia", &mut s3)?;
    assert_eq!(s3.get(..8), Some(MSE_VC.as_slice()));
    let (c3, ia3, n3) = decode_mse_step3_payload(&s3)?;
    assert!(c3 == 3 && ia3 == b"init-ia" && n3 == s3.len());
    encode_mse_step4_payload(2, &[0xbb; 7], &mut s4)?;
    assert_eq!(decode_mse_step4_payload(&s4)?, (2, s4.len()));
    *s3.get_mut(7).ok_or(err("s3"))? = 1;
    *s4.get_mut(0).ok_or(err("s4"))? = 1;
    assert!(decode_mse_step3_payload(&s3).is_err() && decode_mse_step4_payload(&s4).is_err());
    Ok(())
}
