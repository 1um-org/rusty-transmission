//! U10d: timing and known-answer harness for `shim::wide::powm` (F-U10c-1).
//!   u10d-wide bench [n]          time DH::publicKey / setPeerPublicKey (n calls each, default 200)
//!   u10d-wide emit [count] [seed] print random and edge-case `powm` tuples, one per line:
//!                                  `B E base exp mod result` (hex); `check.py` verifies each
//!                                  against Python's pow(base, exp, mod).
use libtransmission::peer_mse::DH;
use libtransmission::shim::wide::{powm, UintWide};
use std::time::Instant;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        // xorshift64*
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545F4914F6CDD1D)
    }
    /// A limb biased towards the values that exercise Knuth D's corner cases.
    fn limb(&mut self) -> u64 {
        match self.next() % 8 {
            0 => 0,
            1 => 1,
            2 => u64::MAX,
            3 => 1 << 63,
            4 => (1 << 63) - 1,
            5 => (1 << 63) + 1,
            _ => self.next(),
        }
    }
    fn hex(&mut self, bits: usize) -> String {
        let nl = bits.div_ceil(64);
        let mut s = String::new();
        for i in (0..nl).rev() {
            let mut l = self.limb();
            if i == nl - 1 && bits % 64 != 0 {
                l &= (1u64 << (bits % 64)) - 1;
            }
            s += &format!("{l:016x}");
        }
        s
    }
}

fn hexs<const W: usize>(x: &UintWide<W>) -> String {
    x.to_be_bytes().iter().map(|b| format!("{b:02x}")).collect()
}

fn one<const B: usize, const E: usize>(r: &mut Rng, mlimbs: usize) {
    let base = r.hex(B);
    let exp = r.hex(E);
    let mut m = r.hex((mlimbs * 64).min(B));
    if m.chars().all(|c| c == '0') {
        m = "1".into();
    }
    let bu = UintWide::<B>::from_hex_str(&base);
    let eu = UintWide::<E>::from_hex_str(&exp);
    let mu = UintWide::<B>::from_hex_str(&m);
    let res = powm(&bu, &eu, &mu);
    println!(
        "{B} {E} {} {} {} {}",
        hexs(&bu),
        hexs(&eu),
        hexs(&mu),
        hexs(&res)
    );
}

fn emit(count: usize, seed: u64) {
    let mut r = Rng(seed | 1);
    for i in 0..count {
        let ml = 1 + (i % 12);
        one::<768, 160>(&mut r, ml);
        one::<768, 768>(&mut r, ml);
        one::<256, 64>(&mut r, 1 + i % 4);
        one::<128, 128>(&mut r, 1 + i % 2);
        one::<64, 64>(&mut r, 1);
        one::<192, 16>(&mut r, 1 + i % 3);
    }
}

fn bench(n: usize) {
    let pb = DH::new(&[0xc3u8; 20]).publicKey();
    let t = Instant::now();
    for i in 0..n {
        let mut k = [0x11u8; 20];
        k[0] = i as u8;
        k[19] = (i * 7) as u8;
        let mut d = DH::new(&k);
        std::hint::black_box(d.publicKey());
    }
    let pk = t.elapsed();
    let t = Instant::now();
    for i in 0..n {
        let mut k = [0x22u8; 20];
        k[0] = i as u8;
        k[19] = (i * 5) as u8;
        let mut d = DH::new(&k);
        d.setPeerPublicKey(&pb);
        std::hint::black_box(&d);
    }
    let sk = t.elapsed();
    println!(
        "publicKey: {:.4} ms each; setPeerPublicKey: {:.4} ms each (n={n})",
        pk.as_secs_f64() * 1e3 / n as f64,
        sk.as_secs_f64() * 1e3 / n as f64
    );
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let num = |i: usize, d: u64| a.get(i).and_then(|s| s.parse().ok()).unwrap_or(d);
    match a.get(1).map(String::as_str) {
        Some("bench") => bench(num(2, 200) as usize),
        Some("emit") => emit(num(2, 200) as usize, num(3, 1)),
        _ => eprintln!("usage: u10d-wide bench [n] | emit [count] [seed]"),
    }
}
