//! Music libraries. `store` keeps them in the database, `scan` brings them in line with the files,
//! `watcher` notices the changes and `routes` answers the interface.

pub mod routes;
pub mod scan;
pub mod store;
pub mod watcher;

use crate::{audio::covers::Covers, error::ApiError, storage::Storage};
use sqlx::SqlitePool;
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        Arc, Mutex, MutexGuard, PoisonError,
    },
};
use tokio::sync::{Notify, Semaphore};

/// Covers extracted at once. Each one holds a decoded picture in memory.
const COVER_WORKERS: usize = 2;

/// Where a library is with its files, as the interface follows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub scanning: bool,
    pub done: usize,
    pub total: usize,
    /// Changes whenever the tracks do, so the interface reads them again only then.
    pub revision: u64,
    /// Followed folders that cannot be reached at the moment.
    pub offline: Vec<String>,
}

#[derive(Default)]
struct Progress {
    status: Status,
    /// A scan is waiting for its turn, so another request adds nothing.
    queued: bool,
    done: Arc<AtomicUsize>,
}

pub struct Service {
    pub database: SqlitePool,
    pub covers: Covers,
    pub cover_workers: Semaphore,
    /// One edit of the files at a time.
    pub editing: tokio::sync::Mutex<()>,
    /// Wakes the watcher when the followed folders change.
    pub folders_changed: Notify,
    storage: Box<dyn Fn() -> Result<Storage, String> + Send + Sync>,
    scanning: tokio::sync::Mutex<()>,
    progress: Mutex<HashMap<i64, Progress>>,
    stopping: AtomicBool,
}

impl Service {
    /// `storage` is asked at each use, since disks come and go while the application runs.
    pub fn new(
        database: SqlitePool,
        covers: PathBuf,
        storage: impl Fn() -> Result<Storage, String> + Send + Sync + 'static,
    ) -> Self {
        Self {
            database,
            covers: Covers::new(covers),
            cover_workers: Semaphore::new(COVER_WORKERS),
            editing: tokio::sync::Mutex::new(()),
            folders_changed: Notify::new(),
            storage: Box::new(storage),
            scanning: tokio::sync::Mutex::new(()),
            progress: Mutex::default(),
            stopping: AtomicBool::new(false),
        }
    }

    pub fn storage(&self) -> Result<Storage, String> {
        (self.storage)()
    }

    /// Supported audio file at a logical path. Reads the disks, so it belongs on a blocking thread.
    pub fn audio_file(&self, logical: &str) -> Result<PathBuf, ApiError> {
        if !crate::audio::is_supported(Path::new(logical)) {
            return Err(ApiError::Unsupported);
        }
        self.storage()
            .and_then(|storage| storage.file(logical))
            .map_err(|_| ApiError::Unavailable)
    }

    /// Makes the scans give up, so that the process can end.
    pub fn stop(&self) {
        self.stopping.store(true, Ordering::Relaxed);
    }

    pub fn is_stopping(&self) -> bool {
        self.stopping.load(Ordering::Relaxed)
    }

    fn progress(&self) -> MutexGuard<'_, HashMap<i64, Progress>> {
        self.progress.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn status(&self, library: i64) -> Status {
        let mut progress = self.progress();
        let progress = progress.entry(library).or_default();
        let mut status = progress.status.clone();
        status.scanning |= progress.queued;
        status.done = progress.done.load(Ordering::Relaxed);
        status
    }

    /// Tells the interface that the tracks of a library changed.
    pub fn changed(&self, library: i64) {
        self.progress().entry(library).or_default().status.revision += 1;
    }

    fn forget(&self, library: i64) {
        self.progress().remove(&library);
    }
}

#[cfg(test)]
#[path = "../../tests/library/mod.rs"]
mod tests;
