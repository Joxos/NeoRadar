//! Pure NeoRadar domain model.
//!
//! This crate owns the vocabulary of a battle (server, relation, ship,
//! participant, stats and watch state) and the roster/aggregate rules used by
//! every consumer. It deliberately has no filesystem, network, Tauri or UI
//! dependencies; those live in `neoradar-infrastructure`, `neoradar-providers`
//! and the desktop shell.
//!
//! Start with [`battle::Battle`] for the input shape, then
//! [`battlefield::Battlefield`] for the grouped/sorted view handed to the UI.

pub mod battle;
pub mod battlefield;
pub mod stats;
pub mod watch;

pub use battle::{
    Battle, MarkOfExcellence, MoeMark, Participant, Relation, Server, ShipClass, ShipInfo,
    ShipNameLanguage,
};
pub use battlefield::{Battlefield, TeamAggregate};
pub use stats::{AccountStats, PlayerStats, ShipStats, StatValue};
pub use watch::WatchStatus;
