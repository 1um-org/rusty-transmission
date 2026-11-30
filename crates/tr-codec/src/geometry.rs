use core::cmp::Ordering;

use crate::CodecError;

/// Half-open index or byte range `[begin, end)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span<T> {
    pub begin: T,
    pub end: T,
}

/// Byte, piece, and block coordinates of a position within a torrent.
#[derive(Debug, Clone, Copy, Default)]
pub struct Location {
    pub byte: u64,
    pub piece: u32,
    pub piece_offset: u32,
    pub block: u32,
    pub block_offset: u32,
}

impl PartialEq for Location {
    fn eq(&self, other: &Self) -> bool {
        self.byte == other.byte
    }
}
impl Eq for Location {}
impl PartialOrd for Location {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for Location {
    fn cmp(&self, other: &Self) -> Ordering {
        self.byte.cmp(&other.byte)
    }
}

/// Piece and 16 KiB block geometry for a torrent's byte stream.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BlockInfo {
    total_size: u64,
    n_blocks: u32,
    n_pieces: u32,
    final_block_size: u32,
    piece_size: u32,
    final_piece_size: u32,
}

impl BlockInfo {
    /// Standard BitTorrent request block size (16 KiB).
    pub const BLOCK_SIZE: u32 = 16_384;

    /// Constructs geometry for `total_size` bytes with `piece_size`-byte pieces.
    pub fn new(total_size: u64, piece_size: u32) -> Result<Self, CodecError> {
        if piece_size == 0 {
            return Ok(Self::default());
        }
        if piece_size < Self::BLOCK_SIZE {
            return Err(CodecError::Invalid(
                "piece_size must be 0 or >= 16384".into(),
            ));
        }
        Ok(Self {
            total_size,
            n_blocks: checked_count(total_size, Self::BLOCK_SIZE)?,
            n_pieces: checked_count(total_size, piece_size)?,
            final_block_size: non_zero_rem(total_size, Self::BLOCK_SIZE),
            piece_size,
            final_piece_size: non_zero_rem(total_size, piece_size),
        })
    }

    pub const fn is_initialized(&self) -> bool {
        self.piece_size != 0
    }
    pub const fn total_size(&self) -> u64 {
        self.total_size
    }
    pub const fn piece_count(&self) -> u32 {
        self.n_pieces
    }
    pub const fn block_count(&self) -> u32 {
        self.n_blocks
    }
    pub const fn piece_size(&self) -> u32 {
        self.piece_size
    }

    /// Size in bytes of `piece`, accounting for a shorter final piece.
    pub fn piece_size_at(&self, piece: u32) -> u32 {
        if !self.is_initialized() {
            return 0;
        }
        size_at(piece, self.n_pieces, self.piece_size, self.final_piece_size)
    }

    /// Size in bytes of `block`, accounting for a shorter final block.
    pub fn block_size_at(&self, block: u32) -> u32 {
        if !self.is_initialized() {
            return 0;
        }
        size_at(
            block,
            self.n_blocks,
            Self::BLOCK_SIZE,
            self.final_block_size,
        )
    }

    /// Location of the torrent's `byte_idx`th byte.
    pub fn byte_loc(&self, byte_idx: u64) -> Location {
        if !self.is_initialized() {
            return Location::default();
        }
        let bs = u64::from(Self::BLOCK_SIZE);
        let ps = u64::from(self.piece_size);
        let block = sat_u32(byte_idx / bs);
        let piece = sat_u32(byte_idx / ps);
        let block_offset = sat_u32(byte_idx.saturating_sub(u64::from(block).saturating_mul(bs)));
        let piece_offset = sat_u32(byte_idx.saturating_sub(u64::from(piece).saturating_mul(ps)));
        Location {
            byte: byte_idx,
            piece,
            piece_offset,
            block,
            block_offset,
        }
    }

    /// Location of the first byte in `block`.
    pub fn block_loc(&self, block: u32) -> Location {
        self.byte_loc(u64::from(block).saturating_mul(u64::from(Self::BLOCK_SIZE)))
    }

    /// Location of the last byte in `block`.
    pub fn block_last_loc(&self, block: u32) -> Location {
        let base = u64::from(block).saturating_mul(u64::from(Self::BLOCK_SIZE));
        self.byte_loc(base.saturating_add(u64::from(self.block_size_at(block)).saturating_sub(1)))
    }

    /// Location of `piece` plus `offset` and `length`.
    pub fn piece_loc(&self, piece: u32, offset: u32, length: u32) -> Location {
        let base = u64::from(piece).saturating_mul(u64::from(self.piece_size));
        self.byte_loc(
            base.saturating_add(u64::from(offset))
                .saturating_add(u64::from(length)),
        )
    }

    fn piece_last_loc(&self, piece: u32) -> Location {
        let base = u64::from(piece).saturating_mul(u64::from(self.piece_size));
        self.byte_loc(base.saturating_add(u64::from(self.piece_size_at(piece)).saturating_sub(1)))
    }

