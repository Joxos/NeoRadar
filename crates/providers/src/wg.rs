//! WG Public API provider.
//!
//! Fetches account/clan/ship PvP statistics from the region host returned by
//! [`neoradar_domain::Server::api_host`]. CN/RU are not supported by this API;
//! the desktop shell selects Vortex for those regions.

use std::collections::HashMap;
use std::sync::Arc;

use async_trait::async_trait;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use tokio::task::JoinSet;

use neoradar_application::{AppError, ProgressSink, StatsProvider};
use neoradar_domain::{Battle, Participant, PlayerStats, Server, StatValue};

use crate::common::{
    FETCH_CONCURRENCY, ProviderError, build_url, group_participants, known, parse_value, winrate,
};
use crate::http::HttpTransport;

const ACCOUNT_FIELDS: &str = "hidden_profile,statistics.pvp.wins,statistics.pvp.battles,statistics.pvp_solo.wins,statistics.pvp_solo.battles,statistics.pvp_div2.wins,statistics.pvp_div2.battles,statistics.pvp_div3.wins,statistics.pvp_div3.battles";
const ACCOUNT_EXTRA: &str = "statistics.pvp_solo,statistics.pvp_div2,statistics.pvp_div3";
const CLAN_FIELDS: &str = "clan_id,clan.tag";
const CLAN_EXTRA: &str = "clan";
const SHIP_FIELDS: &str = "pvp.wins,pvp.battles,pvp.damage_dealt";
const SHIP_EXTRA: &str = "pvp_solo,pvp_div2,pvp_div3";

/// WG Public configuration; `secondary_server` groups enemies separately.
#[derive(Clone, Debug)]
pub struct WgOptions {
    pub app_id: String,
    pub secondary_server: Option<Server>,
}

/// WG Public API implementation of [`StatsProvider`].
pub struct WgPublicProvider {
    transport: Arc<dyn HttpTransport>,
    options: WgOptions,
    progress: Option<ProgressSink>,
}

