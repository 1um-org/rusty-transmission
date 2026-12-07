use super::*;

impl HttpWebseedFetch<'_, '_> {
    /// Fetch and assemble a piece-local block using the torrent's ordered file spans.
    pub async fn fetch_block(
        &mut self,
        geometry: BlockInfo,
        layout: &FilePieceMap,
        files: &[TorrentFile],
        block: BlockRequest,
    ) -> Result<Bytes, EngineError> {
        let mut transferred = 0;
        self.fetch_block_accounted(geometry, layout, files, block, &mut transferred)
            .await
    }

    pub async fn fetch_block_accounted(
        &mut self,
        geometry: BlockInfo,
        layout: &FilePieceMap,
        files: &[TorrentFile],
        block: BlockRequest,
        transferred: &mut u64,
    ) -> Result<Bytes, EngineError> {
        self.fetch_block_inner(None, geometry, layout, files, block, transferred)
            .await
    }

    /// Like `fetch_block_accounted`, reusing idle HTTP/1.1 connections from `idle`.
    pub async fn fetch_block_accounted_keepalive(
        &mut self,
        idle: &mut KeepAlive,
        geometry: BlockInfo,
        layout: &FilePieceMap,
        files: &[TorrentFile],
        block: BlockRequest,
        transferred: &mut u64,
    ) -> Result<Bytes, EngineError> {
        self.fetch_block_inner(Some(idle), geometry, layout, files, block, transferred)
            .await
    }