    /// Half-open block index span `[begin, end)` covered by `piece`.
    pub fn block_span_for_piece(&self, piece: u32) -> Span<u32> {
        if !self.is_initialized() {
            return Span { begin: 0, end: 0 };
        }
        let begin = self.piece_loc(piece, 0, 0).block;
        let end = self.piece_last_loc(piece).block.saturating_add(1);
        Span { begin, end }
    }

    /// Half-open byte offset span `[begin, end)` covered by `piece`.
    pub fn byte_span_for_piece(&self, piece: u32) -> Span<u64> {
        if !self.is_initialized() {
            return Span { begin: 0, end: 0 };
        }
        let begin = self.piece_loc(piece, 0, 0).byte;
        let end = begin.saturating_add(u64::from(self.piece_size_at(piece)));
        Span { begin, end }
    }
}

/// Mapping between torrent files, byte spans, and piece spans.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FilePieceMap {
    file_bytes: Vec<Span<u64>>,
    file_pieces: Vec<Span<u32>>,
    edge_pieces: Vec<u32>,
    total_size: u64,
}

impl FilePieceMap {
    /// Builds a file-to-piece map from `block_info` and ordered `file_sizes`.
    pub fn from_file_sizes(block_info: &BlockInfo, file_sizes: &[u64]) -> Result<Self, CodecError> {
        let mut file_bytes = Vec::with_capacity(file_sizes.len());
        let mut file_pieces = Vec::with_capacity(file_sizes.len());
        let mut edge_pieces = Vec::new();
        let piece_count = block_info.piece_count();
        let mut offset: u64 = 0;
        for &file_size in file_sizes {
            let begin_byte = offset;
            let end_byte = begin_byte
                .checked_add(file_size)
                .ok_or_else(|| CodecError::Invalid("file sizes overflow u64".into()))?;
            file_bytes.push(Span {
                begin: begin_byte,
                end: end_byte,
            });

            if piece_count == 0 {
                file_pieces.push(Span { begin: 0, end: 0 });
            } else {
                let last_piece = piece_count.saturating_sub(1);
                let begin_piece = block_info.byte_loc(begin_byte).piece.min(last_piece);
                edge_pieces.push(begin_piece);
                let end_piece = if file_size != 0 {
                    let final_piece = block_info.byte_loc(end_byte.saturating_sub(1)).piece;
                    edge_pieces.push(final_piece);
                    final_piece.saturating_add(1)
                } else {
                    begin_piece.saturating_add(1)
                };
                file_pieces.push(Span {
                    begin: begin_piece,
                    end: end_piece,
                });
            }
            offset = end_byte;
        }
        edge_pieces.sort_unstable();
        edge_pieces.dedup();
        Ok(Self {
            file_bytes,
            file_pieces,
            edge_pieces,
            total_size: offset,
        })
    }

    pub fn file_count(&self) -> usize {
        self.file_pieces.len()
    }
    pub const fn total_size(&self) -> u64 {
        self.total_size
    }
    pub fn piece_span_for_file(&self, file: usize) -> Option<Span<u32>> {
        self.file_pieces.get(file).copied()
    }
    pub fn byte_span_for_file(&self, file: usize) -> Option<Span<u64>> {
        self.file_bytes.get(file).copied()
    }
    pub fn edge_pieces(&self) -> &[u32] {
        &self.edge_pieces
    }

    /// Maps a torrent byte `offset` to `(file_index, offset_within_file)`.
    pub fn file_offset(&self, offset: u64) -> Option<(usize, u64)> {
        if offset >= self.total_size {
            return None;
        }
        let idx = self.file_bytes.partition_point(|s| s.end <= offset);
        self.file_bytes
            .get(idx)
            .and_then(|s| offset.checked_sub(s.begin).map(|r| (idx, r)))
    }

    /// Half-open file index span `[begin, end)` overlapping `piece`.
    pub fn file_span_for_piece(&self, piece: u32) -> Span<usize> {
        let begin = self.file_pieces.partition_point(|s| s.end <= piece);
        let end = self.file_pieces.partition_point(|s| s.begin <= piece);
        Span { begin, end }
    }
}

fn checked_count(total: u64, unit: u32) -> Result<u32, CodecError> {
    let max = u32::MAX as usize;
    u32::try_from(total.div_ceil(u64::from(unit))).map_err(|_| CodecError::TooLarge { max })
}

fn size_at(idx: u32, count: u32, regular: u32, final_sz: u32) -> u32 {
    if count == 0 {
        0
    } else if idx.checked_add(1) == Some(count) {
        final_sz
    } else {
        regular
    }
}

fn non_zero_rem(total: u64, divisor: u32) -> u32 {
    match u32::try_from(total % u64::from(divisor)) {
        Ok(rem) if rem != 0 => rem,
        _ => divisor,
    }
}

fn sat_u32(val: u64) -> u32 {
    match u32::try_from(val) {
        Ok(n) => n,
        Err(_) => u32::MAX,
    }
}
