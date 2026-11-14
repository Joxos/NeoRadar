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
    /// Accepts the old spelling while parsing fixtures; new files use `negative`.
    pub fn from_code(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "none" => Some(Self::None),
            "positive" => Some(Self::Positive),
            "negative" | "negtive" => Some(Self::Negative),
            "cheater" => Some(Self::Cheater),
            _ => None,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Positive => "positive",
            Self::Negative => "negative",
            Self::Cheater => "cheater",
        }
    }

    pub fn label_zh(self) -> &'static str {
        match self {
            Self::None => "无",
            Self::Positive => "正向关注",
            Self::Negative => "负向关注",
            Self::Cheater => "作弊嫌疑",
        }
    }
}
