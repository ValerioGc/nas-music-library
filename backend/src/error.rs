//! Errors of the API. The answer carries a code, which the interface translates, and never a path
//! or a system detail.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use std::{fmt, io};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApiError {
    InvalidName,
    NameTaken,
    LastLibrary,
    NotFound,
    /// The folder or its disk cannot be reached at the moment.
    Unavailable,
    /// The folder is already followed by the library.
    AlreadyAdded,
    /// The track belongs to a followed folder, which would add it back.
    Followed,
    Unsupported,
    ReadOnly,
    /// The file changed while its tags were being written.
    Changed,
    InvalidTags,
    InvalidCover,
    InvalidImport,
    Internal,
}

impl ApiError {
    pub fn code(self) -> &'static str {
        match self {
            Self::InvalidName => "invalid_name",
            Self::NameTaken => "name_taken",
            Self::LastLibrary => "last_library",
            Self::NotFound => "not_found",
            Self::Unavailable => "unavailable",
            Self::AlreadyAdded => "already_added",
            Self::Followed => "followed",
            Self::Unsupported => "unsupported",
            Self::ReadOnly => "read_only",
            Self::Changed => "changed",
            Self::InvalidTags => "invalid_tags",
            Self::InvalidCover => "invalid_cover",
            Self::InvalidImport => "invalid_import",
            Self::Internal => "internal",
        }
    }

    fn status(self) -> StatusCode {
        match self {
            Self::InvalidName | Self::InvalidTags | Self::InvalidCover | Self::InvalidImport => {
                StatusCode::BAD_REQUEST
            }
            Self::NotFound => StatusCode::NOT_FOUND,
            Self::NameTaken
            | Self::LastLibrary
            | Self::AlreadyAdded
            | Self::Followed
            | Self::Changed => StatusCode::CONFLICT,
            Self::Unsupported => StatusCode::UNSUPPORTED_MEDIA_TYPE,
            Self::ReadOnly => StatusCode::FORBIDDEN,
            Self::Unavailable => StatusCode::SERVICE_UNAVAILABLE,
            Self::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    /// Logs the reason, which the answer leaves out.
    pub fn internal(reason: impl fmt::Display) -> Self {
        eprintln!("<3>the request could not be completed: {reason}");
        Self::Internal
    }
}

impl From<sqlx::Error> for ApiError {
    fn from(error: sqlx::Error) -> Self {
        Self::internal(error)
    }
}

impl From<tokio::task::JoinError> for ApiError {
    fn from(error: tokio::task::JoinError) -> Self {
        Self::internal(error)
    }
}

impl From<io::Error> for ApiError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::NotFound => Self::NotFound,
            io::ErrorKind::PermissionDenied | io::ErrorKind::ReadOnlyFilesystem => Self::ReadOnly,
            _ => Self::internal(error),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status(), Json(json!({ "error": self.code() }))).into_response()
    }
}

#[cfg(test)]
#[path = "../tests/error.rs"]
mod tests;
