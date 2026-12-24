use super::*;

#[tokio::test]
async fn answers_with_a_code_and_never_with_the_reason() {
    let error = ApiError::from(io::Error::other("/srv/storage/secret"));
    assert_eq!(error, ApiError::Internal);
    let response = error.into_response();
    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body = axum::body::to_bytes(response.into_body(), 1024)
        .await
        .unwrap();
    assert_eq!(&body[..], br#"{"error":"internal"}"#);
}

#[test]
fn tells_what_the_system_refused() {
    for (kind, error) in [
        (io::ErrorKind::NotFound, ApiError::NotFound),
        (io::ErrorKind::PermissionDenied, ApiError::ReadOnly),
        (io::ErrorKind::ReadOnlyFilesystem, ApiError::ReadOnly),
    ] {
        assert_eq!(ApiError::from(io::Error::from(kind)), error);
    }
    assert_eq!(ApiError::from(sqlx::Error::PoolClosed), ApiError::Internal);
}

#[test]
fn every_error_has_its_status() {
    for (error, code, status) in [
        (ApiError::InvalidName, "invalid_name", 400),
        (ApiError::InvalidTags, "invalid_tags", 400),
        (ApiError::InvalidCover, "invalid_cover", 400),
        (ApiError::InvalidImport, "invalid_import", 400),
        (ApiError::ReadOnly, "read_only", 403),
        (ApiError::NotFound, "not_found", 404),
        (ApiError::NameTaken, "name_taken", 409),
        (ApiError::LastLibrary, "last_library", 409),
        (ApiError::AlreadyAdded, "already_added", 409),
        (ApiError::Followed, "followed", 409),
        (ApiError::Changed, "changed", 409),
        (ApiError::Unsupported, "unsupported", 415),
        (ApiError::Internal, "internal", 500),
        (ApiError::Unavailable, "unavailable", 503),
    ] {
        assert_eq!(error.code(), code);
        assert_eq!(error.status().as_u16(), status, "{code}");
    }
}
