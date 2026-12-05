use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};
use tr_codec::geometry::{BlockInfo, Span};
use tr_codec::json::Value;
use tr_codec::wire::bt_msg::{BtMsg, decode_frame, encode};
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, decode_bt_handshake, encode_bt_handshake};
use tr_codec::{InfoHash, PeerId};
use tr_engine::peer::wishlist::{MAX_REQUEST_WINDOW, Wishlist, WishlistMediator};
use tr_engine::{EngineConfig, EnvMode, PrivacyProfile, StorageRoots};

#[path = "tib_selection.rs"]
mod selection;

use super::common::TEN_TIB;
pub(super) use super::common::{FILE0, PIECE, TIB, TestResult};

const WINDOW: u32 = 64;
pub(super) const BUDGET: Duration = Duration::from_secs(20);
const MAX_FRAME: usize = 1 << 20;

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

pub(super) type Res<T = ()> = Result<T, Box<dyn std::error::Error>>;

pub(super) struct Dir(pub(super) PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn obj<const N: usize>(items: [(&str, Value); N]) -> Value {
    Value::Object(items.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

pub(super) fn u64_arr(xs: &[u64]) -> Value {
    Value::Array(xs.iter().map(|&x| x.into()).collect())
}

pub(super) fn live_cfg(root: &Path, port: u16) -> Res<EngineConfig> {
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

pub(super) async fn send_msg(s: &mut TcpStream, msg: BtMsg<'_>) -> Res {
    let mut out = Vec::new();
    encode(&msg, &mut out)?;
    Ok(s.write_all(&out).await?)
}

pub(super) async fn next_msg(s: &mut TcpStream, want_cancel: bool) -> Res<(u32, u32, u32)> {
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

pub(super) async fn connect_ready(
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
