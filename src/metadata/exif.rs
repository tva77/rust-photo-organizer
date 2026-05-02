#![forbid(unsafe_code)]
#![allow(clippy::redundant_closure)]

use crate::error::{ForgError, Result};
use crate::metadata::{DateTimeSource, FileMetadata};
use chrono::{DateTime, TimeZone, Utc};
use std::path::Path;

use exif::{Field, In, Tag, Value, Reader};

/// Async version of EXIF extraction with optimized I/O
pub async fn extract_exif_async(path: &Path) -> Result<FileMetadata> {
    let path = path.to_path_buf();
    
    // Run blocking EXIF extraction on dedicated thread pool
    let metadata = tokio::task::spawn_blocking(move || {
        extract_exif_internal(&path)
    }).await.map_err(|e| ForgError::Fatal(format!("Task join error: {}", e)))?;
    
    metadata
}

/// Synchronous EXIF extraction (kept for backward compatibility)
pub fn extract_exif(path: &Path) -> Result<FileMetadata> {
    extract_exif_internal(path)
}

fn extract_exif_internal(path: &Path) -> Result<FileMetadata> {
    // OPTIMIZATION #4: Use blocking file I/O in blocking context
    let file = std::fs::File::open(path)
        .map_err(|e| ForgError::Io(e))?;
    
    // Use larger buffer for better I/O performance (64KB)
    let mut bufreader = std::io::BufReader::with_capacity(64 * 1024, &file);
    let exif_data = Reader::new()
        .read_from_container(&mut bufreader)
        .map_err(|e| ForgError::Fatal(format!("Failed to read EXIF: {}", e)))?;
    
    let mut metadata = FileMetadata::default();

        // Extract DateTimeOriginal
        if let Some(datetime_original) = exif_data.get_field(Tag::DateTimeOriginal, In::PRIMARY) {
            let dt_str = datetime_original.value.display_as(Tag::DateTimeOriginal).to_string();
            if let Some(dt) = parse_exif_date(&dt_str) {
                metadata.datetime = Some(dt);
                metadata.datetime_source = DateTimeSource::Exif;
            }
        }
        
        // Fallback to DateTimeDigitized
        if metadata.datetime.is_none() {
            if let Some(datetime_digitized) = exif_data.get_field(Tag::DateTimeDigitized, In::PRIMARY) {
                let dt_str = datetime_digitized.value.display_as(Tag::DateTimeDigitized).to_string();
                if let Some(dt) = parse_exif_date(&dt_str) {
                    metadata.datetime = Some(dt);
                    metadata.datetime_source = DateTimeSource::ExifFallback;
                }
            }
        }
        
        // Fallback to DateTime
        if metadata.datetime.is_none() {
            if let Some(datetime) = exif_data.get_field(Tag::DateTime, In::PRIMARY) {
                let dt_str = datetime.value.display_as(Tag::DateTime).to_string();
                if let Some(dt) = parse_exif_date(&dt_str) {
                    metadata.datetime = Some(dt);
                    metadata.datetime_source = DateTimeSource::ExifFallback;
                }
            }
        }
        
        // Extract camera make
        if let Some(make) = exif_data.get_field(Tag::Make, In::PRIMARY) {
            metadata.camera_make = Some(make.value.display_as(Tag::Make).to_string());
        }
        
        // Extract camera model
        if let Some(model) = exif_data.get_field(Tag::Model, In::PRIMARY) {
            metadata.camera_model = Some(model.value.display_as(Tag::Model).to_string());
        }
        
        // Extract lens model
        if let Some(lens) = exif_data.get_field(Tag::LensModel, In::PRIMARY) {
            metadata.lens_model = Some(lens.value.display_as(Tag::LensModel).to_string());
        }
        
        // Extract focal length
        if let Some(focal) = exif_data.get_field(Tag::FocalLength, In::PRIMARY) {
            if let Value::Rational(ref rats) = focal.value {
                if !rats.is_empty() {
                    metadata.focal_length_mm = Some(rats[0].to_f64() as f32);
                }
            }
        }
        
        // Extract ISO
        if let Some(iso) = exif_data.get_field(Tag::ISOSpeed, In::PRIMARY) {
            if let Value::Short(ref shorts) = iso.value {
                if !shorts.is_empty() {
                    metadata.iso = Some(shorts[0] as u32);
                }
            }
        }
        
        // Extract aperture
        if let Some(aperture) = exif_data.get_field(Tag::FNumber, In::PRIMARY) {
            if let Value::Rational(ref rats) = aperture.value {
                if !rats.is_empty() {
                    metadata.aperture = Some(rats[0].to_f64() as f32);
                }
            }
        }
        
        // Extract shutter speed
        if let Some(exposure) = exif_data.get_field(Tag::ExposureTime, In::PRIMARY) {
            if let Value::Rational(ref rats) = exposure.value {
                if !rats.is_empty() {
                    metadata.shutter_speed = Some((rats[0].num, rats[0].denom));
                }
            }
        }
        
        // Extract image dimensions
        if let Some(width) = exif_data.get_field(Tag::PixelXDimension, In::PRIMARY) {
            if let Value::Short(ref shorts) = width.value {
                if !shorts.is_empty() {
                    metadata.width_px = Some(shorts[0] as u32);
                }
            }
        }
        
        if let Some(height) = exif_data.get_field(Tag::PixelYDimension, In::PRIMARY) {
            if let Value::Short(ref shorts) = height.value {
                if !shorts.is_empty() {
                    metadata.height_px = Some(shorts[0] as u32);
                }
            }
        }
        
        // Extract GPS
        if let Some(lat) = exif_data.get_field(Tag::GPSLatitude, In::PRIMARY) {
            if let Ok(lat_val) = convert_gps(lat) {
                metadata.gps_lat = Some(lat_val);
            }
        }
        
        if let Some(lon) = exif_data.get_field(Tag::GPSLongitude, In::PRIMARY) {
            if let Ok(lon_val) = convert_gps(lon) {
                metadata.gps_lon = Some(lon_val);
            }
        }
        
        // Final fallback to filesystem mtime if no datetime
        if metadata.datetime.is_none() {
            let metadata_fs = std::fs::metadata(path)
                .map_err(|e| ForgError::Io(e))?;
            let modified = metadata_fs.modified()
                .map_err(|e| ForgError::Io(e))?;
            metadata.datetime = Some(DateTime::from(modified));
            metadata.datetime_source = DateTimeSource::Filesystem;
        }
        
        Ok(metadata)
}

