#![forbid(unsafe_code)]

use crate::metadata::FileMetadata;
use crate::pattern::{Pattern, PatternSegment, Token, TokenName};
use chrono::{DateTime, Utc};
use std::collections::HashMap;
use std::path::Path;

pub struct TokenResolver {
    seq_counters: HashMap<String, u64>,
}

impl TokenResolver {
    pub fn new() -> Self {
        TokenResolver {
            seq_counters: HashMap::new(),
        }
    }

    pub fn resolve(
        &mut self,
        pattern: &Pattern,
        metadata: &FileMetadata,
        source_path: &Path,
        dest_folder: &Path,
    ) -> Result<String, String> {
        let mut result = String::new();

        for segment in &pattern.segments {
            match segment {
                PatternSegment::Literal(s) => {
                    result.push_str(s);
                }
                PatternSegment::Token(token) => {
                    let value = self.resolve_token(token, metadata, source_path, dest_folder, pattern)?;
                    result.push_str(&value);
                }
            }
        }

        // Sanitize illegal characters
        let sanitized = sanitize_filename(&result);

        // Check 255-byte limit
        if sanitized.len() > 255 {
            return Err("Filename exceeds 255 byte limit".to_string());
        }

        Ok(sanitized)
    }

    #[allow(dead_code)]
    pub fn resolve_folder(
        &mut self,
        pattern: &Pattern,
        metadata: &FileMetadata,
        source_path: &Path,
        dest_folder: &Path,
    ) -> Result<String, String> {
        let mut result = String::new();

        for segment in &pattern.segments {
            match segment {
                PatternSegment::Literal(s) => {
                    result.push_str(s);
                }
                PatternSegment::Token(token) => {
                    let value = self.resolve_token(token, metadata, source_path, dest_folder, pattern)?;
                    result.push_str(&value);
                }
            }
        }

        // Sanitize illegal characters for folder path
        let sanitized = sanitize_filename(&result);

        Ok(sanitized)
    }

    fn resolve_token(
        &mut self,
        token: &Token,
        metadata: &FileMetadata,
        source_path: &Path,
        dest_folder: &Path,
        pattern: &Pattern,
    ) -> Result<String, String> {
        let value = match &token.name {
            TokenName::Date => format_date(metadata.datetime, &token.format_spec, "%Y-%m-%d"),
            TokenName::Time => format_date(metadata.datetime, &token.format_spec, "%H-%M-%S"),
            TokenName::Year => format_date(metadata.datetime, &token.format_spec, "%Y"),
            TokenName::Month => format_date(metadata.datetime, &token.format_spec, "%m"),
            TokenName::Day => format_date(metadata.datetime, &token.format_spec, "%d"),
            TokenName::Hour => format_date(metadata.datetime, &token.format_spec, "%H"),
            TokenName::Minute => format_date(metadata.datetime, &token.format_spec, "%M"),
            TokenName::Second => format_date(metadata.datetime, &token.format_spec, "%S"),
            TokenName::CameraMake => metadata.camera_make.clone().unwrap_or_default(),
            TokenName::CameraModel => metadata.camera_model.clone().unwrap_or_default(),
            TokenName::LensModel => metadata.lens_model.clone().unwrap_or_default(),
            TokenName::FocalLength => metadata.focal_length_mm.map(|f| format_with_spec(f.into(), &token.format_spec)).unwrap_or_default(),
            TokenName::Iso => metadata.iso.map(|i| format_with_spec(i as f64, &token.format_spec)).unwrap_or_default(),
            TokenName::Aperture => metadata.aperture.map(|a| format!("f{}", a)).unwrap_or_default(),
            TokenName::Shutter => metadata.shutter_speed.map(|(n, d)| format!("1/{}", d / n.max(1))).unwrap_or_default(),
            TokenName::Width => metadata.width_px.map(|w| format_with_spec(w as f64, &token.format_spec)).unwrap_or_default(),
            TokenName::Height => metadata.height_px.map(|h| format_with_spec(h as f64, &token.format_spec)).unwrap_or_default(),
            TokenName::GpsLat => metadata.gps_lat.map(|l| format!("{:.4}", l)).unwrap_or_default(),
            TokenName::GpsLon => metadata.gps_lon.map(|l| format!("{:.4}", l)).unwrap_or_default(),
            TokenName::Codec => metadata.codec.clone().unwrap_or_default(),
            TokenName::Resolution => metadata.resolution_label.clone().unwrap_or_default(),
            TokenName::Fps => metadata.fps.map(|f| format!("{}fps", f)).unwrap_or_default(),
            TokenName::Seq => {
                let folder_key = dest_folder.to_string_lossy().to_string();
                let counter = self.seq_counters.entry(folder_key).or_insert(0);
                *counter += 1;
                let seq = *counter;
                
                // Apply format spec if present (e.g., :04d for zero-padding)
                if let Some(spec) = &token.format_spec {
                    if spec.starts_with("0") && spec.ends_with("d") {
                        let width: usize = spec[1..spec.len()-1].parse().unwrap_or(1);
                        format!("{:0width$}", seq, width = width)
                    } else {
                        seq.to_string()
                    }
                } else {
                    seq.to_string()
                }
            }
            TokenName::Ext => {
                source_path
                    .extension()
                    .map(|e| e.to_string_lossy().to_lowercase())
                    .unwrap_or_default()
            }
            TokenName::OriginalName => {
                let stem = source_path
                    .file_stem()
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_default();
                
                // Automatically append extension unless {ext} token is also in pattern
                if pattern.has_ext_token {
                    stem
                } else {
                    let ext = source_path
                        .extension()
                        .map(|e| e.to_string_lossy().to_lowercase())
                        .unwrap_or_default();
                    if ext.is_empty() {
                        stem
                    } else {
                        format!("{}.{}", stem, ext)
                    }
                }
            }
        };

        Ok(value)
    }

    #[allow(dead_code)]
    pub fn reset_seq_counter(&mut self, folder: &str) {
        self.seq_counters.remove(folder);
    }
}

impl Default for TokenResolver {
    fn default() -> Self {
        Self::new()
    }
}

fn format_date(datetime: Option<DateTime<Utc>>, format_spec: &Option<String>, default_format: &str) -> String {
    match datetime {
        Some(dt) => {
            let format_str = format_spec.as_deref().unwrap_or(default_format);
            // Handle month name format
            let format_str = if format_str.contains("MMMM") {
                format_str.replace("MMMM", "%B")
            } else {
                format_str.to_string()
            };
            dt.format(&format_str).to_string()
        }
        None => String::new(),
    }
}

fn format_with_spec(value: f64, format_spec: &Option<String>) -> String {
    if let Some(spec) = format_spec {
        if spec.starts_with("0") && spec.ends_with("d") {
            let width: usize = spec[1..spec.len()-1].parse().unwrap_or(1);
            format!("{:0width$}", value as i64, width = width)
        } else {
            value.to_string()
        }
    } else {
        value.to_string()
    }
}

fn sanitize_filename(input: &str) -> String {
    // Replace illegal characters with hyphen
    // Illegal: \ : * ? " < > | (note: / is valid as path separator)
    let illegal = ['\\', ':', '*', '?', '"', '<', '>', '|'];
    
    let mut result = String::new();
    for c in input.chars() {
        if illegal.contains(&c) {
            result.push('-');
        } else {
            result.push(c);
        }
    }
    
    result
}
