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

    /// Fetch and assemble a block using only the precomputed overlapping file spans.
    pub async fn fetch_block_spans_keepalive(
        &mut self,
        idle: &mut KeepAlive,
        geometry: BlockInfo,
        spans: (&[WebseedFileSpan], bool),
        block: BlockRequest,
        lazy_tls: Option<(&EnvMode, &mut Option<SharedTlsConfig>)>,
        transferred: &mut u64,
    ) -> Result<Bytes, EngineError> {
        let (spans, multi_file) = spans;
        let end_in_piece = u64::from(block.offset) + u64::from(block.length);
        let offset = geometry.piece_loc(block.piece, block.offset, 0).byte;
        let end = offset + u64::from(block.length);
        let valid = block.piece < geometry.piece_count()
            && (1..=BlockInfo::BLOCK_SIZE).contains(&block.length)
            && end_in_piece <= u64::from(geometry.piece_size_at(block.piece))
            && end <= geometry.total_size();
        if !valid {
            return Err(invalid("invalid webseed block or file layout"));
        }
        self.fetch_block_with(
            Some(idle),
            (offset, end),
            multi_file,
            lazy_tls,
            transferred,
            |off| {
                let idx = spans.partition_point(|s| s.end <= off);
                let span = spans
                    .get(idx)
                    .filter(|s| s.begin <= off && off < s.end)
                    .ok_or_else(|| invalid("webseed block has no file"))?;
                let len = (end.min(span.end) - off) as u32;
                Ok((span.path.as_str(), off - span.begin, len, span.is_pad))
            },
        )
        .await
    }

    async fn fetch_block_inner(
        &mut self,
        idle: Option<&mut KeepAlive>,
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
        let offset = geometry.piece_loc(block.piece, block.offset, 0).byte;
        let end = offset + u64::from(block.length);
        self.fetch_block_with(
            idle,
            (offset, end),
            files.len() > 1,
            None,
            transferred,
            |off| {
                let (index, file_offset) = layout
                    .file_offset(off)
                    .ok_or_else(|| invalid("webseed block has no file"))?;
                let file = files
                    .get(index)
                    .ok_or_else(|| invalid("webseed file index is out of range"))?;
                let span = layout
                    .byte_span_for_file(index)
                    .filter(|span| span.end - span.begin == file.length)
                    .ok_or_else(|| invalid("inconsistent webseed file span"))?;
                let len = (end.min(span.end) - off) as u32;
                Ok((file.path.as_str(), file_offset, len, file.is_pad))
            },
        )
        .await
    }

    async fn fetch_block_with<'a, F>(
        &mut self,
        mut idle: Option<&mut KeepAlive>,
        range: (u64, u64),
        multi_file: bool,
        mut lazy_tls: Option<(&EnvMode, &mut Option<SharedTlsConfig>)>,
        transferred: &mut u64,
        resolve: F,
    ) -> Result<Bytes, EngineError>
    where
        F: Fn(u64) -> Result<(&'a str, u64, u32, bool), EngineError>,
    {
        let (mut offset, end) = range;
        within_timeout(async {
            let (start, mut assembled) = (offset, BytesMut::new());
            while offset < end {
                let (path, file_offset, length, is_pad) = resolve(offset)?;
                let next = offset + u64::from(length);
                if is_pad {
                    if offset == start && next == end {
                        return Ok(Bytes::from(vec![0u8; length as usize]));
                    }
                    assembled.resize(assembled.len() + length as usize, 0);
                } else {
                    let lazy = lazy_tls.as_mut().map(|(env, slot)| {
                        let env: &EnvMode = env;
                        let slot: &mut Option<SharedTlsConfig> = slot;
                        (env, slot)
                    });
                    let bytes = self
                        .get_range_with(
                            idle.as_deref_mut(),
                            (path, multi_file),
                            (file_offset, length),
                            lazy,
                            transferred,
                        )
                        .await?;
                    if offset == start && next == end {
                        return Ok(bytes);
                    }
                    assembled.extend_from_slice(&bytes);
                }
                offset = next;
            }
            Ok(assembled.freeze())
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use std::{error::Error, io, time::Duration};

    use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
    use tokio::net::{TcpListener, TcpStream};
    use tr_codec::geometry::{BlockInfo, FilePieceMap};
    use tr_codec::metainfo::TorrentFile;

    use crate::net::{http_client::HttpClient, http_pool::KeepAlive, ssrf::SsrfPolicy};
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
        let (seed, mut dns, mut idle) = (
            Webseed::from_url(url)?,
            DnsProcPool::new(2),
            KeepAlive::default(),
        );
        let mut fetcher = HttpWebseedFetch {
            seed: &seed,
            client: &client,
            dns: &mut dns,
            profile,
            cookies: &[],
            now_unix: 1,
        };
        let serve = async {
            let mut stream = BufReader::new(listener.accept().await?.0);
            let r1 = read_http_req(&mut stream).await?;
            let resp1 = "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-1/2\r\nContent-Length: 2\r\n\r\nab";
            stream.get_mut().write_all(resp1.as_bytes()).await?;
            let r2 = read_http_req(&mut stream).await?;
            let resp2 = "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes 0-1/2\r\nContent-Length: 2\r\nConnection: close\r\n\r\ncd";
            stream.get_mut().write_all(resp2.as_bytes()).await?;
            Ok::<_, io::Error>((r1, r2))
        };
        let fetch = async {
            let (mut tx, mut out) = (0, Vec::new());
            for (offset, length) in [(0, 6), (6, 4)] {
                let req = BlockRequest {
                    piece: 0,
                    offset,
                    length,
                };
                out.push(
                    fetcher
                        .fetch_block_accounted_keepalive(
                            &mut idle, geometry, &layout, &files, req, &mut tx,
                        )
                        .await?,
                );
            }
            Ok::<_, crate::error::EngineError>((out, tx))
        };
        let (served, fetched) =
            tokio::time::timeout(Duration::from_secs(5), async { tokio::join!(serve, fetch) })
                .await
                .map_err(|e| io::Error::new(io::ErrorKind::TimedOut, e))?;
        let ((r1, r2), (out, transferred)) = (served?, fetched?);
        assert!(r1.starts_with("get /ws/a.bin ") && r2.starts_with("get /ws/b.bin "));
        assert_eq!(
            out.first().map(|b| b.as_ref()),
            Some(b"ab\0\0cd".as_slice())
        );
        assert_eq!(out.get(1).map(|b| b.as_ref()), Some([0u8; 4].as_slice()));
        assert_eq!(transferred, 4);
        Ok(())
    }
}
