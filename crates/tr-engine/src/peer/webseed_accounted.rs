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
        lazy_tls: Option<(&EnvMode, &mut LazyTls)>,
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
            |off| resolve_span(spans, off, end),
        )
        .await
    }

    /// Fetch contiguous runs of blocks up to `ResponseKind::Webseed.cap()`, splitting at file
    /// boundaries and zero-filling `.pad` files without HTTP requests, then slice back into
    /// per-block `Bytes`.
    pub async fn fetch_blocks_coalesced_keepalive(
        &mut self,
        idle: &mut KeepAlive,
        geometry: BlockInfo,
        spans: (&[WebseedFileSpan], bool),
        blocks: &[(u32, BlockRequest)],
        lazy_tls: Option<(&EnvMode, &mut LazyTls)>,
        transferred: &mut u64,
    ) -> Result<Vec<(u32, Bytes)>, EngineError> {
        if blocks.is_empty() {
            return Ok(Vec::new());
        }
        let max_run = u64::try_from(ResponseKind::Webseed.cap()).unwrap_or(u64::MAX);
        type CoalescedRun = (u64, u64, Vec<(u32, u64, u64)>);
        let mut runs: Vec<CoalescedRun> = Vec::new();
        for &(idx, block) in blocks {
            let end_in_piece = u64::from(block.offset) + u64::from(block.length);
            let begin = geometry.piece_loc(block.piece, block.offset, 0).byte;
            let end = begin + u64::from(block.length);
            let valid = block.piece < geometry.piece_count()
                && (1..=BlockInfo::BLOCK_SIZE).contains(&block.length)
                && end_in_piece <= u64::from(geometry.piece_size_at(block.piece))
                && end <= geometry.total_size();
            if !valid {
                return Err(invalid("invalid webseed block or file layout"));
            }
            if let Some((_, run_end, run_blocks)) = runs
                .last_mut()
                .filter(|(rs, re, _)| *re == begin && end.saturating_sub(*rs) <= max_run)
            {
                *run_end = end;
                run_blocks.push((idx, begin, end));
            } else {
                runs.push((begin, end, vec![(idx, begin, end)]));
            }
        }
        let (spans, multi_file) = spans;
        let mut lazy_tls = lazy_tls;
        within_timeout(async {
            let mut out = Vec::with_capacity(blocks.len());
            for (run_start, run_end, run_blocks) in runs {
                let run_bytes = self
                    .fetch_coalesced_run(
                        idle,
                        (run_start, run_end),
                        (spans, multi_file),
                        lazy_tls.as_mut().map(|(e, s)| (&**e, &mut **s)),
                        transferred,
                    )
                    .await?;
                for (idx, b_begin, b_end) in run_blocks {
                    let rel_start = usize::try_from(b_begin - run_start)
                        .map_err(|_| invalid("webseed slice start overflow"))?;
                    let rel_end = usize::try_from(b_end - run_start)
                        .map_err(|_| invalid("webseed slice end overflow"))?;
                    let slice = run_bytes
                        .get(rel_start..rel_end)
                        .ok_or_else(|| invalid("webseed slice out of bounds"))?;
                    out.push((idx, run_bytes.slice_ref(slice)));
                }
            }
            Ok(out)
        })
        .await
    }

    async fn fetch_coalesced_run(
        &mut self,
        idle: &mut KeepAlive,
        (run_start, run_end): (u64, u64),
        (spans, multi_file): (&[WebseedFileSpan], bool),
        mut lazy_tls: Option<(&EnvMode, &mut LazyTls)>,
        transferred: &mut u64,
    ) -> Result<Bytes, EngineError> {
        let run_len = usize::try_from(run_end - run_start)
            .map_err(|_| invalid("webseed coalesced run too large"))?;
        let mut offset = run_start;
        let mut assembled = BytesMut::new();
        while offset < run_end {
            let (path, file_offset, length, is_pad) = resolve_span(spans, offset, run_end)?;
            let next = offset + u64::from(length);
            if is_pad {
                if offset == run_start && next == run_end {
                    return Ok(Bytes::from(vec![0u8; length as usize]));
                }
                if assembled.is_empty() {
                    assembled.reserve(run_len);
                }
                assembled.resize(assembled.len() + length as usize, 0);
            } else {
                let lazy = lazy_tls.as_mut().map(|(env, slot)| (&**env, &mut **slot));
                let bytes = self
                    .get_range_with(
                        Some(idle),
                        (path, multi_file),
                        (file_offset, length),
                        lazy,
                        transferred,
                    )
                    .await?;
                if offset == run_start && next == run_end {
                    return Ok(bytes);
                }
                if assembled.is_empty() {
                    assembled.reserve(run_len);
                }
                assembled.extend_from_slice(&bytes);
            }
            offset = next;
        }
        Ok(assembled.freeze())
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
        mut lazy_tls: Option<(&EnvMode, &mut LazyTls)>,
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
                        let slot: &mut LazyTls = slot;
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

fn resolve_span(
    spans: &[WebseedFileSpan],
    off: u64,
    end: u64,
) -> Result<(&str, u64, u32, bool), EngineError> {
    let idx = spans.partition_point(|s| s.end <= off);
    let span = spans
        .get(idx)
        .filter(|s| s.begin <= off && off < s.end)
        .ok_or_else(|| invalid("webseed block has no file"))?;
    let len = u32::try_from(end.min(span.end) - off)
        .map_err(|_| invalid("webseed span length overflow"))?;
    Ok((span.path.as_str(), off - span.begin, len, span.is_pad))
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
            dns: crate::net::dns::DnsSource::Pool(&mut dns),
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

    #[tokio::test(flavor = "current_thread")]
    async fn coalesced_fetch_splits_at_one_mib_cap_and_gaps_and_classifies_errors() -> TestResult {
        use crate::net::http_caps::ResponseKind;
        use crate::peer::webseed::{WebseedErrorReason, WebseedFileSpan, classify_error};
        use http::StatusCode;
        use std::time::Instant;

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
        let (seed, mut dns, mut idle) = (
            Webseed::from_url(url)?,
            DnsProcPool::new(2),
            KeepAlive::default(),
        );
        // 65 contiguous 16 KiB blocks = 1 MiB + 16 KiB -> must split at 64 blocks (1 MiB) + 1 block,
        // plus 1 non-contiguous block after a gap.
        let total_blocks = 67u32;
        let piece_size = total_blocks * 16_384;
        let geometry = BlockInfo::new(u64::from(piece_size), 16_384)?;
        let spans = vec![WebseedFileSpan {
            begin: 0,
            end: u64::from(piece_size),
            path: "big.bin".into(),
            is_pad: false,
        }];
        let mut blocks: Vec<(u32, BlockRequest)> = (0..65u32)
            .map(|i| {
                (
                    i,
                    BlockRequest {
                        piece: 0,
                        offset: i * 16_384,
                        length: 16_384,
                    },
                )
            })
            .collect();
        blocks.push((
            66,
            BlockRequest {
                piece: 0,
                offset: 66 * 16_384,
                length: 16_384,
            },
        ));
        let server = async {
            let mut s = BufReader::new(listener.accept().await?.0);
            let mut reqs = Vec::new();
            for (expected_len, close) in [
                (ResponseKind::Webseed.cap(), false),
                (16_384, false),
                (16_384, true),
            ] {
                let req = read_http_req(&mut s).await?;
                let range_line = req
                    .lines()
                    .find(|l| l.starts_with("range: bytes="))
                    .unwrap_or_default()
                    .to_owned();
                let suffix = range_line
                    .strip_prefix("range: bytes=")
                    .unwrap_or_default()
                    .to_owned();
                reqs.push(range_line);
                let conn = if close { "Connection: close\r\n" } else { "" };
                let head = format!(
                    "HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {suffix}/{piece_size}\r\n\
                     Content-Length: {expected_len}\r\n{conn}\r\n"
                );
                s.get_mut().write_all(head.as_bytes()).await?;
                s.get_mut().write_all(&vec![0x5Au8; expected_len]).await?;
            }
            Ok::<_, io::Error>(reqs)
        };
        let mut fetcher = HttpWebseedFetch {
            seed: &seed,
            client: &client,
            dns: crate::net::dns::DnsSource::Pool(&mut dns),
            profile,
            cookies: &[],
            now_unix: 1,
        };
        let mut transferred = 0;
        let fetch = fetcher.fetch_blocks_coalesced_keepalive(
            &mut idle,
            geometry,
            (&spans, false),
            &blocks,
            None,
            &mut transferred,
        );
        let (res, srv) = tokio::time::timeout(Duration::from_secs(5), async {
            tokio::join!(fetch, server)
        })
        .await
        .map_err(|e| io::Error::new(io::ErrorKind::TimedOut, e))?;
        let out = res?;
        let reqs = srv?;
        assert_eq!(reqs.len(), 3);
        assert_eq!(
            reqs.first().map(String::as_str),
            Some("range: bytes=0-1048575")
        );
        assert_eq!(
            reqs.get(1).map(String::as_str),
            Some("range: bytes=1048576-1064959")
        );
        assert_eq!(
            reqs.get(2).map(String::as_str),
            Some("range: bytes=1081344-1097727")
        );
        assert_eq!(out.len(), 66);
        assert_eq!(transferred, 66u64 * 16_384);

        // Verify 404 triggers immediate long quarantine, while 503 uses transient escalation.
        let mut seed_404 = Webseed::from_url(format!("http://{}/missing", listener.local_addr()?))?;
        let now = Instant::now();
        let t1 = seed_404.try_start(now).ok_or("ticket")?;
        let err_404: crate::error::EngineError = io::Error::new(
            io::ErrorKind::InvalidData,
            super::WebseedFetchError::HttpStatus(StatusCode::NOT_FOUND),
        )
        .into();
        assert_eq!(
            classify_error(&err_404),
            (WebseedErrorReason::HttpStatus, true)
        );
        assert_eq!(
            seed_404.finish_with_error(t1, Some(&err_404), now),
            (true, Some(WebseedErrorReason::HttpStatus))
        );
        assert_eq!(seed_404.available(now + Duration::from_secs(119)), 0);
        assert_eq!(seed_404.available(now + Duration::from_secs(120)), 1);

        let err_503: crate::error::EngineError = io::Error::new(
            io::ErrorKind::InvalidData,
            super::WebseedFetchError::HttpStatus(StatusCode::SERVICE_UNAVAILABLE),
        )
        .into();
        assert_eq!(
            classify_error(&err_503),
            (WebseedErrorReason::HttpStatus, false)
        );
        Ok(())
    }
}
