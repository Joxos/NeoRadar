//! Vortex API provider.
//!
//! Required for CN and RU, and used as the auto-mode fallback elsewhere.
//! Besides ordinary account/ship statistics, Vortex supplies mastery signs and
//! Marks of Excellence that WG Public does not expose.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::task::JoinSet;

use neoradar_application::{AppError, ProgressSink, StatsProvider};
use neoradar_domain::{
    Battle, MarkOfExcellence, MoeMark, Participant, PlayerStats, Server, StatValue,
};

use crate::common::{
    FETCH_CONCURRENCY, ProviderError, average, group_participants, known, parse_value, segment_url,
    winrate,
};
use crate::http::HttpTransport;

/// Vortex configuration; `secondary_server` groups enemies separately.
#[derive(Clone, Debug)]
pub struct VortexOptions {
    pub secondary_server: Option<Server>,
}

/// Vortex API implementation of [`StatsProvider`].
#[derive(Clone)]
pub struct VortexProvider {
    transport: Arc<dyn HttpTransport>,
    options: VortexOptions,
    progress: Option<ProgressSink>,
}

impl VortexProvider {
    /// Create a provider over an injectable transport.
    pub fn new(transport: Arc<dyn HttpTransport>, options: VortexOptions) -> Self {
        Self {
            transport,
            options,
            progress: None,
        }
    }

    /// Attach the optional progress callback.
    #[must_use]
    pub fn with_progress(mut self, progress: ProgressSink) -> Self {
        self.progress = Some(progress);
        self
    }

    fn report(&self, done: usize, total: usize) {
        if let Some(progress) = &self.progress {
            progress(done, total);
        }
    }

    async fn enrich_inner(&self, mut battle: Battle) -> Result<Battle, ProviderError> {
        let primary = battle.server;
        let mut participants = std::mem::take(&mut battle.participants);
        let total = participants.len();
        if total > 0 {
            self.report(0, total);
        }
        let groups = group_participants(&participants, primary, self.options.secondary_server);
        let mut done = 0;
        for (server, indices) in groups {
            self.fetch_group(&mut participants, &indices, server, &mut done, total)
                .await?;
        }
        Ok(Battle {
            participants,
            ..battle
        })
    }

    async fn fetch_group(
        &self,
        participants: &mut [Participant],
        indices: &[usize],
        server: Server,
        done: &mut usize,
        total: usize,
    ) -> Result<(), ProviderError> {
        for index in indices {
            participants[*index].server = server;
        }

        let base = format!("https://vortex.{}", server.api_host());
        let mut pending = indices.iter().copied();
        let mut in_flight = JoinSet::new();
        loop {
            while in_flight.len() < FETCH_CONCURRENCY {
                let Some(index) = pending.next() else {
                    break;
                };
                let provider = self.clone();
                let mut participant = participants[index].clone();
                let base = base.clone();
                in_flight.spawn(async move {
                    let result = provider.fetch_participant(&mut participant, &base).await;
                    (index, result, participant)
                });
            }
            let Some(joined) = in_flight.join_next().await else {
                break;
            };
            let (index, result, participant) = joined.map_err(|error| {
                ProviderError::Api(format!("vortex stats worker failed: {error}"))
            })?;
            if let Err(error) = result {
                in_flight.abort_all();
                return Err(error);
            }
            participants[index] = participant;
            *done += 1;
            self.report(*done, total);
        }
        Ok(())
    }

