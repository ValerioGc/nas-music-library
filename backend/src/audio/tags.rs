//! Tags of an audio file. Every edit is made on a copy that replaces the original only once it is
//! complete, so an interrupted write never damages the file.

use super::{is_supported, Stamp};
use crate::error::ApiError;
use image::{ImageFormat, ImageReader};
use lofty::{
    config::WriteOptions,
    file::TaggedFile,
    picture::{MimeType, Picture, PictureType},
    prelude::{Accessor, AudioFile, ItemKey, TaggedFileExt},
    tag::Tag,
};
use serde::{Deserialize, Deserializer};
use std::{
    fs::{self, File},
    io::Cursor,
    path::{Path, PathBuf},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

/// Start of the name of the copy an edit is written on. The leading dot hides it from the scan.
const STAGING_PREFIX: &str = ".nas-music-library-";

/// Age after which a copy counts as left behind by an interrupted edit.
const STAGING_MAX_AGE: Duration = Duration::from_secs(60 * 60);

pub const MAX_COVER_BYTES: usize = 5 * 1024 * 1024;
pub const MAX_COVER_PIXELS: u64 = 16 * 1024 * 1024;
const MAX_TEXT: usize = 512;
const YEARS: std::ops::RangeInclusive<u32> = 1000..=9999;

/// Largest correction taken from a tag, in decibels. A wider one comes from a broken tag.
const MAX_GAIN: f64 = 60.0;

/// Tags as stored in the file, with no fallback.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tags {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub year: Option<u32>,
    pub genre: Option<String>,
    pub track_number: Option<u32>,
    pub disc_number: Option<u32>,
    pub duration_ms: i64,
    pub gain_db: Option<f64>,
    pub has_cover: bool,
}

/// Fields to change. An absent field is left as it is and `null` clears its tag.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TagChanges {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default, deserialize_with = "present")]
    pub artist: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub album: Option<Option<String>>,
    #[serde(default, deserialize_with = "present")]
    pub year: Option<Option<u32>>,
    #[serde(default, deserialize_with = "present")]
    pub genre: Option<Option<String>>,
}

/// Tells a field sent as `null` from one that was not sent.
fn present<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

impl TagChanges {
    pub fn validate(&self) -> Result<(), ApiError> {
        let fits = |text: &str| text.chars().count() <= MAX_TEXT && !text.contains('\0');
        let texts = [&self.artist, &self.album, &self.genre];
        let valid = self
            .title
            .as_ref()
            .is_none_or(|title| !title.trim().is_empty() && fits(title))
            && texts.into_iter().flatten().flatten().all(|text| fits(text))
            && self.year.flatten().is_none_or(|year| YEARS.contains(&year));
        if valid && *self != Self::default() {
            Ok(())
        } else {
            Err(ApiError::InvalidTags)
        }
    }

    fn apply(&self, tag: &mut Tag) {
        if let Some(title) = &self.title {
            tag.set_title(title.trim().to_owned());
        }
        for (key, value) in [
            (ItemKey::TrackArtist, &self.artist),
            (ItemKey::AlbumTitle, &self.album),
            (ItemKey::Genre, &self.genre),
        ] {
            let Some(value) = value else { continue };
            match value
                .as_deref()
                .map(str::trim)
                .filter(|text| !text.is_empty())
            {
                Some(text) => {
                    tag.insert_text(key, text.to_owned());
                }
                None => tag.remove_key(key),
            }
        }
        if let Some(year) = self.year {
            tag.remove_key(ItemKey::RecordingDate);
            tag.remove_key(ItemKey::Year);
            if let Some(year) = year {
                tag.insert_text(ItemKey::RecordingDate, year.to_string());
            }
        }
    }
}

fn open(path: &Path) -> Result<TaggedFile, ApiError> {
    if !is_supported(path) {
        return Err(ApiError::Unsupported);
    }
    // A malformed file must not end the task that reads it.
    std::panic::catch_unwind(|| lofty::read_from_path(path))
        .map_err(|_| ApiError::Unsupported)?
        .map_err(|_| ApiError::Unsupported)
}

fn main_tag(file: &TaggedFile) -> Option<&Tag> {
    file.primary_tag().or_else(|| file.first_tag())
}

fn year(tag: &Tag) -> Option<u32> {
    if let Some(date) = tag.date() {
        return Some(u32::from(date.year));
    }
    tag.get_string(ItemKey::Year)
        .or_else(|| tag.get_string(ItemKey::RecordingDate))
        .and_then(|value| value.get(..4).unwrap_or(value).parse().ok())
}

/// ReplayGain correction, written as `-7.35 dB`.
fn gain(value: &str) -> Option<f64> {
    let value = value.trim();
    let number = value
        .get(..value.len().saturating_sub(2))
        .filter(|_| value.to_ascii_lowercase().ends_with("db"))
        .unwrap_or(value);
    number
        .trim()
        .parse()
        .ok()
        .filter(|gain: &f64| gain.is_finite() && gain.abs() <= MAX_GAIN)
}

