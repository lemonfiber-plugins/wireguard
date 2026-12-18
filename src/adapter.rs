//! What this adapter says it is, and the kit that serves its contract.

use std::sync::Arc;

use lemonfiber_adapter_kit::Kit;
use lemonfiber_contract::adapter::{About, Release};
use lemonfiber_contract::capabilities::network::egress;

use crate::wireguard::WireGuard;

/// The upstream this adapter fronts, as its project names itself.
pub const UPSTREAM: &str = "WireGuard";

include!(concat!(env!("OUT_DIR"), "/fronted.rs"));

/// What this adapter says it is: the contract it speaks and the release it supports.
#[must_use]
pub fn about() -> About {
    About {
        speaks: vec![lemonfiber_contract::spoken(
            egress::CAPABILITY,
            egress::MAJOR,
        )],
        upstream: UPSTREAM.to_owned(),
        releases: vec![Release {
            version: RELEASE.to_owned(),
            digest: DIGEST.to_owned(),
        }],
    }
}

/// The contract, served from `guard` under `key`.
#[must_use]
pub fn kit(key: String, guard: Arc<WireGuard>) -> Kit {
    Kit::new(key, about()).serving(egress::served(guard))
}

#[cfg(test)]
mod tests;
