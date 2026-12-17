use std::path::PathBuf;

use common_core::{contextual::ContextualError, type_registry::TypeRegistry, types::Dirs};
use serde::{Deserialize, Serialize};

use crate::config::AppConfig;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_data_dir")]
    data_dir: String,
    #[serde(default = "default_tmp_dir")]
    tmp_dir: String,
}
fn default_data_dir() -> String {
    "/var/lib/memory-seek".to_string()
}
fn default_tmp_dir() -> String {
    "/var/tmp/memory-seek".to_string()
}
impl Default for Config {
    fn default() -> Self {
        Self {
            data_dir: default_data_dir(),
            tmp_dir: default_tmp_dir(),
        }
    }
}

pub async fn init(config: &AppConfig, registry: &mut TypeRegistry) -> Result<(), ContextualError> {
    let cfg = &config.dirs;

    let data = PathBuf::from(&cfg.data_dir);
    let tmp = PathBuf::from(&cfg.tmp_dir);

    let dirs = Dirs { data, tmp };
    dirs.create_all()?;

    registry.insert(dirs);

    Ok(())
}
