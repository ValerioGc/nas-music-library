use super::*;
use axum::body::to_bytes;
use flate2::read::GzDecoder;
use std::io::Read;

/// The encoding and the body of the answer to a browser that accepts `encodings`.
async fn answer(value: &impl Serialize, encodings: Option<&str>) -> (bool, Vec<u8>) {
    let mut headers = HeaderMap::new();
    if let Some(encodings) = encodings {
        headers.insert(header::ACCEPT_ENCODING, encodings.parse().unwrap());
    }
    let response = json(value, &headers).unwrap();
    assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
    assert_eq!(response.headers()[header::VARY], "accept-encoding");
    let gzip = response
        .headers()
        .get(header::CONTENT_ENCODING)
        .is_some_and(|encoding| encoding == "gzip");
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (gzip, body.to_vec())
}

#[tokio::test]
async fn compresses_for_a_browser_that_takes_it() {
    let names = vec!["Città elettrica"; 10_000];
    let plain = serde_json::to_vec(&names).unwrap();
    for encodings in ["gzip", "deflate, GZIP;q=0.5, br"] {
        let (gzip, body) = answer(&names, Some(encodings)).await;
        assert!(gzip, "{encodings}");
        assert!(body.len() < plain.len() / 5);
        let mut read = Vec::new();
        GzDecoder::new(&body[..]).read_to_end(&mut read).unwrap();
        assert_eq!(read, plain);
    }
}

#[tokio::test]
async fn sends_plain_text_to_any_other() {
    for encodings in [
        None,
        Some("br"),
        Some("gzip;q=0"),
        Some("gzip;q=high"),
        Some("identity"),
    ] {
        let (gzip, body) = answer(&["One"], encodings).await;
        assert!(!gzip, "{encodings:?}");
        assert_eq!(body, br#"["One"]"#);
    }
}
