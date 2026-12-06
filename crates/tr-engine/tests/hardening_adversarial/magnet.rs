use std::fs;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tr_codec::crypto::sha1_digest;
use tr_codec::json::{self, Value};
use tr_codec::metainfo::{MagnetMetainfo, MetadataDownload};
use tr_codec::wire::bt_msg::BtMsg;
use tr_codec::wire::handshake_frame::{BtHandshakeFlags, decode_bt_handshake, encode_bt_handshake};
use tr_codec::wire::ltep::LtepHandshake;
use tr_codec::wire::{BT_HANDSHAKE_LEN, MAX_METADATA_SIZE, METADATA_PIECE_SIZE, UT_METADATA_ID};
use tr_codec::{InfoHash, PeerId};
use tr_engine::disk::ConfinedDir;
use tr_engine::torrent::magnet_dl::MagnetDownload;
use tr_engine::torrent::state::TorrentEntry;
use tr_engine::torrent::{Torrent, TorrentId};
use tr_engine::{ClockMode, Engine, EngineHandle, ManualClock, PrivacyProfile};

use super::{
    LIVE_WAIT as WAIT, TestResult, live_boot_dual as boot_dual,
    live_free_dual_port as free_dual_port, live_poll as poll, live_send as send,
    live_wait_u64 as wait_u,
};

pub(super) const SHORT: Duration = Duration::from_secs(6);
pub(super) const META_PCT: &str = "metadata_percent_complete";

pub(super) struct MetaHarness {
    pub(super) _tmp: TempDir,
    pub(super) eng: Engine,
    pub(super) h: EngineHandle,
    pub(super) manual: ManualClock,
    pub(super) port: u16,
    pub(super) id: i64,
    pub(super) hash: InfoHash,
    pub(super) valid: Vec<u8>,
}

impl MetaHarness {
    pub(super) async fn start(name: &str) -> TestResult<Self> {
        let mut valid = format!(
            "d6:lengthi1e4:name{}:{name}12:piece lengthi16384e6:pieces20:",
            name.len()
        )
        .into_bytes();
        valid.extend_from_slice(&[9; 20]);
        valid.push(b'e');
        Self::start_with_info(valid).await
    }

