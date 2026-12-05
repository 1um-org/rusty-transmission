use std::collections::BTreeSet;
use std::fs;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};
use tr_codec::geometry::{BlockInfo, Span};
use tr_codec::json::Value;
use tr_codec::metainfo::{MakemetaInput, makemeta};
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, decode_bt_handshake, encode_bt_handshake};
use tr_codec::{InfoHash, PeerId};
use tr_engine::peer::wishlist::{MAX_REQUEST_WINDOW, Wishlist, WishlistMediator};
use tr_engine::view::{TorrentGetFormat, TorrentGetIds, TorrentGetReq};
use tr_engine::{
    Engine, EngineConfig, EngineHandle, EngineSeams, EnvMode, PrivacyProfile, StorageRoots,
    acquire_config_lock,
};

use super::common::{FILE0, PIECE, TEN_TIB, TIB, TestResult};

const WINDOW: u32 = 64;
const BUDGET: Duration = Duration::from_secs(20);
const MAX_FRAME: usize = 1 << 20;
const HIGH_PIECE: u32 = 655_358;
const TAIL_PIECE: u32 = 655_359;

/// 10 TiB swarm view where the client wants only the last `WINDOW` pieces.
struct TenTib {
    blocks: BlockInfo,
    first_wanted: u32,
}

impl TenTib {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let blocks = BlockInfo::new(TEN_TIB, PIECE)?;
        let first_wanted = blocks.piece_count() - WINDOW;
        Ok(Self {
            blocks,
            first_wanted,
        })
    }
}

impl WishlistMediator for TenTib {
    fn client_has_block(&self, _: u32) -> bool {
        false
    }
    fn client_has_piece(&self, _: u32) -> bool {
        false
    }
    fn client_wants_piece(&self, piece: u32) -> bool {
        piece >= self.first_wanted
    }
    fn is_sequential_download(&self) -> bool {
        false
    }
    fn sequential_download_from_piece(&self) -> u32 {
        0
    }
    fn count_piece_replication(&self, _: u32) -> usize {
        1
    }
    fn block_span(&self, piece: u32) -> Span<u32> {
        self.blocks.block_span_for_piece(piece)
    }
    fn piece_count(&self) -> u32 {
        self.blocks.piece_count()
    }
    fn priority(&self, _: u32) -> i8 {
        0
    }
}

fn blocks_of(spans: &[Span<u32>]) -> BTreeSet<u32> {
    spans.iter().flat_map(|s| s.begin..s.end).collect()
}

#[test]
fn wishlist_plans_requests_at_high_block_indices() -> TestResult {
    let med = TenTib::new()?;
    assert!(med.piece_count() > 655_000);
    let start = Instant::now();
    let mut wishlist = Wishlist::new(&med, 42);
    assert!(
        start.elapsed() < Duration::from_secs(10),
        "{:?}",
        start.elapsed()
    );
    assert_eq!(wishlist.candidates().len(), WINDOW as usize);

    let first_block = med.block_span(med.first_wanted).begin;
    let total_blocks = med.blocks.block_count();
    assert!(first_block > 600_000_000);

    let mut requested = BTreeSet::new();
    for _ in 0..8 {
        let spans = wishlist.next(MAX_REQUEST_WINDOW, |_| true);
        let blocks = blocks_of(&spans);
        assert_eq!(blocks.len(), MAX_REQUEST_WINDOW);
        assert!(blocks.iter().all(|&b| b >= first_block && b < total_blocks));
        assert!(
            blocks.is_disjoint(&requested),
            "re-planned requested blocks"
        );
        for span in &spans {
            wishlist.on_sent_request(*span);
        }
        requested.extend(blocks);
    }
    assert!(blocks_of(&wishlist.next(usize::MAX, |_| true)).len() <= MAX_REQUEST_WINDOW);
    assert!(wishlist.next(MAX_REQUEST_WINDOW, |_| false).is_empty());
    if let Some(&block) = requested.iter().next() {
        wishlist.on_got_block(block);
        assert!(
            wishlist
                .candidates()
                .iter()
                .all(|c| !c.requested.contains(&block) && !c.unrequested.contains(&block))
        );
    }
    Ok(())
}

#[test]
fn final_short_piece_has_short_final_block() -> TestResult {
    let med = TenTib::new()?;
    let span = med.block_span(med.piece_count() - 1);
    assert_eq!(span.end, med.blocks.block_count());
    assert_eq!(med.blocks.block_size_at(span.end - 1), 16_384 - 100);
    Ok(())
}