impl WgPublicProvider {
    /// Create a provider over an injectable transport.
    pub fn new(transport: Arc<dyn HttpTransport>, options: WgOptions) -> Self {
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

        let mut names = Vec::new();
        for index in indices {
            let participant = &participants[*index];
            if participant.account_id.is_none()
                && !participant.name.trim().is_empty()
                && !participant.name.starts_with(':')
            {
                names.push(participant.name.clone());
            }
        }

        if names.is_empty() {
            return Ok(());
        }

        let base = format!("https://api.{}/wows", server.api_host());
        let list_url = build_url(
            &base,
            "/account/list/",
            &[
                ("application_id", self.options.app_id.clone()),
                ("type", "exact".to_string()),
                ("search", names.join(",")),
            ],
        )?;
        let list_value = self.transport.get_json(&list_url).await?;
        let accounts = envelope::<Vec<AccountSearchItem>>(list_value)?.unwrap_or_default();

        for index in indices {
            let participant = &mut participants[*index];
            if participant.account_id.is_some() {
                continue;
            }
            if let Some(account) = accounts
                .iter()
                .find(|account| account.nickname == participant.name)
                .or_else(|| {
                    accounts
                        .iter()
                        .find(|account| account.nickname.eq_ignore_ascii_case(&participant.name))
                })
            {
                participant.account_id = Some(account.account_id);
            }
        }

        let mut ids: Vec<String> = indices
            .iter()
            .filter_map(|index| participants[*index].account_id)
            .map(|id| id.to_string())
            .collect();
        ids.sort();
        ids.dedup();
        if ids.is_empty() {
            return Err(ProviderError::Api(
                "WG Public did not resolve any account ids for this battle".into(),
            ));
        }

        let info_url = build_url(
            &base,
            "/account/info/",
            &[
                ("application_id", self.options.app_id.clone()),
                ("account_id", ids.join(",")),
                ("extra", ACCOUNT_EXTRA.to_string()),
                ("fields", ACCOUNT_FIELDS.to_string()),
            ],
        )?;
        let info_value = self.transport.get_json(&info_url).await?;
        let infos =
            envelope::<HashMap<String, Option<AccountInfo>>>(info_value)?.unwrap_or_default();

        for index in indices {
            let participant = &mut participants[*index];
            let Some(account_id) = participant.account_id else {
                continue;
            };
            let Some(Some(info)) = infos.get(&account_id.to_string()) else {
                continue;
            };
            if info.hidden_profile.unwrap_or(false) {
                participant.is_hidden = true;
                participant.stats = PlayerStats::hidden();
                continue;
            }
            apply_account_stats(participant, info);
        }

        self.apply_clans(participants, &base, &ids).await;

        let mut tasks = Vec::new();
        for index in indices {
            let participant = &participants[*index];
            if participant.is_hidden || participant.ship.id <= 0 {
                continue;
            }
            let Some(account_id) = participant.account_id else {
                continue;
            };
            let ship_url = build_url(
                &base,
                "/ships/stats/",
                &[
                    ("application_id", self.options.app_id.clone()),
                    ("account_id", account_id.to_string()),
                    ("ship_id", participant.ship.id.to_string()),
                    ("extra", SHIP_EXTRA.to_string()),
                    ("fields", SHIP_FIELDS.to_string()),
                ],
            )?;
            tasks.push((*index, account_id.to_string(), ship_url));
        }

        let mut ship_entries: HashMap<usize, Option<ShipStatsEntry>> = HashMap::new();
        let mut tasks = tasks.into_iter();
        let mut in_flight = JoinSet::new();
        loop {
            while in_flight.len() < FETCH_CONCURRENCY {
                let Some((index, account_id, url)) = tasks.next() else {
                    break;
                };
                let transport = self.transport.clone();
                in_flight.spawn(async move {
                    let entry = match transport.get_json(&url).await {
                        Ok(value) => envelope::<HashMap<String, Vec<ShipStatsEntry>>>(value)
                            .ok()
                            .flatten()
                            .and_then(|data| {
                                data.get(&account_id)
                                    .and_then(|entries| entries.first().cloned())
                            }),
                        Err(_) => None,
                    };
                    (index, entry)
                });
            }
            let Some(joined) = in_flight.join_next().await else {
                break;
            };
            let (index, entry) = joined.map_err(|error| {
                ProviderError::Api(format!("ship stats worker failed: {error}"))
            })?;
            ship_entries.insert(index, entry);
        }

        for index in indices {
            let participant = &mut participants[*index];
            if !participant.is_hidden && participant.account_id.is_some() {
                apply_ship_stats(
                    participant,
                    ship_entries.get(index).and_then(Option::as_ref),
                );
            }

            *done += 1;
            self.report(*done, total);
        }

        Ok(())
    }

    async fn apply_clans(&self, participants: &mut [Participant], base: &str, ids: &[String]) {
        let url = match build_url(
            base,
            "/clans/accountinfo/",
            &[
                ("application_id", self.options.app_id.clone()),
                ("account_id", ids.join(",")),
                ("extra", CLAN_EXTRA.to_string()),
                ("fields", CLAN_FIELDS.to_string()),
            ],
        ) {
            Ok(url) => url,
            Err(_) => return,
        };
        let Ok(value) = self.transport.get_json(&url).await else {
            return;
        };
        let Ok(Some(data)) = envelope::<HashMap<String, Option<ClanInfo>>>(value) else {
            return;
        };

        for participant in participants {
            let Some(account_id) = participant.account_id else {
                continue;
            };
            let Some(Some(info)) = data.get(&account_id.to_string()) else {
                continue;
            };
            if let Some(tag) = info.clan.as_ref().and_then(|clan| clan.tag.as_ref()) {
                participant.clan_tag = Some(tag.clone());
            }
        }
    }
}

