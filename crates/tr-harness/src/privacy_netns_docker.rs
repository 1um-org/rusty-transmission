use std::io;
use std::path::{Path, PathBuf};
use std::process::Output;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::{HarnessError, oracle};

pub(crate) type Result<T> = std::result::Result<T, HarnessError>;
pub(crate) const PRODUCT_SANDBOX: &[&str] = &[
    "--cap-drop",
    "ALL",
    "--read-only",
    "--security-opt",
    "no-new-privileges",
];
pub(crate) const HELPER: &str = "/tmp/tr-harness";

pub(crate) fn fail(detail: impl Into<String>) -> HarnessError {
    crate::docker_util::fail(detail)
}

pub(crate) fn raw(args: &[&str]) -> Result<Output> {
    crate::docker_util::raw(args)
}

pub(crate) fn docker(args: &[&str]) -> Result<String> {
    crate::docker_util::docker_text(args)
}

pub(crate) fn wait_for(duration: Duration, poll: impl FnMut() -> Result<bool>) -> Result<()> {
    crate::docker_util::wait_for(
        duration,
        Duration::from_millis(200),
        "fixture readiness deadline expired",
        poll,
    )
}

pub(crate) struct Fixture {
    name: String,
    workers: Vec<String>,
    networks: Vec<String>,
    volumes: Vec<String>,
    temp: PathBuf,
    binary: PathBuf,
    platform: &'static str,
    product_platform: String,
}

impl Fixture {
    pub(crate) fn new(slot: u8) -> Result<Self> {
        let fallback =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/tmp/tr-harness-arm64");
        let binary = match std::env::var_os("TR_HARNESS_LINUX") {
            Some(value) => PathBuf::from(value),
            None => std::env::current_exe()
                .ok()
                .filter(|exe| executable_platform(exe).is_ok() || !fallback.is_file())
                .unwrap_or(fallback),
        };
        let platform = executable_platform(&binary)?;
        let product_platform = docker(&[
            "image",
            "inspect",
            "--format",
            "{{.Os}}/{{.Architecture}}",
            &product_image(),
        ])?;
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(io::Error::other)?
            .as_nanos();
        let name = fixture_name(std::process::id(), slot, nonce);
        let temp = std::env::temp_dir().join(&name);
        std::fs::create_dir(&temp)?;
        Ok(Self {
            name,
            workers: Vec::new(),
            networks: Vec::new(),
            volumes: Vec::new(),
            temp,
            binary,
            platform,
            product_platform,
        })
    }

    pub(crate) fn reference_platform(&self) -> &'static str {
        self.platform
    }

    pub(crate) fn product_platform(&self) -> &str {
        &self.product_platform
    }

    pub(crate) fn temporary(&self, name: &str) -> PathBuf {
        self.temp.join(name)
    }

    pub(crate) fn network(&mut self, label: &str, v4: &str, v6: &str) -> Result<String> {
        let name = format!("{}-{label}", self.name);
        docker(&[
            "network",
            "create",
            "--internal",
            "--ipv6",
            "--subnet",
            v4,
            "--subnet",
            v6,
            &name,
        ])?;
        self.networks.push(name.clone());
        Ok(name)
    }

    pub(crate) fn create(
        &mut self,
        options: &[&str],
        image: &str,
        args: &[&str],
    ) -> Result<String> {
        let mut command = vec!["create", "--pull=never"];
        command.extend(options);
        command.push(image);
        command.extend(args);
        let id = docker(&command)?;
        self.workers.push(id.clone());
        Ok(id)
    }

    pub(crate) fn worker(&mut self, options: &[&str], args: &[&str]) -> Result<String> {
        let mut launch = vec!["--platform", self.platform, "--entrypoint", HELPER];
        launch.extend(options);
        let id = self.create(&launch, oracle::REFERENCE_IMAGE, args)?;
        self.copy(&self.binary, &format!("{id}:{HELPER}"))?;
        Ok(id)
    }

    pub(crate) fn copy(&self, source: &Path, destination: &str) -> Result<()> {
        let source = source
            .to_str()
            .ok_or_else(|| fail("non-UTF-8 fixture path"))?;
        docker(&["cp", source, destination])?;
        Ok(())
    }

    pub(crate) fn volume(&mut self, label: &str) -> Result<String> {
        let name = format!("{}-{label}", self.name);
        docker(&["volume", "create", &name])?;
        self.volumes.push(name.clone());
        Ok(name)
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        for id in self.workers.iter().rev() {
            let _ = raw(&["rm", "-fv", id]);
        }
        for net in self.networks.iter().rev() {
            let _ = raw(&["network", "rm", net]);
        }
        for volume in self.volumes.iter().rev() {
            let _ = raw(&["volume", "rm", volume]);
        }
        let _ = std::fs::remove_dir_all(&self.temp);
    }
}

