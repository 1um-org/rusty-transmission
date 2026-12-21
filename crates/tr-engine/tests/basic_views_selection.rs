#![forbid(unsafe_code)]
//! Live wire rates, lazy `torrent-get` fields and piece selection, observed via a fake peer.

#[path = "timing_transfer_a/common.rs"]
mod common;
#[path = "../src/seams/temp_root.rs"]
mod temp_root;

use std::collections::BTreeSet;
use std::time::{Duration, Instant};

use common::{Env, TestResult, add, field, obj, path_value, pattern, shutdown, wait_field};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, encode_bt_handshake};
use tr_codec::{InfoHash, PeerId, json::Value, metainfo::parse_torrent};
use tr_engine::{Engine, EngineHandle, TorrentGetFormat, TorrentGetIds, TorrentGetReq};

/// `(piece, offset, length)` of one request frame.
type Req = (u32, u32, u32);

const PIECE: u32 = 32 * 1024;
const WAIT: u64 = 10;
const SEQ: [&str; 2] = ["sequential_download", "sequential_download_from_piece"];
const LAZY: &str = "peers tracker_stats eta recheck_progress desired_available is_finished is_stalled metadata_percent_complete peer_limit";

fn ints(values: &[i64]) -> Value {
    Value::Array(values.iter().map(|v| (*v).into()).collect())
}

fn at<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or(&Value::Null)
}

fn pos(v: &Value) -> bool {
    v.as_f64() > Some(0.0) || v.as_array().is_some_and(|a| !a.is_empty())
}

