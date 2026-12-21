use std::fs;
use std::net::TcpListener;
use std::time::{Duration, Instant};

use tokio::time::{sleep, timeout};
use tr_codec::InfoHash;
use tr_codec::json::Value;
use tr_codec::metainfo::{MakemetaInput, makemeta};
use tr_codec::wire::bt_msg::BtMsg;
use tr_engine::view::{TorrentGetFormat, TorrentGetIds, TorrentGetReq};
use tr_engine::{Engine, EngineHandle, EngineSeams, EnvMode, acquire_config_lock};

use super::{
    BUDGET, Dir, FILE0, PIECE, TIB, TestResult, connect_ready, live_cfg, next_msg, obj, send_msg,
    u64_arr,
};

const HIGH_PIECE: u32 = 655_358;
const TAIL_PIECE: u32 = 655_359;

fn bitfield_bytes(pieces: usize, only: Option<u32>) -> Vec<u8> {
    let mut bf = vec![if only.is_some() { 0 } else { 0xFF }; pieces.div_ceil(8)];
    if let Some(p) = only {
        if let Some(b) = bf.get_mut((p / 8) as usize) {
            *b |= 1 << (7 - (p % 8));
        }
    } else {
        let len = bf.len();
        if let Some(last) = bf.last_mut() {
            *last <<= len * 8 - pieces;
        }
    }
    bf
}

async fn wait_u64(h: &EngineHandle, field: &str, want: u64) -> TestResult {
    let req = TorrentGetReq {
        ids: TorrentGetIds::All,
        fields: vec![field.into()],
        format: TorrentGetFormat::Object,
    };
    let deadline = Instant::now() + BUDGET;
    while Instant::now() < deadline {
        let rows = h.torrent_get(req.clone()).await?.torrents;
        if rows
            .as_array()
            .and_then(|r| r.first())
            .and_then(|r| r.get(field))
            .and_then(Value::as_u64)
            == Some(want)
        {
            return Ok(());
        }
        sleep(Duration::from_millis(15)).await;
    }
    Err(format!("timed out waiting for {field} == {want}").into())
}

#[tokio::test(flavor = "current_thread")]
async fn live_engine_piece_selection_and_dnd_endgame_at_ten_tib() -> TestResult {
    let root = crate::temp_root::unique_temp_root("tr-tib-wl");
    let _guard = Dir(root.clone());
    let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
    let cfg = live_cfg(&root, port)?;
    let lock = acquire_config_lock(&cfg.config_dir)?;
    let engine = Engine::start(
        cfg,
        EngineSeams {
            env: EnvMode::Fixed(Default::default()),
            ..Default::default()
        },
        lock,
    )
    .await?;
    let h = engine.handle();

    let pieces = 655_360usize;
    let bytes = makemeta(&MakemetaInput {
        name: "ten-tib-wl",
        files: &[
            ("a", FILE0),
            ("b", 6 * TIB - 2 * u64::from(PIECE)),
            ("c", u64::from(PIECE)),
            ("d", 100 * 16_384),
        ],
        piece_size: PIECE,
        piece_hashes: &vec![[0u8; 20]; pieces],
        ..MakemetaInput::default()
    })?;
    let tpath = root.join("ten-tib-wl.torrent");
    fs::write(&tpath, bytes)?;
    let added = h
        .torrent_add(obj([
            ("filename", tpath.to_string_lossy().as_ref().into()),
            ("paused", false.into()),
            ("priority_high", u64_arr(&[2])),
        ]))
        .await?;
    let info = added.get("torrent_added").ok_or("torrent_added")?;
    let hash = InfoHash::from_hex(
        info.get("hash_string")
            .and_then(Value::as_str)
            .ok_or("hash")?,
    )?;
    let ids = u64_arr(&[info.get("id").and_then(Value::as_u64).ok_or("id")?]);
    let full_bf = bitfield_bytes(pieces, None);

    let mut p1 = connect_ready("127.0.0.1", port, &hash, 10, &full_bf).await?;
    let r1 = next_msg(&mut p1, false).await?;
    assert_eq!(
        r1.0, HIGH_PIECE,
        "High piece beyond 4096 must be selected first"
    );
    send_msg(
        &mut p1,
        BtMsg::Piece {
            index: r1.0,
            offset: r1.1,
            block: &vec![1u8; r1.2 as usize],
        },
    )
    .await?;
    wait_u64(&h, "have_unchecked", 16_384).await?;

    h.torrent_set(obj([
        ("ids", ids.clone()),
        ("priority_normal", u64_arr(&[2])),
    ]))
    .await?;
    let mut p2 = connect_ready("::1", port, &hash, 11, &full_bf).await?;
    assert_eq!(
        next_msg(&mut p2, false).await?.0,
        HIGH_PIECE,
        "Partial piece beyond 4096 must be selected"
    );

    drop((p1, p2));
    wait_u64(&h, "peers_connected", 0).await?;
    h.torrent_set(obj([
        ("ids", ids.clone()),
        ("files_unwanted", u64_arr(&[0, 1])),
    ]))
    .await?;

    let tail_bf = bitfield_bytes(pieces, Some(TAIL_PIECE));
    let mut p1 = connect_ready("127.0.0.1", port, &hash, 12, &tail_bf).await?;
    for i in 0..100 {
        let req = next_msg(&mut p1, false).await?;
        assert_eq!(req.0, TAIL_PIECE);
        if i < 94 {
            let block = vec![2u8; req.2 as usize];
            let msg = BtMsg::Piece {
                index: req.0,
                offset: req.1,
                block: &block,
            };
            send_msg(&mut p1, msg).await?;
        }
    }
    let mut p2 = connect_ready("::1", port, &hash, 13, &tail_bf).await?;
    wait_u64(&h, "peers_connected", 2).await?;
    assert!(
        timeout(Duration::from_millis(150), next_msg(&mut p2, false))
            .await
            .is_err(),
        "allow_dup only in endgame"
    );

    h.torrent_set(obj([("ids", ids), ("files_unwanted", u64_arr(&[0, 1, 2]))]))
        .await?;
    let dup = next_msg(&mut p2, false).await?;
    assert_eq!(
        dup.0, TAIL_PIECE,
        "allow_dup must fire when wanted_left <= 512"
    );
    send_msg(
        &mut p1,
        BtMsg::Piece {
            index: dup.0,
            offset: dup.1,
            block: &vec![2u8; dup.2 as usize],
        },
    )
    .await?;
    assert_eq!(
        next_msg(&mut p2, true).await?,
        dup,
        "DND endgame must cancel duplicate block"
    );

    drop((p1, p2));
    assert!(!engine.close(Duration::from_secs(8)).await.0.timed_out);
    Ok(())
}
