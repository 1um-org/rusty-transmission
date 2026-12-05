use std::{fs, time::Duration};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::{Instant, sleep, timeout};
use tr_codec::json::{self, Value};
use tr_codec::wire::bt_msg::BtMsg;
use tr_engine::{ClockMode, EngineHandle, ManualClock};

use super::{
    LIVE_BLOCK as BLOCK, LIVE_WAIT as WAIT, LiveMsg as Msg, TestResult, live_add as add,
    live_boot as boot, live_dial as dial, live_free_port as free_port, live_next as next,
    live_poll as poll, live_send as send, live_wait_u64 as wait_u,
};

async fn alt(h: &EngineHandle) -> TestResult<Option<bool>> {
    let v = h
        .session_get(Some(vec!["alt_speed_enabled".into()]))
        .await?;
    Ok(v.get("alt_speed_enabled").and_then(Value::as_bool))
}

#[tokio::test(flavor = "current_thread")]
async fn alt_speeds_1s_schedule_poll_and_manual_toggle_persistence() -> TestResult {
    let manual = ManualClock::new(1_699_920_000_000);
    let extra = r#","alt_speed_enabled":false,"alt_speed_time_enabled":true,"alt_speed_time_begin":60,"alt_speed_time_end":120,"alt_speed_time_day":127,"alt_speed_down":25,"alt_speed_up":25"#;
    let (tmp, engine) = boot(0, extra, ClockMode::Manual(manual.clone())).await?;
    let h = engine.handle();
    assert_eq!(alt(&h).await?, Some(false));
    manual.set_millis(1_699_920_000_000 + 60 * 60_000);
    let end = Instant::now() + Duration::from_secs(4);
    while alt(&h).await? != Some(true) {
        if Instant::now() >= end {
            return Err("alt_speed 1s poll missed".into());
        }
        sleep(Duration::from_millis(50)).await;
    }
    h.session_set(json::parse(br#"{"alt_speed_enabled":false}"#)?)
        .await?;
    assert_eq!(alt(&h).await?, Some(false));
    sleep(Duration::from_millis(1_300)).await;
    assert_eq!(alt(&h).await?, Some(false));
    assert!(!engine.close(WAIT).await.0.timed_out);
    let saved = json::parse(&fs::read(tmp.0.join("c/settings.json"))?)?;
    let flag = saved
        .get("alt-speed-enabled")
        .or_else(|| saved.get("alt_speed_enabled"));
    assert_eq!(flag.and_then(Value::as_bool), Some(false));
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn outbound_backpressure_flushes_without_stalling() -> TestResult {
    let port = free_port().await?;
    let (tmp, engine) = boot(port, r#","encryption":"allowed""#, ClockMode::System).await?;
    let data = vec![0x5Au8; BLOCK];
    fs::write(tmp.0.join("d/f.bin"), &data)?;
    let (id, hash) = add(&engine.handle(), &tmp.0, "f.bin", &data, "").await?;
    wait_u(&engine.handle(), id, "status", 6).await?;
    let req = BtMsg::Request {
        index: 0,
        offset: 0,
        length: BLOCK as u32,
    };
    let mut p = dial(port, hash, 3, true, &vec![req; 300]).await?;
    let (mut buf, mut rejects) = (Vec::new(), 0usize);
    timeout(Duration::from_secs(6), async {
        while rejects < 300 {
            if matches!(next(&mut p, &mut buf, 1).await?, Msg::Reject) {
                rejects += 1;
            }
        }
        TestResult::Ok(())
    })
    .await??;
    assert_eq!((rejects, engine.died().borrow().as_deref()), (300, None));
    assert!(!engine.close(WAIT).await.0.timed_out);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn upload_credit_backpressure_and_zero_upload_limit_non_deadlock() -> TestResult {
    let port = free_port().await?;
    let up0 = r#","encryption":"allowed","speed_limit_up":0,"speed_limit_up_enabled":true"#;
    let (tmp, engine) = boot(port, up0, ClockMode::System).await?;
    let h = engine.handle();
    let dl: Vec<u8> = (0..2 * BLOCK).map(|i| (i % 251) as u8).collect();
    let ds: Vec<u8> = (0..32 * BLOCK).map(|i| ((i * 7) % 251) as u8).collect();
    let (id_l, hash_l) = add(&h, &tmp.0, "l.bin", &dl, "").await?;
    wait_u(&h, id_l, "status", 4).await?;
    let init = [BtMsg::Bitfield(&[0b1100_0000]), BtMsg::Unchoke];
    let mut mock = dial(port, hash_l, 4, false, &init).await?;
    let serve = async {
        let (mut buf, mut served) = (Vec::new(), 0usize);
        while served < 2 {
            if let Msg::Req(i, o, l) = next(&mut mock, &mut buf, 2).await? {
                let s = i as usize * BLOCK + o as usize;
                let blk = dl.get(s..s + l as usize).ok_or("rng")?;
                let msg = BtMsg::Piece {
                    index: i,
                    offset: o,
                    block: blk,
                };
                send(&mut mock, &[msg]).await?;
                served += 1;
            }
        }
        TestResult::Ok(())
    };
    tokio::select! {
        res = wait_u(&h, id_l, "have_valid", dl.len() as u64) => { res.map_err(|e| format!("mock wait: {e}"))?; }
        res = serve => {
            res.map_err(|e| format!("mock serve: {e}"))?;
            wait_u(&h, id_l, "have_valid", dl.len() as u64).await.map_err(|e| format!("mock wait2: {e}"))?;
        }
    }
    drop(mock);

    h.session_set(json::parse(br#"{"speed_limit_up_enabled":false}"#)?)
        .await?;
    fs::write(tmp.0.join("d/s1.bin"), &ds)?;
    fs::write(tmp.0.join("d/s2.bin"), &ds)?;
    let (id_s1, hash_s1) = add(&h, &tmp.0, "s1.bin", &ds, "").await?;
    let (id_s2, hash_s2) = add(&h, &tmp.0, "s2.bin", &ds, "").await?;
    wait_u(&h, id_s1, "status", 6).await?;
    wait_u(&h, id_s2, "status", 6).await?;
    let intr = [BtMsg::Interested];
    let (mut slow, mut fast) = tokio::try_join!(
        dial(port, hash_s1, 5, false, &intr),
        dial(port, hash_s2, 6, false, &intr),
    )?;
    let (mut sb, mut fb) = (Vec::new(), Vec::new());
    timeout(WAIT, async {
        while !matches!(next(&mut slow, &mut sb, 32).await?, Msg::Unchoke) {}
        while !matches!(next(&mut fast, &mut fb, 32).await?, Msg::Unchoke) {}
        TestResult::Ok(())
    })
    .await??;
    let reqs: Vec<_> = (0..32u32)
        .map(|i| BtMsg::Request {
            index: i,
            offset: 0,
            length: BLOCK as u32,
        })
        .collect();
    send(&mut slow, &reqs).await?;
    sleep(Duration::from_millis(200)).await;
    for chunk in reqs.chunks(8) {
        send(&mut fast, chunk).await?;
        let mut got = 0;
        while got < chunk.len() {
            if let Msg::Piece(i, o, b) = next(&mut fast, &mut fb, 32).await? {
                let at = i as usize * BLOCK + o as usize;
                assert_eq!(ds.get(at..at + b.len()), Some(b.as_slice()));
                got += 1;
            }
        }
    }
    drop((slow, fast));
    assert_eq!(*engine.died().borrow(), None);
    assert!(!engine.close(WAIT).await.0.timed_out);
    Ok(())
}

fn padded(total: usize) -> Vec<u8> {
    let (p, s) = (b"d8:completei5e8:intervali60e7:padding", b"5:peers0:e");
    let mut out = p.to_vec();
    out.extend_from_slice(format!("{}:", total - p.len() - 8 - s.len()).as_bytes());
    out.resize(total - s.len(), b'a');
    out.extend_from_slice(s);
    out
}

#[tokio::test(flavor = "current_thread")]
async fn live_announce_4_mib_response_cap() -> TestResult {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;
    let (big, ok) = (padded(4 * 1024 * 1024 + 1), padded(4 * 1024 * 1024));
    let (tmp, engine) = boot(0, "", ClockMode::System).await?;
    let (h, d1, d2) = (engine.handle(), vec![1u8; BLOCK], vec![2u8; BLOCK]);
    fs::write(tmp.0.join("d/b.bin"), &d1)?;
    fs::write(tmp.0.join("d/o.bin"), &d2)?;
    let (u1, u2) = (
        format!("http://{addr}/big/announce"),
        format!("http://{addr}/ok/announce"),
    );
    let (id_big, _) = add(&h, &tmp.0, "b.bin", &d1, &u1).await?;
    let (id_ok, _) = add(&h, &tmp.0, "o.bin", &d2, &u2).await?;
    let tracker = async {
        while let Ok((mut sock, _)) = listener.accept().await {
            let (mut req, mut buf) = (Vec::new(), [0u8; 1024]);
            while !req.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = sock.read(&mut buf).await.unwrap_or(0);
                if n == 0 {
                    break;
                }
                req.extend_from_slice(buf.get(..n).unwrap_or_default());
            }
            let text = String::from_utf8_lossy(&req);
            let body = if text.contains("/big/announce") {
                Some(&big)
            } else if text.contains("/ok/announce") {
                Some(&ok)
            } else {
                None
            };
            if let Some(body) = body {
                let hdr = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = sock.write_all(hdr.as_bytes()).await;
                let _ = sock.write_all(body).await;
            } else {
                let _ = sock
                    .write_all(
                        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                    )
                    .await;
            }
            let _ = sock.shutdown().await;
        }
        Err::<(), Box<dyn std::error::Error>>("tracker closed".into())
    };
    let verify = async {
        let rows = poll(&h, &["id", "tracker_stats"], |rows| {
            let done = |id| {
                rows.iter()
                    .find(|r| r.get("id").and_then(Value::as_i64) == Some(id))
                    .and_then(|r| r.pointer("/tracker_stats/0/has_announced"))
                    .and_then(Value::as_bool)
                    == Some(true)
            };
            done(id_big) && done(id_ok)
        })
        .await?;
        let stat = |id, key: &str| {
            rows.iter()
                .find(|r| r.get("id").and_then(Value::as_i64) == Some(id))
                .and_then(|r| r.pointer(&format!("/tracker_stats/0/{key}")))
                .cloned()
        };
        assert_eq!(stat(id_big, "last_announce_succeeded"), Some(false.into()));
        assert_eq!(stat(id_ok, "last_announce_succeeded"), Some(true.into()));
        assert_eq!(stat(id_ok, "seeder_count"), Some(5.into()));
        TestResult::Ok(())
    };
    let res = tokio::select! { res = verify => res, res = tracker => res };
    assert_eq!(*engine.died().borrow(), None);
    assert!(!engine.close(WAIT).await.0.timed_out);
    res
}
