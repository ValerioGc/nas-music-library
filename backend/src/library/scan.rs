//! Brings a library in line with its files. Only new and changed files are read, told by their size
//! and date. A folder that cannot be reached keeps its tracks, marked as missing.

use super::{
    store::{self, Known, ReadFile},
    Service,
};
use crate::{
    audio::{self, tags, Stamp},
    error::ApiError,
    storage::{self, Storage},
};
use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc, Mutex, PoisonError,
    },
};

/// Depth at which a folder stops being read.
const MAX_DEPTH: usize = 32;

/// Files read at once. More would only make the disk of the NAS seek.
const READERS: usize = 4;

/// A file found on the disks, not read yet.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Found {
    logical: String,
    path: PathBuf,
    stamp: Stamp,
}

/// What is on the disks for a library.
#[derive(Debug, Default)]
struct Listing {
    found: HashMap<String, Found>,
    /// Followed folders that could not be read.
    offline: Vec<String>,
}

/// What a scan has to do to the stored tracks.
#[derive(Debug, Default)]
struct Plan {
    read: Vec<Found>,
    back: Vec<i64>,
    missing: Vec<i64>,
    gone: Vec<i64>,
}

/// Collects the audio files under `folder`, skipping links and hidden names. An error means that
/// the listing is not complete.
fn list(
    folder: &Path,
    logical: &str,
    depth: usize,
    stopping: &dyn Fn() -> bool,
    found: &mut HashMap<String, Found>,
) -> std::io::Result<()> {
    for entry in fs::read_dir(folder)? {
        if stopping() {
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let path = entry.path();
        if storage::is_hidden(name) {
            tags::remove_abandoned(&path);
            continue;
        }
        let logical = format!("{}/{name}", logical.trim_end_matches('/'));
        let kind = entry.file_type()?;
        if kind.is_dir() {
            if depth < MAX_DEPTH {
                match list(&path, &logical, depth + 1, stopping, found) {
                    // A folder closed to the application, or removed during the scan.
                    Err(error)
                        if matches!(
                            error.kind(),
                            std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::NotFound
                        ) => {}
                    listed => listed?,
                }
            }
        } else if kind.is_file() && audio::is_supported(&path) {
            if let Ok(metadata) = entry.metadata() {
                let stamp = Stamp::of(&metadata);
                found.insert(
                    logical.clone(),
                    Found {
                        logical,
                        path,
                        stamp,
                    },
                );
            }
        }
    }
    Ok(())
}

/// Reads the followed folders and the files added on their own.
fn survey(
    storage: &Result<Storage, String>,
    folders: &[String],
    known: &[Known],
    stopping: &dyn Fn() -> bool,
) -> Listing {
    let mut listing = Listing::default();
    let Ok(storage) = storage else {
        listing.offline = folders.to_vec();
        return listing;
    };
    for folder in folders {
        let mut found = HashMap::new();
        let listed = storage
            .folder(folder)
            .is_ok_and(|resolved| list(&resolved.path, folder, 0, stopping, &mut found).is_ok());
        if listed {
            listing.found.extend(found);
        } else {
            listing.offline.push(folder.clone());
        }
    }
    let alone = known.iter().filter(|track| {
        track.manual
            && !folders
                .iter()
                .any(|folder| storage::covers(folder, &track.path))
    });
    for track in alone {
        let Ok(path) = storage.file(&track.path) else {
            continue;
        };
        if let Ok(stamp) = Stamp::read(&path) {
            listing.found.insert(
                track.path.clone(),
                Found {
                    logical: track.path.clone(),
                    path,
                    stamp,
                },
            );
        }
    }
    listing
}

/// Compares what is stored with what is on the disks.
fn plan(folders: &[String], known: &[Known], mut listing: Listing) -> Plan {
    let mut plan = Plan::default();
    let under =
        |folders: &[String], path: &str| folders.iter().any(|folder| storage::covers(folder, path));
    for track in known {
        if let Some(found) = listing.found.remove(&track.path) {
            if found.stamp != track.stamp() {
                plan.read.push(found);
            } else if track.missing {
                plan.back.push(track.id);
            }
        } else if under(&listing.offline, &track.path)
            || (track.manual && !under(folders, &track.path))
        {
            if !track.missing {
                plan.missing.push(track.id);
            }
        } else {
            plan.gone.push(track.id);
        }
    }
    plan.read.extend(listing.found.into_values());
    plan
}

/// Reads the tags of the files on a few threads. A file whose tags cannot be read is kept with its
/// name as title, since the browser may still play it.
fn read_all(
    files: &[Found],
    done: &AtomicUsize,
    stopping: &(dyn Fn() -> bool + Sync),
) -> Vec<ReadFile> {
    let next = AtomicUsize::new(0);
    let read = Mutex::new(Vec::with_capacity(files.len()));
    std::thread::scope(|scope| {
        for _ in 0..READERS.min(files.len()) {
            scope.spawn(|| {
                while let Some(file) = files.get(next.fetch_add(1, Ordering::Relaxed)) {
                    if stopping() {
                        break;
                    }
                    let tags = tags::read(&file.path).unwrap_or_default();
                    read.lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .push(ReadFile {
                            path: file.logical.clone(),
                            stamp: file.stamp,
                            tags,
                        });
                    done.fetch_add(1, Ordering::Relaxed);
                }
            });
        }
    });
    let mut read = read.into_inner().unwrap_or_else(PoisonError::into_inner);
    // The readers end in any order, and the tracks are listed as they are stored.
    read.sort_unstable_by(|left: &ReadFile, right| left.path.cmp(&right.path));
    read
}

/// Files stored together, so that a long first scan shows its tracks as it goes.
const STORE_EVERY: usize = 500;

impl Service {
    /// Queues a scan of a library, unless one is already waiting.
    pub fn request_scan(self: &Arc<Self>, library: i64) {
        {
            let mut progress = self.progress();
            let progress = progress.entry(library).or_default();
            if progress.queued {
                return;
            }
            progress.queued = true;
        }
        let service = Arc::clone(self);
        tokio::spawn(async move { service.scan(library).await });
    }

    /// Scans a library when its turn comes.
    pub async fn scan(self: Arc<Self>, library: i64) {
        let _turn = self.scanning.lock().await;
        let done = Arc::new(AtomicUsize::new(0));
        {
            let mut progress = self.progress();
            let progress = progress.entry(library).or_default();
            progress.queued = false;
            progress.done = Arc::clone(&done);
            progress.status.scanning = true;
            progress.status.total = 0;
        }
        if let Err(error) = self.bring_in_line(library, &done).await {
            if error != ApiError::NotFound {
                eprintln!("<4>the scan of a library did not end: {}", error.code());
            }
        }
        if let Some(progress) = self.progress().get_mut(&library) {
            progress.status.scanning = false;
        }
    }

    async fn bring_in_line(
        self: &Arc<Self>,
        library: i64,
        done: &Arc<AtomicUsize>,
    ) -> Result<(), ApiError> {
        store::library(&self.database, library).await?;
        let folders = store::folders(&self.database, library).await?;
        let known = store::known(&self.database, library).await?;
        let service = Arc::clone(self);
        let (plan, offline) = tokio::task::spawn_blocking(move || {
            let listing = survey(&service.storage(), &folders, &known, &|| {
                service.is_stopping()
            });
            let offline = listing.offline.clone();
            (plan(&folders, &known, listing), offline)
        })
        .await?;
        if self.is_stopping() {
            return Ok(());
        }
        {
            let mut progress = self.progress();
            let progress = progress.entry(library).or_default();
            progress.status.total = plan.read.len();
            progress.status.offline = offline;
        }

        let settled = !(plan.back.is_empty() && plan.missing.is_empty() && plan.gone.is_empty());
        if settled {
            let mut transaction = self.database.begin().await?;
            store::mark_missing(&mut transaction, &plan.back, false).await?;
            store::mark_missing(&mut transaction, &plan.missing, true).await?;
            store::drop_tracks(&mut transaction, &plan.gone).await?;
            transaction.commit().await?;
            self.changed(library);
        }

        let mut files = plan.read;
        files.sort_unstable_by(|left, right| left.logical.cmp(&right.logical));
        for batch in files.chunks(STORE_EVERY) {
            let batch = batch.to_vec();
            let done = Arc::clone(done);
            let service = Arc::clone(self);
            let read = tokio::task::spawn_blocking(move || {
                read_all(&batch, &done, &|| service.is_stopping())
            })
            .await?;
            let mut transaction = self.database.begin().await?;
            // The library may have been removed while its files were read.
            store::library_exists(&mut transaction, library).await?;
            store::store_read(&mut transaction, library, read).await?;
            transaction.commit().await?;
            self.changed(library);
            if self.is_stopping() {
                break;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "../../tests/library/scan.rs"]
mod tests;
