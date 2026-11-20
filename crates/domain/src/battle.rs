//! Battle input model: servers, relations, ships and participants.
//!
//! These types are produced by a [`crate::battle::Battle`] source and enriched
//! by statistics providers before [`crate::battlefield::Battlefield`] splits
//! them into teams.

use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

use crate::stats::PlayerStats;
use crate::watch::WatchStatus;

/// Resolved game region. `AUTO` belongs to settings, not to a parsed battle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Server {
    Ru,
    Eu,
    Na,
    Asia,
    Cn,
}

impl Server {
    /// Parse the value written by the client log (`asia`, `ru`, ...).
    pub fn from_realm(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "ru" => Some(Self::Ru),
            "eu" => Some(Self::Eu),
            "na" => Some(Self::Na),
            "asia" => Some(Self::Asia),
            "cn" => Some(Self::Cn),
            _ => None,
        }
    }

    /// Uppercase code used by settings and the watch-list file.
    pub fn code(self) -> &'static str {
        match self {
            Self::Ru => "RU",
            Self::Eu => "EU",
            Self::Na => "NA",
            Self::Asia => "ASIA",
            Self::Cn => "CN",
        }
    }

    /// Hostname used by the WG Public API for this region.
    pub fn api_host(self) -> &'static str {
        match self {
            Self::Ru => "korabli.su",
            Self::Eu => "worldofwarships.eu",
            Self::Na => "worldofwarships.com",
            Self::Asia => "worldofwarships.asia",
            Self::Cn => "wowsgame.cn",
        }
    }

    /// WG Public does not expose CN/RU statistics; those regions need Vortex.
    pub fn is_vortex_required(self) -> bool {
        matches!(self, Self::Ru | Self::Cn)
    }
}

/// Relation as encoded in `tempArenaInfo.json` (`"0"`, `"1"`, `"2"`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Relation {
    SelfPlayer,
    Ally,
    Enemy,
}

impl Relation {
    /// Parse the numeric relation written in `tempArenaInfo.json`.
    pub fn from_arena(value: &str) -> Option<Self> {
        match value.trim() {
            "0" => Some(Self::SelfPlayer),
            "1" => Some(Self::Ally),
            "2" => Some(Self::Enemy),
            _ => None,
        }
    }

    /// `SelfPlayer` and `Ally` both belong to the local team.
    pub fn is_ally(self) -> bool {
        matches!(self, Self::SelfPlayer | Self::Ally)
    }

    /// Stable code used by the UI and persisted watch-list data.
    pub fn code(self) -> &'static str {
        match self {
            Self::SelfPlayer => "self",
            Self::Ally => "ally",
            Self::Enemy => "enemy",
        }
    }
}

/// Ship class used for roster ordering and UI labels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShipClass {
    Battleship,
    Cruiser,
    Destroyer,
    Carrier,
    Submarine,
    Unknown,
}

impl ShipClass {
    /// Parse the WG short type (`BB`, `CA`/`CL`, `DD`, `CV`, `SS`).
    pub fn from_code(value: &str) -> Self {
        match value.trim().to_ascii_uppercase().as_str() {
            "BB" => Self::Battleship,
            "CA" | "CL" => Self::Cruiser,
            "DD" => Self::Destroyer,
            "CV" => Self::Carrier,
            "SS" => Self::Submarine,
            _ => Self::Unknown,
        }
    }

    /// WG-style short code used by serialized DTOs.
    pub fn code(self) -> &'static str {
        match self {
            Self::Battleship => "BB",
            Self::Cruiser => "CA",
            Self::Destroyer => "DD",
            Self::Carrier => "CV",
            Self::Submarine => "SS",
            Self::Unknown => "??",
        }
    }

    /// Chinese label used by the desktop UI.
    pub fn label_zh(self) -> &'static str {
        match self {
            Self::Battleship => "战列舰",
            Self::Cruiser => "巡洋舰",
            Self::Destroyer => "驱逐舰",
            Self::Carrier => "航母",
            Self::Submarine => "潜艇",
            Self::Unknown => "未知",
        }
    }

    /// Roster order used by the battlefield and the original ApeRadar: lower
    /// rank appears first (carrier → battleship → cruiser → destroyer → sub).
    pub fn rank(self) -> u8 {
        match self {
            Self::Carrier => 0,
            Self::Battleship => 1,
            Self::Cruiser => 2,
            Self::Destroyer => 3,
            Self::Submarine => 4,
            Self::Unknown => 5,
        }
    }
}

