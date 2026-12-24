//! Requests of the interface about libraries, tracks and files.

use super::{
    store::{self, ImportMode, Library, ReadFile, Track},
    Service, Status,
};
use crate::{
    audio::{self, covers::CoverSize, tags, Stamp},
    error::ApiError,
    gzip,
    storage::{self, VolumeName},
};
use axum::{
    body::{Body, Bytes},
    extract::{DefaultBodyLimit, Path, Query, State},
    http::{header, HeaderMap, HeaderValue, Request, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post, put},
    Json, Router,
};
use serde::{Deserialize, Serialize};
use std::{path::PathBuf, sync::Arc};
use tower_http::services::ServeFile;

/// Tracks changed by one request, and paths added or imported by one.
const MAX_TRACKS: usize = 5_000;
const MAX_IMPORTED: usize = 100_000;
const MAX_IMPORT_BYTES: usize = 32 * 1024 * 1024;

const EXPORT_VERSION: u32 = 1;

type Shared = State<Arc<Service>>;
type Answer<T> = Result<Json<T>, ApiError>;

pub fn router(service: Arc<Service>) -> Router {
    Router::new()
        .route("/api/libraries", get(libraries).post(create))
        .route("/api/libraries/{id}", put(rename).delete(delete))
        .route(
            "/api/libraries/{id}/folders",
            post(add_folder).delete(remove_folder),
        )
        .route("/api/libraries/{id}/files", post(add_files))
        .route("/api/libraries/{id}/scan", post(scan))
        .route("/api/libraries/{id}/status", get(status))
        .route(
            "/api/libraries/{id}/tracks",
            get(tracks).delete(remove_tracks),
        )
        .route("/api/libraries/{id}/export", get(export))
        .route(
            "/api/libraries/{id}/import",
            post(import).layer(DefaultBodyLimit::max(MAX_IMPORT_BYTES)),
        )
        .route("/api/tracks/tags", put(write_tags))
        .route(
            "/api/tracks/cover",
            put(write_cover)
                .delete(remove_cover)
                .layer(DefaultBodyLimit::max(tags::MAX_COVER_BYTES)),
        )
        .route("/api/tracks/{id}/audio", get(track_audio))
        .route("/api/tracks/{id}/cover", get(track_cover))
        .route("/api/file", get(file))
        .route("/api/file/audio", get(file_audio))
        .route("/api/file/cover", get(file_cover))
        .route("/api/volumes", get(volumes))
        .with_state(service)
}

/// Work on the disks, kept off the workers of the server.
async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, ApiError> + Send + 'static,
) -> Result<T, ApiError> {
    tokio::task::spawn_blocking(work).await?
}

/// Names of the disks that hold the followed folders, empty when the registry cannot be read.
async fn volumes(State(service): Shared) -> Json<Vec<VolumeName>> {
    let names = blocking(move || {
        Ok(service
            .storage()
            .map(|storage| storage.names())
            .unwrap_or_default())
    });
    Json(names.await.unwrap_or_default())
}

async fn libraries(State(service): Shared) -> Answer<Vec<Library>> {
    store::libraries(&service.database).await.map(Json)
}

#[derive(Deserialize)]
struct Named {
    name: String,
}

async fn create(
    State(service): Shared,
    Json(wanted): Json<Named>,
) -> Result<(StatusCode, Json<Library>), ApiError> {
    let library = store::create(&service.database, &wanted.name).await?;
    Ok((StatusCode::CREATED, Json(library)))
}

async fn rename(
    State(service): Shared,
    Path(id): Path<i64>,
    Json(wanted): Json<Named>,
) -> Answer<Library> {
    store::rename(&service.database, id, &wanted.name)
        .await
        .map(Json)
}

