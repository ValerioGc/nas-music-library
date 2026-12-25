//! Scans a library when its folders change. Network disks announce nothing, so their folders are
//! read again at intervals, like those that cannot be reached or watched.

use super::{store, Service};
use crate::{audio, storage};
use notify::{Event, EventKind, RecursiveMode, Watcher};
use std::{collections::HashSet, path::Path, sync::Arc, time::Duration};
use tokio::{
    sync::mpsc,
    time::{timeout_at, Instant},
};

/// Quiet time after a change before the scan, and the longest wait while changes keep coming.
const SETTLE: Duration = Duration::from_secs(3);
const LONGEST: Duration = Duration::from_secs(60);

/// Interval between two reads of the folders that are not watched.
const POLL: Duration = Duration::from_secs(10 * 60);

/// A path without an audio extension may still be a folder, so only regular files of other kinds
/// are left out.
fn matters(root: &Path, event: &Event) -> bool {
    if matches!(event.kind, EventKind::Access(_)) {
        return false;
    }
    event.need_rescan()
        || event.paths.iter().any(|path| {
            let hidden = path.strip_prefix(root).is_ok_and(|relative| {
                relative
                    .iter()
                    .any(|part| storage::is_hidden(&part.to_string_lossy()))
            });
            !hidden && (audio::is_supported(path) || !path.is_file())
        })
}

/// Watches of the followed folders, and the libraries to read at intervals instead.
#[derive(Default)]
struct Watching {
    watchers: Vec<notify::RecommendedWatcher>,
    polled: HashSet<i64>,
}

/// Watches the folders of every library, reporting the library that changed.
fn watch(
    service: &Service,
    followed: &[(i64, Vec<String>)],
    changes: &mpsc::UnboundedSender<i64>,
) -> Watching {
    let mut watching = Watching::default();
    let Ok(storage) = service.storage() else {
        watching.polled = followed.iter().map(|(library, _)| *library).collect();
        return watching;
    };
    for (library, folders) in followed {
        for folder in folders {
            let watcher = storage
                .folder(folder)
                .ok()
                .filter(|resolved| !resolved.network)
                .and_then(|resolved| {
                    let (library, root) = (*library, resolved.path.clone());
                    let changes = changes.clone();
                    let mut watcher =
                        notify::recommended_watcher(move |event: notify::Result<Event>| {
                            if event.map_or(true, |event| matters(&root, &event)) {
                                let _ = changes.send(library);
                            }
                        })
                        .ok()?;
                    watcher
                        .watch(&resolved.path, RecursiveMode::Recursive)
                        .map_err(|error| eprintln!("<4>a folder is not watched: {error}"))
                        .ok()?;
                    Some(watcher)
                });
            match watcher {
                Some(watcher) => watching.watchers.push(watcher),
                None => {
                    watching.polled.insert(*library);
                }
            }
        }
    }
    watching
}

/// Waits for the changes to settle, and tells which libraries they touch.
async fn settled(first: i64, changes: &mut mpsc::UnboundedReceiver<i64>) -> HashSet<i64> {
    let mut libraries = HashSet::from([first]);
    let deadline = Instant::now() + LONGEST;
    while let Ok(Some(library)) =
        timeout_at((Instant::now() + SETTLE).min(deadline), changes.recv()).await
    {
        libraries.insert(library);
    }
    libraries
}

/// Follows the folders until the application ends, after a first scan of every library.
pub async fn run(service: Arc<Service>) {
    // Both outlive a new choice of the folders, so that a change made meanwhile is not lost.
    let (sender, mut changes) = mpsc::unbounded_channel();
    let mut watching = Watching::default();
    let mut known = Vec::new();
    loop {
        // Asked before the folders are read, so that a change made meanwhile is not lost.
        let folders_changed = service.folders_changed.notified();
        let followed: Vec<(i64, Vec<String>)> = store::libraries(&service.database)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|library| (library.id, library.folders))
            .collect();
        let (watched, sender) = (Arc::clone(&service), sender.clone());
        let Ok((renewed, followed)) =
            tokio::task::spawn_blocking(move || (watch(&watched, &followed, &sender), followed))
                .await
        else {
            return;
        };
        drop(std::mem::replace(&mut watching, renewed));
        // A scan made before the folders were watched may have missed a change.
        for library in followed.iter().filter(|library| !known.contains(*library)) {
            service.request_scan(library.0);
        }
        known = followed;
        tokio::pin!(folders_changed);
        loop {
            tokio::select! {
                () = &mut folders_changed => break,
                () = tokio::time::sleep(POLL), if !watching.polled.is_empty() => {
                    for library in &watching.polled {
                        service.request_scan(*library);
                    }
                    // A disk may be back, and its folders can be watched again.
                    break;
                }
                Some(first) = changes.recv() => {
                    for library in settled(first, &mut changes).await {
                        service.request_scan(library);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "../../tests/library/watcher.rs"]
mod tests;
