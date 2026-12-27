use tr_codec::geometry::BlockInfo;

use crate::error::EngineError;
use crate::peer::BlockRequest;
use crate::peer::webseed::{WebseedFileSpan, WebseedTicket};
use crate::torrent::TorrentId;

pub struct WebseedTask {
    pub task_id: u64,
    pub torrent: TorrentId,
    pub url_idx: usize,
    pub url: String,
    pub ticket: WebseedTicket,
    pub geometry: BlockInfo,
    pub multi_file: bool,
    pub file_spans: Vec<WebseedFileSpan>,
    pub blocks: Vec<(u32, BlockRequest)>,
    pub transferred: u64,
    pub now_unix: Option<i64>,
}

impl WebseedTask {
    pub fn requested_bytes(&self) -> u64 {
        self.blocks.iter().fold(0u64, |total, (_, block)| {
            total.saturating_add(u64::from(block.length))
        })
    }
}

pub struct WebseedBatchError {
    pub error: EngineError,
    pub transferred: u64,
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeMap, BTreeSet};
    use std::error::Error;
    use std::io;
    use std::time::{Duration, Instant};

    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::InfoHash;
    use tr_codec::metainfo::{TorrentFile, TorrentMetainfo};

    use crate::net::{http_client::HttpClient, ssrf::SsrfPolicy};
    use crate::seams::{EnvMode, PrivacyProfile};
    use crate::session::mediators::{decode_webseed_batch, run_webseed_batch};
    use crate::session::timers::WebseedState;
    use crate::spawner::DnsProcPool;
    use crate::torrent::{Torrent, TorrentId, TorrentState, state::TorrentEntry};

    async fn serve_block(
        s: &mut BufReader<TcpStream>,
        byte: u8,
        close: bool,
    ) -> io::Result<String> {
        let mut req = String::new();
        loop {
            let n = req.len();
            if s.read_line(&mut req).await? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            if req.get(n..) == Some("\r\n") {
                break;
            }
        }
        let conn = if close { "Connection: close\r\n" } else { "" };
        let head = format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-16383/16384\r\n\
             Content-Length: 16384\r\n{conn}\r\n"
        );
        s.get_mut().write_all(head.as_bytes()).await?;
        s.get_mut().write_all(&[byte; 16_384]).await?;
        Ok(req.to_ascii_lowercase())
    }

    #[tokio::test(flavor = "current_thread")]
    async fn run_webseed_batch_reuses_keepalive_and_skips_pad_files() -> Result<(), Box<dyn Error>>
    {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/ws", listener.local_addr()?);
        let f = |p: &str, i, is_pad| TorrentFile {
            path: p.into(),
            length: 16_384,
            begin_piece: i,
            end_piece: i + 1,
            is_pad,
        };
        let meta = TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([5; 20])),
            name: "pad".into(),
            piece_size: 16_384,
            piece_count: 3,
            pieces: vec![[5; 20]; 3],
            total_size: 49_152,
            files: vec![
                f("a.bin", 0, false),
                f(".pad/16k", 1, true),
                f("b.bin", 2, false),
            ],
            webseeds: vec![url],
            ..Default::default()
        };
        let mut t = Torrent::from_metainfo(TorrentId(5), meta)?;
        t.state = TorrentState::Running;
        let entry = TorrentEntry::new(t, String::new(), None, 0);
        let torrents = BTreeMap::from([(TorrentId(5), entry)]);
        let (mut cands, mut ws) = (BTreeSet::new(), WebseedState::default());
        ws.refresh(&torrents, &mut cands);
        let task = ws
            .next_task(&torrents, &cands, |_| true, Instant::now())
            .ok_or("missing task")?;
        let p = PrivacyProfile::UpstreamCompat;
        let env = EnvMode::Fixed(Default::default());
        let pol = SsrfPolicy::new(p, Some(true), false, 9091, &env)?;
        let client = HttpClient {
            tls: None,
            proxy: None,
            policy: &pol,
            bind: None,
            ipv6_enabled: false,
            timeout: Duration::from_secs(4),
        };
        let server = async {
            let mut s = BufReader::new(listener.accept().await?.0);
            let r1 = serve_block(&mut s, b'a', false).await?;
            let r2 = serve_block(&mut s, b'b', true).await?;
            Ok::<_, io::Error>((r1, r2))
        };
        let (mut dns, mut charged) = (DnsProcPool::new(2), 0);
        let run = run_webseed_batch(&client, &mut dns, &task, &[], p, 1, &mut charged);
        let both = async { tokio::join!(run, server) };
        let (batch, srv) = tokio::time::timeout(Duration::from_secs(5), both).await?;
        let ((raw, total), (r1, r2)) = (batch.map_err(|e| e.error)?, srv?);
        assert_eq!((charged, total), (32_768, 32_768));
        assert!(r1.starts_with("get /ws/a.bin ") && r2.starts_with("get /ws/b.bin "));
        let blocks = decode_webseed_batch(&raw)?;
        assert_eq!(blocks.len(), 3);
        assert!(
            blocks
                .first()
                .is_some_and(|(i, b)| *i == 0 && b.as_ref() == [b'a'; 16_384])
        );
        assert!(
            blocks
                .get(1)
                .is_some_and(|(i, b)| *i == 1 && b.as_ref() == [0u8; 16_384])
        );
        assert!(
            blocks
                .get(2)
                .is_some_and(|(i, b)| *i == 2 && b.as_ref() == [b'b'; 16_384])
        );
        Ok(())
    }

    async fn serve_range(s: &mut BufReader<TcpStream>, close: bool) -> io::Result<String> {
        let mut req = String::new();
        loop {
            let n = req.len();
            if s.read_line(&mut req).await? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            if req.get(n..) == Some("\r\n") {
                break;
            }
        }
        let first = req.lines().next().unwrap_or_default();
        let (byte, total): (u8, u64) = if first.starts_with("GET /ws/f000.bin ") {
            (0xA0, 24_576)
        } else if first.starts_with("GET /ws/f001.bin ") {
            (0xB1, 524_288)
        } else {
            return Err(io::Error::new(io::ErrorKind::InvalidData, first));
        };
        let range = req
            .lines()
            .find_map(|l| {
                let (k, v) = l.split_once(':')?;
                k.eq_ignore_ascii_case("range")
                    .then(|| v.trim().strip_prefix("bytes="))
                    .flatten()
            })
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing range"))?;
        let (start_s, end_s) = range
            .split_once('-')
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "bad range"))?;
        let start: u64 = start_s
            .parse()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let end: u64 = end_s
            .parse()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let len = usize::try_from(end - start + 1)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        let conn = if close { "Connection: close\r\n" } else { "" };
        let head = format!(
            "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-{end}/{total}\r\n\
             Content-Length: {len}\r\n{conn}\r\n"
        );
        s.get_mut().write_all(head.as_bytes()).await?;
        s.get_mut().write_all(&vec![byte; len]).await?;
        Ok(format!("{first} {range}"))
    }

    #[tokio::test(flavor = "current_thread")]
    async fn next_task_clones_only_overlapping_file_spans_for_200_file_torrent()
    -> Result<(), Box<dyn Error>> {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/ws", listener.local_addr()?);
        let piece_size = 524_288u32;
        let files: Vec<TorrentFile> = (0..200usize)
            .map(|i| TorrentFile {
                path: format!("f{i:03}.bin"),
                length: if i == 0 {
                    24_576
                } else {
                    u64::from(piece_size)
                },
                begin_piece: 0,
                end_piece: 1,
                is_pad: false,
            })
            .collect();
        let total_size: u64 = files.iter().map(|f| f.length).sum();
        let piece_count = u32::try_from(total_size.div_ceil(u64::from(piece_size)))?;
        let meta = TorrentMetainfo {
            info_hash: Some(InfoHash::from_bytes([7; 20])),
            name: "many".into(),
            piece_size,
            piece_count,
            pieces: vec![[7; 20]; piece_count as usize],
            total_size,
            files,
            webseeds: vec![url],
            ..Default::default()
        };
        let mut t = Torrent::from_metainfo(TorrentId(7), meta)?;
        t.state = TorrentState::Running;
        let entry = TorrentEntry::new(t, String::new(), None, 0);
        let torrents = BTreeMap::from([(TorrentId(7), entry)]);
        let (mut cands, mut ws) = (BTreeSet::new(), WebseedState::default());
        ws.refresh(&torrents, &mut cands);
        let task = ws
            .next_task(&torrents, &cands, |_| true, Instant::now())
            .ok_or("missing task")?;
        assert!(task.multi_file && task.file_spans.len() == 2);
        let p = PrivacyProfile::UpstreamCompat;
        let env = EnvMode::Fixed(Default::default());
        let pol = SsrfPolicy::new(p, Some(true), false, 9091, &env)?;
        let client = HttpClient {
            tls: None,
            proxy: None,
            policy: &pol,
            bind: None,
            ipv6_enabled: false,
            timeout: Duration::from_secs(4),
        };
        let server = async {
            let mut s = BufReader::new(listener.accept().await?.0);
            let r1 = serve_range(&mut s, false).await?;
            let r2 = serve_range(&mut s, true).await?;
            Ok::<_, io::Error>((r1, r2))
        };
        let (mut dns, mut charged) = (DnsProcPool::new(2), 0);
        let run = run_webseed_batch(&client, &mut dns, &task, &[], p, 1, &mut charged);
        let (batch, srv) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(run, server) })
                .await?;
        let (raw, total) = batch.map_err(|e| e.error)?;
        let (r1, r2) = srv?;
        assert!(r1.starts_with("GET /ws/f000.bin ") && r1.ends_with(" 0-24575"));
        assert!(r2.starts_with("GET /ws/f001.bin ") && r2.ends_with(" 0-499711"));
        assert_eq!((charged, total), (524_288, 524_288));
        let blocks = decode_webseed_batch(&raw)?;
        assert_eq!(blocks.len(), 32);
        assert!(
            blocks
                .first()
                .is_some_and(|(i, b)| *i == 0 && b.as_ref() == [0xA0; 16_384])
        );
        let mut cross = vec![0xA0u8; 8_192];
        cross.extend_from_slice(&[0xB1u8; 8_192]);
        assert!(
            blocks
                .get(1)
                .is_some_and(|(i, b)| *i == 1 && b.as_ref() == cross.as_slice())
        );
        assert!(
            blocks
                .get(2..)
                .is_some_and(|rest| rest.iter().all(|(_, b)| b.as_ref() == [0xB1; 16_384]))
        );
        Ok(())
    }
}
