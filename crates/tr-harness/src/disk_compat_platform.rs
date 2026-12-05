//! Resolve each local image platform once per profile sandbox.

use tr_engine::EnvMode;

use crate::HarnessError;
use crate::oracle::Target;

use super::{docker, ensure, failure};

pub(super) struct Platforms {
    reference: String,
    product: String,
}

impl Platforms {
    pub(super) fn resolve(env: &EnvMode) -> Result<Self, HarnessError> {
        Ok(Self {
            reference: image_platform(Target::Reference, env)?,
            product: image_platform(Target::Product, env)?,
        })
    }

    pub(super) fn get(&self, target: Target) -> &str {
        match target {
            Target::Reference | Target::Port => &self.reference,
            Target::Product => &self.product,
        }
    }
}

fn image_platform(target: Target, env: &EnvMode) -> Result<String, HarnessError> {
    let image = target.image(env).to_string_lossy().into_owned();
    let platform = docker::docker(&[
        "image",
        "inspect",
        "-f",
        "{{.Os}}/{{.Architecture}}",
        &image,
    ])?;
    ensure(
        platform.contains('/'),
        format!("unexpected Docker platform: {platform}"),
    )?;
    Ok(platform)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_linux_platforms_and_direct_entrypoint_without_docker() -> Result<(), HarnessError> {
        for (target, platform) in [
            (Target::Product, "linux/amd64"),
            (Target::Reference, "linux/arm64"),
            (Target::Port, "linux/arm64"),
        ] {
            let command = super::super::docker::command(
                target,
                &Default::default(),
                "1000:1000",
                platform,
                &EnvMode::Fixed(Default::default()),
            )?;
            let args: Vec<_> = command.get_args().filter_map(|arg| arg.to_str()).collect();
            assert!(args.windows(2).any(|pair| pair == ["--platform", platform]));
            assert!(
                args.windows(2)
                    .any(|pair| pair == ["--entrypoint", crate::oracle::DAEMON])
            );
            assert!(args.contains(&"--pull=never"));
        }
        Ok(())
    }
}
