use libtransmission::peer_mse::DH;
use std::time::Instant;
fn main() {
    // two DH sides: publicKey() = 1 powm, setPeerPublicKey = 1 powm
    let mut a = DH::new(&[0x5au8; 20]);
    let mut b = DH::new(&[0xc3u8; 20]);
    let pa = a.publicKey();
    let pb = b.publicKey();
    let n = 200;
    let t = Instant::now();
    for i in 0..n {
        let mut k = [0x11u8; 20];
        k[0] = i as u8; k[19] = (i * 7) as u8;
        let mut d = DH::new(&k);
        std::hint::black_box(d.publicKey());
    }
    let pk = t.elapsed();
    let t = Instant::now();
    for i in 0..n {
        let mut k = [0x22u8; 20];
        k[0] = i as u8; k[19] = (i * 5) as u8;
        let mut d = DH::new(&k);
        d.setPeerPublicKey(&pb);
        std::hint::black_box(&d);
    }
    let sk = t.elapsed();
    a.setPeerPublicKey(&pb);
    b.setPeerPublicKey(&pa);
    println!("publicKey: {:.3} ms each; setPeerPublicKey: {:.3} ms each (n={})", pk.as_secs_f64() * 1e3 / n as f64, sk.as_secs_f64() * 1e3 / n as f64, n);
}
