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
                let bytes = self
                    .get_range(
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
