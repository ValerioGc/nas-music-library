use super::*;
use crate::{
    audio::fixtures::{plain, png, tagged},
    test_support::Scratch,
};
use std::{fs::FileTimes, os::unix::fs::PermissionsExt};

const EXTENSIONS: [&str; 5] = ["mp3", "flac", "m4a", "ogg", "wav"];

fn changes(value: serde_json::Value) -> TagChanges {
    serde_json::from_value(value).unwrap()
}

fn names(folder: &Path) -> Vec<String> {
    fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn writes_and_reads_the_tags_of_every_format() {
    let scratch = Scratch::new("tags-formats");
    for extension in EXTENSIONS {
        let path = scratch.path().join(format!("song.{extension}"));
        tagged(&path, "Title");
        let tags = read(&path).unwrap();
        assert_eq!(tags.title.as_deref(), Some("Title"), "{extension}");
        assert_eq!(tags.artist.as_deref(), Some("Artist"), "{extension}");
        assert_eq!(tags.album.as_deref(), Some("Album"), "{extension}");
        assert_eq!(tags.genre.as_deref(), Some("Rock"), "{extension}");
        assert_eq!(tags.year, Some(1999), "{extension}");
        assert!(!tags.has_cover, "{extension}");
    }
    assert_eq!(names(scratch.path()).len(), EXTENSIONS.len());
}

#[test]
fn an_edit_changes_only_the_fields_it_names() {
    let scratch = Scratch::new("tags-partial");
    for extension in EXTENSIONS {
        let path = scratch.path().join(format!("song.{extension}"));
        tagged(&path, "Title");
        let edit = changes(serde_json::json!({ "artist": "  Other ", "year": null, "genre": "" }));
        write(&path, &edit).unwrap();
        write(&path, &edit).unwrap();
        let tags = read(&path).unwrap();
        assert_eq!(tags.title.as_deref(), Some("Title"), "{extension}");
        assert_eq!(tags.artist.as_deref(), Some("Other"), "{extension}");
        assert_eq!(tags.year, None, "{extension}");
        assert_eq!(tags.genre, None, "{extension}");
    }
}

#[test]
fn replaces_and_removes_the_cover_without_touching_the_tags() {
    let scratch = Scratch::new("tags-cover");
    for extension in EXTENSIONS {
        let path = scratch.path().join(format!("song.{extension}"));
        tagged(&path, "Title");
        for side in [4, 8] {
            let cover = png(side, side);
            write_cover(&path, Some(&cover)).unwrap();
            assert_eq!(picture(&path).unwrap(), Some(cover), "{extension}");
        }
        assert!(read(&path).unwrap().has_cover, "{extension}");
        write_cover(&path, None).unwrap();
        let tags = read(&path).unwrap();
        assert!(!tags.has_cover, "{extension}");
        assert_eq!(tags.title.as_deref(), Some("Title"), "{extension}");
    }
}

#[test]
fn keeps_the_audio_and_the_permissions() {
    let scratch = Scratch::new("tags-audio");
    let path = scratch.path().join("song.wav");
    plain(&path);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o640)).unwrap();
    let before = read(&path).unwrap().duration_ms;
    write(&path, &changes(serde_json::json!({ "title": "New" }))).unwrap();
    assert_eq!(read(&path).unwrap().duration_ms, before);
    assert_eq!(before, 500);
    let mode = fs::metadata(&path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
}

#[test]
fn refuses_what_is_not_a_cover() {
    let scratch = Scratch::new("tags-bad-cover");
    let path = scratch.path().join("song.mp3");
    tagged(&path, "Title");
    let before = fs::read(&path).unwrap();
    let too_large = vec![0; MAX_COVER_BYTES + 1];
    let truncated = png(8, 8)[..12].to_vec();
    for bytes in [b"text".to_vec(), too_large, truncated, png(5000, 4000)] {
        assert_eq!(
            write_cover(&path, Some(&bytes)),
            Err(ApiError::InvalidCover)
        );
    }
    assert_eq!(fs::read(&path).unwrap(), before);
}

