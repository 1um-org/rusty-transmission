use std::io;

use serde_json::{Value, json};
use tr_codec::compat::{Style, convert_jsonrpc};
use tr_codec::rpc_types::RpcErrorCode;

use super::{COMPAT, Fixture, STRICT, TestResult, check_code, close, request};
use crate::rpc::methods::{METHODS, RpcMethod, resolve};

#[test]
fn registry_exposes_the_20_sync_and_four_async_methods() -> TestResult {
    assert_eq!(METHODS.len(), 24);
    let async_methods: Vec<_> = METHODS
        .iter()
        .filter(|spec| spec.is_async)
        .map(|spec| spec.method)
        .collect();
    assert_eq!(
        async_methods,
        [
            RpcMethod::BlocklistUpdate,
            RpcMethod::PortTest,
            RpcMethod::TorrentAdd,
            RpcMethod::TorrentRenamePath
        ]
    );
    for spec in METHODS {
        assert_eq!(resolve(spec.name)?, &spec);
    }
    let error = resolve("missing")
        .err()
        .ok_or_else(|| io::Error::other("unknown method resolved"))?;
    assert_eq!(error.code, RpcErrorCode::MethodNotFound);
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn argument_and_backend_errors_have_canonical_codes() -> TestResult {
    let fixture = Fixture::new()?;
    let (engine, server) = fixture.engine(COMPAT).await?;
    let ctx = &server.methods;
    for (method, args, code) in [
        ("session_get", json!([]), RpcErrorCode::InvalidParams),
        (
            "torrent_get",
            json!({"fields":["unknown"]}),
            RpcErrorCode::InvalidParams,
        ),
        ("torrent_add", json!({}), RpcErrorCode::InvalidParams),
        (
            "torrent_add",
            json!({"metainfo":"not-base64"}),
            RpcErrorCode::UnrecognizedInfo,
        ),
        (
            "torrent_add",
            json!({"metainfo":"ZA=="}),
            RpcErrorCode::UnrecognizedInfo,
        ),
        (
            "torrent_add",
            json!({"filename":"ftp://127.0.0.1/file"}),
            RpcErrorCode::HttpError,
        ),
        (
            "torrent_add",
            json!({"filename":"sftp://127.0.0.1/file"}),
            RpcErrorCode::HttpError,
        ),
        (
            "torrent_add",
            json!({"metainfo":"ZA==","labels":["  "]}),
            RpcErrorCode::InvalidParams,
        ),
        (
            "torrent_add",
            json!({"metainfo":"ZA==","labels":["a,b"]}),
            RpcErrorCode::InvalidParams,
        ),
        (
            "torrent_add",
            json!({"metainfo":"ZA==","download_dir":"relative"}),
            RpcErrorCode::PathNotAbsolute,
        ),
        (
            "free_space",
            json!({"path":"relative"}),
            RpcErrorCode::PathNotAbsolute,
        ),
        (
            "torrent_set_location",
            json!({"location":"relative"}),
            RpcErrorCode::PathNotAbsolute,
        ),
        (
            "group_set",
            json!({"name":"negative","speed_limit_up":-1}),
            RpcErrorCode::InvalidParams,
        ),
    ] {
        check_code(request(ctx, method, args).await, code)?;
    }
    let missing = fixture.downloads.join("missing");
    let result = request(ctx, "free_space", json!({"path":missing.to_string_lossy()})).await;
    let error = result.err().ok_or("missing directory was accepted")?;
    assert_eq!(error.code, RpcErrorCode::SystemError);
    assert_eq!(
        error.into_object().data.and_then(|data| data.result),
        Some(json!({
            "path":missing.to_string_lossy(),"size_bytes":-1,"total_size":-1
        }))
    );
    let groups = request(ctx, "group_get", Value::Null).await?;
    assert_eq!(groups, json!({"group":[]}));
    let path = fixture.metainfo()?;
    request(
        ctx,
        "torrent_add",
        json!({"filename":path.to_string_lossy(),"paused":true}),
    )
    .await?;
    for (args, code) in [
        (json!({"files_wanted":[1]}), RpcErrorCode::FileIdxOor),
        (
            json!({"sequential_download_from_piece":1}),
            RpcErrorCode::PieceIdxOor,
        ),
        (
            json!({"tracker_list":"not a tracker"}),
            RpcErrorCode::InvalidTrackerList,
        ),
        (
            json!({"tracker_add":["not a tracker"]}),
            RpcErrorCode::SetAnnounceList,
        ),
    ] {
        check_code(request(ctx, "torrent_set", args).await, code)?;
    }
    check_code(
        request(
            ctx,
            "torrent_rename_path",
            json!({"path":"payload","name":"a/b"}),
        )
        .await,
        RpcErrorCode::InvalidParams,
    )?;
    close(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn strict_profile_preserves_locked_settings_and_rejects_awaitable_path_work() -> TestResult {
    let fixture = Fixture::new()?;
    let (engine, server) = fixture.engine(STRICT).await?;
    let ctx = &server.methods;
    let fields =
        json!({"fields":["download_dir","incomplete_dir","speed_limit_down","dht_enabled"]});
    let before = request(ctx, "session_get", fields.clone()).await?;
    let outside = fixture.config.join("forbidden");
    let outside = outside.to_string_lossy();
    for patch in [
        json!({"dht_enabled":false,"speed_limit_down":271}),
        json!({"download_dir":outside,"speed_limit_down":272}),
        json!({"incomplete_dir":outside,"speed_limit_down":273}),
    ] {
        check_code(
            request(ctx, "session_set", patch).await,
            RpcErrorCode::InvalidParams,
        )?;
        assert_eq!(request(ctx, "session_get", fields.clone()).await?, before);
    }
    let magnet = "magnet:?xt=urn:btih:0123456789012345678901234567890123456789";
    let path = fixture.metainfo()?;
    for args in [
        json!({"filename":magnet,"download_dir":outside}),
        json!({"filename":"http://127.0.0.1:1/torrent","download_dir":outside}),
        json!({"metainfo":"ZA==","download_dir":outside}),
        json!({"filename":path.to_string_lossy(),"download_dir":outside}),
        json!({"filename":outside}),
    ] {
        check_code(
            request(ctx, "torrent_add", args).await,
            RpcErrorCode::InvalidParams,
        )?;
    }
    check_code(
        request(ctx, "free_space", json!({"path":outside})).await,
        RpcErrorCode::InvalidParams,
    )?;
    check_code(
        request(
            ctx,
            "torrent_set_location",
            json!({"location":outside,"move":true}),
        )
        .await,
        RpcErrorCode::InvalidParams,
    )?;
    let denied = request(ctx, "port_test", Value::Null)
        .await
        .err()
        .ok_or("port test was accepted")?;
    assert_eq!(denied.code, RpcErrorCode::InvalidParams);
    assert!(denied.to_string().contains("privacy"));
    let added = request(ctx, "torrent_add", json!({"filename":magnet,"paused":true})).await?;
    assert!(added.pointer("/torrent_added/id").is_some());
    close(engine).await;
    Ok(())
}

#[tokio::test(flavor = "current_thread")]
async fn legacy_envelopes_preserve_fields_tags_and_recent_selector_semantics() -> TestResult {
    let fixture = Fixture::new()?;
    let (engine, server) = fixture.engine(COMPAT).await?;
    let ctx = &server.methods;
    let args = convert_jsonrpc(
        json!({"method":"session-get","tag":31,"arguments":{"fields":["download-dir","rpc-version"]}}),
        Style::Tr5,
    )?;
    assert_eq!(args.get("method"), Some(&json!("session_get")));
    let params = args
        .get("params")
        .cloned()
        .ok_or("missing converted session params")?;
    let value = request(ctx, "session_get", params).await?;
    let response = convert_jsonrpc(json!({"jsonrpc":"2.0","id":31,"result":value}), Style::Tr4)?;
    assert_eq!(response.get("tag"), Some(&json!(31)));
    assert_eq!(response.pointer("/arguments/rpc-version"), Some(&json!(19)));
    assert!(response.pointer("/arguments/download-dir").is_some());

    let path = fixture.metainfo()?;
    request(
        ctx,
        "torrent_add",
        json!({"filename":path.to_string_lossy(),"paused":true}),
    )
    .await?;
    let args = convert_jsonrpc(
        json!({
            "method":"torrent-get",
            "tag":32,
            "arguments":{"fields":["id","downloadDir","totalSize"],"format":"table","ids":"recently-active"},
        }),
        Style::Tr5,
    )?;
    let value = request(
        ctx,
        "torrent_get",
        args.get("params")
            .cloned()
            .ok_or("missing converted torrent params")?,
    )
    .await?;
    assert_eq!(
        value.pointer("/torrents/0"),
        Some(&json!(["id", "download_dir", "total_size"]))
    );
    assert_eq!(value.get("removed"), Some(&json!([])));
    let response = convert_jsonrpc(json!({"jsonrpc":"2.0","id":32,"result":value}), Style::Tr4)?;
    assert_eq!(response.get("tag"), Some(&json!(32)));
    assert_eq!(
        response.pointer("/arguments/torrents/0"),
        Some(&json!(["id", "downloadDir", "totalSize"]))
    );
    close(engine).await;
    Ok(())
}

#[test]
fn announce_list_failures_map_to_protocol_error_one() {
    for detail in ["error setting announce list", "announce list unchanged"] {
        let argument = tr_engine::TorrentError::InvalidArgument(detail.into());
        let io_error = io::Error::new(io::ErrorKind::InvalidInput, argument);
        let codec_error = tr_codec::CodecError::Invalid(detail.into());
        for error in [io_error.into(), codec_error.into()] {
            let result = crate::rpc::methods::torrent_set::classify(error);
            assert_eq!(result.code, RpcErrorCode::SetAnnounceList);
            assert_eq!(result.status(), http::StatusCode::OK);
            assert_eq!(result.detail.as_deref(), Some(detail));
        }
    }
}