pub fn read(path: &Path) -> Result<Tags, ApiError> {
    let file = open(path)?;
    let duration_ms = i64::try_from(file.properties().duration().as_millis()).unwrap_or(0);
    let Some(tag) = main_tag(&file) else {
        return Ok(Tags {
            duration_ms,
            ..Tags::default()
        });
    };
    let text = |value: Option<&str>| {
        value
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_owned)
    };
    Ok(Tags {
        title: text(tag.title().as_deref()),
        artist: text(tag.artist().as_deref()),
        album: text(tag.album().as_deref()),
        album_artist: text(tag.get_string(ItemKey::AlbumArtist)),
        year: year(tag),
        genre: text(tag.genre().as_deref()),
        track_number: tag.track(),
        disc_number: tag.disk(),
        duration_ms,
        gain_db: tag.get_string(ItemKey::ReplayGainTrackGain).and_then(gain),
        has_cover: !tag.pictures().is_empty(),
    })
}

/// First picture of the tag, as stored.
pub fn picture(path: &Path) -> Result<Option<Vec<u8>>, ApiError> {
    Ok(main_tag(&open(path)?)
        .and_then(|tag| tag.pictures().first())
        .map(|picture| picture.data().to_vec()))
}

/// Type of a picture chosen as cover, taken from its content.
fn cover_type(bytes: &[u8]) -> Result<MimeType, ApiError> {
    if bytes.len() > MAX_COVER_BYTES {
        return Err(ApiError::InvalidCover);
    }
    let kind = match image::guess_format(bytes) {
        Ok(ImageFormat::Png) => MimeType::Png,
        Ok(ImageFormat::Jpeg) => MimeType::Jpeg,
        _ => return Err(ApiError::InvalidCover),
    };
    let (width, height) = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|_| ApiError::InvalidCover)?
        .into_dimensions()
        .map_err(|_| ApiError::InvalidCover)?;
    if u64::from(width) * u64::from(height) > MAX_COVER_PIXELS {
        return Err(ApiError::InvalidCover);
    }
    Ok(kind)
}

/// Copy beside the original, with the same extension so that its format is still recognised.
fn staging_path(path: &Path) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_nanos());
    path.with_file_name(format!(
        "{STAGING_PREFIX}{nonce}.{}",
        super::extension(path)
    ))
}

/// Removes a copy left behind by an interrupted edit. A recent one may still be in use.
pub fn remove_abandoned(path: &Path) {
    let staged = path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(|name| name.starts_with(STAGING_PREFIX));
    let abandoned = || {
        fs::symlink_metadata(path)
            .ok()
            .filter(fs::Metadata::is_file)
            .and_then(|metadata| metadata.modified().ok())
            .and_then(|modified| modified.elapsed().ok())
            .is_some_and(|age| age > STAGING_MAX_AGE)
    };
    if staged && abandoned() {
        let _ = fs::remove_file(path);
    }
}

/// Removes the copy when the edit does not reach its end.
struct Staged(PathBuf);

impl Drop for Staged {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// Compares the length of the audio before and after an edit. The length of some files is only
/// estimated, so a small difference is allowed.
fn same_audio(before: Duration, after: Duration) -> bool {
    before.abs_diff(after) <= Duration::from_secs(1)
}

/// Applies `edit` to a copy of the file and puts it in place of the original.
///
/// The whole file is saved rather than the single tag, which would be merged with the stored one
/// and keep a removed cover.
fn edit(path: &Path, edit: impl FnOnce(&mut Tag)) -> Result<(), ApiError> {
    // A rename would replace a read-only file too.
    drop(File::options().write(true).open(path)?);
    let before = Stamp::read(path)?;
    let staged = Staged(staging_path(path));
    fs::copy(path, &staged.0)?;

    let mut file = open(&staged.0)?;
    let duration = file.properties().duration();
    let mut tag = main_tag(&file)
        .cloned()
        .unwrap_or_else(|| Tag::new(file.primary_tag_type()));
    edit(&mut tag);
    file.clear();
    file.insert_tag(tag);
    file.save_to_path(&staged.0, WriteOptions::default())
        .map_err(ApiError::internal)?;
    // The copy takes the place of the original only when it still holds the same audio.
    if !same_audio(duration, open(&staged.0)?.properties().duration()) {
        return Err(ApiError::Unsupported);
    }
    File::open(&staged.0)?.sync_all()?;

    if Stamp::read(path)? != before {
        return Err(ApiError::Changed);
    }
    fs::rename(&staged.0, path)?;
    Ok(())
}

pub fn write(path: &Path, changes: &TagChanges) -> Result<(), ApiError> {
    changes.validate()?;
    edit(path, |tag| changes.apply(tag))
}

/// Replaces the cover, or removes it with `None`.
pub fn write_cover(path: &Path, cover: Option<&[u8]>) -> Result<(), ApiError> {
    let picture = cover
        .map(|bytes| {
            cover_type(bytes).map(|kind| {
                Picture::unchecked(bytes.to_vec())
                    .mime_type(kind)
                    .pic_type(PictureType::CoverFront)
                    .build()
            })
        })
        .transpose()?;
    edit(path, |tag| {
        while !tag.pictures().is_empty() {
            tag.remove_picture(0);
        }
        if let Some(picture) = picture {
            tag.push_picture(picture);
        }
    })
}

#[cfg(test)]
#[path = "../../tests/audio/tags.rs"]
mod tests;
