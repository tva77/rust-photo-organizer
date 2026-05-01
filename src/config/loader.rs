#![forbid(unsafe_code)]
#![allow(clippy::derivable_impls)]

use crate::error::{ForgError, Result};
use crate::output::OutputMode;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ConflictMode {
    Skip,
    Overwrite,
    Rename,
}

impl Default for ConflictMode {
    fn default() -> Self {
        ConflictMode::Skip
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct TokenFallbacks {
    #[serde(default)]
    pub camera_make: String,
    #[serde(default)]
    pub camera_model: String,
    #[serde(default)]
    pub lens_model: String,
    #[serde(default)]
    pub focal_length: String,
    #[serde(default)]
    pub iso: String,
    #[serde(default)]
    pub aperture: String,
    #[serde(default)]
    pub shutter: String,
    #[serde(default)]
    pub codec: String,
    #[serde(default)]
    pub resolution: String,
    #[serde(default)]
    pub fps: String,
}

impl Default for TokenFallbacks {
    fn default() -> Self {
        TokenFallbacks {
            camera_make: String::new(),
            camera_model: String::new(),
            lens_model: String::new(),
            focal_length: String::new(),
            iso: String::new(),
            aperture: String::new(),
            shutter: String::new(),
            codec: String::new(),
            resolution: String::new(),
            fps: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_pattern")]
    pub default_pattern: String,
    #[serde(default = "default_folder")]
    pub default_folder: String,
    #[serde(default)]
    pub on_conflict: ConflictMode,
    #[serde(default = "default_threads")]
    pub threads: usize,
    #[serde(default)]
    pub quiet: bool,
    #[serde(default = "default_output")]
    pub output: OutputMode,
    #[serde(default)]
    pub fallbacks: TokenFallbacks,
}

fn default_pattern() -> String {
    "{date:YYYY-MM-DD}_{seq:04d}".to_string()
}

fn default_folder() -> String {
    "{date:YYYY}/{date:MM}".to_string()
}

fn default_threads() -> usize {
    0
}

fn default_output() -> OutputMode {
    OutputMode::Human
}

impl Default for Config {
    fn default() -> Self {
        Config {
            default_pattern: default_pattern(),
            default_folder: default_folder(),
            on_conflict: ConflictMode::default(),
            threads: default_threads(),
            quiet: false,
            output: default_output(),
            fallbacks: TokenFallbacks::default(),
        }
    }
}

impl Config {
    pub fn load() -> Result<Self> {
        let mut config = Config::default();

        // Load global config from ~/.config/forg/config.toml
        if let Some(global_config) = Self::load_global_config()? {
            config = Self::merge(config, global_config);
        }

        // Load project config from .forg.toml in current directory
        if let Some(project_config) = Self::load_project_config()? {
            config = Self::merge(config, project_config);
        }

        Ok(config)
    }

    fn load_global_config() -> Result<Option<Self>> {
        let home_dir = std::env::var("HOME")
            .map_err(|e| ForgError::Config(format!("HOME env var not set: {}", e)))?;
        
        let config_path = PathBuf::from(home_dir)
            .join(".config")
            .join("forg")
            .join("config.toml");

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)
                .map_err(|e| ForgError::Config(format!("Failed to read global config: {}", e)))?;
            let config: Config = toml::from_str(&content)
                .map_err(|e| ForgError::Config(format!("Failed to parse global config: {}", e)))?;
            Ok(Some(config))
        } else {
            Ok(None)
        }
    }

    fn load_project_config() -> Result<Option<Self>> {
        let config_path = PathBuf::from(".forg.toml");

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)
                .map_err(|e| ForgError::Config(format!("Failed to read project config: {}", e)))?;
            let config: Config = toml::from_str(&content)
                .map_err(|e| ForgError::Config(format!("Failed to parse project config: {}", e)))?;
            Ok(Some(config))
        } else {
            Ok(None)
        }
    }

    fn merge(base: Config, override_config: Config) -> Config {
        Config {
            default_pattern: if !override_config.default_pattern.is_empty() {
                override_config.default_pattern
            } else {
                base.default_pattern
            },
            default_folder: if !override_config.default_folder.is_empty() {
                override_config.default_folder
            } else {
                base.default_folder
            },
            on_conflict: override_config.on_conflict,
            threads: override_config.threads,
            quiet: override_config.quiet,
            output: override_config.output,
            fallbacks: TokenFallbacks {
                camera_make: if !override_config.fallbacks.camera_make.is_empty() {
                    override_config.fallbacks.camera_make
                } else {
                    base.fallbacks.camera_make
                },
                camera_model: if !override_config.fallbacks.camera_model.is_empty() {
                    override_config.fallbacks.camera_model
                } else {
                    base.fallbacks.camera_model
                },
                lens_model: if !override_config.fallbacks.lens_model.is_empty() {
                    override_config.fallbacks.lens_model
                } else {
                    base.fallbacks.lens_model
                },
                focal_length: if !override_config.fallbacks.focal_length.is_empty() {
                    override_config.fallbacks.focal_length
                } else {
                    base.fallbacks.focal_length
                },
                iso: if !override_config.fallbacks.iso.is_empty() {
                    override_config.fallbacks.iso
                } else {
                    base.fallbacks.iso
                },
                aperture: if !override_config.fallbacks.aperture.is_empty() {
                    override_config.fallbacks.aperture
                } else {
                    base.fallbacks.aperture
                },
                shutter: if !override_config.fallbacks.shutter.is_empty() {
                    override_config.fallbacks.shutter
                } else {
                    base.fallbacks.shutter
                },
                codec: if !override_config.fallbacks.codec.is_empty() {
                    override_config.fallbacks.codec
                } else {
                    base.fallbacks.codec
                },
                resolution: if !override_config.fallbacks.resolution.is_empty() {
                    override_config.fallbacks.resolution
                } else {
                    base.fallbacks.resolution
                },
                fps: if !override_config.fallbacks.fps.is_empty() {
                    override_config.fallbacks.fps
                } else {
                    base.fallbacks.fps
                },
            },
        }
    }
}
