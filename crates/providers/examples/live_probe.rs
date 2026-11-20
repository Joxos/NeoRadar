//! Live diagnostic probe for the WG Public provider.
//!
//! Requires network access and a valid WG application id; not used by tests.

use std::sync::Arc;

use neoradar_application::StatsProvider;
use neoradar_domain::{Battle, Participant, Relation, Server, ShipClass, ShipInfo, StatValue};
use neoradar_providers::{
    ReqwestTransport, TransportOptions, WG_PUBLIC_APP_ID, WgOptions, WgPublicProvider,
};

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("tokio runtime");
    runtime.block_on(async {
        let transport = Arc::new(
            ReqwestTransport::new(&TransportOptions {
                delay_ms: 120,
                ..TransportOptions::default()
            })
            .expect("transport"),
        );
        let provider = WgPublicProvider::new(
            transport,
            WgOptions {
                app_id: WG_PUBLIC_APP_ID.to_string(),
                secondary_server: None,
            },
        );
        let participant = Participant::new(
            "test00110",
            Relation::SelfPlayer,
            ShipInfo {
                id: 4_281_251_536,
                name: "live probe".into(),
                class: ShipClass::Unknown,
                tier: 10,
                nation: "japan".into(),
            },
            Server::Asia,
        );
        let battle = Battle {
            battle_type: "RandomBattle".into(),
            map_name: None,
            started_at: None,
            server: Server::Asia,
            participants: vec![participant],
        };

        let enriched = provider
            .enrich(battle)
            .await
            .expect("live WG Public request");
        let player = &enriched.participants[0];
        println!(
            "account_id={:?} battles={:?} winrate={:?} hidden={}",
            player.account_id,
            player.stats.account.battles,
            player.stats.account.winrate,
            player.is_hidden
        );
        println!(
            "ship battles={:?} winrate={:?}",
            player.stats.ship.battles, player.stats.ship.winrate
        );
        assert_ne!(player.stats.account.battles, StatValue::Unavailable);
    });
}