/// Engine on a known port plus one torrent of `files` x `pieces` pieces; returns the dial target.
async fn setup(
    label: &str,
    (files, pieces): (u8, usize),
    extra: Vec<(&str, Value)>,
) -> TestResult<(Env, Engine, (u16, InfoHash), Vec<u8>)> {
    let env = Env::new(label)?;
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let port = listener.local_addr()?.port();
    drop(listener);
    let engine = env
        .start(&format!(r#","peer_port":{port},"bind_address_ipv6":"::1""#))
        .await?;
    let names: Vec<String> = (0..files).map(|i| format!("f{i}.bin")).collect();
    let payload: Vec<(&str, Vec<u8>)> = (0..files)
        .zip(&names)
        .map(|(i, n)| (n.as_str(), pattern(pieces * PIECE as usize, i)))
        .collect();
    let path = env.torrent(label, &payload, PIECE, &[], &[])?;
    let hash = parse_torrent(&std::fs::read(&path)?)?
        .info_hash
        .ok_or("no info hash")?;
    let data: Vec<u8> = payload.iter().flat_map(|(_, d)| d.clone()).collect();
    env.write(&env.root, "payload.bin", &data)?; // reference copy, outside the download dir
    let mut args = vec![("filename", path_value(&path))];
    args.extend(extra);
    add(&engine.handle(), args).await?;
    Ok((env, engine, (port, hash), data))
}

async fn row(handle: &EngineHandle, fields: &[&str]) -> TestResult<Value> {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: fields.iter().map(|f| (*f).to_owned()).collect(),
        format: TorrentGetFormat::Object,
    };
    let rows = handle.torrent_get(req).await?.torrents;
    rows.as_array()
        .and_then(|r| r.first())
        .cloned()
        .ok_or_else(|| "no torrent row".into())
}

fn blocks(reqs: &[Req]) -> usize {
    let set: BTreeSet<_> = reqs.iter().map(|r| (r.0, r.1)).collect();
    set.len()
}

fn order(reqs: &[Req]) -> Vec<u32> {
    let mut out: Vec<u32> = Vec::new();
    for &(piece, ..) in reqs {
        if !out.contains(&piece) {
            out.push(piece);
        }
    }
    out
}

/// A remote peer that answers requests on demand.
struct Peer(TcpStream, Vec<u8>, Vec<u8>); // stream, receive buffer, payload

impl Peer {
    /// Dials (retrying while the engine still starts the torrent), advertises `have`
    /// and unchokes. `None` means every piece (and unchoked).
    async fn open(to: (u16, InfoHash), data: Vec<u8>, have: Option<&[u32]>) -> TestResult<Self> {
        let (port, hash) = to;
        let end = Instant::now() + Duration::from_secs(WAIT);
        // One IP per peer: the full peer dials over IPv4, the partial, choked one over IPv6.
        let id = PeerId([have.map_or(7, |h| h.len() as u8); 20]);
        let shake = encode_bt_handshake(BtHandshakeFlags::default(), &hash, &id);
        let stream = loop {
            let mut stream = if have.is_none() {
                TcpStream::connect(("127.0.0.1", port)).await?
            } else {
                TcpStream::connect(("::1", port)).await?
            };
            stream.write_all(&shake).await?;
            match stream.read_exact(&mut [0u8; 68]).await {
                Ok(_) => break stream,
                Err(_) if Instant::now() < end => sleep(Duration::from_millis(50)).await,
                Err(error) => return Err(error.into()),
            }
        };
        let mut peer = Self(stream, Vec::new(), data);
        // Only real piece bits are set: spare bits in the last byte must stay zero.
        let count = peer.2.len().div_ceil(PIECE as usize);
        let mut bits = vec![0u8; count.div_ceil(8)];
        for piece in (0..count as u32).filter(|p| have.is_none_or(|h| h.contains(p))) {
            if let Some(byte) = bits.get_mut(piece as usize / 8) {
                *byte |= 0x80 >> (piece % 8);
            }
        }
        peer.send(&BtMsg::Bitfield(&bits)).await?;
        if have.is_none() {
            peer.send(&BtMsg::Unchoke).await?;
        }
        Ok(peer)
    }

    async fn send(&mut self, msg: &BtMsg<'_>) -> TestResult {
        let mut out = Vec::new();
        encode(msg, &mut out)?;
        Ok(self.0.write_all(&out).await?)
    }

    /// Reads requests until `want` distinct blocks were asked for; answers them when `serve`.
    async fn pump(&mut self, serve: bool, want: usize) -> TestResult<Vec<Req>> {
        let end = Instant::now() + Duration::from_secs(WAIT);
        let (mut seen, pieces) = (Vec::new(), self.2.len().div_ceil(PIECE as usize));
        while blocks(&seen) < want {
            while let Some((msg, used)) = decode_frame(&self.1, Some(pieces))? {
                let req = match msg {
                    BtMsg::Request {
                        index,
                        offset,
                        length,
                    } => Some((index, offset, length)),
                    _ => None,
                };
                self.1.drain(..used);
                let Some((index, offset, length)) = req else {
                    continue;
                };
                seen.push((index, offset, length));
                let start = index as usize * PIECE as usize + offset as usize;
                let block = self
                    .2
                    .get(start..start + length as usize)
                    .ok_or("request outside payload")?
                    .to_vec();
                if serve {
                    self.send(&BtMsg::Piece {
                        index,
                        offset,
                        block: &block,
                    })
                    .await?;
                }
            }
            if Instant::now() >= end {
                return Err(format!("timed out after {} requests", seen.len()).into());
            }
            let mut chunk = [0u8; 4096];
            if let Ok(read) = timeout(Duration::from_millis(100), self.0.read(&mut chunk)).await {
                match read? {
                    0 => return Err("engine closed the peer connection".into()),
                    n => self.1.extend_from_slice(chunk.get(..n).unwrap_or_default()),
                }
            }
        }
        Ok(seen)
    }
}

#[tokio::test(flavor = "current_thread")]
async fn live_rates_and_lazy_torrent_get_fields() -> TestResult {
    let (_env, engine, to, data) = setup("rates", (1, 8), vec![]).await?;
    let handle = engine.handle();
    assert!(row(&handle, &["name"]).await?.get("peers").is_none());
    let before = field(&handle, "activity_date").await?.as_i64().unwrap_or(0);
    let mut peer = Peer::open(to, data, None).await?;
    peer.pump(true, 6).await?;
    wait_field(&handle, "rate_download", WAIT, pos).await?;
    let end = Instant::now() + Duration::from_secs(WAIT);
    while !pos(at(&handle.session_stats().await?, "download_speed")) {
        assert!(Instant::now() < end, "session download_speed stayed 0");
        sleep(Duration::from_millis(25)).await;
    }
    let now = field(&handle, "activity_date").await?.as_i64().unwrap_or(0);
    assert!(now > 0 && now >= before, "activity_date {before} -> {now}");
    wait_field(&handle, "peers", WAIT, pos).await?;
    let fields = row(&handle, &LAZY.split(' ').collect::<Vec<_>>()).await?;
    assert!(LAZY.split(' ').all(|k| fields.get(k).is_some()), "{fields}");
    assert_eq!(at(&fields, "is_finished"), &Value::Bool(false));
    assert_eq!(at(&fields, "metadata_percent_complete").as_f64(), Some(1.0));
    assert!(pos(at(&fields, "peer_limit")) && at(&fields, "tracker_stats").is_array());
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn file_priorities_order_requests_and_unwanted_file_is_skipped() -> TestResult {
    let (_env, engine, to, data) = setup("prio", (4, 1), vec![]).await?;
    let handle = engine.handle();
    let edit = obj([
        ("ids", ints(&[1])),
        ("priority_low", ints(&[0])),
        ("priority_high", ints(&[2])),
        ("files_unwanted", ints(&[3])),
    ]);
    handle.torrent_set(edit).await?;
    assert_eq!(field(&handle, "priorities").await?, ints(&[-1, 0, 1, 0]));
    let mut peer = Peer::open(to, data, None).await?;
    let reqs = peer.pump(true, 6).await?;
    assert_eq!(order(&reqs), vec![2, 1, 0]);
    wait_field(&handle, "percent_done", WAIT, |v| v.as_f64() == Some(1.0)).await?;
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn sequential_download_from_piece_requests_in_order_from_cursor() -> TestResult {
    let extra = vec![
        ("sequential_download", true.into()),
        ("sequential_download_from_piece", 2i64.into()),
    ];
    let (_env, engine, to, data) = setup("seq", (1, 4), extra).await?;
    let mut peer = Peer::open(to, data, None).await?;
    let reqs = peer.pump(true, 8).await?;
    assert_eq!(order(&reqs), vec![2, 3, 0, 1]);
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn sequential_flags_survive_magnet_add() -> TestResult {
    // No metadata exchange here: the start piece stays pending (reads 0), the flag is kept.
    let env = Env::new("magnet")?;
    let engine = env.start("").await?;
    let magnet = "magnet:?xt=urn:btih:0123456789abcdef0123456789abcdef01234567";
    let args = obj([
        ("filename", magnet.into()),
        ("sequential_download", true.into()),
        ("sequential_download_from_piece", 3i64.into()),
        ("paused", true.into()),
    ]);
    let handle = engine.handle();
    handle.torrent_add(args).await?;
    let got = row(&handle, &SEQ).await?;
    assert_eq!(at(&got, "sequential_download"), &Value::Bool(true));
    assert_eq!(at(&got, "sequential_download_from_piece").as_i64(), Some(0));
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn rarest_first_prefers_pieces_fewest_peers_hold() -> TestResult {
    let (_env, engine, to, data) = setup("rarest", (1, 4), vec![]).await?;
    // Peer B holds pieces 0 and 1 but stays choked, so it never takes requests.
    let _b = Peer::open(to, data.clone(), Some(&[0, 1])).await?;
    let handle = engine.handle();
    wait_field(&handle, "peers_connected", WAIT, pos).await?;
    // Peer A holds everything: pieces 2 and 3 have one holder, pieces 0 and 1 have two.
    let mut a = Peer::open(to, data, None).await?;
    let reqs = a.pump(true, 4).await?;
    let mut head = order(&reqs).into_iter().take(2).collect::<Vec<_>>();
    head.sort_unstable();
    assert_eq!(head, vec![2, 3]);
    shutdown(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn pipelining_keeps_more_than_sixteen_blocks_outstanding() -> TestResult {
    let (_env, engine, to, data) = setup("pipe", (1, 40), vec![]).await?;
    let mut peer = Peer::open(to, data, None).await?;
    peer.pump(true, 18).await?; peer.pump(false, 17).await?;
    shutdown(engine).await;
    Ok(())
}
