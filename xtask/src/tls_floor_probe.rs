use std::path::Path;

pub(super) const BUILDER: &str = "rust:1.100.0-trixie";
pub(super) const SPECS: [&str; 2] = [
    "x86_64-unknown-linux-gnu|linux/amd64|qemu-x86_64|Broadwell|qemu64",
    "aarch64-unknown-linux-gnu|linux/arm64|qemu-aarch64|max|cortex-a53",
];

pub(super) fn probe_toml(engine_path: &Path) -> String {
    let ep = engine_path.display().to_string().replace('\\', "\\\\");
    format!(
        "[package]\nname = \"tls-floor-probe\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n\
         [workspace]\n\n[dependencies]\n\
         tr-engine = {{ path = \"{ep}\" }}\n\
         rustls = {{ version = \"0.23.46\", default-features = false, features = [\"std\", \"tls12\", \"logging\"] }}\n\
         rustls-graviola = \"0.4.0\"\n"
    )
}

pub(super) const PROBE_SRC: &str = r#"#![forbid(unsafe_code)]
use rustls::crypto::cipher::{AeadKey, Iv, OutboundChunks, OutboundPlainMessage};
use rustls::{ContentType, NamedGroup, ProtocolVersion, SupportedCipherSuite};
use tr_engine::{EngineError, EnvMode};

fn run_crypto() -> Result<(), rustls::Error> {
    let p = rustls_graviola::default_provider();
    p.secure_random.fill(&mut [0u8; 16])?;
    for g in &p.kx_groups {
        let a = g.start()?;
        if matches!(
            g.name(),
            NamedGroup::X25519 | NamedGroup::secp256r1 | NamedGroup::secp384r1
        ) {
            let _ = a.complete(g.start()?.pub_key())?;
        }
    }
    let (mut tls12, mut tls13) = (0usize, 0usize);
    let (iv_buf, extra_buf) = ([0x22u8; 12], [0x33u8; 8]);
    for s in &p.cipher_suites {
        match s {
            SupportedCipherSuite::Tls13(c) => {
                let h = c.common.hash_provider.hash(b"tls-floor");
                let _ = c
                    .hkdf_provider
                    .extract_from_secret(None, h.as_ref())
                    .expand_block(&[b"tls-floor"]);
                let mut enc = c
                    .aead_alg
                    .encrypter(AeadKey::from([0x11; 32]), Iv::from(iv_buf));
                let msg = OutboundPlainMessage {
                    typ: ContentType::ApplicationData,
                    version: ProtocolVersion::TLSv1_3,
                    payload: OutboundChunks::Single(h.as_ref()),
                };
                let _ = enc.encrypt(msg, 0)?;
                tls13 += 1;
            }
            SupportedCipherSuite::Tls12(c) => {
                let h = c.common.hash_provider.hash(b"tls-floor");
                c.prf_provider.for_secret(
                    &mut [0u8; 48],
                    &[0x44; 48],
                    b"master secret",
                    h.as_ref(),
                );
                let sh = c.aead_alg.key_block_shape();
                let iv = iv_buf.get(..sh.fixed_iv_len).unwrap_or(&[]);
                let ex = extra_buf.get(..sh.explicit_nonce_len).unwrap_or(&[]);
                let mut enc = c.aead_alg.encrypter(AeadKey::from([0x11; 32]), iv, ex);
                let msg = OutboundPlainMessage {
                    typ: ContentType::ApplicationData,
                    version: ProtocolVersion::TLSv1_2,
                    payload: OutboundChunks::Single(h.as_ref()),
                };
                let _ = enc.encrypt(msg, 0)?;
                tls12 += 1;
            }
        }
    }
    if tls12 == 0 || tls13 == 0 {
        return Err(rustls::Error::General("missing TLS 1.2/1.3 suites".into()));
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match tr_engine::net::tls::require_cpu_floor(&EnvMode::Process) {
        Ok(()) => {}
        Err(EngineError::TlsCpuFloor) => {
            println!("TlsCpuFloor");
            return std::process::ExitCode::FAILURE;
        }
        Err(err) => {
            eprintln!("unexpected cpu floor error: {err}");
            return std::process::ExitCode::FAILURE;
        }
    }
    if let Err(err) = run_crypto() {
        eprintln!("tls crypto error: {err}");
        return std::process::ExitCode::FAILURE;
    }
    println!("TLS_FLOOR_OK");
    std::process::ExitCode::SUCCESS
}
"#;

pub(super) fn docker_probe_script(tr: &str, of: &str, qemu: &str, at: &str, lo: &str) -> String {
    let ev = match qemu {
        "qemu-aarch64" => "TR_MASK_ARM64_CRYPTO=1 ",
        _ => "",
    };
    format!(
        "cargo build --target-dir target-{tr}{of} && (command -v {qemu} >/dev/null || \
         (apt-get update -qq && apt-get install -y -qq --no-install-recommends qemu-user)) && \
         {{ b=target-{tr}/debug/tls-floor-probe; a=$({qemu} -cpu {at} \"$b\" 2>&1); ac=$?; \
         l=$({ev}{qemu} -cpu {lo} \"$b\" 2>&1); lc=$?; \
         printf '__AT__:%s\\n%s\\n__LO__:%s\\n%s\\n' \"$ac\" \"$a\" \"$lc\" \"$l\"; }}"
    )
}

pub(super) fn parse_docker_qemu_output(out: &str) -> Result<[(i32, &str); 2], String> {
    fn split<'a>(s: &'a str, tag: &str) -> Result<(i32, &'a str, &'a str), String> {
        let (h, t) = s.rsplit_once(tag).ok_or_else(|| format!("missing {tag}"))?;
        let (rc, body) = t.split_once('\n').ok_or_else(|| format!("bad {tag}"))?;
        let code = rc.trim().parse().map_err(|_| format!("bad {tag}"))?;
        Ok((code, h, body))
    }
    let (lc, pre, lo) = split(out, "__LO__:")?;
    let (ac, _, ao) = split(pre, "__AT__:")?;
    Ok([(ac, ao), (lc, lo)])
}

