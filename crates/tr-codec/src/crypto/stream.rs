use crate::CodecError;

const CRC32C_POLY: u32 = 0x82f6_3b78;

const fn crc32c_entry(byte: u32) -> u32 {
    let (mut crc, mut bit) = (byte, 0);
    while bit < 8 {
        crc = if (crc & 1) != 0 {
            (crc >> 1) ^ CRC32C_POLY
        } else {
            crc >> 1
        };
        bit += 1;
    }
    crc
}

macro_rules! crc32c_rows {
    ($($base:expr),* $(,)?) => {[$(
        crc32c_entry($base), crc32c_entry($base + 1), crc32c_entry($base + 2), crc32c_entry($base + 3),
        crc32c_entry($base + 4), crc32c_entry($base + 5), crc32c_entry($base + 6), crc32c_entry($base + 7),
        crc32c_entry($base + 8), crc32c_entry($base + 9), crc32c_entry($base + 10), crc32c_entry($base + 11),
        crc32c_entry($base + 12), crc32c_entry($base + 13), crc32c_entry($base + 14), crc32c_entry($base + 15),
    )*]};
}

const fn build_crc32c_table() -> [u32; 256] {
    crc32c_rows!(
        0x00, 0x10, 0x20, 0x30, 0x40, 0x50, 0x60, 0x70, 0x80, 0x90, 0xa0, 0xb0, 0xc0, 0xd0, 0xe0,
        0xf0
    )
}

const CRC32C_TABLE: [u32; 256] = build_crc32c_table();

/// Computes the Castagnoli CRC-32C checksum matching `madler-crcany/crc32iscsi.c`.
#[must_use]
pub fn crc32c(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in data {
        crc = (crc >> 8)
            ^ CRC32C_TABLE
                .get(usize::from((crc as u8) ^ b))
                .copied()
                .unwrap_or(0);
    }
    !crc
}

/// RC4 stream cipher (used for BitTorrent MSE/PE obfuscation).
#[derive(Clone)]
pub struct Rc4 {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4 {
    /// Initializes RC4 state from `key`; rejects empty keys.
    pub fn new(key: &[u8]) -> Result<Self, CodecError> {
        if key.is_empty() {
            return Err(CodecError::Invalid("empty rc4 key".into()));
        }
        let mut s = [0u8; 256];
        for (idx, slot) in s.iter_mut().enumerate() {
            *slot = idx as u8;
        }
        let mut j = 0u8;
        let mut key_iter = key.iter().copied().cycle();
        for i in 0..256usize {
            let Some(si) = s.get(i).copied() else { break };
            j = j
                .wrapping_add(si)
                .wrapping_add(key_iter.next().unwrap_or(0));
            s.swap(i, usize::from(j));
        }
        Ok(Self { s, i: 0, j: 0 })
    }

    /// Initializes RC4 state and discards the first 1024 keystream bytes (MSE/PE).
    pub fn new_mse(key: &[u8]) -> Result<Self, CodecError> {
        let mut rc4 = Self::new(key)?;
        rc4.discard(1024);
        Ok(rc4)
    }

    fn next_byte(&mut self) -> u8 {
        self.i = self.i.wrapping_add(1);
        let si = self.s.get(usize::from(self.i)).copied().unwrap_or(0);
        self.j = self.j.wrapping_add(si);
        let sj = self.s.get(usize::from(self.j)).copied().unwrap_or(0);
        self.s.swap(usize::from(self.i), usize::from(self.j));
        self.s
            .get(usize::from(si.wrapping_add(sj)))
            .copied()
            .unwrap_or(0)
    }

    /// Advances and discards `n` keystream bytes.
    pub fn discard(&mut self, n: usize) {
        for _ in 0..n {
            let _ = self.next_byte();
        }
    }

    /// XORs `buf` in place with the RC4 keystream.
    pub fn apply(&mut self, buf: &mut [u8]) {
        for b in buf {
            *b ^= self.next_byte();
        }
    }

    /// XORs `src` into `dst` with the RC4 keystream; requires equal lengths.
    pub fn process(&mut self, src: &[u8], dst: &mut [u8]) -> Result<(), CodecError> {
        if src.len() != dst.len() {
            return Err(CodecError::Invalid(format!(
                "rc4 length mismatch: {} != {}",
                src.len(),
                dst.len()
            )));
        }
        for (d, &s) in dst.iter_mut().zip(src.iter()) {
            *d = s ^ self.next_byte();
        }
        Ok(())
    }
}

/// Deterministic `xoshiro256**` PRNG seeded via SplitMix64.
#[derive(Debug, Clone)]
pub struct Xoshiro256 {
    state: [u64; 4],
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

impl Xoshiro256 {
    /// Seeds `xoshiro256**` from a 64-bit integer using SplitMix64.
    #[must_use]
    pub fn from_seed(seed: u64) -> Self {
        let mut sm = seed;
        Self {
            state: [
                splitmix64(&mut sm),
                splitmix64(&mut sm),
                splitmix64(&mut sm),
                splitmix64(&mut sm),
            ],
        }
    }

    /// Constructs `Xoshiro256` directly from a 256-bit state array.
    #[must_use]
    pub const fn from_state(state: [u64; 4]) -> Self {
        Self { state }
    }

    /// Generates the next 64-bit output via `xoshiro256**`.
    pub fn next_u64(&mut self) -> u64 {
        let [mut s0, mut s1, mut s2, mut s3] = self.state;
        let result = s1.wrapping_mul(5).rotate_left(7).wrapping_mul(9);
        let t = s1 << 17;
        s2 ^= s0;
        s3 ^= s1;
        s1 ^= s2;
        s0 ^= s3;
        s2 ^= t;
        s3 = s3.rotate_left(45);
        self.state = [s0, s1, s2, s3];
        result
    }

    /// Fills `dst` with little-endian bytes from `next_u64`.
    pub fn fill_bytes(&mut self, dst: &mut [u8]) {
        let mut chunks = dst.chunks_exact_mut(8);
        for chunk in &mut chunks {
            chunk.copy_from_slice(&self.next_u64().to_le_bytes());
        }
        let rem = chunks.into_remainder();
        if !rem.is_empty() {
            for (d, &s) in rem.iter_mut().zip(self.next_u64().to_le_bytes().iter()) {
                *d = s;
            }
        }
    }
}
