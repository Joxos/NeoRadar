//! Remote statistics providers for NeoRadar.
//!
//! Providers implement [`neoradar_application::StatsProvider`] on top of the
//! [`http::HttpTransport`] port. The default stack is
//! [`wg::WgPublicProvider`] with [`vortex::VortexProvider`] as the auto-mode
//! fallback. Network access is injectable so provider behavior can be tested
//! without live requests.

pub mod common;
pub mod fallback;
pub mod http;
pub mod vortex;
pub mod wg;

pub use common::{ProviderError, group_participants};
pub use fallback::FallbackStatsProvider;
pub use http::{HttpTransport, ReqwestTransport, TransportOptions};
pub use vortex::{VortexOptions, VortexProvider};
pub use wg::{WgOptions, WgPublicProvider};

/// WG Public application id used by the desktop shell.
pub const WG_PUBLIC_APP_ID: &str = "447ec579e994976e39dec0e7d0bac644";