async fn delete(State(service): Shared, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
    store::delete(&service.database, id).await?;
    service.forget(id);
    service.folders_changed.notify_one();
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
struct AtPath {
    path: String,
}

async fn add_folder(
    State(service): Shared,
    Path(id): Path<i64>,
    Json(wanted): Json<AtPath>,
) -> Answer<Library> {
    let path = storage::normalize(&wanted.path).ok_or(ApiError::NotFound)?;
    let (asked, folder) = (Arc::clone(&service), path.clone());
    blocking(move || {
        asked
            .storage()
            .and_then(|storage| storage.folder(&folder))
            .map_err(|_| ApiError::Unavailable)
    })
    .await?;
    store::add_folder(&service.database, id, &path).await?;
    service.folders_changed.notify_one();
    service.request_scan(id);
    store::library(&service.database, id).await.map(Json)
}

async fn remove_folder(
    State(service): Shared,
    Path(id): Path<i64>,
    Query(wanted): Query<AtPath>,
) -> Answer<Library> {
    store::remove_folder(&service.database, id, &wanted.path).await?;
    service.folders_changed.notify_one();
    service.request_scan(id);
    store::library(&service.database, id).await.map(Json)
}

#[derive(Deserialize)]
struct Paths {
    paths: Vec<String>,
}

/// Logical paths of supported files, refused as a whole when one is not valid.
fn audio_paths(paths: &[String], limit: usize) -> Option<Vec<String>> {
    if paths.len() > limit {
        return None;
    }
    paths
        .iter()
        .map(|path| {
            storage::normalize(path).filter(|path| audio::is_supported(std::path::Path::new(path)))
        })
        .collect()
}

async fn add_files(
    State(service): Shared,
    Path(id): Path<i64>,
    Json(wanted): Json<Paths>,
) -> Result<StatusCode, ApiError> {
    let paths = audio_paths(&wanted.paths, MAX_TRACKS).ok_or(ApiError::Unsupported)?;
    store::add_files(&service.database, id, &paths).await?;
    service.request_scan(id);
    Ok(StatusCode::ACCEPTED)
}

async fn scan(State(service): Shared, Path(id): Path<i64>) -> Result<StatusCode, ApiError> {
    store::library(&service.database, id).await?;
    service.request_scan(id);
    Ok(StatusCode::ACCEPTED)
}

async fn status(State(service): Shared, Path(id): Path<i64>) -> Answer<Status> {
    store::library(&service.database, id).await?;
    Ok(Json(service.status(id)))
}

async fn tracks(
    State(service): Shared,
    Path(id): Path<i64>,
    headers: HeaderMap,
) -> Result<Response, ApiError> {
    let tracks = store::tracks(&service.database, id).await?;
    blocking(move || gzip::json(&tracks, &headers)).await
}

#[derive(Deserialize)]
struct Ids {
    ids: Vec<i64>,
}

async fn remove_tracks(
    State(service): Shared,
    Path(id): Path<i64>,
    Json(wanted): Json<Ids>,
) -> Result<StatusCode, ApiError> {
    store::remove_tracks(&service.database, id, &wanted.ids).await?;
    service.changed(id);
    Ok(StatusCode::NO_CONTENT)
}

/// Folders and single files of a library. The tags stay in the files, which an import reads again.
#[derive(Debug, Serialize, Deserialize)]
struct Export {
    app: String,
    version: u32,
    name: String,
    folders: Vec<String>,
    files: Vec<String>,
}

async fn export(State(service): Shared, Path(id): Path<i64>) -> Answer<Export> {
    let library = store::library(&service.database, id).await?;
    Ok(Json(Export {
        app: crate::ID.to_owned(),
        version: EXPORT_VERSION,
        name: library.name,
        folders: library.folders,
        files: store::manual_files(&service.database, id).await?,
    }))
}

#[derive(Deserialize)]
struct ImportOptions {
    mode: ImportMode,
}

async fn import(
    State(service): Shared,
    Path(id): Path<i64>,
    Query(options): Query<ImportOptions>,
    body: Bytes,
) -> Answer<Library> {
    let export: Export = serde_json::from_slice(&body).map_err(|_| ApiError::InvalidImport)?;
    if export.app != crate::ID
        || export.version > EXPORT_VERSION
        || export.folders.len() > MAX_TRACKS
    {
        return Err(ApiError::InvalidImport);
    }
    let folders = export
        .folders
        .iter()
        .map(|folder| storage::normalize(folder))
        .collect::<Option<Vec<_>>>()
        .ok_or(ApiError::InvalidImport)?;
    let files = audio_paths(&export.files, MAX_IMPORTED).ok_or(ApiError::InvalidImport)?;
    store::import(&service.database, id, options.mode, &folders, &files).await?;
    service.folders_changed.notify_one();
    service.request_scan(id);
    store::library(&service.database, id).await.map(Json)
}

#[derive(Deserialize)]
struct TagEdit {
    ids: Vec<i64>,
    changes: tags::TagChanges,
}

#[derive(Debug, Serialize)]
struct Refused {
    id: i64,
    error: &'static str,
}

/// Outcome of an edit, track by track.
#[derive(Debug, Serialize)]
struct Edited {
    updated: Vec<Track>,
    failed: Vec<Refused>,
}

/// Applies `edit` to the file of each track, and stores the tags read back from it.
async fn edit_tracks(
    service: &Arc<Service>,
    ids: &[i64],
    edit: impl Fn(&std::path::Path) -> Result<(), ApiError> + Clone + Send + 'static,
) -> Answer<Edited> {
    if ids.is_empty() || ids.len() > MAX_TRACKS {
        return Err(ApiError::InvalidTags);
    }
    let _turn = service.editing.lock().await;
    let mut edited = Edited {
        updated: Vec::new(),
        failed: Vec::new(),
    };
    for id in ids {
        match edit_track(service, *id, edit.clone()).await {
            Ok(track) => edited.updated.push(track),
            Err(error) => edited.failed.push(Refused {
                id: *id,
                error: error.code(),
            }),
        }
    }
    Ok(Json(edited))
}

async fn edit_track(
    service: &Arc<Service>,
    id: i64,
    edit: impl Fn(&std::path::Path) -> Result<(), ApiError> + Send + 'static,
) -> Result<Track, ApiError> {
    let (library, track) = store::track(&service.database, id).await?;
    let files = Arc::clone(service);
    let read = blocking(move || {
        let path = files.audio_file(&track.path)?;
        edit(&path)?;
        read_file(&path, track.path)
    })
    .await?;
    let mut connection = service.database.acquire().await?;
    store::store_read(&mut connection, library, vec![read]).await?;
    drop(connection);
    service.changed(library);
    Ok(store::track(&service.database, id).await?.1)
}

fn read_file(path: &std::path::Path, logical: String) -> Result<ReadFile, ApiError> {
    Ok(ReadFile {
        path: logical,
        stamp: Stamp::read(path)?,
        tags: tags::read(path)?,
    })
}

async fn write_tags(State(service): Shared, Json(wanted): Json<TagEdit>) -> Answer<Edited> {
    wanted.changes.validate()?;
    let changes = wanted.changes;
    edit_tracks(&service, &wanted.ids, move |path| {
        tags::write(path, &changes)
    })
    .await
}

/// Tracks named in the address, since the body is the picture itself.
#[derive(Deserialize)]
struct CoverOf {
    ids: String,
}

impl CoverOf {
    fn ids(&self) -> Result<Vec<i64>, ApiError> {
        self.ids
            .split(',')
            .map(|id| id.parse().map_err(|_| ApiError::NotFound))
            .collect()
    }
}

async fn write_cover(
    State(service): Shared,
    Query(wanted): Query<CoverOf>,
    body: Bytes,
) -> Answer<Edited> {
    edit_tracks(&service, &wanted.ids()?, move |path| {
        tags::write_cover(path, Some(&body))
    })
    .await
}

async fn remove_cover(State(service): Shared, Query(wanted): Query<CoverOf>) -> Answer<Edited> {
    edit_tracks(&service, &wanted.ids()?, |path| {
        tags::write_cover(path, None)
    })
    .await
}

/// Sends a file, or the part of it the player asks for.
async fn send(
    path: PathBuf,
    kind: &'static str,
    cache: &'static str,
    request: Request<Body>,
) -> Result<Response, ApiError> {
    let mut response = ServeFile::new(path)
        .try_call(request)
        .await
        .map_err(ApiError::internal)?
        .into_response();
    if response.status().is_success() {
        let headers = response.headers_mut();
        headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(kind));
        headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
        headers.insert(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        );
    }
    Ok(response)
}

