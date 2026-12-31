//! WireGuard, read from inside the network namespace of the guard that runs it.
//!
//! The guard runs no control server, so nothing answers whether its tunnel is up. This
//! adapter shares the guard's network namespace and reads the tunnel's interface there:
//! the tunnel is up only where the interface exists and the bytes it has received grew
//! within the last [`WINDOW`]. The guard writes a persistent keepalive for every peer, so
//! a live peer adds received bytes even to an idle tunnel.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use lemonfiber_ports::service::{Applied, Failure, Tunnelling};
use tokio::sync::Mutex;

/// What every failure is blamed on.
pub const SERVICE: &str = "wireguard";

/// The tunnel's interface, as the guard names it.
pub const INTERFACE: &str = "wg0";

/// Where the kernel lists every interface of this network namespace with its counters.
pub const DEVICES: &str = "/proc/net/dev";

/// How long received bytes may stand still before the tunnel is down: WireGuard's
/// reject-after time of 180 seconds, the persistent keepalive of 25 and the rekey
/// timeout of 5.
pub const WINDOW: Duration = Duration::from_secs(180 + 25 + 5);

/// How often the counters are read between the core's questions.
pub const SAMPLED: Duration = Duration::from_secs(5);

/// The received-bytes counter of `/proc/net/dev`, the first after the interface's name.
const RECEIVED: usize = 0;

/// The tunnel's received bytes as last read, when that was, and the last reading they are
/// known to have grown after.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Seen {
    received: u64,
    read: Instant,
    grew: Option<Instant>,
}

/// One WireGuard guard, read through the interface list at `devices`.
pub struct WireGuard {
    devices: PathBuf,
    seen: Mutex<Option<Seen>>,
}

impl WireGuard {
    /// The guard whose interfaces are listed at `devices`.
    #[must_use]
    pub fn new(devices: &Path) -> Self {
        Self {
            devices: devices.to_path_buf(),
            seen: Mutex::new(None),
        }
    }

    /// Read the tunnel's received bytes now and say whether it is up at `now`, one reading
    /// at a time, so none is held to a later one.
    ///
    /// # Errors
    ///
    /// Returns [`Failure::Unavailable`] where the interface list cannot be read.
    pub async fn sample(&self, now: Instant) -> Result<bool, Failure> {
        let mut seen = self.seen.lock().await;
        let listed = tokio::fs::read_to_string(&self.devices)
            .await
            .map_err(|_| Failure::Unavailable {
                service: SERVICE.to_owned(),
            })?;
        let received = received(&listed, INTERFACE);
        *seen = observed(*seen, received, now);
        Ok(up(*seen, now))
    }
}

#[async_trait]
impl Tunnelling for WireGuard {
    async fn up(&self) -> Result<bool, Failure> {
        self.sample(Instant::now()).await
    }

    async fn forwarded(&self) -> Result<Option<u16>, Failure> {
        Ok(None)
    }

    async fn secure(&self) -> Result<Applied, Failure> {
        Ok(Applied::Now)
    }
}

/// The bytes `interface` has received, as `listed` says, or none where it is not listed.
fn received(listed: &str, interface: &str) -> Option<u64> {
    listed.lines().find_map(|line| {
        let (name, counters) = line.split_once(':')?;
        (name.trim() == interface).then_some(())?;
        counters.split_whitespace().nth(RECEIVED)?.parse().ok()
    })
}

/// What is known after reading `received` at `now`, where `seen` was known before.
///
/// A counter first read, or read lower than before because the interface was made anew,
/// says nothing of when it last grew. One that grew did so after the reading before, which
/// is the moment held, so the tunnel is never said up past [`WINDOW`].
fn observed(seen: Option<Seen>, received: Option<u64>, now: Instant) -> Option<Seen> {
    let received = received?;
    let grew = match seen {
        Some(before) if received > before.received => Some(before.read),
        Some(before) if received == before.received => before.grew,
        _ => None,
    };
    Some(Seen {
        received,
        read: now,
        grew,
    })
}

/// Whether the tunnel is up at `now`: its received bytes grew within [`WINDOW`].
fn up(seen: Option<Seen>, now: Instant) -> bool {
    seen.and_then(|seen| seen.grew)
        .is_some_and(|grew| now.saturating_duration_since(grew) <= WINDOW)
}

#[cfg(test)]
mod tests;
