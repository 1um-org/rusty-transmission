#![forbid(unsafe_code)]

use std::time::Duration;

use crate::disk::lock::acquire_config_lock;
use crate::error::{EngineError, TorrentError};
use crate::seams::PrivacyProfile;
use crate::session::Engine;

use super::{Fixture, TestResult, obj, path_value};

#[tokio::test(flavor = "current_thread")]
async fn strict_torrent_commands_validate_storage_before_source_io() -> TestResult {
    let fixture = Fixture::new()?;
    let config = fixture.config(PrivacyProfile::VpnStrict)?;
    let engine = Engine::start(
        config,
        fixture.seams(),
        acquire_config_lock(&fixture.config)?,
    )
    .await?;
    let handle = engine.handle();
    let escaped = fixture.config.join("forbidden");
    let candidates = [
        (
            "filename",
            "magnet:?xt=urn:btih:0123456789012345678901234567890123456789",
        ),
        ("filename", "http://127.0.0.1:1/fixture.torrent"),
        ("metainfo", "ZA=="),
    ];
    for (key, source) in candidates {
        let result = handle
            .torrent_add(obj([
                (key, source.into()),
                ("download_dir", path_value(&escaped)),
            ]))
            .await;
        assert!(matches!(result, Err(EngineError::PathEscape(_))));
    }
    let result = handle
        .torrent_add(obj([("filename", path_value(&escaped))]))
        .await;
    assert!(matches!(result, Err(EngineError::PathEscape(_))));
    let result = handle
        .torrent_add(obj([(
            "filename",
            "ftp://127.0.0.1/fixture.torrent".into(),
        )]))
        .await;
    assert!(matches!(result, Err(EngineError::Io(error)) if matches!(
        error.get_ref().and_then(|inner| inner.downcast_ref::<TorrentError>()),
        Some(TorrentError::UnsupportedUrlScheme(scheme)) if scheme == "ftp"
    )));
    assert!(matches!(
        handle.free_space(escaped.clone()).await,
        Err(EngineError::PathEscape(_))
    ));
    assert!(matches!(
        handle
            .torrent_set_location(obj([
                ("location", path_value(&escaped)),
                ("move", true.into())
            ]))
            .await,
        Err(EngineError::PathEscape(_))
    ));
    let (report, _lock) = engine.close(Duration::from_secs(2)).await;
    assert!(!report.timed_out);
    Ok(())
}