pub(super) fn eval_outcome(
    below: bool,
    code: Option<i32>,
    sig: Option<i32>,
    out: &str,
) -> Result<(), String> {
    if code == Some(132) || sig == Some(4) {
        return Err("SIGILL (exit 132) during tls-floor probe".into());
    }
    match (below, code == Some(0)) {
        (false, true) if out.contains("TLS_FLOOR_OK") => Ok(()),
        (true, false) if out.contains("TlsCpuFloor") => Ok(()),
        _ => Err(format!("bad probe {below}/{code:?}/{sig:?}: {out}")),
    }
}

pub(super) fn select_backend(amd64: bool, arm64: bool) -> &'static str {
    match (amd64, arm64) {
        (true, true) => "host-qemu",
        _ => "docker-qemu-user",
    }
}

pub(super) fn probe_cargo_config(vendor: Option<&Path>) -> Option<String> {
    vendor.map(|p| {
        format!(
            "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n\
             [source.vendored-sources]\ndirectory = \"{}\"\n",
            p.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backend_probe_manifest_and_tls12_13_coverage() {
        let sb = select_backend;
        assert!(sb(true, true) == "host-qemu" && sb(true, false) == "docker-qemu-user");
        assert_eq!(sb(false, true), "docker-qemu-user");
        let toml = probe_toml(Path::new("/repo/crates/tr-engine"));
        assert!(
            toml.contains("tr-engine = { path = \"/repo/crates/tr-engine\" }")
                && toml.contains("rustls =")
                && toml.contains("rustls-graviola")
        );
        let off = probe_cargo_config(Some(Path::new("/repo/vendor")));
        assert!(probe_cargo_config(None).is_none());
        assert!(off.is_some_and(|s| s.contains("vendored-sources") && s.contains("/repo/vendor")));
        let req = "tr_engine::net::tls::require_cpu_floor|default_provider|kx_groups|aead_alg|\
                   hash_provider|hkdf_provider|prf_provider|SupportedCipherSuite::Tls12|\
                   SupportedCipherSuite::Tls13|ProtocolVersion::TLSv1_2|ProtocolVersion::TLSv1_3|\
                   encrypt|TlsCpuFloor|TLS_FLOOR_OK";
        assert!(req.split('|').all(|t| PROBE_SRC.contains(t)));
        assert!(
            !PROBE_SRC.contains("--simulate-below-floor")
                && !PROBE_SRC.contains("is_x86_feature_detected")
                && !PROBE_SRC.contains("is_aarch64_feature_detected")
        );
        let sp = SPECS.join("\n");
        assert!(sp.contains("Broadwell|qemu64") && sp.contains("max|cortex-a53"));
        let x86 = docker_probe_script("x86_64", " --offline", "qemu-x86_64", "Broadwell", "qemu64");
        let dk = "--target-dir target-x86_64 --offline|qemu-user|-cpu Broadwell|-cpu qemu64";
        assert!(dk.split('|').all(|t| x86.contains(t)) && !x86.contains("TR_MASK_ARM64_CRYPTO"));
        let arm = docker_probe_script("aarch64", "", "qemu-aarch64", "max", "cortex-a53");
        let lo_arm = "TR_MASK_ARM64_CRYPTO=1 qemu-aarch64 -cpu cortex-a53";
        assert!(arm.contains("$(qemu-aarch64 -cpu max ") && arm.contains(lo_arm));
        let is_ok = |b, c, o| eval_outcome(b, Some(c), None, o).is_ok();
        let ok = parse_docker_qemu_output("ok\n__AT__:0\nTLS_FLOOR_OK\n__LO__:1\nTlsCpuFloor\n");
        assert!(ok.is_ok_and(|[(a, ao), (l, lo)]| is_ok(false, a, ao) && is_ok(true, l, lo)));
        let sig = parse_docker_qemu_output("__AT__:0\nTLS_FLOOR_OK\n__LO__:132\n");
        assert!(
            sig.is_ok_and(|[_, (l, lo)]| !is_ok(true, l, lo))
                && parse_docker_qemu_output("x").is_err()
        );
    }
}
