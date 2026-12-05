use std::io;
use std::time::Duration;

use serde_json::{Value, json};
use tr_codec::crypto::ssha1;

use crate::oracle;
use crate::privacy_netns::docker::{Fixture, Result, docker, raw, result};

use super::{ensure, health, http, remove, start};

const PASS: &str = "fixture-pass";
const AUTH: &str = "Basic c21va2U6Zml4dHVyZS1wYXNz";

pub(super) fn settings(id: &str) -> Result<Value> {
    let bytes = docker(&["exec", id, "cat", "/config/settings.json"])?;
    let mut value: Value = serde_json::from_str(&bytes).map_err(io::Error::other)?;
    tr_codec::compat::convert_incoming(&mut value, tr_codec::compat::Style::Tr5);
    Ok(value)
}

pub(super) fn credentials(
    fixture: &mut Fixture,
    image: &str,
    platform: &str,
    network: &str,
    worker: &str,
) -> Result<()> {
    let id = start(
        fixture,
        image,
        platform,
        network,
        "10.201.1.22",
        &[
            "--env",
            "TRANSMISSION_RPC_USERNAME=smoke",
            "--env",
            &format!("TRANSMISSION_RPC_PASSWORD={PASS}"),
            "--env",
            "TR_SETTING_SPEED_LIMIT_DOWN=55",
            "--env",
            "TR_SETTING_SPEED_LIMIT_DOWN_ENABLED=true",
        ],
        &[],
    )?;
    let req = json!({"jsonrpc":"2.0","id":1,"method":"session_get","params":{"fields":["speed_limit_down","speed_limit_down_enabled"]}});
    for (auth, status) in [
        (None, 401),
        (Some("Basic c21va2U6d3Jvbmc="), 401),
        (Some(AUTH), 200),
    ] {
        let reply = http(
            worker,
            "10.201.1.22:9091",
            "/transmission/rpc",
            Some(&req.to_string()),
            auth,
        )?;
        ensure(
            reply.get("status") == Some(&json!(status)),
            "RPC authentication result differs",
        )?;
        if status == 200 {
            let answer: Value = serde_json::from_str(
                reply
                    .get("body")
                    .and_then(Value::as_str)
                    .unwrap_or_default(),
            )
            .map_err(io::Error::other)?;
            let actual = result(answer)?;
            ensure(
                actual == json!({"speed_limit_down":55,"speed_limit_down_enabled":true}),
                "typed settings overrides differ",
            )?;
        }
    }
    let saved = settings(&id)?;
    let hash = saved
        .get("rpc_password")
        .and_then(Value::as_str)
        .unwrap_or_default();
    ensure(
        hash.len() == 49 && ssha1::verify(hash, PASS),
        "RPC password is not salted",
    )?;
    ensure(
        docker(&["exec", &id, "stat", "-c", "%a", "/config/settings.json"])? == "600",
        "secret settings mode mismatch",
    )?;
    ensure(
        !raw(&[
            "exec",
            "-e",
            "TR_AUTH=smoke:wrong",
            &id,
            oracle::DAEMON,
            "--healthcheck",
        ])?
        .status
        .success(),
        "bad credentials passed healthcheck",
    )?;
    docker(&[
        "exec",
        "-e",
        "TRANSMISSION_RPC_USERNAME=",
        "-e",
        "TRANSMISSION_RPC_PASSWORD=",
        &id,
        oracle::DAEMON,
        "--healthcheck",
    ])?;
    remove(&id)
}

pub(super) fn start_errors(fixture: &mut Fixture, image: &str, platform: &str) -> Result<()> {
    let mut pending = Vec::new();
    for value in [
        "TR_SETTING_UNKNOWN=1",
        "TR_SETTING_PEER_PORT=wrong",
        "TR_SETTING_DHT_ENABLED=1",
        "TRANSMISSION_RPC_USERNAME=unpaired",
        "PUID=2000",
    ] {
        let id = fixture.create(
            &["--platform", platform, "--network", "none", "--env", value],
            image,
            &[],
        )?;
        docker(&["start", &id])?;
        pending.push((id, value));
    }
    for (id, value) in pending {
        failed_start(&id)?;
        if value.starts_with("PUID") {
            let logs = raw(&["logs", &id])?;
            ensure(
                String::from_utf8_lossy(&logs.stderr).contains("--user"),
                "PUID rejection omitted --user",
            )?;
        }
    }
    let id = fixture.create(
        &[
            "--platform",
            platform,
            "--network",
            "none",
            "--user",
            "1000:4242",
            "--env",
            "PUID=1000",
            "--env",
            "PGID=4242",
        ],
        image,
        &[],
    )?;
    docker(&["start", &id])?;
    health(&id)?;
    remove(&id)
}

pub(super) fn pinned_settings(
    fixture: &mut Fixture,
    image: &str,
    platform: &str,
    network: &str,
) -> Result<()> {
    let volume = fixture.volume("pinned")?;
    let mount = format!("type=volume,source={volume},target=/fixture");
    for (label, initial) in [
        ("empty", ""),
        ("corrupt", "{bad"),
        ("valid", "{\"speed-limit-down\":11}"),
    ] {
        let seed = fixture.create(&["--platform", platform, "--network", "none", "--mount", &mount,
            "--user", "0:0", "--entrypoint", "/bin/sh"], image, &["-ec",
            "printf '%s' \"$1\" > /fixture/settings.json; chown 1000:1000 /fixture/settings.json; chmod 600 /fixture/settings.json",
            "seed", initial])?;
        docker(&["start", "-a", &seed])?;
        let host = docker(&["volume", "inspect", "-f", "{{.Mountpoint}}", &volume])?;
        let pinned = format!("type=bind,source={host}/settings.json,target=/config/settings.json");
        let daemon = fixture.create(
            &[
                "--platform",
                platform,
                "--network",
                network,
                "--mount",
                &pinned,
                "--env",
                "TR_SETTING_SPEED_LIMIT_DOWN=55",
            ],
            image,
            &[],
        )?;
        docker(&["start", &daemon])?;
        if label == "corrupt" {
            failed_start(&daemon)?;
        } else {
            health(&daemon)?;
            ensure(
                settings(&daemon)?.get("speed_limit_down") == Some(&json!(55)),
                "pinned settings override missing",
            )?;
            remove(&daemon)?;
        }
    }
    let locked = fixture.volume("ebusy")?;
    let lock_mount = format!("type=volume,source={locked},target=/config");
    let first = fixture.create(
        &[
            "--platform",
            platform,
            "--network",
            "none",
            "--mount",
            &lock_mount,
        ],
        image,
        &[],
    )?;
    docker(&["start", &first])?;
    health(&first)?;
    let second = fixture.create(
        &[
            "--platform",
            platform,
            "--network",
            "none",
            "--mount",
            &lock_mount,
        ],
        image,
        &[],
    )?;
    docker(&["start", &second])?;
    failed_start(&second)?;
    remove(&first)
}

fn failed_start(id: &str) -> Result<()> {
    ensure(
        crate::privacy_netns::docker::exit_code(id, Duration::from_secs(25))? == "1",
        "invalid settings did not exit 1",
    )
}
