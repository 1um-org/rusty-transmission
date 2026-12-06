use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{self, Value};
use tr_codec::wire::bt_msg::{BtMsg, decode_frame};
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, decode_bt_handshake, encode_bt_handshake};
use tr_codec::wire::ltep::{LtepExtIds, LtepHandshake, UtMetadata};
use tr_codec::wire::{BT_HANDSHAKE_LEN, METADATA_PIECE_SIZE, UT_METADATA_ID};
use tr_codec::{InfoHash, PeerId};
use tr_engine::{ClockMode, Engine, EngineHandle, ManualClock};

use super::magnet::TempDir;
use super::{
    LIVE_WAIT as WAIT, TestResult, live_boot_dual as boot_dual,
    live_free_dual_port as free_dual_port, live_poll as poll, live_send as send,
    live_wait_u64 as wait_u,
};

const START_MS: i64 = 1_700_000_000_000;
const SHORT: Duration = Duration::from_secs(6);
const META_PCT: &str = "metadata_percent_complete";

struct Harness {
    _tmp: TempDir,
    eng: Engine,
    h: EngineHandle,
    manual: ManualClock,
    port: u16,
    id: i64,
    hash: InfoHash,
    valid: Vec<u8>,
}

impl Harness {
    async fn start(name: &str) -> TestResult<Self> {
        let (port, manual) = (free_dual_port().await?, ManualClock::new(START_MS));
        let mode = ClockMode::Manual(manual.clone());
        let (tmp, eng) = boot_dual(port, r#","encryption":"allowed""#, mode).await?;
        let mut valid = format!("d6:lengthi1e4:name{}:{name}", name.len()).into_bytes();
        valid.extend_from_slice(b"12:piece lengthi16384e6:pieces20:");
        valid.extend_from_slice(&[9; 20]);
        valid.push(b'e');
        let hash = InfoHash::from_bytes(sha1_digest(&valid));
        let args = format!(
            r#"{{"filename":"magnet:?xt=urn:btih:{}","download_dir":{:?},"paused":false}}"#,
            hash.to_hex(),
            tmp.0.join("d").to_string_lossy()
        );
        let h = eng.handle();
        let r = h.torrent_add(json::parse(args.as_bytes())?).await?;
        let id = r
            .pointer("/torrent_added/id")
            .or_else(|| r.pointer("/torrent-added/id"))
            .and_then(Value::as_i64)
            .ok_or("missing torrent id")?;
        wait_u(&h, id, "status", 4).await?;
        Ok(Self {
            _tmp: tmp,
            eng,
            h,
            manual,
            port,
            id,
            hash,
            valid,
        })
    }

    async fn dial(&self, host: &str, tag: u8, size: usize) -> TestResult<(TcpStream, Vec<u8>)> {
        let mut s = TcpStream::connect((host, self.port)).await?;
        let fl = BtHandshakeFlags {
            ltep: true,
            fext: false,
            dht: false,
        };
        let pid = PeerId::from_bytes([tag; 20]);
        s.write_all(&encode_bt_handshake(fl, &self.hash, &pid))
            .await?;
        let mut r = [0u8; BT_HANDSHAKE_LEN];
        s.read_exact(&mut r).await?;
        if decode_bt_handshake(&r)?.info_hash != self.hash {
            return Err("handshake hash mismatch".into());
        }
        let ltep = LtepHandshake {
            metadata_size: Some(size),
            extensions: LtepExtIds {
                ut_metadata: Some(UT_METADATA_ID),
                ..LtepExtIds::default()
            },
            ..LtepHandshake::default()
        };
        let payload = ltep.encode(true, false)?;
        let msg = BtMsg::Ltep {
            ext_id: 0,
            payload: &payload,
        };
        send(&mut s, &[msg]).await?;
        Ok((s, Vec::new()))
    }

    async fn wait_row(&self, fields: &[&str], ok: impl Fn(&Value) -> bool) -> TestResult<Value> {
        let mut list = vec!["id"];
        list.extend_from_slice(fields);
        let rows = poll(&self.h, &list, |rows| {
            rows.iter()
                .find(|v| v.get("id").and_then(Value::as_i64) == Some(self.id))
                .is_some_and(&ok)
        })
        .await?;
        rows.into_iter()
            .find(|v| v.get("id").and_then(Value::as_i64) == Some(self.id))
            .ok_or_else(|| "missing row".into())
    }

    async fn wait_pct(&self, want: f64) -> TestResult {
        self.wait_row(&[META_PCT], |r| {
            r.get(META_PCT).and_then(Value::as_f64) == Some(want)
        })
        .await
        .map(|_| ())
    }

    async fn assert_done(&self, name: &str) -> TestResult {
        let row = self
            .wait_row(&[META_PCT, "error", "name"], |r| {
                r.get(META_PCT).and_then(Value::as_f64) == Some(1.0)
            })
            .await?;
        assert_eq!(row.get("error").and_then(Value::as_u64), Some(0));
        assert_eq!(row.get("name").and_then(Value::as_str), Some(name));
        Ok(())
    }

    async fn close_ok(self) {
        assert_eq!(*self.eng.died().borrow(), None);
        assert!(!self.eng.close(WAIT).await.0.timed_out);
    }
}

async fn next_meta_req(s: &mut TcpStream, buf: &mut Vec<u8>) -> TestResult<u32> {
    loop {
        if let Some((msg, used)) = decode_frame(buf, None)? {
            let piece = match msg {
                BtMsg::Ltep { ext_id, payload } if ext_id == UT_METADATA_ID => {
                    match UtMetadata::decode(payload)? {
                        UtMetadata::Request { piece } => Some(piece),
                        _ => None,
                    }
                }
                _ => None,
            };
            buf.drain(..used);
            if let Some(p) = piece {
                return Ok(p);
            }
            continue;
        }
        let mut tmp = [0u8; 4096];
        let n = s.read(&mut tmp).await?;
        if n == 0 {
            return Err("unexpected eof".into());
        }
        buf.extend_from_slice(tmp.get(..n).ok_or("short read")?);
    }
}

async fn send_meta(s: &mut TcpStream, piece: u32, total_size: usize, data: &[u8]) -> TestResult {
    let mut payload = Vec::new();
    UtMetadata::Data {
        piece,
        total_size,
        data,
    }
    .encode(&mut payload)?;
    let msg = BtMsg::Ltep {
        ext_id: UT_METADATA_ID,
        payload: &payload,
    };
    send(s, &[msg]).await
}

async fn wait_closed(s: &mut TcpStream) -> TestResult {
    let mut tmp = [0u8; 1024];
    timeout(SHORT, async {
        loop {
            if matches!(s.read(&mut tmp).await, Ok(0) | Err(_)) {
                return TestResult::Ok(());
            }
        }
    })
    .await?
}

#[tokio::test(flavor = "current_thread")]
async fn wrong_size_hostile_peer_evicted_and_reseeded_from_honest_peer() -> TestResult {
    let m = Harness::start("honest.bin").await?;
    let (mut bad, mut bbuf) = m.dial("127.0.0.1", 1, 2 * METADATA_PIECE_SIZE).await?;
    assert_eq!(
        timeout(SHORT, next_meta_req(&mut bad, &mut bbuf)).await??,
        0
    );

    let (mut ok, mut obuf) = m.dial("::1", 2, m.valid.len()).await?;
    wait_u(&m.h, m.id, "peers_connected", 2).await?;
    assert!(
        timeout(
            Duration::from_millis(1_200),
            next_meta_req(&mut ok, &mut obuf)
        )
        .await
        .is_err(),
        "honest peer with different size must not receive bogus-size requests"
    );

    m.manual.advance(Duration::from_secs(31));
    let (_, req) = tokio::try_join!(wait_closed(&mut bad), async {
        timeout(SHORT, next_meta_req(&mut ok, &mut obuf)).await?
    })?;
    assert_eq!(req, 0);
    send_meta(&mut ok, 0, m.valid.len(), &m.valid).await?;
    m.assert_done("honest.bin").await?;
    drop((bad, ok));
    m.close_ok().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn four_bad_copy_hash_mismatches_strike_peers_without_disabling_magnet() -> TestResult {
    let m = Harness::start("resilient.bin").await?;
    let bad = vec![0xEE; m.valid.len() + 17];
    for (host, tag) in [
        ("127.0.0.1", 10u8),
        ("127.0.0.1", 11),
        ("127.0.0.1", 12),
        ("::1", 20),
    ] {
        if tag == 20 {
            assert!(
                timeout(SHORT, m.dial("127.0.0.1", 19, bad.len()))
                    .await?
                    .is_err(),
                "127.0.0.1 must be strike-banned after 3 bad-copy hash mismatches"
            );
        }
        let (mut p, mut buf) = m.dial(host, tag, bad.len()).await?;
        assert_eq!(timeout(SHORT, next_meta_req(&mut p, &mut buf)).await??, 0);
        send_meta(&mut p, 0, bad.len(), &bad).await?;
        wait_closed(&mut p).await?;
    }
    let row = m
        .wait_row(&["error", META_PCT, "peers_connected"], |r| {
            r.get("peers_connected").and_then(Value::as_u64) == Some(0)
        })
        .await?;
    assert_eq!(row.get("error").and_then(Value::as_u64), Some(0));
    assert_eq!(row.get(META_PCT).and_then(Value::as_f64), Some(0.0));

    let (mut ok, mut obuf) = m.dial("::1", 21, m.valid.len()).await?;
    assert_eq!(timeout(SHORT, next_meta_req(&mut ok, &mut obuf)).await??, 0);
    send_meta(&mut ok, 0, m.valid.len(), &m.valid).await?;
    m.assert_done("resilient.bin").await?;
    drop(ok);
    m.close_ok().await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn stalled_partial_metadata_evicted_after_30s() -> TestResult {
    let m = Harness::start("partial.bin").await?;
    let (sz, piece0) = (2 * METADATA_PIECE_SIZE, vec![0xAB; METADATA_PIECE_SIZE]);
    let (mut p, mut buf) = m.dial("127.0.0.1", 30, sz).await?;
    assert_eq!(timeout(SHORT, next_meta_req(&mut p, &mut buf)).await??, 0);
    send_meta(&mut p, 0, sz, &piece0).await?;
    m.wait_pct(0.5).await?;

    m.manual.advance(Duration::from_secs(15));
    send_meta(&mut p, 0, sz, &piece0).await?;
    sleep(Duration::from_millis(1_200)).await;
    let mid = m.wait_row(&[META_PCT], |_| true).await?;
    assert_eq!(mid.get(META_PCT).and_then(Value::as_f64), Some(0.5));

    m.manual.advance(Duration::from_secs(16));
    wait_closed(&mut p).await?;
    m.wait_pct(0.0).await?;
    drop(p);
    m.close_ok().await;
    Ok(())
}
