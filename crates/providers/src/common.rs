use serde::de::DeserializeOwned;
use serde_json::Value;
use thiserror::Error;

use neoradar_application::AppError;
use neoradar_domain::{Participant, Server, StatValue, WeightingConfig, weighted_winrate};

use crate::http::TransportError;

#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("transport failed: {0}")]
    Transport(#[from] TransportError),
    #[error("API rejected the request: {0}")]
    Api(String),
    #[error("response could not be decoded: {0}")]
    Decode(String),
    #[error("response is missing {0}")]
    Missing(&'static str),
    #[error("URL could not be built: {0}")]
    Url(String),
}

impl From<ProviderError> for AppError {
    fn from(error: ProviderError) -> Self {
        AppError::Stats(error.to_string())
    }
}

/// Split account statistics kept locally until the ship statistics arrive.
#[derive(Clone, Copy, Debug, Default)]
pub struct SplitData {
    pub solo_wr: f64,
    pub solo_battles: f64,
    pub div2_wr: f64,
    pub div2_battles: f64,
    pub div3_wr: f64,
    pub div3_battles: f64,
    pub account_winrate: Option<f64>,
}

pub fn known(value: Option<f64>) -> StatValue<f64> {
    value
        .map(StatValue::Known)
        .unwrap_or(StatValue::Unavailable)
}

pub fn winrate(wins: Option<f64>, battles: Option<f64>) -> StatValue<f64> {
    match battles {
        Some(battles) if battles > 0.0 => StatValue::Known(wins.unwrap_or(0.0) / battles),
        Some(_) => StatValue::Known(0.0),
        None => StatValue::Unavailable,
    }
}

pub fn average(value: Option<f64>, battles: Option<f64>) -> StatValue<f64> {
    match battles {
        Some(battles) if battles > 0.0 => StatValue::Known(value.unwrap_or(0.0) / battles),
        Some(_) => StatValue::Known(0.0),
        None => StatValue::Unavailable,
    }
}

pub fn weighted_value(
    config: &WeightingConfig,
    split: SplitData,
    ship_winrate: f64,
    ship_battles: f64,
) -> StatValue<f64> {
    weighted_winrate(
        config,
        (split.solo_wr, split.solo_battles),
        (split.div2_wr, split.div2_battles),
        (split.div3_wr, split.div3_battles),
        (ship_winrate, ship_battles),
    )
    .or(split.account_winrate)
    .map(StatValue::Known)
    .unwrap_or(StatValue::Unavailable)
}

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

pub fn parse_value<T: DeserializeOwned>(value: Value) -> Result<T, ProviderError> {
    serde_json::from_value(value).map_err(|error| ProviderError::Decode(error.to_string()))
}

/// Split indices into primary-server allies and optional secondary-server enemies.
pub fn group_participants(
    participants: &[Participant],
    primary: Server,
    secondary: Option<Server>,
) -> Vec<(Server, Vec<usize>)> {
    let mut allies = Vec::new();
    let mut enemies = Vec::new();
    for (index, participant) in participants.iter().enumerate() {
        if participant.relation.is_ally() {
            allies.push(index);
        } else {
            enemies.push(index);
        }
    }

    let mut groups = Vec::new();
    if let Some(secondary) = secondary {
        if !allies.is_empty() {
            groups.push((primary, allies));
        }
        if !enemies.is_empty() {
            groups.push((secondary, enemies));
        }
    } else {
        let mut all = allies;
        all.extend(enemies);
        if !all.is_empty() {
            groups.push((primary, all));
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use neoradar_domain::{Relation, ShipInfo};

    fn participant(name: &str, relation: Relation) -> Participant {
        Participant::new(name, relation, ShipInfo::unknown(1), Server::Asia)
    }

    #[test]
    fn groups_by_relation_and_secondary_server() {
        let participants = vec![
            participant("self", Relation::SelfPlayer),
            participant("ally", Relation::Ally),
            participant("enemy", Relation::Enemy),
        ];
        let groups = group_participants(&participants, Server::Asia, Some(Server::Eu));
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].0, Server::Asia);
        assert_eq!(groups[0].1, vec![0, 1]);
        assert_eq!(groups[1].0, Server::Eu);
        assert_eq!(groups[1].1, vec![2]);
    }

    #[test]
    fn winrate_handles_zero_and_missing_battles() {
        assert_eq!(winrate(Some(5.0), Some(10.0)), StatValue::Known(0.5));
        assert_eq!(winrate(Some(0.0), Some(0.0)), StatValue::Known(0.0));
        assert_eq!(winrate(None, None), StatValue::Unavailable);
    }
}
