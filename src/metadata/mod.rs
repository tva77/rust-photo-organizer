#![forbid(unsafe_code)]

pub mod exif;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DateTimeSource {
    Exif,
    ExifFallback,
    VideoContainer,
    Filesystem,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FileMetadata {
    pub datetime: Option<DateTime<Utc>>,
    pub datetime_source: DateTimeSource,
    pub camera_make: Option<String>,
    pub camera_model: Option<String>,
    pub lens_model: Option<String>,
    pub focal_length_mm: Option<f32>,
    pub iso: Option<u32>,
    pub aperture: Option<f32>,
    pub shutter_speed: Option<(u32, u32)>,
    pub width_px: Option<u32>,
    pub height_px: Option<u32>,
    pub gps_lat: Option<f64>,
    pub gps_lon: Option<f64>,
    pub codec: Option<String>,
    pub resolution_label: Option<String>,
    pub fps: Option<u32>,
}

impl Default for FileMetadata {
    fn default() -> Self {
        FileMetadata {
            datetime: None,
            datetime_source: DateTimeSource::Filesystem,
            camera_make: None,
            camera_model: None,
            lens_model: None,
            focal_length_mm: None,
            iso: None,
            aperture: None,
            shutter_speed: None,
            width_px: None,
            height_px: None,
            gps_lat: None,
            gps_lon: None,
            codec: None,
            resolution_label: None,
            fps: None,
        }
    }
}
