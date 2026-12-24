//! Libraries, followed folders and tracks in the database.

use crate::{
    audio::{tags::Tags, Stamp},
    error::ApiError,
    storage,
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, QueryBuilder, Sqlite, SqliteConnection, SqlitePool};
use std::{
    path::Path,
    time::{SystemTime, UNIX_EPOCH},
};

pub const MAX_NAME: usize = 60;

/// Rows written by one statement, within the number of values SQLite accepts.
const BATCH: usize = 500;

#[derive(Debug, Clone, PartialEq, Eq, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Library {
    pub id: i64,
    pub name: String,
    pub track_count: i64,
    #[sqlx(skip)]
    pub folders: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: i64,
    pub path: String,
    pub title: String,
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
    pub size: i64,
    pub modified: i64,
    /// Added on its own rather than found in a followed folder.
    pub manual: bool,
    pub missing: bool,
    pub added_at: i64,
}

/// What a scan needs to know of a stored track.
#[derive(Debug, Clone, PartialEq, Eq, FromRow)]
pub struct Known {
    pub id: i64,
    pub path: String,
    pub size: i64,
    pub modified: i64,
    pub manual: bool,
    pub missing: bool,
}

impl Known {
    pub fn stamp(&self) -> Stamp {
        Stamp {
            size: self.size,
            modified: self.modified,
        }
    }
}

/// A file read by a scan or after an edit.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadFile {
    pub path: String,
    pub stamp: Stamp,
    pub tags: Tags,
}

/// How an import treats what the library already holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImportMode {
    Merge,
    Replace,
}

const TRACK_COLUMNS: &str = "id, path, title, artist, album, album_artist, year, genre, \
    track_number, disc_number, duration_ms, gain_db, has_cover, size, modified, manual, missing, \
    added_at";

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| {
            i64::try_from(elapsed.as_millis()).unwrap_or(i64::MAX)
        })
}

/// Title of a file without one in its tags.
fn title_of(path: &str) -> String {
    Path::new(path).file_stem().map_or_else(
        || path.to_owned(),
        |stem| stem.to_string_lossy().into_owned(),
    )
}

impl Track {
    /// A file played without being in a library.
    pub fn standalone(file: ReadFile) -> Self {
        let ReadFile { path, stamp, tags } = file;
        Self {
            id: 0,
            title: tags.title.unwrap_or_else(|| title_of(&path)),
            path,
            artist: tags.artist,
            album: tags.album,
            album_artist: tags.album_artist,
            year: tags.year,
            genre: tags.genre,
            track_number: tags.track_number,
            disc_number: tags.disc_number,
            duration_ms: tags.duration_ms,
            gain_db: tags.gain_db,
            has_cover: tags.has_cover,
            size: stamp.size,
            modified: stamp.modified,
            manual: true,
            missing: false,
            added_at: 0,
        }
    }
}

fn name_of(name: &str) -> Result<&str, ApiError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME || name.chars().any(char::is_control) {
        return Err(ApiError::InvalidName);
    }
    Ok(name)
}

fn name_taken(error: sqlx::Error) -> ApiError {
    match &error {
        sqlx::Error::Database(refused) if refused.is_unique_violation() => ApiError::NameTaken,
        _ => error.into(),
    }
}

pub async fn libraries(database: &SqlitePool) -> Result<Vec<Library>, ApiError> {
    let mut libraries = sqlx::query_as::<_, Library>(
        "SELECT id, name, (SELECT COUNT(*) FROM tracks WHERE library_id = libraries.id) \
         AS track_count FROM libraries ORDER BY name",
    )
    .fetch_all(database)
    .await?;
    for library in &mut libraries {
        library.folders = folders(database, library.id).await?;
    }
    Ok(libraries)
}

pub async fn library(database: &SqlitePool, id: i64) -> Result<Library, ApiError> {
    let mut library = sqlx::query_as::<_, Library>(
        "SELECT id, name, (SELECT COUNT(*) FROM tracks WHERE library_id = libraries.id) \
         AS track_count FROM libraries WHERE id = ?",
    )
    .bind(id)
    .fetch_optional(database)
    .await?
    .ok_or(ApiError::NotFound)?;
    library.folders = folders(database, id).await?;
    Ok(library)
}

/// Refuses a library removed in the meantime, within the transaction that writes to it.
pub async fn library_exists(connection: &mut SqliteConnection, id: i64) -> Result<(), ApiError> {
    sqlx::query_scalar::<_, i64>("SELECT id FROM libraries WHERE id = ?")
        .bind(id)
        .fetch_optional(connection)
        .await?
        .map(|_| ())
        .ok_or(ApiError::NotFound)
}

pub async fn create(database: &SqlitePool, name: &str) -> Result<Library, ApiError> {
    let id = sqlx::query("INSERT INTO libraries (name, created_at) VALUES (?, ?)")
        .bind(name_of(name)?)
        .bind(now())
        .execute(database)
        .await
        .map_err(name_taken)?
        .last_insert_rowid();
    library(database, id).await
}

