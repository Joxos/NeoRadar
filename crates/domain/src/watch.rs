//! Local watch-list markers attached to participants.
//!
//! The rewrite starts with an empty watch list; the parser accepts the legacy
//! `Negtive` spelling only so test fixtures remain readable.

use serde::{Deserialize, Serialize};

/// Local watch-list marker. There is intentionally no legacy `Negtive` spelling:
/// the rewrite does not import old user data.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WatchStatus {
    #[default]
    None,
    Positive,
    Negative,
    Cheater,
}

impl WatchStatus {
    /// Parse persisted values, including the legacy `negtive` spelling.
    pub fn from_code(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "none" => Some(Self::None),
            "positive" => Some(Self::Positive),
            "negative" | "negtive" => Some(Self::Negative),
            "cheater" => Some(Self::Cheater),
            _ => None,
        }
    }

    /// Canonical value written to the watch-list file.
    pub fn code(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Positive => "positive",
            Self::Negative => "negative",
            Self::Cheater => "cheater",
        }
    }
}