    async fn fetch_block_inner(
        &mut self,
        mut idle: Option<&mut KeepAlive>,
        geometry: BlockInfo,
        layout: &FilePieceMap,
        files: &[TorrentFile],
        block: BlockRequest,
        transferred: &mut u64,
    ) -> Result<Bytes, EngineError> {
        let end_in_piece = u64::from(block.offset) + u64::from(block.length);
        let valid = (1..=BlockInfo::BLOCK_SIZE).contains(&block.length)
            && end_in_piece <= u64::from(geometry.piece_size_at(block.piece))
            && files.len() == layout.file_count()
            && geometry.total_size() == layout.total_size();
        if !valid {
            return Err(invalid("invalid webseed block or file layout"));
        }
        let mut offset = geometry.piece_loc(block.piece, block.offset, 0).byte;
        let end = offset + u64::from(block.length);
        within_timeout(async {
            let start = offset;
            let mut assembled = BytesMut::new();
            while offset < end {
                let (index, file_offset) = layout
                    .file_offset(offset)
                    .ok_or_else(|| invalid("webseed block has no file"))?;
                let file = files
                    .get(index)
                    .ok_or_else(|| invalid("webseed file index is out of range"))?;
                let span = layout
                    .byte_span_for_file(index)
                    .filter(|span| span.end - span.begin == file.length)
                    .ok_or_else(|| invalid("inconsistent webseed file span"))?;
                let length = (end.min(span.end) - offset) as u32;
                if file.is_pad {
                    if offset == start && offset + u64::from(length) == end {
                        return Ok(Bytes::from(vec![0u8; length as usize]));
                    }
                    assembled.resize(assembled.len() + length as usize, 0);
                    offset += u64::from(length);
                    continue;
                }
                let bytes = self
                    .get_range_with(
                        idle.as_deref_mut(),
                        &file.path,
                        file_offset,
                        length,
                        files.len() > 1,
                        transferred,
                    )
                    .await?;
                if offset == start && offset + u64::from(length) == end {
                    return Ok(bytes);
                }
                assembled.extend_from_slice(&bytes);
                offset += u64::from(length);
            }
            Ok(assembled.freeze())
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use std::error::Error;
    use std::io;
    use std::time::Duration;

    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::geometry::{BlockInfo, FilePieceMap};
    use tr_codec::metainfo::TorrentFile;

    use crate::net::http_client::HttpClient;
    use crate::net::http_pool::KeepAlive;
    use crate::net::ssrf::SsrfPolicy;
    use crate::peer::BlockRequest;
    use crate::peer::webseed::{HttpWebseedFetch, Webseed};
    use crate::seams::{EnvMode, PrivacyProfile};
    use crate::spawner::DnsProcPool;

    type TestResult = Result<(), Box<dyn Error>>;

    async fn read_http_req(stream: &mut BufReader<TcpStream>) -> io::Result<String> {
        let mut raw = String::new();
        loop {
            let before = raw.len();
            if stream.read_line(&mut raw).await? == 0 {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            if raw.get(before..) == Some("\r\n") {
                return Ok(raw.to_ascii_lowercase());
            }
        }
    }

    fn make_file(path: &str, length: u64, is_pad: bool) -> TorrentFile {
        TorrentFile {
            path: path.into(),
            length,
            begin_piece: 0,
            end_piece: 1,
            is_pad,
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn pad_files_are_zero_filled_and_keepalive_reuses_socket() -> TestResult {
        let listener = TcpListener::bind("127.0.0.1:0").await?;
        let url = format!("http://{}/ws", listener.local_addr()?);
        let profile = PrivacyProfile::UpstreamCompat;
        let policy = SsrfPolicy::new(
            profile,
            Some(true),
            false,
            9091,
            &EnvMode::Fixed(Default::default()),
        )?;
        let client = HttpClient {
            tls: None,
            proxy: None,
            policy: &policy,
            bind: None,
            ipv6_enabled: false,
            timeout: Duration::from_secs(4),
        };
        let files = vec![
            make_file("a.bin", 2, false),
            make_file(".pad/2", 2, true),
            make_file("b.bin", 2, false),
            make_file(".pad/4", 4, true),
        ];
        let geometry = BlockInfo::new(10, 16_384)?;
        let layout = FilePieceMap::from_file_sizes(&geometry, &[2, 2, 2, 4])?;
        let seed = Webseed::from_url(url)?;
        let mut dns = DnsProcPool::new(2);
        let mut idle = KeepAlive::default();
        let mut fetcher = HttpWebseedFetch {
            seed: &seed,
            client: &client,
            dns: &mut dns,
            profile,
            cookies: &[],
            now_unix: 1,
        };
        let serve = async {
            let (socket, _) = listener.accept().await?;
            let mut stream = BufReader::new(socket);
            let r1 = read_http_req(&mut stream).await?;
            let resp1 = concat!(
                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-1/2\r\n",
                "Content-Length: 2\r\n\r\nab",
            );
            stream.get_mut().write_all(resp1.as_bytes()).await?;
            let r2 = read_http_req(&mut stream).await?;
            let resp2 = concat!(
                "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-1/2\r\n",
                "Content-Length: 2\r\nConnection: close\r\n\r\ncd",
            );
            stream.get_mut().write_all(resp2.as_bytes()).await?;
            Ok::<_, io::Error>((r1, r2))
        };
        let fetch = async {
            let mut transferred = 0;
            let mixed = fetcher
                .fetch_block_accounted_keepalive(
                    &mut idle,
                    geometry,
                    &layout,
                    &files,
                    BlockRequest {
                        piece: 0,
                        offset: 0,
                        length: 6,
                    },
                    &mut transferred,
                )
                .await?;
            let pure_pad = fetcher
                .fetch_block_accounted_keepalive(
                    &mut idle,
                    geometry,
                    &layout,
                    &files,
                    BlockRequest {
                        piece: 0,
                        offset: 6,
                        length: 4,
                    },
                    &mut transferred,
                )
                .await?;
            Ok::<_, crate::error::EngineError>((mixed, pure_pad, transferred))
        };
        let (served, fetched) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(serve, fetch) })
                .await
                .map_err(|e| io::Error::new(io::ErrorKind::TimedOut, e))?;
        let (r1, r2) = served?;
        let (mixed, pure_pad, transferred) = fetched?;
        assert!(r1.starts_with("get /ws/a.bin "));
        assert!(r2.starts_with("get /ws/b.bin "));
        assert_eq!(mixed.as_ref(), b"ab\0\0cd");
        assert_eq!(pure_pad.as_ref(), &[0, 0, 0, 0]);
        assert_eq!(transferred, 4);
        Ok(())
    }
}
