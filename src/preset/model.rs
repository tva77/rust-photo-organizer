#![forbid(unsafe_code)]

use crate::config::ConflictMode;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Preset {
    pub name: String,
    pub pattern: String,
    pub folder: String,
    pub dest: Option<String>,
    pub on_conflict: Option<ConflictMode>,
}

impl Preset {
    pub fn new(name: String, pattern: String, folder: String) -> Self {
        Preset {
            name,
            pattern,
            folder,
            dest: None,
            on_conflict: None,
        }
    }
}
