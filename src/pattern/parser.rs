#![forbid(unsafe_code)]
#![allow(clippy::redundant_closure)]
#![allow(clippy::needless_borrow)]

use crate::error::{ForgError, Result};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TokenName {
    Date,
    Time,
    Year,
    Month,
    Day,
    Hour,
    Minute,
    Second,
    CameraMake,
    CameraModel,
    LensModel,
    FocalLength,
    Iso,
    Aperture,
    Shutter,
    Width,
    Height,
    GpsLat,
    GpsLon,
    Codec,
    Resolution,
    Fps,
    Seq,
    Ext,
    OriginalName,
}

impl TokenName {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "date" => Some(TokenName::Date),
            "time" => Some(TokenName::Time),
            "year" => Some(TokenName::Year),
            "month" => Some(TokenName::Month),
            "day" => Some(TokenName::Day),
            "hour" => Some(TokenName::Hour),
            "minute" => Some(TokenName::Minute),
            "second" => Some(TokenName::Second),
            "camera_make" => Some(TokenName::CameraMake),
            "camera_model" => Some(TokenName::CameraModel),
            "lens_model" => Some(TokenName::LensModel),
            "focal_length" => Some(TokenName::FocalLength),
            "iso" => Some(TokenName::Iso),
            "aperture" => Some(TokenName::Aperture),
            "shutter" => Some(TokenName::Shutter),
            "width" => Some(TokenName::Width),
            "height" => Some(TokenName::Height),
            "gps_lat" => Some(TokenName::GpsLat),
            "gps_lon" => Some(TokenName::GpsLon),
            "codec" => Some(TokenName::Codec),
            "resolution" => Some(TokenName::Resolution),
            "fps" => Some(TokenName::Fps),
            "seq" => Some(TokenName::Seq),
            "ext" => Some(TokenName::Ext),
            "original_name" => Some(TokenName::OriginalName),
            "OriginalName" => Some(TokenName::OriginalName),
            _ => None,
        }
    }

    pub fn is_uniqueness_token(&self) -> bool {
        matches!(
            self,
            TokenName::Date | TokenName::Time | TokenName::Year | TokenName::Month | TokenName::Day | TokenName::Hour | TokenName::Minute | TokenName::Second | TokenName::Seq | TokenName::OriginalName
        )
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Token {
    pub name: TokenName,
    pub format_spec: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum PatternSegment {
    Literal(String),
    Token(Token),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pattern {
    pub raw: String,
    pub segments: Vec<PatternSegment>,
    pub has_uniqueness_token: bool,
    pub has_original_name_token: bool,
    pub has_ext_token: bool,
}

impl Pattern {
    pub fn parse(raw: &str) -> Result<Self> {
        let mut segments = Vec::new();
        let mut chars = raw.chars().peekable();
        let mut has_uniqueness_token = false;
        let mut has_original_name_token = false;
        let mut has_ext_token = false;

        while let Some(c) = chars.next() {
            if c == '{' {
                // Try to parse a token
                let mut token_str = String::new();
                let mut in_format = false;
                let mut format_spec = String::new();

                while let Some(&next_c) = chars.peek() {
                    if next_c == '}' {
                        chars.next(); // consume the closing brace
                        break;
                    } else if next_c == ':' {
                        chars.next(); // consume the colon
                        in_format = true;
                    } else if in_format {
                        format_spec.push(next_c);
                        chars.next();
                    } else {
                        token_str.push(next_c);
                        chars.next();
                    }
                }

                if token_str.is_empty() {
                    return Err(ForgError::BadPattern("Empty token name".to_string()));
                }

                let token_name = TokenName::from_str(&token_str)
                    .ok_or_else(|| ForgError::BadPattern(format!("Unknown token: {}", token_str)))?;

                if token_name.is_uniqueness_token() {
                    has_uniqueness_token = true;
                }

                if token_name == TokenName::OriginalName {
                    has_original_name_token = true;
                }

                if token_name == TokenName::Ext {
                    has_ext_token = true;
                }

                segments.push(PatternSegment::Token(Token {
                    name: token_name,
                    format_spec: if format_spec.is_empty() { None } else { Some(format_spec) },
                }));
            } else {
                // Literal character
                segments.push(PatternSegment::Literal(c.to_string()));
            }
        }

        if !has_uniqueness_token {
            return Err(ForgError::BadPattern(
                "Pattern must contain at least one uniqueness token (date, time, or seq)".to_string()
            ));
        }

        Ok(Pattern {
            raw: raw.to_string(),
            segments,
            has_uniqueness_token,
            has_original_name_token,
            has_ext_token,
        })
    }
}
