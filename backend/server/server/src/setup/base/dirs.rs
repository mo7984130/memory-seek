use std::{fs, path::PathBuf};

use common_core::{contextual::ContextualError, type_registry::TypeRegistry};
use serde::{Deserialize, Serialize};

use crate::config::AppConfig;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_data_dir")]
    data_dir: String,
}
fn default_data_dir() -> String {
    "/var/lib/memory-seek".to_string()
}
impl Default for Config {
    fn default() -> Self {
        Self {
            data_dir: default_data_dir(),
        }
    }
}

pub async fn init(config: &AppConfig, registry: &mut TypeRegistry) -> Result<(), ContextualError> {
    let cfg = &config.dirs;

    let data_dir = PathBuf::from(&cfg.data_dir);

    if !data_dir.exists() {
        fs::create_dir_all(&data_dir)?;
    }

    registry.insert(data_dir);

    Ok(())
}
