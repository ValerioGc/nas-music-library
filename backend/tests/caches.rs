use super::*;
use crate::{
    audio::{
        covers::CoverSize,
        fixtures::{png, tagged},
        tags,
    },
    test_support::Fixture,
};
use axum::{body::Body, http::Request};
use tower::ServiceExt;

async fn call(fixture: &Fixture, method: &str, uri: &str) -> (StatusCode, serde_json::Value) {
    let response = router(Arc::clone(&fixture.service))
        .oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), 1 << 16)
        .await
        .unwrap();
    (status, serde_json::from_slice(&bytes).unwrap_or_default())
}

#[tokio::test]
async fn the_launcher_reads_and_empties_the_covers() {
    let fixture = Fixture::new("caches").await;
    let song = fixture.disk("one.mp3");
    tagged(&song, "One");
    tags::write_cover(&song, Some(&png(8, 8))).unwrap();
    fixture.service.covers.of(&song, CoverSize::Large).unwrap();

    let (status, listed) = call(&fixture, "GET", "/internal/cache").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["caches"][0]["id"], COVERS);
    assert_eq!(listed["caches"][0]["items"], 1);
    assert_eq!(
        call(&fixture, "DELETE", "/internal/cache/other").await.0,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        call(&fixture, "DELETE", "/internal/cache/covers").await.0,
        StatusCode::NO_CONTENT
    );
    assert_eq!(fixture.service.covers.usage(), (0, 0));
}
