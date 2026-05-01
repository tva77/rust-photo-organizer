#![forbid(unsafe_code)]
#![allow(clippy::ptr_arg)]

use crate::error::{ForgError, Result};
use crate::metadata::exif;
use crate::output::OutputMode;
use serde_json;
use std::path::PathBuf;

pub fn handle_info(file: String, output: Option<String>) -> Result<()> {
    let path = PathBuf::from(&file);
    
    if !path.exists() {
        return Err(ForgError::PathNotFound(format!("File not found: {}", file)));
    }
    
    let metadata = exif::extract_exif(&path)?;
    
    let output_mode = match output.as_deref() {
        Some("json") => OutputMode::Json,
        Some("human") | None => OutputMode::Human,
        Some(s) => return Err(ForgError::Config(format!("Invalid output mode: {}", s))),
    };
    
    match output_mode {
        OutputMode::Human => print_human_info(&metadata, &path),
        OutputMode::Json => print_json_info(&metadata, &path),
    }
    
    Ok(())
}

fn print_human_info(metadata: &crate::metadata::FileMetadata, path: &PathBuf) {
    println!("File: {}", path.display());
    println!();
    
    if let Some(dt) = &metadata.datetime {
        println!("DateTime: {}", dt);
        println!("Source: {:?}", metadata.datetime_source);
    }
    
    if let Some(make) = &metadata.camera_make {
        println!("Camera Make: {}", make);
    }
    
    if let Some(model) = &metadata.camera_model {
        println!("Camera Model: {}", model);
    }
    
    if let Some(lens) = &metadata.lens_model {
        println!("Lens: {}", lens);
    }
    
    if let Some(focal) = metadata.focal_length_mm {
        println!("Focal Length: {}mm", focal);
    }
    
    if let Some(iso) = metadata.iso {
        println!("ISO: {}", iso);
    }
    
    if let Some(aperture) = metadata.aperture {
        println!("Aperture: f{}", aperture);
    }
    
    if let Some((n, d)) = metadata.shutter_speed {
        println!("Shutter: 1/{}", d / n.max(1));
    }
    
    if let Some(w) = metadata.width_px {
        if let Some(h) = metadata.height_px {
            println!("Dimensions: {}x{}", w, h);
        }
    }
    
    if let Some(lat) = metadata.gps_lat {
        if let Some(lon) = metadata.gps_lon {
            println!("GPS: {}, {}", lat, lon);
        }
    }
    
    if let Some(codec) = &metadata.codec {
        println!("Codec: {}", codec);
    }
    
    if let Some(res) = &metadata.resolution_label {
        println!("Resolution: {}", res);
    }
    
    if let Some(fps) = metadata.fps {
        println!("FPS: {}", fps);
    }
}

fn print_json_info(metadata: &crate::metadata::FileMetadata, _path: &PathBuf) {
    let json = serde_json::to_string_pretty(&metadata).unwrap_or_else(|_| "{}".to_string());
    println!("{}", json);
}
