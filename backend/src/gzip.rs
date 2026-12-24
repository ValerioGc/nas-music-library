//! JSON answers sent compressed to a browser that takes them. The tracks of a large library are
//! several megabytes of repeated names, which shrink to about a fifth.

use crate::error::ApiError;
use axum::{
    http::{header, HeaderMap, HeaderValue},
    response::{IntoResponse, Response},
};
use flate2::{write::GzEncoder, Compression};
use serde::Serialize;
use std::io::{BufWriter, Write};

/// Whether the browser takes a gzip answer. A weight of zero refuses it.
fn accepted(headers: &HeaderMap) -> bool {
    headers
        .get_all(header::ACCEPT_ENCODING)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|item| {
            let (coding, weight) = item.split_once(';').unwrap_or((item, "q=1"));
            coding.trim().eq_ignore_ascii_case("gzip")
                && weight
                    .trim()
                    .strip_prefix("q=")
                    .and_then(|weight| weight.parse::<f32>().ok())
                    .is_some_and(|weight| weight > 0.0)
        })
}

/// Writes the JSON straight into the encoder, so that the plain text is never held in memory. The
/// fastest level already saves most of the size.
fn compressed(value: &impl Serialize) -> Result<Vec<u8>, ApiError> {
    let mut encoder = BufWriter::new(GzEncoder::new(Vec::new(), Compression::fast()));
    serde_json::to_writer(&mut encoder, value).map_err(ApiError::internal)?;
    encoder.flush()?;
    let encoder = encoder.into_inner().map_err(ApiError::internal)?;
    Ok(encoder.finish()?)
}

/// `value` as JSON, compressed when `headers`, those of the request, allow it. A long one keeps the
/// processor busy, so it belongs on a blocking thread.
pub fn json(value: &impl Serialize, headers: &HeaderMap) -> Result<Response, ApiError> {
    let gzip = accepted(headers);
    let bytes = if gzip {
        compressed(value)?
    } else {
        serde_json::to_vec(value).map_err(ApiError::internal)?
    };
    let mut response = (
        [
            (header::CONTENT_TYPE, "application/json"),
            (header::VARY, "accept-encoding"),
        ],
        bytes,
    )
        .into_response();
    if gzip {
        response
            .headers_mut()
            .insert(header::CONTENT_ENCODING, HeaderValue::from_static("gzip"));
    }
    Ok(response)
}

#[cfg(test)]
#[path = "../tests/gzip.rs"]
mod tests;
