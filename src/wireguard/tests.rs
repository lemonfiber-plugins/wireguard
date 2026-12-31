use std::time::{Duration, Instant};

use lemonfiber_ports::service::{Applied, Failure, Tunnelling};

use super::{observed, received, up, Seen, WireGuard, INTERFACE, SAMPLED, WINDOW};

const LISTED: &str = "Inter-|   Receive                                                |  Transmit
 face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed
    lo:     120       2    0    0    0     0          0         0      120       2    0    0    0     0       0          0
  eth0:    5000      40    0    0    0     0          0         0     3000      30    0    0    0     0       0          0
   wg0:    1480      10    0    0    0     0          0         0     2960      20    0    0    0     0       0          0
";

fn listing(path: &std::path::Path, wg0: u64) {
    let text = LISTED.replace("   wg0:    1480", &format!("   wg0:{wg0:>8}"));
    let _ = std::fs::write(path, text);
}

fn a_listing(name: &str) -> std::path::PathBuf {
    std::env::temp_dir().join(format!("wireguard-adapter-{}-{name}", std::process::id()))
}

#[test]
fn the_tunnel_s_received_bytes_are_read_from_its_line_alone() {
    assert_eq!(received(LISTED, INTERFACE), Some(1480));
    assert_eq!(received(LISTED, "eth0"), Some(5000));
    assert_eq!(received(LISTED, "wg1"), None);
    assert_eq!(received("", INTERFACE), None);
    assert_eq!(received("   wg0: many", INTERFACE), None);
}

#[test]
fn a_counter_read_first_says_nothing_of_when_it_grew() {
    let now = Instant::now();
    let seen = observed(None, Some(1480), now);
    assert_eq!(
        seen,
        Some(Seen {
            received: 1480,
            read: now,
            grew: None
        })
    );
    assert!(!up(seen, now));
}

#[test]
fn the_tunnel_is_up_while_its_received_bytes_grew_within_the_window() {
    let then = Instant::now();
    let first = observed(None, Some(1480), then);
    let grown = observed(first, Some(1512), then);
    let still = observed(grown, Some(1512), then + WINDOW);
    assert!(up(grown, then));
    assert!(up(still, then + WINDOW));
    assert!(!up(still, then + WINDOW + Duration::from_secs(1)));
}

#[test]
fn bytes_that_grew_between_two_readings_count_from_the_first_of_them() {
    let first = Instant::now();
    let second = first + SAMPLED;
    let grown = observed(observed(None, Some(1480), first), Some(1512), second);
    let still = observed(grown, Some(1512), first + WINDOW);
    assert!(up(still, first + WINDOW));
    assert!(!up(still, first + WINDOW + Duration::from_secs(1)));
}

#[test]
fn an_interface_gone_or_made_anew_forgets_when_it_grew() {
    let then = Instant::now();
    let grown = observed(observed(None, Some(1480), then), Some(1512), then);
    assert_eq!(observed(grown, None, then), None);
    let anew = observed(grown, Some(32), then);
    assert_eq!(
        anew,
        Some(Seen {
            received: 32,
            read: then,
            grew: None
        })
    );
    assert!(!up(anew, then));
}

#[tokio::test]
async fn up_reads_the_interface_list_each_time_it_is_asked() {
    let path = a_listing("up");
    listing(&path, 1480);
    let guard = WireGuard::new(&path);
    let then = Instant::now();
    assert_eq!(guard.sample(then).await.ok(), Some(false));
    listing(&path, 1512);
    assert_eq!(guard.sample(then).await.ok(), Some(true));
    assert_eq!(guard.up().await.ok(), Some(true));
    let _ = std::fs::remove_file(&path);
}

#[tokio::test]
async fn a_tunnel_with_no_interface_is_down() {
    let path = a_listing("none");
    let _ = std::fs::write(&path, LISTED.replace("wg0", "wg9"));
    let guard = WireGuard::new(&path);
    assert_eq!(guard.up().await.ok(), Some(false));
    let _ = std::fs::remove_file(&path);
}

#[tokio::test]
async fn an_unreadable_interface_list_leaves_the_guard_unavailable() {
    let guard = WireGuard::new(&a_listing("absent"));
    assert!(matches!(
        guard.up().await,
        Err(Failure::Unavailable { service }) if service == "wireguard"
    ));
}

#[tokio::test]
async fn it_forwards_no_port_and_holds_no_control_credential() {
    let guard = WireGuard::new(&a_listing("unread"));
    assert_eq!(guard.forwarded().await.ok(), Some(None));
    assert_eq!(guard.secure().await.ok(), Some(Applied::Now));
}
