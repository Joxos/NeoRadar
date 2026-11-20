//! Live diagnostic probe for the Vortex provider.
//!
//! Requires network access; not used by tests.

use std::sync::Arc;

use neoradar_application::StatsProvider;
use neoradar_domain::{Battle, Participant, Relation, Server, ShipClass, ShipInfo};
use neoradar_providers::{ReqwestTransport, TransportOptions, VortexOptions, VortexProvider};

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("runtime");
    runtime.block_on(async {
        let transport = Arc::new(
            ReqwestTransport::new(&TransportOptions {
                delay_ms: 120,
                ..TransportOptions::default()
            })
            .expect("transport"),
        );
        let provider = VortexProvider::new(
            transport,
            VortexOptions {
                secondary_server: None,
            },
        );
        let participant = Participant::new(
            "用户_43255140057",
            Relation::SelfPlayer,
            ShipInfo {
                id: 4_179_572_688,
                name: "Conqueror".into(),
                class: ShipClass::Battleship,
                tier: 10,
                nation: "uk".into(),
            },
            Server::Cn,
        );
        let battle = Battle {
            battle_type: "RandomBattle".into(),
            map_name: None,
            started_at: None,
            server: Server::Cn,
            participants: vec![participant],
        };
        let enriched = provider.enrich(battle).await.expect("CN Vortex request");
        let player = &enriched.participants[0];
        println!(
            "account_id={:?} battles={:?} winrate={:?} hidden={} clan={:?}",
            player.account_id,
            player.stats.account.battles,
            player.stats.account.winrate,
            player.is_hidden,
            player.clan_tag
        );
        println!(
            "ship battles={:?} winrate={:?} dmg={:?}",
            player.stats.ship.battles, player.stats.ship.winrate, player.stats.ship.avg_dmg
        );
    });
}
