use common_core::{contextual::ContextualError, type_registry::TypeRegistry};

use crate::config::AppConfig;

#[cfg(feature = "visual")]
mod visual;

#[cfg(feature = "auth")]
mod auth;

pub fn init(
    #[allow(unused, reason = "当无domains需求时, config无用")] config: &AppConfig,
    #[allow(unused, reason = "当无domains需求时, registry无用")] registry: &mut TypeRegistry,
) -> Result<(), ContextualError> {
    #[cfg(feature = "auth")]
    auth::init(config, registry)?;

    #[cfg(feature = "visual")]
    visual::init(config, registry)?;

    Ok(())
}
