//! Library parity fixtures with independent expected values.

use std::path::Path;
use std::process::Command;

use serde_json::{Value, json};
use tr_codec::clients::{CLIENTS, base62_value};
use tr_codec::crypto::{Xoshiro256, dh768::Dh768};
use tr_codec::geometry::{BlockInfo, FilePieceMap, Span};
use tr_codec::metainfo::{TorrentFile, TorrentMetainfo, is_subpath_sanitized};
use tr_codec::rpc_types::{RPC_VERSION, RPC_VERSION_MIN, RPC_VERSION_SEMVER, SESSION_GET_KEYS};
use tr_codec::settings_schema::SettingsSchema;
use tr_codec::wire::krpc::{KrpcBody, KrpcMessage, KrpcQuery};
use tr_engine::ManualClock;
use tr_engine::torrent::limits::SeedRatioProgress;
use tr_engine::torrent::peers_stats::{RatioValue, SeedProgressStats};

use crate::HarnessError;

use super::{Transcript, ensure, failure};

pub(super) fn run(
    rng: &mut Xoshiro256,
    count: u32,
    output: &mut Transcript,
) -> Result<(), HarnessError> {
    constants(output)?;
    for index in 0..count {
        let value = rng.next_u64() % 32_767 + 1;
        let progress = SeedProgressStats::new(
            Some(SeedRatioProgress {
                goal: value * 2,
                left: value,
            }),
            value,
            false,
        );
        ensure(
            !progress.finished && progress.ratio_percent_done == 0.5,
            "seed progress percentage",
        )?;
        output.record("pct", progress.ratio_percent_done.to_bits().to_be_bytes());
        ensure(
            RatioValue::from_bytes(value * 3, value * 2) == RatioValue::Finite(1.5),
            "upload ratio",
        )?;
        output.record("ratio", 1.5_f64.to_bits().to_be_bytes());

        values_and_ranges(value, output)?;
        names_and_transports(index, output)?;
        wire_and_notifications(index, output)?;
        dh_known_answer(index, output)?;
    }
    Ok(())
}

fn values_and_ranges(value: u64, output: &mut Transcript) -> Result<(), HarnessError> {
    let total = value + 16_384;
    let geometry = BlockInfo::new(total, 16_384).map_err(failure)?;
    let expected_pieces = total.div_ceil(16_384);
    ensure(
        u64::from(geometry.piece_count()) == expected_pieces,
        "piece count rounding",
    )?;
    output.record("values", expected_pieces.to_be_bytes());

    let boundary = geometry.byte_loc(value);
    ensure(
        u64::from(boundary.piece) == value / 16_384,
        "piece index integer division",
    )?;
    output.record("num", boundary.piece.to_be_bytes());
    let span = geometry.byte_span_for_piece(1);
    ensure(
        span == Span {
            begin: 16_384,
            end: total.min(32_768),
        },
        "half-open piece range",
    )?;
    output.record("range", span.end.to_be_bytes());

    let layout = FilePieceMap::from_file_sizes(&geometry, &[value, 0, 16_384]).map_err(failure)?;
    ensure(
        layout.file_count() == 3
            && layout.file_offset(value) == Some((2, 0))
            && layout.byte_span_for_file(1)
                == Some(Span {
                    begin: value,
                    end: value,
                }),
        "zero-length file alignment",
    )?;
    output.record("fpm", value.to_be_bytes());
    Ok(())
}

fn names_and_transports(index: u32, output: &mut Transcript) -> Result<(), HarnessError> {
    let rule = CLIENTS
        .get(index as usize % CLIENTS.len())
        .ok_or_else(|| failure("missing peer fingerprint rule"))?;
    let digit = b'0' + (index % 10) as u8;
    ensure(
        base62_value(digit) == Some(digit - b'0'),
        "peer version digit",
    )?;
    output.record("clients", format!("{rule:?}"));

    let v4 = format!("192.0.2.{}", index % 250 + 1);
    let v6 = format!("2001:db8::{:x}", index % 4096 + 1);
    for text in [v4, v6] {
        let ip = tr_codec::ip::parse_ip(&text).map_err(failure)?;
        ensure(
            ip.to_string() == text,
            "documented IP literal canonical form",
        )?;
        output.record("addr", ip.to_string());
    }
    let name = format!("bibliothèque-{index}/文書.txt");
    ensure(is_subpath_sanitized(&name, false), "Unicode logical path")?;
    output.record("utf8", &name);
    let movie = index.is_multiple_of(2);
    let path = if movie { "clip.mp4" } else { "notes.txt" };
    let meta = TorrentMetainfo {
        files: vec![TorrentFile {
            path: path.into(),
            length: 1,
            begin_piece: 0,
            end_piece: 0,
            is_pad: false,
        }],
        ..TorrentMetainfo::default()
    };
    let mime = meta.primary_mime_type();
    ensure(
        mime == if movie { "video/mp4" } else { "text/plain" },
        "primary MIME type",
    )?;
    output.record("mime", mime);

    let expected = if index.is_multiple_of(2) {
        json!(["tcp", "utp"])
    } else {
        json!(["utp", "tcp"])
    };
    let (key, actual) = SettingsSchema::canonical()
        .validate_env("PREFERRED_TRANSPORTS", &expected.to_string())
        .map_err(failure)?;
    ensure(
        key == "preferred_transports" && actual == expected,
        "transport order",
    )?;
    output.record("transports", actual.to_string());
    Ok(())
}

