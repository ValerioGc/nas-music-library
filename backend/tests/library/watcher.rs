use super::*;
use crate::{
    audio::fixtures::{plain, tagged},
    test_support::{Fixture, Scratch},
};
use notify::event::{AccessKind, CreateKind, Flag};

fn created(path: &Path) -> Event {
    Event::new(EventKind::Create(CreateKind::Any)).add_path(path.to_owned())
}

#[test]
fn only_audio_files_and_folders_matter() {
    let scratch = Scratch::new("watcher-matters");
    let root = scratch.path();
    std::fs::write(root.join("notes.txt"), "notes").unwrap();
    std::fs::create_dir_all(root.join("Album")).unwrap();
    for (name, expected) in [
        ("song.MP3", true),
        ("Album", true),
        ("removed", true),
        ("notes.txt", false),
        (".nas-music-library-1.mp3", false),
        (".trash/song.mp3", false),
    ] {
        assert_eq!(
            matters(root, &created(&root.join(name))),
            expected,
            "{name}"
        );
    }
    let read = Event::new(EventKind::Access(AccessKind::Any)).add_path(root.join("song.mp3"));
    assert!(!matters(root, &read));
    let overflow = Event::new(EventKind::Other).set_flag(Flag::Rescan);
    assert!(matters(root, &overflow));
}

#[tokio::test(flavor = "multi_thread")]
async fn notices_a_new_file_and_a_new_folder() {
    let fixture = Fixture::new("watcher-run").await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    tagged(&fixture.disk("Jazz/three.mp3"), "Three");
    fixture.follow("/Music").await;
    let watcher = tokio::spawn(run(Arc::clone(&fixture.service)));
    fixture.wait_for_titles(&["One"]).await;

    fixture.follow("/Jazz").await;
    fixture.service.folders_changed.notify_one();
    fixture.service.request_scan(fixture.library);
    fixture.wait_for_titles(&["One", "Three"]).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    plain(&fixture.disk("Jazz/Live/two.wav"));
    fixture.wait_for_titles(&["One", "Three", "two"]).await;
    watcher.abort();
}

#[tokio::test(flavor = "multi_thread")]
async fn notices_a_file_added_before_a_new_folder_is_watched() {
    let fixture = Fixture::new("watcher-late").await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    tagged(&fixture.disk("Jazz/three.mp3"), "Three");
    fixture.follow("/Music").await;
    let watcher = tokio::spawn(run(Arc::clone(&fixture.service)));
    fixture.wait_for_titles(&["One"]).await;

    // The scan asked with the new folder ends before the folder is watched.
    fixture.follow("/Jazz").await;
    fixture.service.request_scan(fixture.library);
    fixture.wait_for_titles(&["One", "Three"]).await;
    plain(&fixture.disk("Jazz/two.wav"));
    fixture.service.folders_changed.notify_one();
    fixture.wait_for_titles(&["One", "Three", "two"]).await;
    watcher.abort();
}

#[tokio::test]
async fn reads_at_intervals_what_it_cannot_watch() {
    let fixture = Fixture::new("watcher-polled").await;
    std::fs::create_dir_all(fixture.disk("Music")).unwrap();
    let (sender, _changes) = mpsc::unbounded_channel();
    let followed = [
        (1, vec!["/Music".to_owned()]),
        (2, vec!["/Missing".to_owned()]),
    ];
    let watching = watch(&fixture.service, &followed, &sender);
    assert_eq!(watching.watchers.len(), 1);
    assert_eq!(watching.polled, HashSet::from([2]));
}

#[tokio::test(start_paused = true)]
async fn waits_for_the_changes_to_settle() {
    let (sender, mut changes) = mpsc::unbounded_channel();
    sender.send(2).unwrap();
    sender.send(2).unwrap();
    assert_eq!(settled(1, &mut changes).await, HashSet::from([1, 2]));
}