fn executable_platform(path: &Path) -> Result<&'static str> {
    crate::docker_util::validate_linux_elf(path, None)
}

pub(crate) fn product_image() -> String {
    std::env::var("TR_IMAGE")
        .ok()
        .filter(|tag| !tag.is_empty())
        .unwrap_or_else(|| oracle::PRODUCT_IMAGE.into())
}

pub(crate) fn rpc(worker: &str, address: &str, method: &str, params: Value) -> Result<Value> {
    let request = serde_json::json!({"jsonrpc":"2.0", "id":1, "method":method, "params":params});
    rpc_at(worker, address, request)
}

pub(crate) fn rpc_at(worker: &str, address: &str, request: Value) -> Result<Value> {
    let text = request.to_string();
    let reply = docker(&[
        "exec",
        worker,
        HELPER,
        "privacy-netns",
        "--http-worker",
        address,
        "/transmission/rpc",
        &text,
    ])?;
    let reply: Value = serde_json::from_str(&reply).map_err(io::Error::other)?;
    if reply.get("status").and_then(Value::as_u64) != Some(200) {
        return Err(fail(format!(
            "fixture RPC HTTP status {}",
            reply.get("status").unwrap_or(&Value::Null)
        )));
    }
    serde_json::from_str(
        reply
            .get("body")
            .and_then(Value::as_str)
            .ok_or_else(|| fail("missing fixture RPC response"))?,
    )
    .map_err(|error| io::Error::other(error).into())
}

pub(crate) fn result(value: Value) -> Result<Value> {
    value
        .get("result")
        .filter(|result| result.as_str().is_none())
        .cloned()
        .or_else(|| {
            (value.get("result").and_then(Value::as_str) == Some("success"))
                .then(|| value.get("arguments").cloned())
                .flatten()
        })
        .ok_or_else(|| fail(format!("fixture RPC error: {value}")))
}

pub(crate) fn stop(id: &str) -> Result<()> {
    let started = Instant::now();
    docker(&["stop", "--timeout", "8", id])?;
    if started.elapsed() > Duration::from_secs(8)
        || docker(&["inspect", "-f", "{{.State.ExitCode}}", id])? != "0"
    {
        return Err(fail("daemon did not exit cleanly within eight seconds"));
    }
    Ok(())
}

pub(crate) fn exit_code(id: &str, duration: Duration) -> Result<String> {
    wait_for(duration, || {
        Ok(docker(&["inspect", "-f", "{{.State.Running}}", id])? == "false")
    })?;
    docker(&["wait", id])
}

pub(crate) fn ready(id: &str, duration: Duration) -> Result<()> {
    wait_for(duration, || {
        Ok(raw(&["exec", id, oracle::DAEMON, "--healthcheck"])?
            .status
            .success())
    })
}

pub(crate) fn reject_environment(fixture: &mut Fixture, value: &str) -> Result<()> {
    let prod_platform = fixture.product_platform().to_owned();
    let id = fixture.create(
        &[
            "--platform",
            &prod_platform,
            "--network",
            "none",
            "--env",
            "TR_PRIVACY_PROFILE=vpn-strict",
            "--env",
            value,
        ],
        &product_image(),
        &[],
    )?;
    docker(&["start", &id])?;
    if exit_code(&id, Duration::from_secs(12))? != "1" {
        return Err(fail("invalid privacy configuration was accepted"));
    }
    Ok(())
}

fn fixture_name(pid: u32, slot: u8, nonce: u128) -> String {
    format!("tr-{pid}-s{slot}-{nonce:x}")
}

#[cfg(test)]
mod tests {
    #[test]
    fn fixture_names_separate_parallel_slots_at_same_nonce() {
        let [s0, s1, s2] =
            [0u8, 1, 2].map(|slot| super::fixture_name(42_424, slot, 0x18e0_1234_5678));
        assert!(s0 != s1 && s1 != s2 && s0 != s2);
        for name in [&s0, &s1, &s2] {
            let valid = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-';
            assert!(name.len() + "-net-phys".len() <= 63 && name.bytes().all(valid));
        }
    }
}