    async fn fetch_participant(
        &self,
        participant: &mut Participant,
        base: &str,
    ) -> Result<(), ProviderError> {
        if participant.name.trim().is_empty() || participant.name.starts_with(':') {
            return Ok(());
        }

        if participant.account_id.is_none() {
            let search_url = segment_url(base, &["api", "accounts", "search", &participant.name])?;
            let value = self.transport.get_json(&search_url).await?;
            let results = envelope::<Vec<SearchItem>>(value)?.unwrap_or_default();
            if let Some(item) = results
                .iter()
                .find(|item| item.name == participant.name)
                .or_else(|| {
                    results
                        .iter()
                        .find(|item| item.name.eq_ignore_ascii_case(&participant.name))
                })
            {
                participant.account_id = Some(item.spa_id);
            }
        }

        let Some(account_id) = participant.account_id else {
            return Ok(());
        };
        self.apply_clan(participant, base, account_id).await;

        let account_url = segment_url(base, &["api", "accounts", &account_id.to_string()])?;
        let account_value = self.transport.get_json(&account_url).await?;
        let accounts =
            envelope::<HashMap<String, Option<Account>>>(account_value)?.unwrap_or_default();
        let Some(Some(account)) = accounts.get(&account_id.to_string()) else {
            return Ok(());
        };

        if account.hidden.unwrap_or(false) {
            participant.is_hidden = true;
            participant.stats = PlayerStats::hidden();
            return Ok(());
        }

        let Some(statistics) = account.statistics.as_ref() else {
            return Ok(());
        };
        if !apply_account_stats(participant, statistics) {
            return Ok(());
        }
        if let Some(sign) = statistics.mastery_sign.clone() {
            participant.mastery_sign = Some(sign);
        }

        let ship_id = participant.ship.id;
        let ship_entry = if ship_id > 0 {
            let ship_url = segment_url(
                base,
                &[
                    "api",
                    "accounts",
                    &account_id.to_string(),
                    "ships",
                    &ship_id.to_string(),
                    "pvp",
                ],
            )?;
            match self.transport.get_json(&ship_url).await {
                Ok(value) => envelope::<HashMap<String, Option<ShipData>>>(value)
                    .ok()
                    .flatten()
                    .and_then(|data| {
                        data.get(&account_id.to_string())
                            .and_then(|entry| entry.as_ref())
                            .and_then(|ship| ship.statistics.as_ref())
                            .and_then(|statistics| statistics.get(&ship_id.to_string()))
                            .cloned()
                    }),
                Err(_) => None,
            }
        } else {
            None
        };

        if let Some(entry) = &ship_entry {
            if let Some(sign) = &entry.mastery_sign {
                participant.mastery_sign = Some(sign.clone());
            }
            if let Some(value) = &entry.mark_of_excellence {
                participant.mark_of_excellence = parse_moe_mark(value);
            }
        }
        apply_ship_stats(
            participant,
            ship_entry.as_ref().and_then(|entry| entry.pvp.as_ref()),
        );
        Ok(())
    }

    /// Vortex keeps clan membership on a separate endpoint. Without this call a
    /// CN/RU roster has no clan tags at all, even though the client shows them.
    async fn apply_clan(&self, participant: &mut Participant, base: &str, account_id: i64) {
        let Ok(url) = segment_url(base, &["api", "accounts", &account_id.to_string(), "clans"])
        else {
            return;
        };
        let Ok(value) = self.transport.get_json(&url).await else {
            return;
        };
        let Ok(Some(membership)) = envelope::<ClanMembership>(value) else {
            return;
        };
        if let Some(clan) = membership.clan {
            if let Some(tag) = clan.tag {
                participant.clan_tag = Some(tag);
            }
            participant.clan_color = clan.color;
        }
    }
}

fn apply_account_stats(participant: &mut Participant, statistics: &Statistics) -> bool {
    let pvp = statistics.pvp.as_ref();

    participant.stats.account.battles = known(pvp.and_then(|stats| stats.battles_count));
    participant.stats.account.winrate = winrate(
        pvp.and_then(|stats| stats.wins),
        pvp.and_then(|stats| stats.battles_count),
    );
    participant.stats.account.avg_exp = average(
        pvp.and_then(|stats| stats.original_exp),
        pvp.and_then(|stats| stats.battles_count),
    );
    participant.stats.account.avg_dmg = average(
        pvp.and_then(|stats| stats.damage_dealt),
        pvp.and_then(|stats| stats.battles_count),
    );
    participant.stats.solo_winrate = winrate(
        statistics.pvp_solo.as_ref().and_then(|stats| stats.wins),
        statistics
            .pvp_solo
            .as_ref()
            .and_then(|stats| stats.battles_count),
    );
    participant.stats.div2_winrate = winrate(
        statistics.pvp_div2.as_ref().and_then(|stats| stats.wins),
        statistics
            .pvp_div2
            .as_ref()
            .and_then(|stats| stats.battles_count),
    );
    participant.stats.div3_winrate = winrate(
        statistics.pvp_div3.as_ref().and_then(|stats| stats.wins),
        statistics
            .pvp_div3
            .as_ref()
            .and_then(|stats| stats.battles_count),
    );

    true
}

fn apply_ship_stats(participant: &mut Participant, entry: Option<&Stats>) {
    let battles = entry.and_then(|stats| stats.battles_count).unwrap_or(0.0);
    let wins = entry.and_then(|stats| stats.wins).unwrap_or(0.0);
    let winrate_value = if battles > 0.0 { wins / battles } else { 0.0 };
    let damage = entry.and_then(|stats| stats.damage_dealt).unwrap_or(0.0);

    participant.stats.ship.battles = StatValue::Known(battles);
    participant.stats.ship.winrate = StatValue::Known(winrate_value);
    participant.stats.ship.avg_dmg =
        StatValue::Known(if battles > 0.0 { damage / battles } else { 0.0 });
}

fn envelope<T: DeserializeOwned>(value: Value) -> Result<Option<T>, ProviderError> {
    let envelope: VortexEnvelope<T> = parse_value(value)?;
    if envelope.status != "ok" {
        return Err(ProviderError::Api("Vortex API returned an error".into()));
    }
    Ok(envelope.data)
}

#[derive(Debug, Deserialize)]
struct VortexEnvelope<T> {
    status: String,
    data: Option<T>,
}

