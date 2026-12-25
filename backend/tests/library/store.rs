use super::*;
use crate::test_support::Fixture;

fn paths(values: &[&str]) -> Vec<String> {
    values.iter().map(|value| (*value).to_owned()).collect()
}

#[tokio::test]
async fn names_a_library_once_whatever_the_case() {
    let fixture = Fixture::new("store-names").await;
    let database = &fixture.service.database;
    let second = create(database, "  Classica ").await.unwrap();
    assert_eq!(second.name, "Classica");
    assert_eq!(create(database, "MUSICA").await, Err(ApiError::NameTaken));
    assert_eq!(
        rename(database, second.id, "musica").await,
        Err(ApiError::NameTaken)
    );
    assert_eq!(
        rename(database, second.id, "classica").await.unwrap().name,
        "classica"
    );
    assert_eq!(rename(database, 99, "Jazz").await, Err(ApiError::NotFound));
    for name in ["", "   ", "a\nb", &"a".repeat(MAX_NAME + 1)] {
        assert_eq!(
            create(database, name).await,
            Err(ApiError::InvalidName),
            "{name:?}"
        );
    }
}

#[tokio::test]
async fn keeps_the_last_library() {
    let fixture = Fixture::new("store-last").await;
    let database = &fixture.service.database;
    assert_eq!(
        delete(database, fixture.library).await,
        Err(ApiError::LastLibrary)
    );
    let second = create(database, "Jazz").await.unwrap();
    add_folder(database, fixture.library, "/Music")
        .await
        .unwrap();
    add_files(database, fixture.library, &paths(&["/a.mp3"]))
        .await
        .unwrap();
    delete(database, fixture.library).await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM tracks")
        .fetch_one(database)
        .await
        .unwrap();
    assert_eq!(left, 0);
    assert_eq!(libraries(database).await.unwrap(), [second]);
    assert_eq!(delete(database, 99).await, Err(ApiError::NotFound));
}

#[tokio::test]
async fn an_outer_folder_takes_the_place_of_the_inner_ones() {
    let fixture = Fixture::new("store-folders").await;
    let (database, id) = (&fixture.service.database, fixture.library);
    add_folder(database, id, "/disk/Music/Rock").await.unwrap();
    add_folder(database, id, "/disk/Music 2").await.unwrap();
    add_folder(database, id, "/disk/Music").await.unwrap();
    assert_eq!(
        folders(database, id).await.unwrap(),
        ["/disk/Music", "/disk/Music 2"]
    );
    assert_eq!(
        add_folder(database, id, "/disk/Music/Jazz").await,
        Err(ApiError::AlreadyAdded)
    );
    remove_folder(database, id, "/disk/Music").await.unwrap();
    assert_eq!(
        remove_folder(database, id, "/disk/Music").await,
        Err(ApiError::NotFound)
    );
}

#[tokio::test]
async fn an_import_adds_to_the_library_or_replaces_it() {
    let fixture = Fixture::new("store-import").await;
    let (database, id) = (&fixture.service.database, fixture.library);
    add_folder(database, id, "/disk/Rock").await.unwrap();
    add_files(database, id, &paths(&["/disk/a.mp3"]))
        .await
        .unwrap();

    import(
        database,
        id,
        ImportMode::Merge,
        &paths(&["/disk/Jazz/Live", "/disk/Jazz"]),
        &paths(&["/disk/a.mp3", "/disk/b.mp3"]),
    )
    .await
    .unwrap();
    assert_eq!(
        folders(database, id).await.unwrap(),
        ["/disk/Jazz", "/disk/Rock"]
    );
    assert_eq!(
        manual_files(database, id).await.unwrap(),
        ["/disk/a.mp3", "/disk/b.mp3"]
    );

    import(
        database,
        id,
        ImportMode::Replace,
        &paths(&["/disk/Pop"]),
        &paths(&["/disk/c.mp3"]),
    )
    .await
    .unwrap();
    assert_eq!(folders(database, id).await.unwrap(), ["/disk/Pop"]);
    assert_eq!(manual_files(database, id).await.unwrap(), ["/disk/c.mp3"]);
}

#[tokio::test]
async fn removes_a_single_file_and_not_one_of_a_followed_folder() {
    let fixture = Fixture::new("store-remove").await;
    let (database, id) = (&fixture.service.database, fixture.library);
    add_files(database, id, &paths(&["/Music/a.mp3", "/b.mp3"]))
        .await
        .unwrap();
    add_folder(database, id, "/Music").await.unwrap();
    let tracks = tracks(database, id).await.unwrap();
    let id_of = |path: &str| tracks.iter().find(|track| track.path == path).unwrap().id;
    let (inside, alone) = (id_of("/Music/a.mp3"), id_of("/b.mp3"));
    assert_eq!(
        remove_tracks(database, id, &[alone, inside]).await,
        Err(ApiError::Followed)
    );
    assert_eq!(track_path(database, alone).await.unwrap(), "/b.mp3");
    remove_tracks(database, id, &[alone]).await.unwrap();
    assert_eq!(track_path(database, alone).await, Err(ApiError::NotFound));
    assert_eq!(
        remove_tracks(database, id, &[alone]).await,
        Err(ApiError::NotFound)
    );
    assert_eq!(track(database, alone).await, Err(ApiError::NotFound));
}

#[tokio::test]
async fn removes_a_file_while_another_request_writes() {
    let fixture = Fixture::new("store-writing").await;
    let (database, id) = (&fixture.service.database, fixture.library);
    add_files(database, id, &paths(&["/a.mp3"])).await.unwrap();
    let track = tracks(database, id).await.unwrap()[0].id;
    let ids = [track];
    let removing = remove_tracks(database, id, &ids);
    assert_eq!(fixture.while_writing(removing).await, Ok(()));
}

#[test]
fn a_track_without_a_title_takes_the_name_of_its_file() {
    let track = Track::standalone(ReadFile {
        path: "/Music/My song.live.mp3".to_owned(),
        stamp: Stamp::default(),
        tags: Tags::default(),
    });
    assert_eq!(track.title, "My song.live");
    assert!(track.manual);
}
