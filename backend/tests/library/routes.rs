use super::*;
use crate::{
    audio::fixtures::{plain, png, tagged},
    test_support::Fixture,
};
use serde_json::{json, Value};
use tower::ServiceExt;

struct Reply {
    status: StatusCode,
    headers: axum::http::HeaderMap,
    bytes: Bytes,
}

impl Reply {
    fn json(&self) -> Value {
        serde_json::from_slice(&self.bytes).unwrap_or_default()
    }

    /// Checks the status and gives the error code.
    fn refused(&self, status: u16) -> String {
        assert_eq!(self.status.as_u16(), status);
        self.json()["error"].as_str().unwrap_or_default().to_owned()
    }
}

async fn send_request(fixture: &Fixture, request: Request<Body>) -> Reply {
    let response = router(Arc::clone(&fixture.service))
        .oneshot(request)
        .await
        .unwrap();
    let (parts, body) = response.into_parts();
    Reply {
        status: parts.status,
        headers: parts.headers,
        bytes: axum::body::to_bytes(body, usize::MAX).await.unwrap(),
    }
}

async fn get_at(fixture: &Fixture, uri: &str) -> Reply {
    send_request(fixture, Request::get(uri).body(Body::empty()).unwrap()).await
}

async fn call(fixture: &Fixture, method: &str, uri: &str, body: Value) -> Reply {
    let request = Request::builder()
        .method(method)
        .uri(uri)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(body.to_string()))
        .unwrap();
    send_request(fixture, request).await
}

async fn with_songs(name: &str) -> (Fixture, Vec<i64>) {
    let fixture = Fixture::new(name).await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    tagged(&fixture.disk("Music/two.flac"), "Two");
    fixture.follow("/Music").await;
    fixture.scan().await;
    let ids = fixture
        .tracks()
        .await
        .iter()
        .map(|track| track.id)
        .collect();
    (fixture, ids)
}

#[tokio::test]
async fn manages_the_libraries() {
    let fixture = Fixture::new("routes-libraries").await;
    let created = call(
        &fixture,
        "POST",
        "/api/libraries",
        json!({ "name": "Jazz" }),
    )
    .await;
    assert_eq!(created.status, StatusCode::CREATED);
    let id = created.json()["id"].as_i64().unwrap();
    let uri = format!("/api/libraries/{id}");
    let renamed = call(&fixture, "PUT", &uri, json!({ "name": "Blues" })).await;
    assert_eq!(renamed.json()["name"], "Blues");
    let listed = get_at(&fixture, "/api/libraries").await.json();
    assert_eq!(listed.as_array().unwrap().len(), 2);
    assert_eq!(
        call(&fixture, "DELETE", &uri, json!({})).await.status,
        StatusCode::NO_CONTENT
    );
    let last = format!("/api/libraries/{}", fixture.library);
    let refused = call(&fixture, "DELETE", &last, json!({})).await;
    assert_eq!(refused.refused(409), "last_library");
    assert_eq!(get_at(&fixture, "/api/volumes").await.json(), json!([]));
}

#[tokio::test]
async fn follows_a_folder_and_leaves_it() {
    let fixture = Fixture::new("routes-folders").await;
    tagged(&fixture.disk("Music/one.mp3"), "One");
    let uri = format!("/api/libraries/{}/folders", fixture.library);
    let missing = call(&fixture, "POST", &uri, json!({ "path": "/Missing" })).await;
    assert_eq!(missing.refused(503), "unavailable");
    let climbing = call(&fixture, "POST", &uri, json!({ "path": "/../etc" })).await;
    assert_eq!(climbing.refused(404), "not_found");

    let followed = call(&fixture, "POST", &uri, json!({ "path": "Music/" })).await;
    assert_eq!(followed.json()["folders"], json!(["/Music"]));
    fixture.wait_for_titles(&["One"]).await;
    let left = call(&fixture, "DELETE", &format!("{uri}?path=/Music"), json!({})).await;
    assert_eq!(left.json()["folders"], json!([]));
    fixture.wait_for_titles(&[]).await;
}

#[tokio::test]
async fn adds_and_removes_single_files() {
    let (fixture, ids) = with_songs("routes-files").await;
    tagged(&fixture.disk("alone.mp3"), "Alone");
    let base = format!("/api/libraries/{}", fixture.library);
    let refused = call(
        &fixture,
        "POST",
        &format!("{base}/files"),
        json!({ "paths": ["/alone.mp3", "/notes.txt"] }),
    )
    .await;
    assert_eq!(refused.refused(415), "unsupported");
    let added = call(
        &fixture,
        "POST",
        &format!("{base}/files"),
        json!({ "paths": ["/alone.mp3"] }),
    )
    .await;
    assert_eq!(added.status, StatusCode::ACCEPTED);
    fixture.wait_for_titles(&["Alone", "One", "Two"]).await;

    let tracks = format!("{base}/tracks");
    let followed = call(&fixture, "DELETE", &tracks, json!({ "ids": [ids[0]] })).await;
    assert_eq!(followed.refused(409), "followed");
    let listed = get_at(&fixture, &tracks).await.json();
    let alone = listed
        .as_array()
        .unwrap()
        .iter()
        .find(|track| track["title"] == "Alone")
        .unwrap()["id"]
        .clone();
    let removed = call(&fixture, "DELETE", &tracks, json!({ "ids": [alone] })).await;
    assert_eq!(removed.status, StatusCode::NO_CONTENT);
    assert_eq!(fixture.titles().await, ["One", "Two"]);
}