fn apply_account_stats(participant: &mut Participant, info: &AccountInfo) -> bool {
    let Some(statistics) = info.statistics.as_ref() else {
        return false;
    };
    let pvp = statistics.pvp.as_ref();

    participant.stats.account.battles = known(pvp.and_then(|stats| stats.battles));
    participant.stats.account.winrate = winrate(
        pvp.and_then(|stats| stats.wins),
        pvp.and_then(|stats| stats.battles),
    );
    participant.stats.solo_winrate = winrate(
        statistics.pvp_solo.as_ref().and_then(|stats| stats.wins),
        statistics.pvp_solo.as_ref().and_then(|stats| stats.battles),
    );
    participant.stats.div2_winrate = winrate(
        statistics.pvp_div2.as_ref().and_then(|stats| stats.wins),
        statistics.pvp_div2.as_ref().and_then(|stats| stats.battles),
    );
    participant.stats.div3_winrate = winrate(
        statistics.pvp_div3.as_ref().and_then(|stats| stats.wins),
        statistics.pvp_div3.as_ref().and_then(|stats| stats.battles),
    );

    true
}

fn apply_ship_stats(participant: &mut Participant, entry: Option<&ShipStatsEntry>) {
    let pvp = entry.and_then(|entry| entry.pvp.as_ref());
    let battles = pvp.and_then(|stats| stats.battles).unwrap_or(0.0);
    let wins = pvp.and_then(|stats| stats.wins).unwrap_or(0.0);
    let winrate_value = if battles > 0.0 { wins / battles } else { 0.0 };
    let damage = pvp.and_then(|stats| stats.damage_dealt).unwrap_or(0.0);

    participant.stats.ship.battles = StatValue::Known(battles);
    participant.stats.ship.winrate = StatValue::Known(winrate_value);
    participant.stats.ship.avg_dmg =
        StatValue::Known(if battles > 0.0 { damage / battles } else { 0.0 });
}

fn envelope<T: DeserializeOwned>(value: Value) -> Result<Option<T>, ProviderError> {
    let envelope: WgEnvelope<T> = parse_value(value)?;
    if envelope.status != "ok" {
        let message = envelope
            .error
            .and_then(|error| error.message)
            .unwrap_or_else(|| "unknown WG API error".to_string());
        return Err(ProviderError::Api(message));
    }
    Ok(envelope.data)
}

#[derive(Debug, Deserialize)]
struct WgEnvelope<T> {
    status: String,
    data: Option<T>,
    #[serde(default)]
    error: Option<WgError>,
}

#[derive(Debug, Deserialize)]
struct WgError {
    #[serde(default)]
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AccountSearchItem {
    account_id: i64,
    nickname: String,
}

#[derive(Debug, Deserialize, Clone)]
struct AccountInfo {
    #[serde(default)]
    hidden_profile: Option<bool>,
    #[serde(default)]
    statistics: Option<AccountStatistics>,
}

#[derive(Debug, Deserialize, Clone, Default)]
struct AccountStatistics {
    #[serde(default)]
    pvp: Option<WgStats>,
    #[serde(default)]
    pvp_solo: Option<WgStats>,
    #[serde(default)]
    pvp_div2: Option<WgStats>,
    #[serde(default)]
    pvp_div3: Option<WgStats>,
}

#[derive(Debug, Deserialize, Clone, Default)]
struct WgStats {
    #[serde(default)]
    wins: Option<f64>,
    #[serde(default)]
    battles: Option<f64>,
    #[serde(default)]
    damage_dealt: Option<f64>,
}

#[derive(Debug, Deserialize, Clone)]
struct ClanInfo {
    #[serde(default)]
    clan: Option<ClanTag>,
}

#[derive(Debug, Deserialize, Clone)]
struct ClanTag {
    #[serde(default)]
    tag: Option<String>,
}

#[derive(Debug, Deserialize, Clone, Default)]
struct ShipStatsEntry {
    #[serde(default)]
    pvp: Option<WgStats>,
}

#[async_trait]
impl StatsProvider for WgPublicProvider {
    async fn enrich(&self, battle: Battle) -> Result<Battle, AppError> {
        self.enrich_inner(battle).await.map_err(AppError::from)
    }
}
