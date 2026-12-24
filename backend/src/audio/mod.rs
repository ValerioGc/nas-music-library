//! Audio files, with their tags (`tags`) and cover art (`covers`).

pub mod covers;
pub mod tags;

use std::{fs::Metadata, path::Path, time::UNIX_EPOCH};

/// Formats read, written and played, with the type sent to the browser.
const FORMATS: [(&str, &str); 5] = [
    ("mp3", "audio/mpeg"),
    ("flac", "audio/flac"),
    ("m4a", "audio/mp4"),
    ("ogg", "audio/ogg"),
    ("wav", "audio/wav"),
];

/// Lowercase extension without the dot, empty when the path has none.
pub fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_lowercase)
        .unwrap_or_default()
}

/// Type sent to the browser, `None` for a file that is not a supported format.
pub fn content_type(path: &Path) -> Option<&'static str> {
    let extension = extension(path);
    FORMATS
        .iter()
        .find(|(name, _)| *name == extension)
        .map(|(_, kind)| *kind)
}

pub fn is_supported(path: &Path) -> bool {
    content_type(path).is_some()
}

/// Size and modification time in milliseconds, which tell a changed file from one already read.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stamp {
    pub size: i64,
    pub modified: i64,
}

impl Stamp {
    pub fn of(metadata: &Metadata) -> Self {
        let modified = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map_or(0, |elapsed| elapsed.as_millis());
        Self {
            size: i64::try_from(metadata.len()).unwrap_or(i64::MAX),
            modified: i64::try_from(modified).unwrap_or(i64::MAX),
        }
    }

    pub fn read(path: &Path) -> std::io::Result<Self> {
        std::fs::metadata(path).map(|metadata| Self::of(&metadata))
    }
}

#[cfg(test)]
#[path = "../../tests/audio/fixtures.rs"]
pub mod fixtures;
