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

    pub fn code(self) -> &'static str {
        match self {
            Self::Ru => "RU",
            Self::Eu => "EU",
            Self::Na => "NA",
            Self::Asia => "ASIA",
            Self::Cn => "CN",
        }
    }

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
    pub fn from_arena(value: &str) -> Option<Self> {
        match value.trim() {
            "0" => Some(Self::SelfPlayer),
            "1" => Some(Self::Ally),
            "2" => Some(Self::Enemy),
            _ => None,
        }
    }

    pub fn is_ally(self) -> bool {
        matches!(self, Self::SelfPlayer | Self::Ally)
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::SelfPlayer => "self",
            Self::Ally => "ally",
            Self::Enemy => "enemy",
        }
    }
}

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

    /// Table order used by the battlefield. Lower rank appears first.
    pub fn rank(self) -> u8 {
        match self {
            Self::Battleship => 0,
            Self::Cruiser => 1,
            Self::Destroyer => 2,
            Self::Carrier => 3,
            Self::Submarine => 4,
            Self::Unknown => 5,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ShipNameLanguage {
    Auto,
    ZhCn,
    EnUs,
}

impl ShipNameLanguage {
    pub fn from_code(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "auto" => Some(Self::Auto),
            "zh-cn" | "zh" => Some(Self::ZhCn),
            "en-us" | "en" => Some(Self::EnUs),
            _ => None,
        }
    }
}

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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Participant {
    pub account_id: Option<i64>,
    pub name: String,
    pub relation: Relation,
    pub ship: ShipInfo,
    pub server: Server,
    pub clan_tag: Option<String>,
    pub watch_status: WatchStatus,
    pub is_hidden: bool,
    pub stats: PlayerStats,
}

impl Participant {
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
            watch_status: WatchStatus::None,
            is_hidden: false,
            stats: PlayerStats::unavailable(),
        }
    }
}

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