#[tokio::test]
async fn tells_where_a_scan_is() {
    let (fixture, _) = with_songs("routes-status").await;
    let base = format!("/api/libraries/{}", fixture.library);
    let before = get_at(&fixture, &format!("{base}/status")).await.json();
    assert_eq!(before["done"], 2);
    tagged(&fixture.disk("Music/three.mp3"), "Three");
    let asked = call(&fixture, "POST", &format!("{base}/scan"), json!({})).await;
    assert_eq!(asked.status, StatusCode::ACCEPTED);
    fixture.wait_for_titles(&["One", "Three", "Two"]).await;
    let after = get_at(&fixture, &format!("{base}/status")).await.json();
    assert_ne!(before["revision"], after["revision"]);
    for uri in ["/api/libraries/99/status", "/api/libraries/99/tracks"] {
        assert_eq!(get_at(&fixture, uri).await.refused(404), "not_found");
    }
}

#[tokio::test]
async fn edits_the_tags_in_the_files() {
    let (fixture, ids) = with_songs("routes-tags").await;
    std::fs::remove_file(fixture.disk("Music/two.flac")).unwrap();
    let edited = call(
        &fixture,
        "PUT",
        "/api/tracks/tags",
        json!({ "ids": ids, "changes": { "album": "New", "genre": null } }),
    )
    .await
    .json();
    assert_eq!(edited["updated"][0]["album"], "New");
    assert_eq!(edited["updated"][0]["genre"], Value::Null);
    assert_eq!(edited["updated"][0]["title"], "One");
    assert_eq!(
        edited["failed"],
        json!([{ "id": ids[1], "error": "unavailable" }])
    );
    let stored = tags::read(&fixture.disk("Music/one.mp3")).unwrap();
    assert_eq!(stored.album.as_deref(), Some("New"));

    let revision = fixture.service.status(fixture.library).revision;
    fixture.scan().await;
    let status = fixture.service.status(fixture.library);
    assert_eq!(status.total, 0, "an edited file is not read again");
    assert_eq!(
        status.revision,
        revision + 1,
        "only the removed file changed"
    );

    let nothing = json!({ "ids": [], "changes": { "album": "New" } });
    let empty = call(&fixture, "PUT", "/api/tracks/tags", nothing).await;
    assert_eq!(empty.refused(400), "invalid_tags");
    let invalid = json!({ "ids": [ids[0]], "changes": { "year": 3 } });
    let invalid = call(&fixture, "PUT", "/api/tracks/tags", invalid).await;
    assert_eq!(invalid.refused(400), "invalid_tags");
}

#[tokio::test]
async fn writes_shows_and_removes_a_cover() {
    let (fixture, ids) = with_songs("routes-cover").await;
    let cover = format!("/api/tracks/{}/cover", ids[0]);
    assert_eq!(get_at(&fixture, &cover).await.refused(404), "not_found");
    let uri = format!("/api/tracks/cover?ids={},{}", ids[0], ids[1]);
    let request = Request::put(&uri).body(Body::from(png(20, 20))).unwrap();
    let written = send_request(&fixture, request).await.json();
    assert_eq!(written["updated"].as_array().unwrap().len(), 2);
    assert_eq!(written["updated"][1]["hasCover"], true);

    let shown = get_at(&fixture, &cover).await;
    assert_eq!(shown.headers[header::CONTENT_TYPE], "image/jpeg");
    assert!(shown.headers[header::CACHE_CONTROL]
        .to_str()
        .unwrap()
        .contains("immutable"));
    let small = get_at(&fixture, &format!("{cover}?v=1&size=small")).await;
    assert_eq!(small.status, StatusCode::OK);
    let unknown = get_at(&fixture, &format!("{cover}?size=huge")).await;
    assert_eq!(unknown.status, StatusCode::BAD_REQUEST);

    let request = Request::put(&uri).body(Body::from("text")).unwrap();
    let refused = send_request(&fixture, request).await.json();
    assert_eq!(refused["failed"][0]["error"], "invalid_cover");
    let removed = call(&fixture, "DELETE", &uri, json!({})).await.json();
    assert_eq!(removed["updated"][0]["hasCover"], false);
    let unknown = call(&fixture, "DELETE", "/api/tracks/cover?ids=x", json!({})).await;
    assert_eq!(unknown.refused(404), "not_found");
}