type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn obj<const N: usize>(items: [(&str, Value); N]) -> Value {
    Value::Object(items.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

fn u64_arr(xs: &[u64]) -> Value {
    Value::Array(xs.iter().map(|&x| x.into()).collect())
}

fn live_cfg(root: &Path, port: u16) -> Res<EngineConfig> {
    let (dl, cfg) = (root.join("download"), root.join("config"));
    fs::create_dir_all(&cfg)?;
    fs::create_dir_all(&dl)?;
    let pv = |p: &Path| Value::from(p.to_string_lossy().as_ref());
    Ok(EngineConfig {
        raw_settings: obj([
            ("download_dir", pv(&dl)),
            ("bind_address_ipv4", "127.0.0.1".into()),
            ("bind_address_ipv6", "::1".into()),
            ("peer_port", u64::from(port).into()),
            ("preallocation", 0.into()),
            ("dht_enabled", false.into()),
            ("lpd_enabled", false.into()),
            ("port_forwarding_enabled", false.into()),
            ("scrape_paused_torrents_enabled", false.into()),
            ("blocklist_url", "".into()),
            ("utp_enabled", false.into()),
        ]),
        config_dir: cfg.clone(),
        profile: PrivacyProfile::UpstreamCompat,
        roots: StorageRoots::new(&dl, None, None, &EnvMode::Fixed(Default::default()))?
            .with_config_dir(&cfg)?,
        allow_scripts: false,
        hook_root: None,
        allow_private_fetch: false,
        allow_any_fetch_target: false,
        allowed_redirect_origins: Vec::new(),
    })
}

async fn send_msg(s: &mut TcpStream, msg: BtMsg<'_>) -> Res {
    let mut out = Vec::new();
    encode(&msg, &mut out)?;
    Ok(s.write_all(&out).await?)
}

async fn next_msg(s: &mut TcpStream, want_cancel: bool) -> Res<(u32, u32, u32)> {
    let res: Res<(u32, u32, u32)> = timeout(BUDGET, async {
        loop {
            let mut len_b = [0u8; 4];
            s.read_exact(&mut len_b).await?;
            let len = u32::from_be_bytes(len_b) as usize;
            if len > MAX_FRAME {
                return Err("oversized frame".into());
            }
            let mut buf = Vec::with_capacity(4 + len);
            buf.extend_from_slice(&len_b);
            buf.resize(4 + len, 0);
            s.read_exact(buf.get_mut(4..).ok_or("body")?).await?;
            if let Some((msg, _)) = decode_frame(&buf, None)? {
                match (want_cancel, msg) {
                    (
                        false,
                        BtMsg::Request {
                            index,
                            offset,
                            length,
                        },
                    ) => return Ok((index, offset, length)),
                    (
                        true,
                        BtMsg::Cancel {
                            index,
                            offset,
                            length,
                        },
                    ) => return Ok((index, offset, length)),
                    _ => {}
                }
            }
        }
    })
    .await?;
    res
}

async fn connect_ready(
    host: &str,
    port: u16,
    hash: &InfoHash,
    pid: u8,
    bf: &[u8],
) -> Res<TcpStream> {
    let shake = encode_bt_handshake(
        BtHandshakeFlags::default(),
        hash,
        &PeerId::from_bytes([pid; 20]),
    );
    let deadline = Instant::now() + BUDGET;
    let mut s = loop {
        if Instant::now() >= deadline {
            return Err("peer handshake timed out".into());
        }
        if let Ok(mut c) = TcpStream::connect((host, port)).await
            && c.write_all(&shake).await.is_ok()
        {
            let mut reply = [0u8; 68];
            if c.read_exact(&mut reply).await.is_ok()
                && decode_bt_handshake(&reply)?.info_hash == *hash
            {
                break c;
            }
        }
        sleep(Duration::from_millis(25)).await;
    };
    send_msg(&mut s, BtMsg::Bitfield(bf)).await?;
    send_msg(&mut s, BtMsg::Unchoke).await?;
    Ok(s)
}

fn bitfield_bytes(pieces: usize, only: Option<u32>) -> Vec<u8> {
    let mut bf = vec![if only.is_some() { 0 } else { 0xFF }; pieces.div_ceil(8)];
    if let Some(p) = only {
        if let Some(b) = bf.get_mut((p / 8) as usize) {
            *b |= 1 << (7 - (p % 8));
        }
    } else if let Some(last) = bf.last_mut() {
        *last <<= bf.len() * 8 - pieces;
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
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let root = std::env::temp_dir()
        .canonicalize()?
        .join(format!("tr-tib-wl-{}-{stamp}", std::process::id()));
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
    for _ in 0..100 {
        assert_eq!(next_msg(&mut p1, false).await?.0, TAIL_PIECE);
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
