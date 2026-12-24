use super::*;
use crate::test_support::Scratch;
use std::os::unix::fs::symlink;

#[test]
fn reads_the_registry_of_the_disks() {
    let volumes = parse_registry("a\tMusica\t/srv/a\n\nb\tRete\t/srv/b\tnetwork\n").unwrap();
    assert_eq!(volumes.len(), 2);
    assert!(!volumes[0].network);
    assert!(volumes[1].network);
    for broken in ["a\tb", "a\t\t/srv/a", "a\tb\tc\td\te"] {
        assert!(parse_registry(broken).is_err(), "{broken}");
    }
}

#[test]
fn normalizes_a_logical_path_and_refuses_one_that_climbs_or_hides() {
    assert_eq!(normalize("disk//Music/").as_deref(), Some("/disk/Music"));
    assert_eq!(
        normalize("/disk/...Baby One More Time.mp3").as_deref(),
        Some("/disk/...Baby One More Time.mp3")
    );
    assert_eq!(normalize("/").as_deref(), Some("/"));
    for refused in ["/disk/../etc", "/disk/.hidden/a.mp3", "/disk/./a", "/a\0b"] {
        assert_eq!(normalize(refused), None, "{refused}");
    }
    assert_eq!(normalize(&"a/".repeat(3000)), None);
}

#[test]
fn a_folder_covers_what_it_holds_and_not_a_similar_name() {
    assert!(covers("/disk/Music", "/disk/Music"));
    assert!(covers("/disk/Music", "/disk/Music/a.mp3"));
    assert!(covers("/", "/disk"));
    assert!(!covers("/disk/Music", "/disk/Music 2/a.mp3"));
}

#[test]
fn resolves_inside_the_folder_and_refuses_a_link_that_leaves_it() {
    let scratch = Scratch::new("storage");
    let root = scratch.path().join("root");
    fs::create_dir_all(root.join("Music")).unwrap();
    fs::write(root.join("Music/a.mp3"), "a").unwrap();
    fs::write(scratch.path().join("secret.mp3"), "s").unwrap();
    symlink(
        scratch.path().join("secret.mp3"),
        root.join("Music/link.mp3"),
    )
    .unwrap();
    let storage = Storage::Root(root.clone());

    assert_eq!(
        storage.file("/Music/a.mp3").unwrap(),
        root.join("Music/a.mp3")
    );
    assert!(storage.folder("/Music").is_ok());
    assert!(storage.folder("/Music/a.mp3").is_err());
    assert!(storage.file("/Music").is_err());
    assert!(storage
        .file("/Music/link.mp3")
        .unwrap_err()
        .contains("outside"));
    assert!(storage.file("/Music/missing.mp3").is_err());
    assert!(storage.names().is_empty());
}

#[test]
fn a_disk_must_be_known_and_mounted() {
    let scratch = Scratch::new("volumes");
    let volume = |id: &str, path: &Path| Volume {
        id: id.to_owned(),
        name: "Musica".to_owned(),
        path: path.to_owned(),
        network: true,
    };
    let storage = Storage::Volumes(vec![
        volume("proc", Path::new("/proc")),
        volume("unplugged", scratch.path()),
        volume("gone", &scratch.path().join("gone")),
    ]);
    // `/proc` is a mount point on every Linux machine.
    let resolved = storage.folder("/proc/sys").unwrap();
    assert!(resolved.network);
    assert!(storage
        .resolve("/unplugged")
        .unwrap_err()
        .contains("mounted"));
    assert!(storage.resolve("/gone").unwrap_err().contains("readable"));
    assert!(storage
        .resolve("/other/a")
        .unwrap_err()
        .contains("connected"));
    assert!(storage.resolve("/").is_err());
    assert_eq!(storage.names()[0].id, "proc");
}

#[test]
fn takes_the_disks_from_the_registry_then_from_the_folder() {
    let scratch = Scratch::new("configured");
    let registry = scratch.path().join("registry");
    fs::write(&registry, "a\tMusica\t/srv/a\n").unwrap();
    let registry = registry.to_string_lossy().into_owned();
    let from_registry =
        Storage::configured(&|name| (name == "NAS_STORAGE_REGISTRY").then(|| registry.clone()));
    assert!(matches!(from_registry, Ok(Storage::Volumes(volumes)) if volumes.len() == 1));
    let unreadable =
        Storage::configured(&|name| (name == "NAS_STORAGE_REGISTRY").then(|| "/missing".into()));
    assert!(unreadable.is_err());
    let root = Storage::configured(&|name| (name == "NAS_STORAGE_ROOT").then(|| "/data".into()));
    assert!(matches!(root, Ok(Storage::Root(path)) if path == Path::new("/data")));
    assert!(matches!(
        Storage::configured(&|_| None),
        Ok(Storage::Root(path)) if path.ends_with("data/storage")
    ));
}

#[test]
fn decodes_the_names_of_the_mount_points() {
    assert_eq!(unescape("/srv/My\\040Disk\\134x"), "/srv/My Disk\\x");
}