/// Display language for ship names; `Auto` prefers Chinese then English.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShipNameLanguage {
    Auto,
    ZhCn,
    EnUs,
}

impl ShipNameLanguage {
    /// Parse settings values (`auto`, `zh-cn`, `en-us`).
    pub fn from_code(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Some(Self::Auto),
            "zh-cn" | "zh" => Some(Self::ZhCn),
            "en-us" | "en" => Some(Self::EnUs),
            _ => None,
        }
    }
}

/// Resolved identity and class of one ship in a battle.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShipInfo {
    pub id: i64,
    pub name: String,
    pub class: ShipClass,
    pub tier: u8,
    /// Wargaming nation code (`japan`, `usa`, `ussr`, `uk`, ...).
    pub nation: String,
}

impl ShipInfo {
    /// Placeholder used before the catalog is consulted.
    pub fn unknown(id: i64) -> Self {
        Self {
            id,
            name: format!("#{id}"),
            class: ShipClass::Unknown,
            tier: 0,
            nation: String::new(),
        }
    }
}

/// One Mark of Excellence (卓越印记) of a ship, per the client's
/// `markOfExcellence` entity.
/// A single Mark of Excellence grade, sourced from Vortex.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoeMark {
    pub grade: i64,
    pub percent: Option<f64>,
    pub battles_left: Option<i64>,
    pub received_date: Option<i64>,
}

/// Personal and division Marks of Excellence for one ship.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MarkOfExcellence {
    pub personal: Option<MoeMark>,
    pub division: Option<MoeMark>,
}

/// One participant in a battle, including identity, ship and statistics.
///
/// `account_id` is `None` until a statistics provider resolves the player;
/// `stats` starts as [`PlayerStats::unavailable`] rather than fake zeroes.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Participant {
    pub account_id: Option<i64>,
    pub name: String,
    pub relation: Relation,
    pub ship: ShipInfo,
    pub server: Server,
    pub clan_tag: Option<String>,
    /// Server-side clan tag color (`clanExtended.color` in the client).
    pub clan_color: Option<i64>,
    /// Mastery badge sign (`No_Sign`, `Sign_1`, ...), Vortex only.
    pub mastery_sign: Option<String>,
    /// The ship's Marks of Excellence, Vortex only.
    pub mark_of_excellence: Option<MarkOfExcellence>,
    pub watch_status: WatchStatus,
    pub is_hidden: bool,
    pub stats: PlayerStats,
}

impl Participant {
    /// Create a participant without account id, clan data or statistics.
    pub fn new(
        name: impl Into<String>,
        relation: Relation,
        ship: ShipInfo,
        server: Server,
    ) -> Self {
        Self {
            account_id: None,
            name: name.into(),
            relation,
            ship,
            server,
            clan_tag: None,
            clan_color: None,
            mastery_sign: None,
            mark_of_excellence: None,
            watch_status: WatchStatus::None,
            is_hidden: false,
            stats: PlayerStats::unavailable(),
        }
    }
}

/// Raw battle metadata and the participant list before team aggregation.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Battle {
    pub battle_type: String,
    pub map_name: Option<String>,
    pub started_at: Option<NaiveDateTime>,
    pub server: Server,
    pub participants: Vec<Participant>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn realm_parsing_accepts_the_client_log_values() {
        assert_eq!(Server::from_realm("asia\n"), Some(Server::Asia));
        assert_eq!(Server::from_realm(" RU "), Some(Server::Ru));
        assert_eq!(Server::from_realm("unknown"), None);
    }

    #[test]
    fn relation_zero_and_one_are_allies() {
        assert!(Relation::from_arena("0").unwrap().is_ally());
        assert!(Relation::from_arena("1").unwrap().is_ally());
        assert!(!Relation::from_arena("2").unwrap().is_ally());
        assert!(Relation::from_arena("3").is_none());
    }

    #[test]
    fn ship_class_codes_round_trip() {
        for class in [
            ShipClass::Battleship,
            ShipClass::Cruiser,
            ShipClass::Destroyer,
            ShipClass::Carrier,
            ShipClass::Submarine,
        ] {
            assert_eq!(ShipClass::from_code(class.code()), class);
        }
    }
}
