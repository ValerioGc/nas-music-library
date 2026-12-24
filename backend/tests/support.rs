use crate::{documents, library::store, library::Service, storage::Storage};
use std::{
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::Duration,
};

/// Temporary folder, removed at the end of the test.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "nas-music-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).expect("scratch folder");
        Self(path.canonicalize().expect("scratch path"))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A service on a temporary disk, with one library.
pub struct Fixture {
    pub service: Arc<Service>,
    pub library: i64,
    pub scratch: Scratch,
}

impl Fixture {
    pub async fn new(name: &str) -> Self {
        let scratch = Scratch::new(name);
        let disk = scratch.path().join("disk");
        std::fs::create_dir_all(&disk).expect("disk");
        let database = documents::open(&scratch.path().join("music.sqlite3"))
            .await
            .expect("database");
        let service = Service::new(database, scratch.path().join("covers"), move || {
            Ok(Storage::Root(disk.clone()))
        });
        let library = store::create(&service.database, "Musica")
            .await
            .expect("library")
            .id;
        Self {
            service: Arc::new(service),
            library,
            scratch,
        }
    }

    /// Path on the machine of a logical path.
    pub fn disk(&self, logical: &str) -> PathBuf {
        self.scratch
            .path()
            .join("disk")
            .join(logical.trim_start_matches('/'))
    }

    pub async fn follow(&self, folder: &str) {
        store::add_folder(&self.service.database, self.library, folder)
            .await
            .expect("folder");
    }

    pub async fn scan(&self) {
        Arc::clone(&self.service).scan(self.library).await;
    }

    pub async fn tracks(&self) -> Vec<store::Track> {
        store::tracks(&self.service.database, self.library)
            .await
            .expect("tracks")
    }

    pub async fn titles(&self) -> Vec<String> {
        let mut titles: Vec<String> = self
            .tracks()
            .await
            .into_iter()
            .map(|track| track.title)
            .collect();
        titles.sort();
        titles
    }

    /// Waits for the titles a scan in the background is expected to leave.
    pub async fn wait_for_titles(&self, expected: &[&str]) {
        for _ in 0..400 {
            if self.titles().await == expected {
                return;
            }
            tokio::time::sleep(Duration::from_millis(25)).await;
        }
        assert_eq!(self.titles().await, expected);
    }
}