fn parse_exif_date(date_str: &str) -> Option<DateTime<Utc>> {
    // EXIF format: "YYYY:MM:DD HH:MM:SS" or "YYYY-MM-DD HH:MM:SS"
    let parts: Vec<&str> = date_str.split_whitespace().collect();
    if parts.len() != 2 {
        return None;
    }

    // Try colon separator first (original EXIF format)
    let date_parts: Vec<&str> = parts[0].split(':').collect();
    let use_colons = date_parts.len() == 3;

    // If colons didn't work, try hyphen separator (display_as format)
    let date_parts: Vec<&str> = if use_colons {
        date_parts
    } else {
        parts[0].split('-').collect()
    };

    let time_parts: Vec<&str> = parts[1].split(':').collect();

    if date_parts.len() != 3 || time_parts.len() != 3 {
        return None;
    }

    let year: i32 = date_parts[0].parse().ok()?;
    let month: u32 = date_parts[1].parse().ok()?;
    let day: u32 = date_parts[2].parse().ok()?;
    let hour: u32 = time_parts[0].parse().ok()?;
    let minute: u32 = time_parts[1].parse().ok()?;
    let second: u32 = time_parts[2].parse().ok()?;

    Utc.with_ymd_and_hms(year, month, day, hour, minute, second).single()
}

fn convert_gps(field: &Field) -> Result<f64> {
    if let Value::Rational(ref rats) = field.value {
        if rats.len() >= 3 {
            let degrees = rats[0].to_f64();
            let minutes = rats[1].to_f64();
            let seconds = rats[2].to_f64();
            return Ok(degrees + minutes / 60.0 + seconds / 3600.0);
        }
    }
    Err(ForgError::Fatal("Invalid GPS".to_string()))
}
