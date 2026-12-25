use super::*;
use crate::{
    audio::fixtures::{plain, tagged},
    test_support::Fixture,
};
use std::os::unix::fs::symlink;

#[tokio::test]
async fn follows_what_happens_to_the_files_of_a_folder() {
    let fixture = Fixture::new("scan-follow").await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    tagged(&fixture.disk("Music/Album/two.flac"), "Two");
    plain(&fixture.disk("Music/three.wav"));
    fs::write(fixture.disk("Music/broken.ogg"), "broken").unwrap();
    fs::write(fixture.disk("Music/notes.txt"), "notes").unwrap();
    plain(&fixture.disk("Music/.hidden/four.mp3"));
    symlink(
        fixture.disk("Music/one.mp3"),
        fixture.disk("Music/link.mp3"),
    )
    .unwrap();
    fixture.follow("/Music").await;
    fixture.scan().await;
    assert_eq!(fixture.titles().await, ["One", "Two", "broken", "three"]);
    let status = fixture.service.status(fixture.library);
    assert_eq!((status.done, status.total), (4, 4));
    assert!(!status.scanning && status.offline.is_empty());

    fixture.scan().await;
    let unchanged = fixture.service.status(fixture.library);
    assert_eq!((unchanged.total, unchanged.revision), (0, status.revision));

    fs::remove_file(fixture.disk("Music/three.wav")).unwrap();
    fs::remove_file(fixture.disk("Music/broken.ogg")).unwrap();
    tagged(&fixture.disk("Music/one.mp3"), "One again");
    let identity = |tracks: Vec<store::Track>| {
        tracks
            .into_iter()
            .find(|track| track.path == "/Music/one.mp3")
            .map(|track| (track.id, track.added_at))
    };
    let before = identity(fixture.tracks().await);
    fixture.scan().await;
    assert_eq!(fixture.titles().await, ["One again", "Two"]);
    assert_eq!(identity(fixture.tracks().await), before);
}

#[tokio::test]
async fn keeps_the_tracks_of_a_folder_that_cannot_be_reached() {
    let fixture = Fixture::new("scan-offline").await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    fixture.follow("/Music").await;
    fixture.scan().await;

    fs::rename(fixture.disk("Music"), fixture.disk("Away")).unwrap();
    fixture.scan().await;
    assert!(fixture.tracks().await[0].missing);
    let status = fixture.service.status(fixture.library);
    assert_eq!(status.offline, ["/Music"]);
    fixture.scan().await;
    assert_eq!(
        fixture.service.status(fixture.library).revision,
        status.revision
    );

    fs::rename(fixture.disk("Away"), fixture.disk("Music")).unwrap();
    fixture.scan().await;
    assert!(!fixture.tracks().await[0].missing);
    assert!(fixture.service.status(fixture.library).offline.is_empty());
}

#[tokio::test]
async fn keeps_a_single_file_until_it_is_removed_by_hand() {
    let fixture = Fixture::new("scan-single").await;
    tagged(&fixture.disk("one.mp3"), "One");
    store::add_files(
        &fixture.service.database,
        fixture.library,
        &["/one.mp3".to_owned()],
    )
    .await
    .unwrap();
    assert!(fixture.tracks().await[0].missing);
    fixture.scan().await;
    let track = &fixture.tracks().await[0];
    assert_eq!((track.title.as_str(), track.missing), ("One", false));
    assert!(track.manual);

    fs::remove_file(fixture.disk("one.mp3")).unwrap();
    fixture.scan().await;
    assert!(fixture.tracks().await[0].missing);
}

#[tokio::test]
async fn a_folder_no_longer_followed_takes_its_tracks_away() {
    let fixture = Fixture::new("scan-unfollow").await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    fixture.follow("/Music").await;
    fixture.scan().await;
    store::remove_folder(&fixture.service.database, fixture.library, "/Music")
        .await
        .unwrap();
    fixture.scan().await;
    assert!(fixture.tracks().await.is_empty());
}

#[tokio::test]
async fn gives_up_when_the_application_ends_or_the_library_is_gone() {
    let fixture = Fixture::new("scan-stop").await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    fixture.follow("/Music").await;
    Arc::clone(&fixture.service).scan(99).await;
    fixture.service.stop();
    fixture.scan().await;
    assert!(fixture.tracks().await.is_empty());
}

#[tokio::test]
async fn a_waiting_scan_is_not_queued_twice() {
    let fixture = Fixture::new("scan-queue").await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    fixture.follow("/Music").await;
    let turn = fixture.service.scanning.lock().await;
    fixture.service.request_scan(fixture.library);
    fixture.service.request_scan(fixture.library);
    assert!(fixture.service.status(fixture.library).scanning);
    drop(turn);
    fixture.wait_for_titles(&["One"]).await;
}

#[tokio::test]
async fn stores_the_tracks_while_another_request_writes() {
    let fixture = Fixture::new("scan-writing").await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    fixture.follow("/Music").await;
    fixture.while_writing(fixture.scan()).await;
    assert_eq!(fixture.titles().await, ["One"]);
}

#[test]
fn without_the_disks_every_folder_is_out_of_reach() {
    let folders = ["/Music".to_owned()];
    let listing = survey(&Err("no disks".to_owned()), &folders, &[], &|| false);
    assert_eq!(listing.offline, folders);
    assert!(listing.found.is_empty());
}
