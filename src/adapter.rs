//! What this adapter says it is, and the kit that serves its contract.

use std::sync::Arc;

use lemonfiber_adapter_kit::Kit;
use lemonfiber_contract::adapter::{About, Release, Statement};
use lemonfiber_contract::capabilities::network::egress;
use lemonfiber_contract::Spoken;

use crate::wireguard::WireGuard;

/// The upstream this adapter fronts, as its project names itself.
pub const UPSTREAM: &str = "WireGuard";

include!(concat!(env!("OUT_DIR"), "/fronted.rs"));

/// The minor of `network.egress-guard` this adapter knows every operation and field up to.
const EGRESS_GUARD_MINOR: u32 = 0;

/// Each contract this adapter speaks, offering every operation of it.
const SPEAKS: &[Spoken] = &[egress::speaking(EGRESS_GUARD_MINOR)];

/// What this adapter states of itself: what it speaks and offers, and the releases it supports.
fn statement() -> Statement {
    Statement {
        speaks: SPEAKS,
        upstream: UPSTREAM,
        releases: RELEASES.iter().map(release).collect(),
    }
}

/// What this adapter says it is.
#[must_use]
pub fn about() -> About {
    statement().about()
}

/// One release the adapter supports, from its release and digest.
fn release(&(version, digest): &(&str, &str)) -> Release {
    Release {
        version: version.to_owned(),
        digest: digest.to_owned(),
    }
}

/// The contract, served from `guard` under `key`.
#[must_use]
pub fn kit(key: String, guard: Arc<WireGuard>) -> Kit {
    Kit::new(key, statement()).serving(egress::served(guard))
}

#[cfg(test)]
mod tests;
