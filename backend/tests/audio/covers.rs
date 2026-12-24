use super::*;
use crate::{
    audio::fixtures::{png, tagged},
    test_support::Scratch,
};

fn song(scratch: &Scratch, cover: Option<&[u8]>) -> PathBuf {
    let path = scratch.path().join("song.mp3");
    tagged(&path, "Title");
    if cover.is_some() {
        tags::write_cover(&path, cover).unwrap();
    }
    path
}

fn covers(scratch: &Scratch) -> Covers {
    Covers::new(scratch.path().join("covers"))
}

#[test]
fn reduces_a_cover_and_keeps_it() {
    let scratch = Scratch::new("covers-reduce");
    let path = song(&scratch, Some(&png(1600, 800)));
    let covers = covers(&scratch);
    let first = covers.of(&path, CoverSize::Large).unwrap().unwrap();
    assert_eq!(image::image_dimensions(&first).unwrap(), (640, 320));
    fs::write(&first, "kept").unwrap();
    let second = covers.of(&path, CoverSize::Large).unwrap().unwrap();
    assert_eq!(fs::read(second).unwrap(), b"kept");
}

#[test]
fn keeps_each_size_apart() {
    let scratch = Scratch::new("covers-sizes");
    let path = song(&scratch, Some(&png(800, 400)));
    let covers = covers(&scratch);
    for (size, shown) in [
        (CoverSize::Small, (160, 80)),
        (CoverSize::Large, (640, 320)),
        (CoverSize::Small, (160, 80)),
    ] {
        let cover = covers.of(&path, size).unwrap().unwrap();
        assert_eq!(image::image_dimensions(cover).unwrap(), shown);
    }
    assert_eq!(covers.usage().1, 2);
}

#[test]
fn does_not_decode_a_picture_too_large_for_the_memory() {
    // The largest picture the interface accepts still fits.
    const { assert!(MAX_DECODER_BYTES >= tags::MAX_COVER_PIXELS * 4) };
    assert_eq!(reduce(&png(6000, 6000), 160), None);
}

#[test]
fn a_small_cover_is_not_enlarged() {
    let scratch = Scratch::new("covers-small");
    let path = song(&scratch, Some(&png(10, 10)));
    let cover = covers(&scratch)
        .of(&path, CoverSize::Large)
        .unwrap()
        .unwrap();
    assert_eq!(image::image_dimensions(cover).unwrap(), (10, 10));
}

#[test]
fn a_new_cover_replaces_the_one_kept() {
    let scratch = Scratch::new("covers-changed");
    let path = song(&scratch, Some(&png(10, 10)));
    let covers = covers(&scratch);
    let first = covers.of(&path, CoverSize::Large).unwrap().unwrap();
    tags::write_cover(&path, Some(&png(20, 20))).unwrap();
    let second = covers.of(&path, CoverSize::Large).unwrap().unwrap();
    assert_ne!(first, second);
    assert_eq!(image::image_dimensions(second).unwrap(), (20, 20));
}

#[test]
fn remembers_a_file_without_a_cover() {
    let scratch = Scratch::new("covers-none");
    let path = song(&scratch, None);
    let covers = covers(&scratch);
    assert_eq!(covers.of(&path, CoverSize::Large).unwrap(), None);
    assert_eq!(covers.of(&path, CoverSize::Large).unwrap(), None);
    assert_eq!(covers.usage(), (0, 1));
    assert_eq!(
        covers.of(&scratch.path().join("missing.mp3"), CoverSize::Large),
        Err(ApiError::NotFound)
    );
    assert_eq!(reduce(b"not a picture", 640), None);
    assert_eq!(reduce(&vec![0; MAX_SOURCE_BYTES + 1], 640), None);
}

#[test]
fn removes_the_covers_shown_longest_ago_first() {
    let scratch = Scratch::new("covers-limit");
    let covers = covers(&scratch);
    for (index, name) in ["old", "middle", "new"].iter().enumerate() {
        let entry = covers.folder.join(format!("{name}.jpg"));
        covers.store(&entry, &[1; 10]).unwrap();
        let date = SystemTime::now() - Duration::from_secs(7200 * (3 - index as u64));
        let file = File::options().write(true).open(&entry).unwrap();
        file.set_times(FileTimes::new().set_modified(date)).unwrap();
    }
    renew(&covers.folder.join("old.jpg"));
    covers.reduce_to(30, 10);
    assert_eq!(covers.usage(), (30, 3));
    covers.reduce_to(29, 20);
    assert_eq!(covers.usage(), (20, 2));
    assert!(!covers.folder.join("middle.jpg").exists());
    covers.clear().unwrap();
    assert_eq!(covers.usage(), (0, 0));
}

#[test]
fn an_empty_cache_has_nothing_to_clear() {
    let scratch = Scratch::new("covers-empty");
    let covers = covers(&scratch);
    assert_eq!(covers.usage(), (0, 0));
    assert!(covers.clear().is_ok());
}
