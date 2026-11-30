use super::krpc::{
    Dict, KrpcBody, KrpcNode, KrpcQuery, KrpcReply, KrpcWant, PARSE_NODES_LEN, PARSE_NODES6_LEN,
    PARSE_TOKEN_LEN, PARSE_VALUES_LEN, PARSE_VALUES6_LEN, add_cap, check_len, inv, tl,
};
use crate::bencode::BencValue;
use crate::{CodecError, CompactAddr, InfoHash};

pub(super) fn decode_query(dict: &Dict) -> Result<KrpcBody, CodecError> {
    let q = gb(dict, b"q")?;
    let a = gd(dict, b"a", "missing krpc a")?;
    let id = gid(a, b"id")?;
    Ok(KrpcBody::Query(match q {
        b"ping" => KrpcQuery::Ping(id),
        b"find_node" => KrpcQuery::FindNode {
            id,
            target: gid(a, b"target")?,
            want: get_want(a)?,
        },
        b"get_peers" => KrpcQuery::GetPeers {
            id,
            info_hash: InfoHash::from_bytes(gid(a, b"info_hash")?),
            want: get_want(a)?,
        },
        b"announce_peer" => {
            let p = a.get(b"port".as_slice()).and_then(BencValue::as_int);
            let port = u16::try_from(p.ok_or_else(|| inv("missing port"))?)
                .map_err(|_| inv("invalid port"))?;
            let implied_port = match a.get(b"implied_port".as_slice()) {
                Some(v) => v.as_int().ok_or_else(|| inv("invalid implied_port"))? != 0,
                None => false,
            };
            let token = gb(a, b"token")?.to_vec();
            check_len(&token, PARSE_TOKEN_LEN, "token")?;
            KrpcQuery::AnnouncePeer {
                id,
                info_hash: InfoHash::from_bytes(gid(a, b"info_hash")?),
                port,
                implied_port,
                token,
            }
        }
        _ => return Err(inv("unknown krpc q")),
    }))
}

pub(super) fn decode_reply(dict: &Dict) -> Result<KrpcBody, CodecError> {
    let r = gd(dict, b"r", "missing krpc r")?;
    let id = gid(r, b"id")?;
    let nodes = dec_nodes(r, b"nodes", false)?;
    let nodes6 = dec_nodes(r, b"nodes6", true)?;
    let token = match r.get(b"token".as_slice()) {
        Some(v) => {
            let b = v.as_bytes().ok_or_else(|| inv("token must be bytes"))?;
            if b.len() > PARSE_TOKEN_LEN {
                return Err(tl(PARSE_TOKEN_LEN));
            }
            Some(b.to_vec())
        }
        None => None,
    };
    let (mut values, mut v4, mut v6) = (Vec::new(), 0, 0);
    if let Some(v) = r.get(b"values".as_slice()) {
        for item in v.as_list().ok_or_else(|| inv("values must be list"))? {
            let b = item
                .as_bytes()
                .ok_or_else(|| inv("value item must be bytes"))?;
            match b.len() {
                6 => v4 = add_cap(v4, 6, PARSE_VALUES_LEN)?,
                18 => v6 = add_cap(v6, 18, PARSE_VALUES6_LEN)?,
                _ => return Err(inv("invalid krpc value length")),
            }
            values.push(dec_addr(b, b.len() == 18)?);
        }
    }
    Ok(KrpcBody::Reply(KrpcReply {
        id,
        nodes,
        nodes6,
        values,
        token,
    }))
}

pub(super) fn decode_error(dict: &Dict) -> Result<KrpcBody, CodecError> {
    let err = dict.get(b"e".as_slice()).and_then(BencValue::as_list);
    let [c, m] = err.ok_or_else(|| inv("missing krpc e"))? else {
        return Err(inv("krpc error len"));
    };
    let code = c.as_int().ok_or_else(|| inv("krpc error code"))?;
    let msg = m.as_bytes().ok_or_else(|| inv("krpc error msg"))?;
    Ok(KrpcBody::Error(
        code,
        String::from_utf8_lossy(msg).into_owned(),
    ))
}

fn dec_nodes(d: &Dict, k: &[u8], v6: bool) -> Result<Vec<KrpcNode>, CodecError> {
    let (s, max) = if v6 {
        (38, PARSE_NODES6_LEN)
    } else {
        (26, PARSE_NODES_LEN)
    };
    let Some(v) = d.get(k) else {
        return Ok(Vec::new());
    };
    let b = v.as_bytes().ok_or_else(|| inv("nodes must be bytes"))?;
    if b.len() > max {
        return Err(tl(max));
    }
    if !b.len().is_multiple_of(s) {
        return Err(inv("invalid nodes length"));
    }
    b.chunks_exact(s)
        .map(|c| {
            let (id_s, a) = c.split_at_checked(20).ok_or_else(|| inv("bad node"))?;
            Ok(KrpcNode {
                id: id_s.try_into().map_err(|_| inv("bad id"))?,
                addr: dec_addr(a, v6)?,
            })
        })
        .collect()
}

fn get_want(d: &Dict) -> Result<KrpcWant, CodecError> {
    let Some(v) = d.get(b"want".as_slice()) else {
        return Ok(KrpcWant::default());
    };
    let mut w = KrpcWant::default();
    for x in v.as_list().ok_or_else(|| inv("want must be list"))? {
        match x.as_bytes().ok_or_else(|| inv("want item"))? {
            b"n4" => w.v4 = true,
            b"n6" => w.v6 = true,
            _ => {}
        }
    }
    Ok(w)
}

fn dec_addr(b: &[u8], v6: bool) -> Result<CompactAddr, CodecError> {
    let a = if v6 {
        CompactAddr::decode_v6(b)?.pop().map(CompactAddr::V6)
    } else {
        CompactAddr::decode_v4(b)?.pop().map(CompactAddr::V4)
    };
    a.ok_or_else(|| inv("bad addr"))
}

pub(super) fn gb<'a>(d: &'a Dict, k: &[u8]) -> Result<&'a [u8], CodecError> {
    let b = d.get(k).and_then(BencValue::as_bytes);
    b.ok_or_else(|| inv("missing krpc bytes"))
}

fn gd<'a>(d: &'a Dict, k: &[u8], e: &str) -> Result<&'a Dict, CodecError> {
    d.get(k).and_then(BencValue::as_dict).ok_or_else(|| inv(e))
}

fn gid(d: &Dict, k: &[u8]) -> Result<[u8; 20], CodecError> {
    gb(d, k)?.try_into().map_err(|_| inv("krpc id len"))
}
