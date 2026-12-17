use serde::{Deserialize, Serialize};

use crate::process::VisualProcessConfig;

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct VisualConfig {
    #[serde(default)]
    pub process_config: VisualProcessConfig,
}
