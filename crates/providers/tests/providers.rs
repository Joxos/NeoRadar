use std::sync::Arc;

use async_trait::async_trait;
use serde_json::Value;

use neoradar_application::StatsProvider;
use neoradar_domain::{
    Battle, Participant, Relation, Server, ShipInfo, StatValue, WeightingConfig, weighted_winrate,
};
use neoradar_providers::http::{HttpTransport, TransportError};
use neoradar_providers::{
    FallbackStatsProvider, VortexOptions, VortexProvider, WG_PUBLIC_APP_ID, WgOptions,
    WgPublicProvider,
};

struct FixtureTransport {
    routes: Vec<(&'static str, &'static str)>,
}

#[async_trait]
impl HttpTransport for FixtureTransport {
    async fn get_json(&self, url: &str) -> Result<Value, TransportError> {
        for (needle, body) in &self.routes {
            if url.contains(needle) {
                return serde_json::from_str(body)
                    .map_err(|error| TransportError::Json(error.to_string()));
            }
        }
        Err(TransportError::Request(format!("no fixture for {url}")))
    }
}

fn transport(routes: Vec<(&'static str, &'static str)>) -> Arc<dyn HttpTransport> {
    Arc::new(FixtureTransport { routes })
}

fn battle() -> Battle {
    let participant = Participant::new(
        "test00110",
        Relation::SelfPlayer,
        ShipInfo {
            id: 4_281_251_536,
            name: "Test Ship".into(),
            class: neoradar_domain::ShipClass::Unknown,
            tier: 10,
            nation: "japan".into(),
        },
        Server::Asia,
    );
    Battle {
        battle_type: "RandomBattle".into(),
        map_name: None,
        started_at: None,
        server: Server::Asia,
        participants: vec![participant],
    }
}

fn known(stat: StatValue<f64>) -> Option<f64> {
    stat.known()
}

fn expected_weighted() -> f64 {
    weighted_winrate(
        &WeightingConfig::default(),
        (84.0 / 160.0, 160.0),
        (0.0, 0.0),
        (0.0, 0.0),
        (9.0 / 16.0, 16.0),
    )
    .unwrap()
}

fn wg_routes(info_fixture: &'static str) -> Vec<(&'static str, &'static str)> {
    vec![
        (
            "/account/list/",
            include_str!("fixtures/wg_account_list.json"),
        ),
        ("/account/info/", info_fixture),
        (
            "/clans/accountinfo/",
            include_str!("fixtures/wg_clan_info.json"),
        ),
        (
            "/ships/stats/",
            include_str!("fixtures/wg_ships_stats.json"),
        ),
    ]
}

#[tokio::test]
async fn wg_public_maps_account_clan_and_ship_statistics() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen_by_sink = seen.clone();
    let provider = WgPublicProvider::new(
        transport(wg_routes(include_str!("fixtures/wg_account_info.json"))),
        WgOptions {
            app_id: WG_PUBLIC_APP_ID.into(),
            secondary_server: None,
            weighting: WeightingConfig::default(),
        },
    )
    .with_progress(Arc::new(move |done, total| {
        seen_by_sink.lock().unwrap().push((done, total));
    }));

    let battle = provider.enrich(battle()).await.expect("enrich");
    let participant = &battle.participants[0];
    assert_eq!(participant.account_id, Some(2_000_257_632));
    assert_eq!(known(participant.stats.account.battles), Some(160.0));
    assert!((known(participant.stats.account.winrate).unwrap() - 0.525).abs() < 1e-9);
    assert_eq!(known(participant.stats.ship.battles), Some(16.0));
    assert!((known(participant.stats.ship.winrate).unwrap() - 9.0 / 16.0).abs() < 1e-9);
    assert!(
        (known(participant.stats.weighted_winrate).unwrap() - expected_weighted()).abs() < 1e-9
    );
    assert_eq!(participant.server, Server::Asia);
    assert_eq!(*seen.lock().unwrap(), vec![(0, 1), (1, 1)]);
}

#[tokio::test]
async fn wg_hidden_profile_keeps_hidden_stats_and_skips_ship_lookup() {
    let provider = WgPublicProvider::new(
        transport(wg_routes(include_str!(
            "fixtures/wg_account_info_hidden.json"
        ))),
        WgOptions {
            app_id: WG_PUBLIC_APP_ID.into(),
            secondary_server: None,
            weighting: WeightingConfig::default(),
        },
    );

    let battle = provider.enrich(battle()).await.expect("enrich");
    let participant = &battle.participants[0];
    assert!(participant.is_hidden);
    assert_eq!(participant.stats.account.battles, StatValue::Hidden);
    assert_eq!(participant.stats.weighted_winrate, StatValue::Hidden);
}

#[tokio::test]
async fn vortex_maps_search_account_clan_and_ship_statistics() {
    let seen = Arc::new(std::sync::Mutex::new(Vec::new()));
    let seen_by_sink = seen.clone();
    let provider = VortexProvider::new(
        transport(vec![
            (
                "/accounts/search/",
                include_str!("fixtures/vortex_search.json"),
            ),
            (
                "/ships/4281251536/pvp/",
                include_str!("fixtures/vortex_ship_pvp.json"),
            ),
            ("/clans/", include_str!("fixtures/vortex_clan.json")),
            (
                "/api/accounts/2000257632/",
                include_str!("fixtures/vortex_account.json"),
            ),
        ]),
        VortexOptions {
            secondary_server: None,
            weighting: WeightingConfig::default(),
        },
    )
    .with_progress(Arc::new(move |done, total| {
        seen_by_sink.lock().unwrap().push((done, total));
    }));

    let battle = provider.enrich(battle()).await.expect("enrich");
    let participant = &battle.participants[0];
    assert_eq!(participant.account_id, Some(2_000_257_632));
    assert_eq!(participant.clan_tag.as_deref(), Some("TST"));
    assert_eq!(known(participant.stats.account.battles), Some(160.0));
    assert!((known(participant.stats.account.winrate).unwrap() - 0.525).abs() < 1e-9);
    assert!(known(participant.stats.account.avg_exp).is_some());
    assert_eq!(known(participant.stats.ship.battles), Some(16.0));
    assert!(
        (known(participant.stats.weighted_winrate).unwrap() - expected_weighted()).abs() < 1e-9
    );
    assert_eq!(*seen.lock().unwrap(), vec![(0, 1), (1, 1)]);
}

#[tokio::test]
async fn fallback_uses_vortex_when_wg_public_fails() {
    let wg = WgPublicProvider::new(
        transport(vec![]),
        WgOptions {
            app_id: WG_PUBLIC_APP_ID.into(),
            secondary_server: None,
            weighting: WeightingConfig::default(),
        },
    );
    let vortex = VortexProvider::new(
        transport(vec![
            (
                "/accounts/search/",
                include_str!("fixtures/vortex_search.json"),
            ),
            (
                "/ships/4281251536/pvp/",
                include_str!("fixtures/vortex_ship_pvp.json"),
            ),
            (
                "/api/accounts/2000257632/",
                include_str!("fixtures/vortex_account.json"),
            ),
        ]),
        VortexOptions {
            secondary_server: None,
            weighting: WeightingConfig::default(),
        },
    );
    let fallback = FallbackStatsProvider::new(wg, vortex);

    let battle = fallback.enrich(battle()).await.expect("fallback");
    assert_eq!(
        known(battle.participants[0].stats.account.battles),
        Some(160.0)
    );
}