pub async fn rename(database: &SqlitePool, id: i64, name: &str) -> Result<Library, ApiError> {
    sqlx::query("UPDATE libraries SET name = ? WHERE id = ?")
        .bind(name_of(name)?)
        .bind(id)
        .execute(database)
        .await
        .map_err(name_taken)?;
    library(database, id).await
}

/// Removes a library, except the last one.
pub async fn delete(database: &SqlitePool, id: i64) -> Result<(), ApiError> {
    library(database, id).await?;
    let removed =
        sqlx::query("DELETE FROM libraries WHERE id = ? AND (SELECT COUNT(*) FROM libraries) > 1")
            .bind(id)
            .execute(database)
            .await?;
    if removed.rows_affected() == 0 {
        return Err(ApiError::LastLibrary);
    }
    Ok(())
}

pub async fn folders(database: &SqlitePool, id: i64) -> Result<Vec<String>, ApiError> {
    Ok(
        sqlx::query_scalar("SELECT path FROM folders WHERE library_id = ? ORDER BY path")
            .bind(id)
            .fetch_all(database)
            .await?,
    )
}

/// Follows a folder. The ones inside it are dropped, since it already covers them.
pub async fn add_folder(database: &SqlitePool, id: i64, path: &str) -> Result<(), ApiError> {
    library(database, id).await?;
    let followed = folders(database, id).await?;
    if followed.iter().any(|folder| storage::covers(folder, path)) {
        return Err(ApiError::AlreadyAdded);
    }
    let mut transaction = database.begin().await?;
    for inner in followed
        .iter()
        .filter(|folder| storage::covers(path, folder))
    {
        drop_folder(&mut transaction, id, inner).await?;
    }
    sqlx::query("INSERT INTO folders (library_id, path) VALUES (?, ?)")
        .bind(id)
        .bind(path)
        .execute(&mut *transaction)
        .await?;
    transaction.commit().await?;
    Ok(())
}

async fn drop_folder(
    connection: &mut SqliteConnection,
    id: i64,
    path: &str,
) -> Result<u64, ApiError> {
    Ok(
        sqlx::query("DELETE FROM folders WHERE library_id = ? AND path = ?")
            .bind(id)
            .bind(path)
            .execute(connection)
            .await?
            .rows_affected(),
    )
}

pub async fn remove_folder(database: &SqlitePool, id: i64, path: &str) -> Result<(), ApiError> {
    let mut connection = database.acquire().await?;
    if drop_folder(&mut connection, id, path).await? == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(())
}

/// Adds single files, which the next scan reads.
async fn insert_files(
    connection: &mut SqliteConnection,
    id: i64,
    paths: &[String],
) -> Result<(), ApiError> {
    let added = now();
    for batch in paths.chunks(BATCH) {
        QueryBuilder::<Sqlite>::new(
            "INSERT INTO tracks (library_id, path, title, manual, missing, added_at) ",
        )
        .push_values(batch, |mut row, path| {
            row.push_bind(id)
                .push_bind(path)
                .push_bind(title_of(path))
                .push_bind(true)
                .push_bind(true)
                .push_bind(added);
        })
        .push(" ON CONFLICT (library_id, path) DO NOTHING")
        .build()
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

pub async fn add_files(database: &SqlitePool, id: i64, paths: &[String]) -> Result<(), ApiError> {
    library(database, id).await?;
    let mut transaction = database.begin().await?;
    insert_files(&mut transaction, id, paths).await?;
    transaction.commit().await?;
    Ok(())
}

/// Paths of the files added on their own.
pub async fn manual_files(database: &SqlitePool, id: i64) -> Result<Vec<String>, ApiError> {
    Ok(sqlx::query_scalar(
        "SELECT path FROM tracks WHERE library_id = ? AND manual = 1 ORDER BY path",
    )
    .bind(id)
    .fetch_all(database)
    .await?)
}

/// Brings folders and single files from an export.
pub async fn import(
    database: &SqlitePool,
    id: i64,
    mode: ImportMode,
    imported_folders: &[String],
    files: &[String],
) -> Result<(), ApiError> {
    library(database, id).await?;
    let mut wanted = match mode {
        ImportMode::Merge => folders(database, id).await?,
        ImportMode::Replace => Vec::new(),
    };
    wanted.extend_from_slice(imported_folders);
    // The outer folders come first, so the ones they cover are recognised.
    wanted.sort_unstable();
    let mut outer: Vec<String> = Vec::new();
    for folder in wanted {
        if !outer.iter().any(|kept| storage::covers(kept, &folder)) {
            outer.push(folder);
        }
    }
    let mut transaction = database.begin().await?;
    if mode == ImportMode::Replace {
        sqlx::query("DELETE FROM tracks WHERE library_id = ? AND manual = 1")
            .bind(id)
            .execute(&mut *transaction)
            .await?;
    }
    sqlx::query("DELETE FROM folders WHERE library_id = ?")
        .bind(id)
        .execute(&mut *transaction)
        .await?;
    for folder in &outer {
        sqlx::query("INSERT INTO folders (library_id, path) VALUES (?, ?)")
            .bind(id)
            .bind(folder)
            .execute(&mut *transaction)
            .await?;
    }
    insert_files(&mut transaction, id, files).await?;
    transaction.commit().await?;
    Ok(())
}

pub async fn tracks(database: &SqlitePool, id: i64) -> Result<Vec<Track>, ApiError> {
    library(database, id).await?;
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {TRACK_COLUMNS} FROM tracks WHERE library_id = ? ORDER BY id"
    )))
    .bind(id)
    .fetch_all(database)
    .await?)
}