#[tokio::test]
async fn sends_the_part_of_the_audio_the_player_asks_for() {
    let (fixture, ids) = with_songs("routes-audio").await;
    let whole = get_at(&fixture, &format!("/api/tracks/{}/audio", ids[0])).await;
    assert_eq!(whole.status, StatusCode::OK);
    assert_eq!(whole.headers[header::CONTENT_TYPE], "audio/mpeg");
    assert_eq!(whole.headers[header::ACCEPT_RANGES], "bytes");
    let request = Request::get(format!("/api/tracks/{}/audio", ids[0]))
        .header(header::RANGE, "bytes=10-19")
        .body(Body::empty())
        .unwrap();
    let part = send_request(&fixture, request).await;
    assert_eq!(part.status, StatusCode::PARTIAL_CONTENT);
    assert_eq!(part.bytes, whole.bytes.slice(10..20));
    assert_eq!(
        get_at(&fixture, "/api/tracks/99/audio").await.refused(404),
        "not_found"
    );
}

#[tokio::test]
async fn sends_the_tracks_compressed_when_asked() {
    let (fixture, _) = with_songs("routes-gzip").await;
    let uri = format!("/api/libraries/{}/tracks", fixture.library);
    let plain = get_at(&fixture, &uri).await;
    assert_eq!(plain.json().as_array().unwrap().len(), 2);
    let request = Request::get(&uri)
        .header(header::ACCEPT_ENCODING, "gzip")
        .body(Body::empty())
        .unwrap();
    let reply = send_request(&fixture, request).await;
    assert_eq!(reply.headers[header::CONTENT_ENCODING], "gzip");
    assert!(reply.bytes.len() < plain.bytes.len());
}

#[tokio::test]
async fn plays_a_file_that_is_in_no_library() {
    let fixture = Fixture::new("routes-file").await;
    tagged(&fixture.disk("Downloads/My song.mp3"), "Mine");
    tags::write_cover(&fixture.disk("Downloads/My song.mp3"), Some(&png(8, 8))).unwrap();
    plain(&fixture.disk("Downloads/plain.wav"));
    let query = "path=/Downloads/My%20song.mp3";
    let read = get_at(&fixture, &format!("/api/file?{query}")).await.json();
    assert_eq!((&read["id"], &read["title"]), (&json!(0), &json!("Mine")));
    for (uri, kind) in [
        (format!("/api/file/audio?{query}"), "audio/mpeg"),
        (format!("/api/file/cover?{query}"), "image/jpeg"),
        (format!("/api/file/cover?{query}&size=small"), "image/jpeg"),
        (
            "/api/file/audio?path=/Downloads/plain.wav".into(),
            "audio/wav",
        ),
    ] {
        let reply = get_at(&fixture, &uri).await;
        assert_eq!(reply.headers[header::CONTENT_TYPE], kind);
    }
    for (path, status) in [
        ("/music.sqlite3", 415),
        ("/../music.mp3", 404),
        ("/missing.mp3", 503),
    ] {
        let reply = get_at(&fixture, &format!("/api/file?path={path}")).await;
        reply.refused(status);
    }
    let climbing = get_at(&fixture, "/api/file/audio?path=/../music.mp3").await;
    climbing.refused(503);
}

#[tokio::test]
async fn takes_a_library_to_another_one() {
    let (fixture, _) = with_songs("routes-transfer").await;
    tagged(&fixture.disk("alone.mp3"), "Alone");
    store::add_files(
        &fixture.service.database,
        fixture.library,
        &["/alone.mp3".to_owned()],
    )
    .await
    .unwrap();
    let base = format!("/api/libraries/{}", fixture.library);
    let export = get_at(&fixture, &format!("{base}/export")).await.json();
    assert_eq!(export["folders"], json!(["/Music"]));
    assert_eq!(export["files"], json!(["/alone.mp3"]));

    let other = store::create(&fixture.service.database, "Copy")
        .await
        .unwrap()
        .id;
    let uri = format!("/api/libraries/{other}/import?mode=replace");
    let imported = call(&fixture, "POST", &uri, export.clone()).await.json();
    assert_eq!(imported["folders"], json!(["/Music"]));
    assert_eq!(imported["trackCount"], 1);

    let mut foreign = export.clone();
    foreign["app"] = json!("other");
    let mut newer = export.clone();
    newer["version"] = json!(EXPORT_VERSION + 1);
    let mut climbing = export.clone();
    climbing["folders"] = json!(["/../etc"]);
    let mut unsupported = export;
    unsupported["files"] = json!(["/a.txt"]);
    for refused in [foreign, newer, climbing, unsupported, json!("text")] {
        let reply = call(&fixture, "POST", &uri, refused).await;
        assert_eq!(reply.refused(400), "invalid_import");
    }
}
