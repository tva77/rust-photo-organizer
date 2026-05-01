#![forbid(unsafe_code)]
#![allow(clippy::redundant_closure)]

use crate::error::{ForgError, Result};
use crate::pattern::Pattern;
use crate::preset::Preset;
use regex::Regex;
use std::fs;
use std::path::PathBuf;

pub struct PresetStore;

impl PresetStore {
    fn presets_dir() -> Result<PathBuf> {
        let home = std::env::var("HOME")
            .map_err(|_| ForgError::Config("HOME env var not set".to_string()))?;
        let dir = PathBuf::from(home).join(".config").join("forg").join("presets");
        
        fs::create_dir_all(&dir)
            .map_err(|e| ForgError::Io(e))?;
        
        Ok(dir)
    }

    fn preset_path(name: &str) -> Result<PathBuf> {
        let dir = Self::presets_dir()?;
        Ok(dir.join(format!("{}.toml", name)))
    }

    fn validate_name(name: &str) -> Result<()> {
        let re = Regex::new(r"^[a-zA-Z0-9_-]+$")
            .map_err(|_| ForgError::Config("Invalid regex".to_string()))?;
        
        if !re.is_match(name) {
            return Err(ForgError::Config(
                "Preset name must contain only alphanumeric characters, hyphens, and underscores".to_string()
            ));
        }
        
        Ok(())
    }

    pub fn save(preset: &Preset) -> Result<()> {
        Self::validate_name(&preset.name)?;
        
        let path = Self::preset_path(&preset.name)?;
        let toml = toml::to_string_pretty(preset)
            .map_err(|e| ForgError::Config(format!("Failed to serialize preset: {}", e)))?;
        
        // Atomic write: write to temp file first, then rename
        let temp_path = path.with_extension("tmp");
        fs::write(&temp_path, toml)
            .map_err(|e| ForgError::Io(e))?;
        fs::rename(&temp_path, &path)
            .map_err(|e| ForgError::Io(e))?;
        
        Ok(())
    }

    pub fn load(name: &str) -> Result<Preset> {
        Self::validate_name(name)?;
        
        let path = Self::preset_path(name)?;
        let content = fs::read_to_string(&path)
            .map_err(|e| ForgError::Config(format!("Failed to read preset: {}", e)))?;
        
        let preset: Preset = toml::from_str(&content)
            .map_err(|e| ForgError::Config(format!("Failed to parse preset: {}", e)))?;
        
        // Validate embedded pattern
        if let Err(e) = Pattern::parse(&preset.pattern) {
            return Err(ForgError::Config(format!("Preset has invalid pattern: {}", e)));
        }
        
        Ok(preset)
    }

    pub fn list() -> Result<Vec<String>> {
        let dir = Self::presets_dir()?;
        let mut presets = Vec::new();
        
        for entry in fs::read_dir(&dir)
            .map_err(|e| ForgError::Io(e))?
        {
            let entry = entry.map_err(|e| ForgError::Io(e))?;
            let path = entry.path();
            
            if path.extension().map(|e| e == "toml").unwrap_or(false) {
                if let Some(name) = path.file_stem() {
                    if let Some(name_str) = name.to_str() {
                        presets.push(name_str.to_string());
                    }
                }
            }
        }
        
        presets.sort();
        Ok(presets)
    }

    pub fn delete(name: &str) -> Result<()> {
        Self::validate_name(name)?;
        
        let path = Self::preset_path(name)?;
        fs::remove_file(&path)
            .map_err(|e| ForgError::Io(e))?;
        
        Ok(())
    }

    pub fn export(name: &str) -> Result<String> {
        let preset = Self::load(name)?;
        toml::to_string_pretty(&preset)
            .map_err(|e| ForgError::Config(format!("Failed to serialize preset: {}", e)))
    }

    pub fn import(name: &str, toml_content: &str) -> Result<()> {
        let mut preset: Preset = toml::from_str(toml_content)
            .map_err(|e| ForgError::Config(format!("Failed to parse preset: {}", e)))?;
        
        preset.name = name.to_string();
        Self::save(&preset)
    }
}
