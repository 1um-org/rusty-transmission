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