    pub(super) async fn start_with_info(valid: Vec<u8>) -> TestResult<Self> {
        let (port, manual) = (free_dual_port().await?, ManualClock::new(1_700_000_000_000));
        let (tmp, eng) = boot_dual(
            port,
            r#","encryption":"allowed""#,
            ClockMode::Manual(manual.clone()),
        )
        .await?;
        let (hash, h) = (InfoHash::from_bytes(sha1_digest(&valid)), eng.handle());
        let id = add_magnet(&h, &tmp, hash).await?;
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

    pub(super) async fn add_extra(&self, info: &[u8]) -> TestResult<(i64, InfoHash)> {
        let hash = InfoHash::from_bytes(sha1_digest(info));
        Ok((add_magnet(&self.h, &self._tmp, hash).await?, hash))
    }

    pub(super) async fn dial(
        &self,
        host: &str,
        tag: u8,
        size: usize,
    ) -> TestResult<(TcpStream, Vec<u8>)> {
        self.dial_hash(host, tag, self.hash, size).await
    }
    pub(super) async fn dial_hash(
        &self,
        host: &str,
        tag: u8,
        hash: InfoHash,
        size: usize,
    ) -> TestResult<(TcpStream, Vec<u8>)> {
        let mut s = TcpStream::connect((host, self.port)).await?;
        let fl = BtHandshakeFlags {
            ltep: true,
            fext: false,
            dht: false,
        };
        s.write_all(&encode_bt_handshake(
            fl,
            &hash,
            &PeerId::from_bytes([tag; 20]),
        ))
        .await?;
        let mut r = [0u8; BT_HANDSHAKE_LEN];
        s.read_exact(&mut r).await?;
        if decode_bt_handshake(&r)?.info_hash != hash {
            return Err("handshake hash mismatch".into());
        }
        let mut ltep = LtepHandshake {
            metadata_size: Some(size),
            ..Default::default()
        };
        ltep.extensions.ut_metadata = Some(UT_METADATA_ID);
        let payload = ltep.encode(true, false)?;
        send(
            &mut s,
            &[BtMsg::Ltep {
                ext_id: 0,
                payload: &payload,
            }],
        )
        .await?;
        Ok((s, Vec::new()))
    }
    pub(super) async fn wait_row_id(
        &self,
        id: i64,
        fields: &[&str],
        ok: impl Fn(&Value) -> bool,
    ) -> TestResult<Value> {
        let mut list = vec!["id"];
        list.extend_from_slice(fields);
        let is_id = |v: &&Value| v.get("id").and_then(Value::as_i64) == Some(id);
        let rows = poll(&self.h, &list, |rs| rs.iter().find(is_id).is_some_and(&ok)).await?;
        rows.into_iter()
            .find(|v| is_id(&v))
            .ok_or_else(|| "missing row".into())
    }
    pub(super) async fn wait_row(
        &self,
        fields: &[&str],
        ok: impl Fn(&Value) -> bool,
    ) -> TestResult<Value> {
        self.wait_row_id(self.id, fields, ok).await
    }
    pub(super) async fn wait_pct(&self, want: f64) -> TestResult {
        self.wait_row(&[META_PCT], |r| {
            r.get(META_PCT).and_then(Value::as_f64) == Some(want)
        })
        .await
        .map(|_| ())
    }
    pub(super) async fn assert_done_id(&self, id: i64, name: &str) -> TestResult {
        let row = self
            .wait_row_id(id, &[META_PCT, "error", "name"], |r| {
                r.get(META_PCT).and_then(Value::as_f64) == Some(1.0)
            })
            .await?;
        assert_eq!(row.get("error").and_then(Value::as_u64), Some(0));
        assert_eq!(row.get("name").and_then(Value::as_str), Some(name));
        Ok(())
    }
    pub(super) async fn assert_done(&self, name: &str) -> TestResult {
        self.assert_done_id(self.id, name).await
    }
    pub(super) async fn close_ok(self) {
        assert_eq!(*self.eng.died().borrow(), None);
        assert!(!self.eng.close(WAIT).await.0.timed_out);
    }
}

async fn add_magnet(h: &EngineHandle, tmp: &TempDir, hash: InfoHash) -> TestResult<i64> {
    let args = format!(
        r#"{{"filename":"magnet:?xt=urn:btih:{}","download_dir":{:?},"paused":false}}"#,
        hash.to_hex(),
        tmp.0.join("d").to_string_lossy()
    );
    let r = h.torrent_add(json::parse(args.as_bytes())?).await?;
    let id = r
        .pointer("/torrent_added/id")
        .or_else(|| r.pointer("/torrent-added/id"))
        .and_then(Value::as_i64)
        .ok_or("missing torrent id")?;
    wait_u(h, id, "status", 4).await?;
    Ok(id)
}

pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new() -> std::io::Result<Self> {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(std::io::Error::other)?
            .as_nanos();
        for seq in 0..1024u32 {
            let path = std::env::temp_dir()
                .join(format!("tr-hardening-{}-{nanos}-{seq}", std::process::id()));
            match fs::create_dir(&path) {
                Ok(()) => return Ok(Self(path.canonicalize()?)),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(std::io::ErrorKind::AlreadyExists.into())
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn magnet(hash: InfoHash) -> MagnetMetainfo {
    MagnetMetainfo {
        info_hash: Some(hash),
        ..MagnetMetainfo::default()
    }
}

/// A minimal single-file info dictionary; `name_len` varies its encoded size.
fn info_dict(name_len: usize) -> Vec<u8> {
    let mut info = format!("d6:lengthi1e4:name{name_len}:").into_bytes();
    info.extend(std::iter::repeat_n(b'a', name_len));
    info.extend_from_slice(b"12:piece lengthi16384e6:pieces20:");
    info.extend_from_slice(&[9; 20]);
    info.push(b'e');
    info
}

#[test]
fn claimed_max_size_does_not_allocate_eagerly() -> TestResult {
    let hash = InfoHash::from_bytes([3; 20]);
    let mut dls: Vec<_> = (0..64)
        .map(|_| MagnetDownload::new(magnet(hash), MAX_METADATA_SIZE))
        .collect::<Result<_, _>>()?;
    assert!(dls.iter().all(|dl| dl.percent() == 0.0));
    let first = dls.first_mut().ok_or("no downloads")?;
    assert_eq!(first.next_request(100), Some(0));
    assert!(MagnetDownload::new(magnet(hash), MAX_METADATA_SIZE + 1).is_err());
    assert!(MagnetDownload::new(magnet(hash), 0).is_err());
    assert!(MagnetDownload::new(MagnetMetainfo::default(), 1).is_err());
    Ok(())
}

#[test]
fn hash_mismatch_resets_size_so_valid_metadata_of_another_size_succeeds() -> TestResult {
    let valid = info_dict(40);
    assert!(valid.len() < METADATA_PIECE_SIZE);
    let (hash, tmp) = (InfoHash::from_bytes(sha1_digest(&valid)), TempDir::new()?);
    let dir = ConfinedDir::open_root(&tmp.0, PrivacyProfile::UpstreamCompat)?;
    let tor = Torrent::from_magnet(TorrentId(7), hash);
    let mut entry = TorrentEntry::new(tor, String::new(), None, 0);

    let mut dl = MagnetDownload::new(magnet(hash), METADATA_PIECE_SIZE + 100)?;
    assert!(!dl.accept_piece(0, &vec![0xAA; METADATA_PIECE_SIZE])?);
    assert!(dl.accept_piece(1, &[0xBB; 100])?);
    assert!(dl.finish(&mut entry, &dir).is_err() && !entry.torrent.has_metadata());
    assert_eq!(dl.percent(), 0.0);
    dl.reset()?;
    assert_eq!(dl.next_request(1_000), Some(0));

    let mut dl = MagnetDownload::new(magnet(hash), valid.len())?;
    assert_eq!(dl.next_request(1_000), Some(0));
    assert!(dl.accept_piece(0, &valid)?);
    dl.finish(&mut entry, &dir)?;
    assert!(entry.torrent.has_metadata() && (dl.percent() - 1.0).abs() < f64::EPSILON);
    assert!(fs::metadata(tmp.0.join(format!("{}.torrent", hash.to_hex())))?.len() > 0);
    assert!(MagnetDownload::new(magnet(hash), 0).is_err());
    dl.reset()?;
    assert_eq!(dl.percent(), 0.0);
    assert_eq!(dl.next_request(1_000), Some(0));
    assert!(dl.finish(&mut entry, &dir).is_err() && entry.torrent.has_metadata());
    Ok(())
}

#[test]
fn metadata_download_grows_lazily_in_piece_sized_chunks() -> TestResult {
    let mut dl = MetadataDownload::new(MAX_METADATA_SIZE)?;
    let last = dl.piece_count() - 1;
    let last_len = dl.piece_length(last).ok_or("no last piece")?;
    assert!(dl.metadata().is_empty() && !dl.set_metadata_piece(last, &vec![1; last_len])?);
    assert!(dl.metadata().is_empty() && dl.percent() > 0.0 && dl.percent() < 1.0);
    for piece in 0..last {
        let len = dl.piece_length(piece).ok_or("no piece")?;
        assert_eq!(len, METADATA_PIECE_SIZE);
        let done = dl.set_metadata_piece(piece, &vec![2; len])?;
        assert!(done == (piece + 1 == last) && (done || dl.metadata().is_empty()));
    }
    assert!(dl.is_complete() && dl.metadata().len() == MAX_METADATA_SIZE);
    Ok(())
}
