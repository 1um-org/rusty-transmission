//! Command builders for local, already-built comparison images.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use tr_engine::EnvMode;

use crate::HarnessError;

pub const REFERENCE_IMAGE: &str = "rusty-transmission/reference:4.1.4";
pub const PRODUCT_IMAGE: &str = "rusty-transmission/transmission:latest";
pub const PORT_IMAGE: &str = "rusty-transmission/port:ab9000611";
pub const DAEMON: &str = "/usr/local/bin/transmission-daemon";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Reference,
    Product,
    Port,
}

impl Target {
    pub fn image(self, env: &EnvMode) -> OsString {
        match self {
            Self::Reference => REFERENCE_IMAGE.into(),
            Self::Product => env
                .var_os("TR_IMAGE")
                .filter(|value| !value.is_empty())
                .unwrap_or_else(|| PRODUCT_IMAGE.into()),
            Self::Port => PORT_IMAGE.into(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct BindMount {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub read_only: bool,
}

impl BindMount {
    fn argument(&self) -> Result<OsString, HarnessError> {
        let source = path_part(&self.source)?;
        let destination = path_part(&self.destination)?;
        let mut result = OsString::from("type=bind,source=");
        result.push(source);
        result.push(",target=");
        result.push(destination);
        if self.read_only {
            result.push(",readonly");
        }
        Ok(result)
    }
}

fn path_part(path: &Path) -> Result<&std::ffi::OsStr, HarnessError> {
    let value = path.as_os_str();
    if !path.is_absolute()
        || value
            .as_encoded_bytes()
            .iter()
            .any(|byte| matches!(byte, b',' | b'"' | 0))
    {
        return Err(HarnessError::Argument(
            "invalid Docker bind mount path".into(),
        ));
    }
    Ok(value)
}

/// All targets start the daemon binary directly inside the container.
#[derive(Clone, Debug, Default)]
pub struct LaunchOptions {
    pub image: Option<OsString>,
    pub name: Option<String>,
    /// Name of a caller-managed isolated network. Without it, networking is disabled.
    pub network: Option<String>,
    pub detached: bool,
    pub mounts: Vec<BindMount>,
    pub environment: BTreeMap<String, OsString>,
    pub config_dir: Option<PathBuf>,
    pub daemon_args: Vec<OsString>,
}

pub fn command(
    target: Target,
    options: &LaunchOptions,
    env: &EnvMode,
) -> Result<Command, HarnessError> {
    let image = options.image.clone().unwrap_or_else(|| target.image(env));
    if image.is_empty() || image.as_encoded_bytes().starts_with(b"-") {
        return Err(HarnessError::Argument(
            "invalid Docker image reference".into(),
        ));
    }
    let mut command = Command::new("docker");
    command.args(["run", "--rm", "--pull=never", "--entrypoint", DAEMON]);
    command.args(["--network", options.network.as_deref().unwrap_or("none")]);
    if let Some(name) = &options.name {
        command.args(["--name", name]);
    }
    if options.detached {
        command.arg("--detach");
    }
    for mount in &options.mounts {
        command.arg("--mount").arg(mount.argument()?);
    }
    for (name, value) in &options.environment {
        if name.is_empty() || name.contains('=') {
            return Err(HarnessError::Argument(
                "invalid Docker environment name".into(),
            ));
        }
        let mut arg = OsString::from(name);
        arg.push("=");
        arg.push(value);
        command.arg("--env").arg(arg);
    }
    command.arg(image).args(["-f", "-g"]).arg(
        options
            .config_dir
            .as_deref()
            .unwrap_or(Path::new("/config")),
    );
    command.args(&options.daemon_args);
    Ok(command)
}

pub fn launch(target: Target, options: &LaunchOptions, env: &EnvMode) -> Result<(), HarnessError> {
    let status = command(target, options, env)?.status()?;
    if status.success() {
        Ok(())
    } else {
        Err(HarnessError::Child {
            program: "docker",
            status,
        })
    }
}
