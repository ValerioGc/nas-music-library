use super::*;
use crate::test_support::Fixture;

#[tokio::test]
async fn a_library_starts_idle_and_its_changes_are_counted() {
    let fixture = Fixture::new("service").await;
    let service = &fixture.service;
    assert_eq!(service.status(fixture.library), Status::default());
    service.changed(fixture.library);
    service.changed(fixture.library);
    assert_eq!(service.status(fixture.library).revision, 2);
    service.forget(fixture.library);
    assert_eq!(service.status(fixture.library).revision, 0);
}

#[tokio::test]
async fn finds_only_supported_files_that_can_be_reached() {
    let fixture = Fixture::new("audio-file").await;
    crate::audio::fixtures::plain(&fixture.disk("Music/a.mp3"));
    let service = &fixture.service;
    assert_eq!(
        service.audio_file("/Music/a.mp3"),
        Ok(fixture.disk("Music/a.mp3"))
    );
    assert_eq!(
        service.audio_file("/Music/a.txt"),
        Err(ApiError::Unsupported)
    );
    assert_eq!(
        service.audio_file("/Music/b.mp3"),
        Err(ApiError::Unavailable)
    );
}