fn wire_and_notifications(index: u32, output: &mut Transcript) -> Result<(), HarnessError> {
    let clock = ManualClock::new(i64::from(index));
    let (events, mut early) = tokio::sync::broadcast::channel(4);
    clock.advance(std::time::Duration::from_millis(5));
    let mut later = events.subscribe();
    let instant = clock.now_millis();
    ensure(events.send(instant).map_err(failure)? == 2, "event fanout")?;
    ensure(
        early.try_recv().map_err(failure)? == i64::from(index) + 5
            && later.try_recv().map_err(failure)? == instant,
        "clocked observer event",
    )?;
    output.record("observable", instant.to_be_bytes());

    let id = tr_codec::crypto::sha1_digest(&index.to_be_bytes());
    let message = KrpcMessage {
        tid: index.to_be_bytes().to_vec(),
        body: KrpcBody::Query(KrpcQuery::Ping(id)),
    };
    let wire = message.encode().map_err(failure)?;
    ensure(
        KrpcMessage::decode(&wire).map_err(failure)? == message,
        "BEP 5 ping fields",
    )?;
    output.record("dht", wire);
    Ok(())
}

fn dh_known_answer(index: u32, output: &mut Transcript) -> Result<(), HarnessError> {
    // Small fixed exponents give a directly calculable group result. These keys are test-only.
    let a = (index % 5 + 1) as u8;
    let b = (index / 5 % 5 + 1) as u8;
    let key = |exponent| {
        let mut private = [0; 20];
        if let Some(last) = private.last_mut() {
            *last = exponent;
        }
        Dh768::from_private(private)
    };
    let (left, right) = (key(a), key(b));
    let shared = left.shared_secret(&right.public_key()).map_err(failure)?;
    let reciprocal = right.shared_secret(&left.public_key()).map_err(failure)?;
    let expected = (1_u32 << u32::from(a * b)).to_be_bytes();
    ensure(
        shared == reciprocal
            && shared.ends_with(&expected)
            && shared.iter().take(92).all(|&byte| byte == 0),
        "DH interoperability known answer",
    )?;
    output.record("dh", shared);
    Ok(())
}

fn constants(output: &mut Transcript) -> Result<(), HarnessError> {
    ensure(
        (RPC_VERSION, RPC_VERSION_MIN, RPC_VERSION_SEMVER) == (19, 14, "6.0.1")
            && SESSION_GET_KEYS.len() == 62
            && CLIENTS.len() == 131,
        "session/RPC constants",
    )?;
    output.record(
        "constants",
        format!("{RPC_VERSION}/{RPC_VERSION_MIN}/{RPC_VERSION_SEMVER}"),
    );
    Ok(())
}

pub(super) fn daemon_parity(counts: &mut Transcript) -> Result<(), HarnessError> {
    let cargo = |operation| {
        let mut command = Command::new(env!("CARGO"));
        command
            .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")))
            .args([
                operation,
                "--quiet",
                "--locked",
                "--offline",
                "-p",
                "transmission-daemon",
            ]);
        if !cfg!(debug_assertions) {
            command.arg("--release");
        }
        command
    };
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(failure)?
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("tr-difftest-{}-{stamp}", std::process::id()));
    std::fs::create_dir(&dir)?;
    let output = cargo("run")
        .env_remove("TRANSMISSION_HOME")
        .env("TR_SETTING_RPC_PORT", "19091")
        .args(["--", "--dump-settings", "-g"])
        .arg(&dir)
        .args(["-p", "19092"])
        .output();
    std::fs::remove_dir(&dir)?;
    let output = output?;
    ensure(
        output.status.success(),
        String::from_utf8_lossy(&output.stderr),
    )?;
    let settings: Value = serde_json::from_slice(&output.stdout).map_err(failure)?;
    ensure(
        settings.get("rpc_port") == Some(&json!(19092)),
        "daemon CLI/environment precedence",
    )?;
    counts.record("daemon_cli", b"rpc_port=19092");

    let result = cargo("test")
        .args(["--lib", "tr4_single_and_tr5_batch_share_the_method_catalog"])
        .output()?;
    ensure(
        result.status.success() && String::from_utf8_lossy(&result.stdout).contains("1 passed"),
        format!(
            "daemon RPC envelope test failed: {}",
            String::from_utf8_lossy(&result.stderr)
        ),
    )?;
    counts.record("daemon_http", b"Tr4 single + Tr5 batch");
    Ok(())
}
