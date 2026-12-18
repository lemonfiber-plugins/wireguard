//! The manifest, as the core at the pinned commit reads it.

use toml::{Table, Value};

/// What the core says of a capability in `[requires]` it does not offer a plugin, which
/// the plugin verdict reports and does not fail on, since `targets.toml` claims no install.
const UNOFFERED: &str = "is not something this build offers a plugin";

fn manifest() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.toml")).unwrap_or_default()
}

#[test]
fn the_pinned_core_refuses_nothing_in_the_manifest_the_plugin_verdict_fails_on() {
    let read: Result<lemonfiber_plugin::Manifest, _> = toml::from_str(&manifest());
    let refused: Vec<String> = match read {
        Ok(manifest) => lemonfiber_plugin::refusals(&manifest, &[])
            .into_iter()
            .filter(|violation| !violation.message.contains(UNOFFERED))
            .map(|violation| format!("{}: {}", violation.location, violation.message))
            .collect(),
        Err(why) => vec![why.to_string()],
    };
    assert!(refused.is_empty(), "{refused:#?}");
}

/// The tag and digest of the service an adapter service fronts, or none where no
/// service fronts another.
fn fronted(manifest: &Table) -> Option<(String, String)> {
    let services = manifest.get("service")?.as_array()?;
    let id = services
        .iter()
        .find_map(|service| service.get("fronts").and_then(Value::as_str))?;
    let pinned = services
        .iter()
        .find(|service| service.get("id").and_then(Value::as_str) == Some(id))?;
    let text = |key: &str| pinned.get(key).and_then(Value::as_str).map(str::to_owned);
    Some((text("tag")?, text("digest")?))
}

#[test]
fn the_adapter_names_the_release_of_the_service_it_fronts_and_nothing_else() {
    let named: Vec<(String, String)> = wireguard_adapter::adapter::about()
        .releases
        .into_iter()
        .map(|release| (release.version, release.digest))
        .collect();
    let fronted = fronted(&manifest().parse().unwrap_or_default());
    assert_eq!(named, fronted.into_iter().collect::<Vec<_>>());
}
