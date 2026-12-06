use std::collections::BTreeMap;

use super::krpc_decode::{decode_error, decode_query, decode_reply, gb};
use crate::bencode::{self, BencValue, MAX_DEPTH_TRACKER, MAX_NODES_NETWORK, encode};
use crate::{CodecError, CompactAddr, InfoHash};

pub const PARSE_TID_LEN: usize = 16;
pub const PARSE_TOKEN_LEN: usize = 128;
pub const PARSE_NODES_LEN: usize = 26 * 16;
pub const PARSE_NODES6_LEN: usize = 38 * 16;
pub const PARSE_VALUES_LEN: usize = 2048;
pub const PARSE_VALUES6_LEN: usize = 2048;
pub(super) type Dict = BTreeMap<Vec<u8>, BencValue>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KrpcWant {
    pub v4: bool,
    pub v6: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KrpcNode {
    pub id: [u8; 20],
    pub addr: CompactAddr,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KrpcQuery {
    Ping([u8; 20]),
    FindNode {
        id: [u8; 20],
        target: [u8; 20],
        want: KrpcWant,
    },
    GetPeers {
        id: [u8; 20],
        info_hash: InfoHash,
        want: KrpcWant,
    },
    AnnouncePeer {
        id: [u8; 20],
        info_hash: InfoHash,
        port: u16,
        implied_port: bool,
        token: Vec<u8>,
    },
}
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct KrpcReply {
    pub id: [u8; 20],
    pub nodes: Vec<KrpcNode>,
    pub nodes6: Vec<KrpcNode>,
    pub values: Vec<CompactAddr>,
    pub token: Option<Vec<u8>>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KrpcBody {
    Query(KrpcQuery),
    Reply(KrpcReply),
    Error(i64, String),
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KrpcMessage {
    pub tid: Vec<u8>,
    pub body: KrpcBody,
}

impl KrpcMessage {
    pub fn encode(&self) -> Result<Vec<u8>, CodecError> {
        check_len(&self.tid, PARSE_TID_LEN, "tid")?;
        let mut root = Dict::new();
        ins_b(&mut root, b"t", &self.tid);
        match &self.body {
            KrpcBody::Query(q) => {
                let mut a = Dict::new();
                let qn: &[u8] = match q {
                    KrpcQuery::Ping(id) => {
                        ins_b(&mut a, b"id", id);
                        b"ping"
                    }
                    KrpcQuery::FindNode { id, target, want } => {
                        ins_b(&mut a, b"id", id);
                        ins_b(&mut a, b"target", target);
                        put_want(*want, &mut a);
                        b"find_node"
                    }
                    KrpcQuery::GetPeers {
                        id,
                        info_hash,
                        want,
                    } => {
                        ins_b(&mut a, b"id", id);
                        ins_b(&mut a, b"info_hash", info_hash.as_bytes());
                        put_want(*want, &mut a);
                        b"get_peers"
                    }
                    KrpcQuery::AnnouncePeer {
                        id,
                        info_hash,
                        port,
                        implied_port,
                        token,
                    } => {
                        check_len(token, PARSE_TOKEN_LEN, "token")?;
                        ins_b(&mut a, b"id", id);
                        ins_b(&mut a, b"info_hash", info_hash.as_bytes());
                        ins_i(&mut a, b"port", i64::from(*port));
                        ins_b(&mut a, b"token", token);
                        implied_port.then(|| ins_i(&mut a, b"implied_port", 1));
                        b"announce_peer"
                    }
                };
                ins_b(&mut root, b"y", b"q");
                ins_b(&mut root, b"q", qn);
                ins_d(&mut root, b"a", a);
            }
            KrpcBody::Reply(r) => {
                let mut d = Dict::new();
                ins_b(&mut d, b"id", &r.id);
                put_nodes(&mut d, b"nodes", &r.nodes, false)?;
                put_nodes(&mut d, b"nodes6", &r.nodes6, true)?;
                let (mut vals, mut v4, mut v6) = (Vec::new(), 0, 0);
                for &addr in &r.values {
                    match addr {
                        CompactAddr::V4(_) => v4 = add_cap(v4, 6, PARSE_VALUES_LEN)?,
                        CompactAddr::V6(_) => v6 = add_cap(v6, 18, PARSE_VALUES6_LEN)?,
                    }
                    vals.push(BencValue::Bytes(enc_addr(addr)));
                }
                if !vals.is_empty() {
                    d.insert(b"values".to_vec(), BencValue::List(vals));
                }
                if let Some(tok) = &r.token {
                    check_len(tok, PARSE_TOKEN_LEN, "token")?;
                    ins_b(&mut d, b"token", tok);
                }
                ins_b(&mut root, b"y", b"r");
                ins_d(&mut root, b"r", d);
            }
            KrpcBody::Error(code, msg) => {
                ins_b(&mut root, b"y", b"e");
                let l = vec![BencValue::Int(*code), bv(msg.as_bytes())];
                root.insert(b"e".to_vec(), BencValue::List(l));
            }
        }
        Ok(encode(&BencValue::Dict(root)))
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, CodecError> {
        let val = bencode::decode_budget(bytes, MAX_DEPTH_TRACKER, MAX_NODES_NETWORK)?;
        let dict = val.as_dict().ok_or_else(|| inv("krpc root must be dict"))?;
        let tid = gb(dict, b"t")?;
        check_len(tid, PARSE_TID_LEN, "tid")?;
        let tid = tid.to_vec();
        let body = match gb(dict, b"y")? {
            b"q" => decode_query(dict)?,
            b"r" => decode_reply(dict)?,
            b"e" => decode_error(dict)?,
            _ => return Err(inv("unknown krpc y")),
        };
        Ok(Self { tid, body })
    }
}

fn put_nodes(d: &mut Dict, k: &[u8], ns: &[KrpcNode], v6: bool) -> Result<(), CodecError> {
    let (s, max) = if v6 {
        (38, PARSE_NODES6_LEN)
    } else {
        (26, PARSE_NODES_LEN)
    };
    let cap = ns
        .len()
        .checked_mul(s)
        .filter(|&c| c <= max)
        .ok_or(tl(max))?;
    if cap == 0 {
        return Ok(());
    }
    let mut b = Vec::with_capacity(cap);
    for n in ns {
        if matches!(n.addr, CompactAddr::V6(_)) != v6 {
            return Err(inv("nodes family mismatch"));
        }
        b.extend_from_slice(&n.id);
        b.extend_from_slice(&enc_addr(n.addr));
    }
    ins_b(d, k, &b);
    Ok(())
}
fn put_want(w: KrpcWant, d: &mut Dict) {
    let mut l = Vec::with_capacity(2);
    w.v4.then(|| l.push(bv(b"n4")));
    w.v6.then(|| l.push(bv(b"n6")));
    if !l.is_empty() {
        d.insert(b"want".to_vec(), BencValue::List(l));
    }
}
fn enc_addr(a: CompactAddr) -> Vec<u8> {
    match a {
        CompactAddr::V4(s) => CompactAddr::encode_v4(&[s]),
        CompactAddr::V6(s) => CompactAddr::encode_v6(&[s]),
    }
}
pub(super) fn tl(max: usize) -> CodecError {
    CodecError::TooLarge { max }
}
pub(super) fn inv(msg: impl Into<String>) -> CodecError {
    CodecError::Invalid(msg.into())
}
pub(super) fn bv(b: &[u8]) -> BencValue {
    BencValue::Bytes(b.to_vec())
}
pub(super) fn ins_b(d: &mut Dict, k: &[u8], v: &[u8]) {
    d.insert(k.to_vec(), bv(v));
}
pub(super) fn ins_i(d: &mut Dict, k: &[u8], v: i64) {
    d.insert(k.to_vec(), BencValue::Int(v));
}
pub(super) fn ins_d(d: &mut Dict, k: &[u8], v: Dict) {
    d.insert(k.to_vec(), BencValue::Dict(v));
}
pub(super) fn check_len(b: &[u8], max: usize, name: &str) -> Result<(), CodecError> {
    if b.is_empty() {
        return Err(inv(format!("empty {name}")));
    }
    (b.len() <= max).then_some(()).ok_or(tl(max))
}
pub(super) fn add_cap(tot: usize, step: usize, max: usize) -> Result<usize, CodecError> {
    tot.checked_add(step).filter(|&n| n <= max).ok_or(tl(max))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn krpc_rejects_over_network_node_budget() {
        let mut payload = Vec::with_capacity(65_600 * 3 + 80);
        payload.extend_from_slice(b"d1:ad2:id20:01234567890123456789e1:q4:ping1:t2:aa1:xl");
        for _ in 0..65_600 {
            payload.extend_from_slice(b"i1e");
        }
        payload.extend_from_slice(b"e1:y1:qe");
        assert_eq!(
            KrpcMessage::decode(&payload),
            Err(CodecError::TooLarge {
                max: MAX_NODES_NETWORK
            })
        );
    }
}
