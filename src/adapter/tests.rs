use std::sync::Arc;

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use lemonfiber_adapter_kit::testing::unborne;
use lemonfiber_contract::adapter::{about_path, ready_path, About};
use lemonfiber_contract::capabilities::network::egress;
use tower::ServiceExt as _;

use super::{about, kit, release, RELEASES, UPSTREAM};
use crate::wireguard::WireGuard;

fn path(operation: &str) -> String {
    lemonfiber_contract::path(egress::CAPABILITY, egress::MAJOR, operation)
}

fn a_key() -> String {
    ('e'..='t').collect()
}

fn listed() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("wireguard-adapter-kit-{}", std::process::id()))
}

async fn answered(path: &str, key: Option<&str>) -> (StatusCode, Vec<u8>) {
    let method = if path.starts_with("/lemonfiber/adapter/") {
        "GET"
    } else {
        "POST"
    };
    let mut request = Request::builder().method(method).uri(path);
    if let Some(key) = key {
        request = request.header(header::AUTHORIZATION, format!("Bearer {key}"));
    }
    let Ok(request) = request.body(Body::from(if method == "GET" { "" } else { "{}" })) else {
        return (StatusCode::IM_A_TEAPOT, Vec::new());
    };
    let guard = Arc::new(WireGuard::new(&listed()));
    let Ok(response) = kit(a_key(), guard).router().oneshot(request).await;
    let status = response.status();
    let bytes = axum::body::to_bytes(response.into_body(), usize::MAX)
        .await
        .map(|bytes| bytes.to_vec())
        .unwrap_or_default();
    (status, bytes)
}

#[tokio::test]
async fn it_answers_every_operation_it_says_it_offers_and_no_other() {
    let guard = Arc::new(WireGuard::new(&listed()));

    assert_eq!(
        unborne(&kit(a_key(), guard), &[]).await,
        Vec::<String>::new()
    );
}

#[test]
fn it_speaks_the_egress_guard_contract_and_names_the_releases_its_recordings_were_taken_from() {
    let said = about();
    assert_eq!(said.speaks, ["network.egress-guard@1"]);
    assert_eq!(said.upstream, UPSTREAM);
    assert_eq!(
        said.releases
            .iter()
            .map(|release| (release.version.as_str(), release.digest.as_str()))
            .collect::<Vec<_>>(),
        RELEASES
    );
}

#[test]
fn a_release_is_its_tag_and_the_digest_beside_it() {
    let said = release(&("1.0.20260223-r0-ls134", "sha256:8788"));
    assert_eq!(
        (said.version.as_str(), said.digest.as_str()),
        ("1.0.20260223-r0-ls134", "sha256:8788")
    );
}

#[tokio::test]
async fn about_and_readiness_are_answered_under_the_plugin_s_key() {
    let key = a_key();
    let (status, body) = answered(&about_path(), Some(&key)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<About>(&body).ok(), Some(about()));
    assert_eq!(
        answered(&ready_path(), Some(&key)).await,
        (StatusCode::OK, b"true".to_vec())
    );
}

#[tokio::test]
async fn nothing_is_answered_without_the_key_or_under_another() {
    for key in [None, Some("another")] {
        let (status, _) = answered(&path("up"), key).await;
        assert_eq!(status, StatusCode::UNAUTHORIZED);
    }
}

#[tokio::test]
async fn the_tunnel_is_answered_over_the_contract() {
    let _ = std::fs::write(
        listed(),
        "   wg0:    1480 10 0 0 0 0 0 0 2960 20 0 0 0 0 0 0\n",
    );
    let key = a_key();
    let (status, body) = answered(&path("up"), Some(&key)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(serde_json::from_slice::<bool>(&body).ok(), Some(false));
    let secured = answered(&path("secure"), Some(&key)).await;
    assert_eq!(secured, (StatusCode::OK, b"null".to_vec()));
    let _ = std::fs::remove_file(listed());
}
