#![forbid(unsafe_code)]
#![allow(clippy::redundant_closure)]

use crate::error::{ForgError, Result};
use crate::preset::{Preset, PresetStore};
use std::path::PathBuf;

pub fn handle_save(
    name: String,
    pattern: Option<String>,
    folder: Option<String>,
    dest: Option<String>,
    on_conflict: Option<String>,
) -> Result<()> {
    let mut preset = Preset::new(name, pattern.unwrap_or_else(|| "{date:%Y-%m-%d}_{seq:04d}".to_string()), folder.unwrap_or_else(|| "{year}/{month}".to_string()));
    
    if let Some(d) = dest {
        preset.dest = Some(expand_tilde(&d));
    }
    
    if let Some(oc) = on_conflict {
        preset.on_conflict = Some(parse_conflict_mode(&oc)?);
    }
    
    PresetStore::save(&preset)?;
    println!("Preset '{}' saved successfully", preset.name);
    Ok(())
}

pub fn handle_list() -> Result<()> {
    let presets = PresetStore::list()?;
    
    if presets.is_empty() {
        println!("No presets found");
    } else {
        println!("Available presets:");
        for name in presets {
            println!("  - {}", name);
        }
    }
    
    Ok(())
}

pub fn handle_show(name: String) -> Result<()> {
    let preset = PresetStore::load(&name)?;
    let toml = toml::to_string_pretty(&preset)
        .map_err(|e| ForgError::Config(format!("Failed to serialize preset: {}", e)))?;
    println!("{}", toml);
    Ok(())
}

pub fn handle_export(name: String) -> Result<()> {
    let toml = PresetStore::export(&name)?;
    println!("{}", toml);
    Ok(())
}

pub fn handle_import(file: String) -> Result<()> {
    let content = std::fs::read_to_string(&file)
        .map_err(|e| ForgError::Io(e))?;
    
    let path_buf = PathBuf::from(&file);
    let name = path_buf
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| ForgError::Config("Invalid preset file name".to_string()))?;
    
    PresetStore::import(name, &content)?;
    println!("Preset '{}' imported successfully", name);
    Ok(())
}

pub fn handle_delete(name: String) -> Result<()> {
    PresetStore::delete(&name)?;
    println!("Preset '{}' deleted successfully", name);
    Ok(())
}

fn parse_conflict_mode(s: &str) -> Result<crate::config::ConflictMode> {
    match s {
        "skip" => Ok(crate::config::ConflictMode::Skip),
        "overwrite" => Ok(crate::config::ConflictMode::Overwrite),
        "rename" => Ok(crate::config::ConflictMode::Rename),
        _ => Err(ForgError::Config(format!("Invalid conflict mode: {}", s))),
    }
}

fn expand_tilde(path: &str) -> String {
    if path.starts_with('~') {
        if let Ok(home) = std::env::var("HOME") {
            return path.replacen('~', &home, 1);
        }
    }
    path.to_string()
}