/// A track with the library it belongs to.
pub async fn track(database: &SqlitePool, id: i64) -> Result<(i64, Track), ApiError> {
    let track = sqlx::query_as::<_, Track>(sqlx::AssertSqlSafe(format!(
        "SELECT {TRACK_COLUMNS} FROM tracks WHERE id = ?"
    )))
    .bind(id)
    .fetch_optional(database)
    .await?
    .ok_or(ApiError::NotFound)?;
    let library = sqlx::query_scalar("SELECT library_id FROM tracks WHERE id = ?")
        .bind(id)
        .fetch_one(database)
        .await?;
    Ok((library, track))
}

pub async fn track_path(database: &SqlitePool, id: i64) -> Result<String, ApiError> {
    sqlx::query_scalar("SELECT path FROM tracks WHERE id = ?")
        .bind(id)
        .fetch_optional(database)
        .await?
        .ok_or(ApiError::NotFound)
}

/// Removes files added on their own. The ones of a followed folder would come back.
pub async fn remove_tracks(database: &SqlitePool, id: i64, ids: &[i64]) -> Result<(), ApiError> {
    let folders = folders(database, id).await?;
    let mut transaction = database.begin().await?;
    for track in ids {
        let path: String =
            sqlx::query_scalar("SELECT path FROM tracks WHERE id = ? AND library_id = ?")
                .bind(track)
                .bind(id)
                .fetch_optional(&mut *transaction)
                .await?
                .ok_or(ApiError::NotFound)?;
        if folders.iter().any(|folder| storage::covers(folder, &path)) {
            return Err(ApiError::Followed);
        }
        sqlx::query("DELETE FROM tracks WHERE id = ?")
            .bind(track)
            .execute(&mut *transaction)
            .await?;
    }
    transaction.commit().await?;
    Ok(())
}

pub async fn known(database: &SqlitePool, id: i64) -> Result<Vec<Known>, ApiError> {
    Ok(sqlx::query_as(
        "SELECT id, path, size, modified, manual, missing FROM tracks WHERE library_id = ?",
    )
    .bind(id)
    .fetch_all(database)
    .await?)
}

/// Stores files just read, new or changed.
pub async fn store_read(
    connection: &mut SqliteConnection,
    id: i64,
    files: Vec<ReadFile>,
) -> Result<(), ApiError> {
    let added = now();
    for file in files {
        let ReadFile { path, stamp, tags } = file;
        sqlx::query(
            "INSERT INTO tracks (library_id, path, title, artist, album, album_artist, year, \
             genre, track_number, disc_number, duration_ms, gain_db, has_cover, size, modified, \
             added_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?) \
             ON CONFLICT (library_id, path) DO UPDATE SET title = excluded.title, \
             artist = excluded.artist, album = excluded.album, \
             album_artist = excluded.album_artist, year = excluded.year, genre = excluded.genre, \
             track_number = excluded.track_number, disc_number = excluded.disc_number, \
             duration_ms = excluded.duration_ms, gain_db = excluded.gain_db, \
             has_cover = excluded.has_cover, size = excluded.size, modified = excluded.modified, \
             missing = 0",
        )
        .bind(id)
        .bind(&path)
        .bind(tags.title.unwrap_or_else(|| title_of(&path)))
        .bind(tags.artist)
        .bind(tags.album)
        .bind(tags.album_artist)
        .bind(tags.year)
        .bind(tags.genre)
        .bind(tags.track_number)
        .bind(tags.disc_number)
        .bind(tags.duration_ms)
        .bind(tags.gain_db)
        .bind(tags.has_cover)
        .bind(stamp.size)
        .bind(stamp.modified)
        .bind(added)
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

/// Marks tracks as reachable or not.
pub async fn mark_missing(
    connection: &mut SqliteConnection,
    ids: &[i64],
    missing: bool,
) -> Result<(), ApiError> {
    for id in ids {
        sqlx::query("UPDATE tracks SET missing = ? WHERE id = ?")
            .bind(missing)
            .bind(id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

pub async fn drop_tracks(connection: &mut SqliteConnection, ids: &[i64]) -> Result<(), ApiError> {
    for id in ids {
        sqlx::query("DELETE FROM tracks WHERE id = ?")
            .bind(id)
            .execute(&mut *connection)
            .await?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../tests/library/store.rs"]
mod tests;