#[derive(Debug, Deserialize)]
struct SearchItem {
    spa_id: i64,
    name: String,
}

#[derive(Debug, Deserialize)]
struct ClanMembership {
    #[serde(default)]
    clan: Option<ClanSummary>,
}

#[derive(Debug, Deserialize)]
struct ClanSummary {
    #[serde(default)]
    tag: Option<String>,
    /// Server-side tag color (`clanExtended.color` in the client), e.g. 11776947.
    #[serde(default)]
    color: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct Account {
    #[serde(default)]
    hidden: Option<bool>,
    #[serde(default)]
    statistics: Option<Statistics>,
}

#[derive(Debug, Deserialize, Clone, Default)]
struct Statistics {
    #[serde(default)]
    pvp: Option<Stats>,
    #[serde(default)]
    pvp_solo: Option<Stats>,
    #[serde(default)]
    pvp_div2: Option<Stats>,
    #[serde(default)]
    pvp_div3: Option<Stats>,
    /// Mastery badge sign name (`No_Sign`, `Sign_1`, ...).
    #[serde(default)]
    mastery_sign: Option<String>,
}

#[derive(Debug, Deserialize, Clone, Default)]
struct Stats {
    #[serde(default)]
    battles_count: Option<f64>,
    #[serde(default)]
    wins: Option<f64>,
    #[serde(default)]
    damage_dealt: Option<f64>,
    #[serde(default)]
    original_exp: Option<f64>,
}

#[derive(Debug, Deserialize)]
struct ShipData {
    #[serde(default)]
    statistics: Option<HashMap<String, ShipStatistics>>,
}

#[derive(Debug, Deserialize, Clone)]
struct ShipStatistics {
    #[serde(default)]
    pvp: Option<Stats>,
    #[serde(default)]
    mastery_sign: Option<String>,
    /// Marks of Excellence; parsed tolerantly below because only empty samples
    /// (`{"personal": {}, "division": {}}`) could be verified from live data.
    #[serde(default)]
    mark_of_excellence: Option<serde_json::Value>,
}

/// `mark_of_excellence.personal|division` -> the client's mark entity fields
/// (`grade`, `percent`, `battlesLeft`, `receivedDate`). Both an object and a
/// grade-keyed map of objects are accepted; anything else parses to `None`.
fn parse_moe_mark(value: &serde_json::Value) -> Option<MarkOfExcellence> {
    fn mark(value: &serde_json::Value) -> Option<MoeMark> {
        let object = if value.is_object() && value.get("grade").is_some() {
            value.clone()
        } else {
            value
                .as_object()?
                .values()
                .find(|item| item.is_object())?
                .clone()
        };
        let get = |keys: &[&str]| {
            keys.iter()
                .find_map(|key| object.get(*key).cloned())
                .and_then(|value| {
                    value
                        .as_f64()
                        .or_else(|| value.as_i64().map(|value| value as f64))
                })
        };
        let grade = get(&["grade"])?;
        Some(MoeMark {
            grade: grade as i64,
            percent: get(&["percent"]),
            battles_left: get(&["battles_left", "battlesLeft"]).map(|value| value as i64),
            received_date: get(&["received_date", "receivedDate"]).map(|value| value as i64),
        })
    }

    let personal = value.get("personal").and_then(mark);
    let division = value
        .get("division")
        .or_else(|| value.get("group"))
        .and_then(mark);
    (personal.is_some() || division.is_some()).then_some(MarkOfExcellence { personal, division })
}

#[async_trait]
impl StatsProvider for VortexProvider {
    async fn enrich(&self, battle: Battle) -> Result<Battle, AppError> {
        self.enrich_inner(battle).await.map_err(AppError::from)
    }
}

#[cfg(test)]
mod moe_tests {
    use super::*;

    #[test]
    fn parses_marks_from_object_and_keyed_shapes() {
        let value: Value = serde_json::json!({
            "personal": {"grade": 2, "percent": 75.5, "battles_left": 10, "received_date": 1700000000},
            "division": {}
        });
        let marks = parse_moe_mark(&value).expect("personal mark");
        let personal = marks.personal.expect("personal");
        assert_eq!(personal.grade, 2);
        assert_eq!(personal.percent, Some(75.5));
        assert_eq!(personal.battles_left, Some(10));
        assert_eq!(personal.received_date, Some(1_700_000_000));
        assert!(marks.division.is_none());

        let keyed: Value = serde_json::json!({"personal": {"2": {"grade": 2, "battlesLeft": 3}}, "division": {"1": {"grade": 1}}});
        let marks = parse_moe_mark(&keyed).expect("keyed marks");
        assert_eq!(marks.personal.expect("personal").battles_left, Some(3));
        assert_eq!(marks.division.expect("division").grade, 1);

        assert!(parse_moe_mark(&serde_json::json!({"personal": {}, "division": {}})).is_none());
    }
}
