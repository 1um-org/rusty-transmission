use super::range::resolve_span;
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

#[cfg(test)]
#[path = "webseed_accounted_tests.rs"]
mod tests;