async fn audio_response(
    service: Arc<Service>,
    logical: String,
    request: Request<Body>,
) -> Result<Response, ApiError> {
    let path = blocking(move || service.audio_file(&logical)).await?;
    let kind = audio::content_type(&path).ok_or(ApiError::Unsupported)?;
    send(path, kind, "no-cache", request).await
}

/// How a cover is shown.
#[derive(Deserialize)]
struct Shown {
    #[serde(default)]
    size: CoverSize,
}

/// The address of a cover names the date of its file, so the browser can keep it.
async fn cover_response(
    service: Arc<Service>,
    logical: String,
    size: CoverSize,
    request: Request<Body>,
) -> Result<Response, ApiError> {
    let _worker = service
        .cover_workers
        .acquire()
        .await
        .map_err(ApiError::internal)?;
    let covers = Arc::clone(&service);
    let cover = blocking(move || covers.covers.of(&covers.audio_file(&logical)?, size))
        .await?
        .ok_or(ApiError::NotFound)?;
    send(
        cover,
        "image/jpeg",
        "private, max-age=31536000, immutable",
        request,
    )
    .await
}

async fn track_audio(
    State(service): Shared,
    Path(id): Path<i64>,
    request: Request<Body>,
) -> Result<Response, ApiError> {
    let path = store::track_path(&service.database, id).await?;
    audio_response(service, path, request).await
}

async fn track_cover(
    State(service): Shared,
    Path(id): Path<i64>,
    Query(shown): Query<Shown>,
    request: Request<Body>,
) -> Result<Response, ApiError> {
    let path = store::track_path(&service.database, id).await?;
    cover_response(service, path, shown.size, request).await
}

/// A file opened from File Manager, played without entering a library.
async fn file(State(service): Shared, Query(wanted): Query<AtPath>) -> Answer<Track> {
    let logical = storage::normalize(&wanted.path).ok_or(ApiError::NotFound)?;
    blocking(move || {
        let path = service.audio_file(&logical)?;
        read_file(&path, logical).map(|read| Json(Track::standalone(read)))
    })
    .await
}

async fn file_audio(
    State(service): Shared,
    Query(wanted): Query<AtPath>,
    request: Request<Body>,
) -> Result<Response, ApiError> {
    audio_response(service, wanted.path, request).await
}

async fn file_cover(
    State(service): Shared,
    Query(wanted): Query<AtPath>,
    Query(shown): Query<Shown>,
    request: Request<Body>,
) -> Result<Response, ApiError> {
    cover_response(service, wanted.path, shown.size, request).await
}

#[cfg(test)]
#[path = "../../tests/library/routes.rs"]
mod tests;