#[test]
fn refuses_the_values_a_tag_cannot_hold() {
    for refused in [
        serde_json::json!({}),
        serde_json::json!({ "title": "  " }),
        serde_json::json!({ "artist": "a".repeat(513) }),
        serde_json::json!({ "album": "a\u{0}b" }),
        serde_json::json!({ "year": 999 }),
        serde_json::json!({ "year": 10_000 }),
    ] {
        assert_eq!(
            changes(refused.clone()).validate(),
            Err(ApiError::InvalidTags),
            "{refused}"
        );
    }
    assert!(serde_json::from_str::<TagChanges>(r#"{"path":"/x"}"#).is_err());
    assert!(changes(serde_json::json!({ "genre": null }))
        .validate()
        .is_ok());
}

#[test]
fn a_file_that_cannot_be_read_or_written_is_left_as_it_is() {
    let scratch = Scratch::new("tags-broken");
    let edit = changes(serde_json::json!({ "title": "New" }));
    let broken = scratch.path().join("broken.flac");
    fs::write(&broken, "not audio").unwrap();
    assert_eq!(read(&broken), Err(ApiError::Unsupported));
    assert_eq!(write(&broken, &edit), Err(ApiError::Unsupported));
    assert_eq!(fs::read(&broken).unwrap(), b"not audio");
    assert_eq!(
        read(&scratch.path().join("notes.txt")),
        Err(ApiError::Unsupported)
    );
    assert_eq!(
        write(&scratch.path().join("missing.mp3"), &edit),
        Err(ApiError::NotFound)
    );
    assert_eq!(names(scratch.path()), ["broken.flac"]);
}

#[test]
fn a_file_changed_during_the_edit_is_not_replaced() {
    let scratch = Scratch::new("tags-changed");
    let path = scratch.path().join("song.mp3");
    tagged(&path, "Title");
    let outcome = edit(&path, |tag| {
        fs::write(&path, "written by another program").unwrap();
        tag.set_title("Lost".to_owned());
    });
    assert_eq!(outcome, Err(ApiError::Changed));
    assert_eq!(fs::read(&path).unwrap(), b"written by another program");
    assert_eq!(names(scratch.path()), ["song.mp3"]);
}

#[test]
fn reads_the_correction_of_the_volume() {
    for (value, expected) in [
        ("-7.35 dB", Some(-7.35)),
        ("+2.1DB", Some(2.1)),
        ("3", Some(3.0)),
        ("900 dB", None),
        ("NaN", None),
        ("loud", None),
        ("é", None),
        ("", None),
    ] {
        assert_eq!(gain(value), expected, "{value}");
    }
}

#[test]
fn removes_only_the_copies_left_behind() {
    let scratch = Scratch::new("tags-abandoned");
    let old = scratch.path().join(format!("{STAGING_PREFIX}1.mp3"));
    let recent = scratch.path().join(format!("{STAGING_PREFIX}2.mp3"));
    let other = scratch.path().join(".other.mp3");
    let past = SystemTime::now() - STAGING_MAX_AGE * 2;
    for path in [&old, &recent, &other] {
        fs::write(path, "copy").unwrap();
    }
    for path in [&old, &other] {
        let file = File::options().write(true).open(path).unwrap();
        file.set_times(FileTimes::new().set_modified(past)).unwrap();
    }
    for path in [&old, &recent, &other] {
        remove_abandoned(path);
    }
    assert!(!old.exists());
    assert!(recent.exists());
    assert!(other.exists());
}

#[test]
fn a_wav_declares_its_size_after_every_edit() {
    let scratch = Scratch::new("tags-riff");
    let path = scratch.path().join("song.wav");
    tagged(&path, "Title");
    for (album, side) in [("A much longer name of an album", 64), ("Short", 2)] {
        write(&path, &changes(serde_json::json!({ "album": album }))).unwrap();
        write_cover(&path, Some(&png(side, side))).unwrap();
        let bytes = fs::read(&path).unwrap();
        let declared = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
        assert_eq!(declared as usize, bytes.len() - 8, "{album}");
        assert_eq!(read(&path).unwrap().duration_ms, 500);
    }
}

#[test]
fn a_copy_that_lost_its_audio_does_not_replace_the_original() {
    let scratch = Scratch::new("tags-lost");
    let path = scratch.path().join("song.wav");
    plain(&path);
    let long = open(&path).unwrap().properties().duration();
    assert!(same_audio(long, long + Duration::from_millis(400)));
    assert!(!same_audio(long * 10, long));
}
