//! Resolves logical paths, `/<disk id>/Music`, on the disks of the launcher registry
//! `NAS_STORAGE_REGISTRY`. A disk must be mounted, because the empty folder of a disconnected disk
//! would look like a library whose files were all deleted.

use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Volume {
    pub id: String,
    /// Disk name as shown in File Manager.
    pub name: String,
    pub path: PathBuf,
    /// Share of another machine, whose changes are not announced by the kernel.
    pub network: bool,
}

#[derive(Debug, Clone)]
pub enum Storage {
    /// Data disks of the NAS, which must be mounted.
    Volumes(Vec<Volume>),
    /// Single folder standing in for the disks in development.
    Root(PathBuf),
}

/// Disk as the page names it, the first segment of a logical path and its name.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct VolumeName {
    pub id: String,
    pub name: String,
}

/// File or folder on the machine, and whether it is on a network disk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub path: PathBuf,
    pub network: bool,
}

pub fn parse_registry(content: &str) -> Result<Vec<Volume>, String> {
    let mut volumes = Vec::new();
    for line in content.lines().filter(|line| !line.trim().is_empty()) {
        let fields: Vec<&str> = line.split('\t').collect();
        if !matches!(fields.len(), 3 | 4) || fields.iter().any(|field| field.is_empty()) {
            return Err("the registry of the disks is not readable".to_owned());
        }
        volumes.push(Volume {
            id: fields[0].to_owned(),
            name: fields[1].to_owned(),
            path: PathBuf::from(fields[2]),
            network: fields.get(3) == Some(&"network"),
        });
    }
    Ok(volumes)
}

/// Tells a hidden name. One that starts with an ellipsis, like the title of a song, is not hidden.
pub fn is_hidden(name: &str) -> bool {
    name.starts_with('.') && !name.starts_with("..")
}

/// Logical path with one leading slash and no empty segment, `None` when it climbs or hides.
pub fn normalize(logical: &str) -> Option<String> {
    let segments: Vec<&str> = logical
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if logical.len() > 4096
        || logical.contains('\0')
        || segments
            .iter()
            .any(|segment| *segment == ".." || is_hidden(segment))
    {
        return None;
    }
    Some(format!("/{}", segments.join("/")))
}

/// Tells whether the logical path `inner` is `outer` or lies inside it.
pub fn covers(outer: &str, inner: &str) -> bool {
    outer == "/"
        || inner
            .strip_prefix(outer)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

impl Storage {
    /// Disks granted by the launcher, or the development folder.
    pub fn from_env() -> Result<Self, String> {
        Self::configured(&|name| std::env::var(name).ok().filter(|value| !value.is_empty()))
    }

    fn configured(setting: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        if let Some(registry) = setting("NAS_STORAGE_REGISTRY") {
            let content = fs::read_to_string(&registry)
                .map_err(|error| format!("the registry of the disks is not readable: {error}"))?;
            return parse_registry(&content).map(Self::Volumes);
        }
        if let Some(root) = setting("NAS_STORAGE_ROOT") {
            return Ok(Self::Root(PathBuf::from(root)));
        }
        if cfg!(debug_assertions) {
            return Ok(Self::Root(
                PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("data/storage"),
            ));
        }
        Err("the data disks are not available to this application".to_owned())
    }

    /// Resolves a logical path on its disk, following links, and refuses one that leads outside it.
    pub fn resolve(&self, logical: &str) -> Result<Resolved, String> {
        let logical = normalize(logical).ok_or("the path is not valid")?;
        let mut segments = logical.split('/').filter(|segment| !segment.is_empty());
        let (volume, network) = match self {
            Self::Volumes(volumes) => {
                let id = segments.next().ok_or("the path names no disk")?;
                let volume = volumes
                    .iter()
                    .find(|volume| volume.id == id)
                    .ok_or("the disk is not connected")?;
                (volume.path.as_path(), volume.network)
            }
            Self::Root(root) => (root.as_path(), false),
        };
        let volume = volume
            .canonicalize()
            .map_err(|error| format!("the disk is not readable: {error}"))?;
        if matches!(self, Self::Volumes(_)) && !is_mounted(&volume) {
            return Err("the disk is not mounted".to_owned());
        }
        let path = segments
            .fold(volume.clone(), |path, segment| path.join(segment))
            .canonicalize()
            .map_err(|error| format!("the path is not reachable: {error}"))?;
        if !path.starts_with(&volume) {
            return Err("the path is outside its disk".to_owned());
        }
        Ok(Resolved { path, network })
    }

    /// Folder at a logical path.
    pub fn folder(&self, logical: &str) -> Result<Resolved, String> {
        self.resolve(logical).and_then(|found| {
            if found.path.is_dir() {
                Ok(found)
            } else {
                Err("the path is not a folder".to_owned())
            }
        })
    }

    /// Regular file at a logical path.
    pub fn file(&self, logical: &str) -> Result<PathBuf, String> {
        self.resolve(logical).and_then(|found| {
            if found.path.is_file() {
                Ok(found.path)
            } else {
                Err("the path is not a file".to_owned())
            }
        })
    }

    /// Disk names the page shows instead of ids, empty without a registry.
    pub fn names(&self) -> Vec<VolumeName> {
        match self {
            Self::Volumes(volumes) => volumes
                .iter()
                .map(|volume| VolumeName {
                    id: volume.id.clone(),
                    name: volume.name.clone(),
                })
                .collect(),
            Self::Root(_) => Vec::new(),
        }
    }
}

/// Tells whether a folder is a mount point, since a disconnected disk leaves an empty folder
/// behind.
pub fn is_mounted(path: &Path) -> bool {
    let Ok(mounts) = fs::read_to_string("/proc/self/mountinfo") else {
        return false;
    };
    mounts.lines().any(|line| {
        line.split_whitespace()
            .nth(4)
            .is_some_and(|mount| Path::new(&unescape(mount)) == path)
    })
}

/// Decodes a mountinfo path, where space, tab, newline and backslash are octal escaped.
fn unescape(field: &str) -> String {
    field
        .replace("\\040", " ")
        .replace("\\011", "\t")
        .replace("\\012", "\n")
        .replace("\\134", "\\")
}

#[cfg(test)]
#[path = "../tests/storage.rs"]
mod tests;
