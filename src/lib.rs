//! lemonfiber's adapter for WireGuard: the `network.egress-guard` contract, spoken from
//! inside the network namespace of the guard that runs the tunnel, read off the tunnel's
//! interface.

pub mod adapter;
pub mod wireguard;
