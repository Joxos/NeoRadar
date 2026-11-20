//! Shared provider helpers: errors, URL building and statistic conversion.
//!
//! These helpers keep WG and Vortex behavior consistent, especially the
//! distinction between `Unavailable` (no data) and `Known(0.0)`.

use serde::de::DeserializeOwned;
use serde_json::Value;
use thiserror::Error;

use neoradar_application::AppError;
use neoradar_domain::StatValue;

use crate::http::TransportError;

/// Each provider keeps four participant requests in flight. The transport's
/// rate limiter still spaces the actual HTTP calls.
pub(crate) const FETCH_CONCURRENCY: usize = 4;

/// Errors from a remote statistics source.
#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("transport failed: {0}")]
    Transport(#[from] TransportError),
    #[error("API rejected the request: {0}")]
    Api(String),
    #[error("response could not be decoded: {0}")]
    Decode(String),
    #[error("URL could not be built: {0}")]
    Url(String),
}

impl From<ProviderError> for AppError {
    fn from(error: ProviderError) -> Self {
        AppError::Stats(error.to_string())
    }
}

/// Convert an optional API number into a domain statistic.
pub fn known(value: Option<f64>) -> StatValue<f64> {
    value
        .map(StatValue::Known)
        .unwrap_or(StatValue::Unavailable)
}

/// Compute `wins / battles`; a zero battle count is `Known(0.0)`, not missing.
pub fn winrate(wins: Option<f64>, battles: Option<f64>) -> StatValue<f64> {
    match battles {
        Some(battles) if battles > 0.0 => StatValue::Known(wins.unwrap_or(0.0) / battles),
        Some(_) => StatValue::Known(0.0),
        None => StatValue::Unavailable,
    }
}

/// Compute an average from an optional total and battle count.
pub fn average(value: Option<f64>, battles: Option<f64>) -> StatValue<f64> {
    match battles {
        Some(battles) if battles > 0.0 => StatValue::Known(value.unwrap_or(0.0) / battles),
        Some(_) => StatValue::Known(0.0),
        None => StatValue::Unavailable,
    }
}

/// Build a URL from a base, path and query pairs.
pub fn build_url(
    base: &str,
    path: &str,
    params: &[(&str, String)],
) -> Result<String, ProviderError> {
    let mut url = url::Url::parse(&format!("{base}{path}"))
        .map_err(|error| ProviderError::Url(error.to_string()))?;
    {
        let mut query = url.query_pairs_mut();
        for (key, value) in params {
            query.append_pair(key, value);
        }
    }
    Ok(url.to_string())
}

/// Build a path-segment URL, escaping each segment.
pub fn segment_url(base: &str, segments: &[&str]) -> Result<String, ProviderError> {
    let mut url = url::Url::parse(&format!("{base}/"))
        .map_err(|error| ProviderError::Url(error.to_string()))?;
    {
        let mut path = url
            .path_segments_mut()
            .map_err(|_| ProviderError::Url("URL cannot be a base".into()))?;
        path.pop_if_empty();
        for segment in segments {
            path.push(segment);
        }
        path.push("");
    }
    Ok(url.to_string())
}

/// Deserialize a JSON value into an API DTO.
pub fn parse_value<T: DeserializeOwned>(value: Value) -> Result<T, ProviderError> {
    serde_json::from_value(value).map_err(|error| ProviderError::Decode(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn winrate_handles_zero_and_missing_battles() {
        assert_eq!(winrate(Some(5.0), Some(10.0)), StatValue::Known(0.5));
        assert_eq!(winrate(Some(0.0), Some(0.0)), StatValue::Known(0.0));
        assert_eq!(winrate(None, None), StatValue::Unavailable);
    }
}
