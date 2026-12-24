//! Cache of the covers, reduced to the size the interface shows. An entry is named after the path
//! and the stamp of its file, so a changed file is never served its old cover. Without the cache
//! every cover would be read from its audio file again.

use super::{tags, Stamp};
use crate::error::ApiError;
use image::{codecs::jpeg::JpegEncoder, ImageReader, Limits};
use serde::Deserialize;
use std::{
    fs::{self, File, FileTimes},
    io::Cursor,
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, SystemTime},
};

const QUALITY: u8 = 85;

/// Size a cover is asked in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CoverSize {
    /// Rows of the lists and bar of the player.
    Small,
    /// Cards, album and full page player.
    #[default]
    Large,
}

impl CoverSize {
    /// Longest side, in pixels.
    const fn side(self) -> u32 {
        match self {
            Self::Small => 160,
            Self::Large => 640,
        }
    }
}

/// Largest picture decoded from a tag, in bytes and in pixels per side.
const MAX_SOURCE_BYTES: usize = 32 * 1024 * 1024;
const MAX_SOURCE_SIDE: u32 = 10_000;
const MAX_DECODER_BYTES: u64 = 96 * 1024 * 1024;

/// Size over which the entries shown longest ago are removed, down to `TARGET_BYTES`.
const MAX_BYTES: u64 = 256 * 1024 * 1024;
const TARGET_BYTES: u64 = MAX_BYTES / 5 * 4;

/// Bytes written between two checks of the size, which reads the whole folder.
const CHECK_EVERY: u64 = 16 * 1024 * 1024;

/// Age of an entry before showing it again renews its date.
const RENEW_AFTER: Duration = Duration::from_secs(60 * 60);

#[derive(Debug)]
pub struct Covers {
    folder: PathBuf,
    written: AtomicU64,
}

/// FNV-1a, stable across versions unlike the hasher of the standard library.
fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The picture reduced to a JPEG, `None` when it cannot be decoded.
fn reduce(bytes: &[u8], side: u32) -> Option<Vec<u8>> {
    if bytes.len() > MAX_SOURCE_BYTES {
        return None;
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(MAX_SOURCE_SIDE);
    limits.max_image_height = Some(MAX_SOURCE_SIDE);
    limits.max_alloc = Some(MAX_DECODER_BYTES);
    reader.limits(limits);
    let picture = reader.decode().ok()?;
    let picture = if picture.width().max(picture.height()) > side {
        picture.thumbnail(side, side)
    } else {
        picture
    };
    let mut reduced = Vec::new();
    JpegEncoder::new_with_quality(&mut reduced, QUALITY)
        .encode_image(&picture.to_rgb8())
        .ok()?;
    Some(reduced)
}

/// Renews the date of an entry, by which the oldest ones are removed.
fn renew(path: &Path) {
    let stale = fs::metadata(path)
        .and_then(|metadata| metadata.modified())
        .is_ok_and(|modified| modified.elapsed().is_ok_and(|age| age > RENEW_AFTER));
    if stale {
        if let Ok(file) = File::options().write(true).open(path) {
            let _ = file.set_times(FileTimes::new().set_modified(SystemTime::now()));
        }
    }
}

impl Covers {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            written: AtomicU64::new(0),
        }
    }

    /// Cached cover of an audio file, `None` when it has none that can be shown. An empty entry
    /// records a file without a cover.
    pub fn of(&self, path: &Path, size: CoverSize) -> Result<Option<PathBuf>, ApiError> {
        let stamp = Stamp::read(path)?;
        let entry = self.folder.join(format!(
            "{:016x}-{:x}-{:x}-{}.jpg",
            hash(&path.to_string_lossy()),
            stamp.modified,
            stamp.size,
            size.side()
        ));
        if let Ok(metadata) = fs::metadata(&entry) {
            renew(&entry);
            return Ok((metadata.len() > 0).then_some(entry));
        }
        let cover = tags::picture(path)?.and_then(|bytes| reduce(&bytes, size.side()));
        self.store(&entry, cover.as_deref().unwrap_or_default())?;
        Ok(cover.map(|_| entry))
    }

    /// Writes an entry through a partial file, which two requests at once never share.
    fn store(&self, entry: &Path, bytes: &[u8]) -> Result<(), ApiError> {
        static PARTIAL: AtomicU64 = AtomicU64::new(0);
        fs::create_dir_all(&self.folder)?;
        let partial =
            entry.with_extension(format!("{}.part", PARTIAL.fetch_add(1, Ordering::Relaxed)));
        fs::write(&partial, bytes)?;
        fs::rename(&partial, entry)?;
        let size = bytes.len() as u64;
        if self.written.fetch_add(size, Ordering::Relaxed) + size >= CHECK_EVERY {
            self.written.store(0, Ordering::Relaxed);
            self.reduce_to(MAX_BYTES, TARGET_BYTES);
        }
        Ok(())
    }

    fn entries(&self) -> Vec<(PathBuf, fs::Metadata)> {
        fs::read_dir(&self.folder)
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|entry| {
                let metadata = entry.metadata().ok().filter(fs::Metadata::is_file)?;
                Some((entry.path(), metadata))
            })
            .collect()
    }

    /// Bytes and number of the covers kept.
    pub fn usage(&self) -> (u64, usize) {
        let entries = self.entries();
        let bytes = entries.iter().map(|(_, metadata)| metadata.len()).sum();
        (bytes, entries.len())
    }

    /// Over `limit`, removes the entries shown longest ago until `target` is reached.
    fn reduce_to(&self, limit: u64, target: u64) {
        let mut entries = self.entries();
        let mut total: u64 = entries.iter().map(|(_, metadata)| metadata.len()).sum();
        if total <= limit {
            return;
        }
        entries.sort_by_key(|(_, metadata)| metadata.modified().ok());
        for (path, metadata) in entries {
            if total <= target {
                break;
            }
            if fs::remove_file(path).is_ok() {
                total = total.saturating_sub(metadata.len());
            }
        }
    }

    pub fn clear(&self) -> Result<(), ApiError> {
        for (path, _) in self.entries() {
            match fs::remove_file(path) {
                Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
                    return Err(error.into());
                }
                _ => {}
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../tests/audio/covers.rs"]
mod tests;
