//! The manifest, as the core at the pinned commit reads it.

use toml::{Table, Value};

fn manifest() -> String {
    std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.toml")).unwrap_or_default()
}

#[test]
fn the_pinned_core_refuses_nothing_in_the_manifest() {
    let read: Result<lemonfiber_plugin::Manifest, _> = toml::from_str(&manifest());
    let refused: Vec<String> = match read {
        Ok(manifest) => lemonfiber_plugin::refusals(&manifest, &[])
            .into_iter()
            .map(|violation| format!("{}: {}", violation.location, violation.message))
            .collect(),
        Err(why) => vec![why.to_string()],
    };
    assert!(refused.is_empty(), "{refused:#?}");
}

/// The release and digest of the service an adapter service fronts, the release its image
/// is built on where it names one and its tag otherwise, or none where no service fronts
/// another.
fn fronted(manifest: &Table) -> Option<(String, String)> {
    let services = manifest.get("service")?.as_array()?;
    let id = services
        .iter()
        .find_map(|service| service.get("fronts").and_then(Value::as_str))?;
    let pinned = services
        .iter()
        .find(|service| service.get("id").and_then(Value::as_str) == Some(id))?;
    let text = |key: &str| pinned.get(key).and_then(Value::as_str).map(str::to_owned);
    let built_on = pinned
        .get("built_on")
        .and_then(|built_on| built_on.get("release"))
        .and_then(Value::as_str)
        .map(str::to_owned);
    Some((built_on.or_else(|| text("tag"))?, text("digest")?))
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

#[test]
fn the_adapter_stands_in_the_network_of_the_guard_it_fronts() {
    let read: Result<lemonfiber_plugin::Manifest, _> = toml::from_str(&manifest());
    let standing: Vec<(String, bool)> = read
        .map(|manifest| manifest.services)
        .unwrap_or_default()
        .iter()
        .filter(|service| service.fronts.as_deref() == Some("wireguard"))
        .map(|service| {
            let fronted = service
                .network
                .as_ref()
                .is_some_and(|network| network.fronted);
            (service.id.clone(), fronted)
        })
        .collect();
    assert_eq!(standing, [("wireguard-adapter".to_owned(), true)]);
}

/// Each secret the manifest declares that `service` is handed, in its environment or as the
/// credential of what it fronts.
fn handed(manifest: &Table, service: &str) -> Vec<String> {
    let declared: Vec<&str> = manifest
        .get("secret")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|secret| secret.get("id")?.as_str())
        .collect();
    let written = manifest
        .get("service")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|one| one.get("id").and_then(Value::as_str) == Some(service))
        .map(ToString::to_string)
        .unwrap_or_default();
    declared
        .into_iter()
        .filter(|id| written.contains(&format!("secret = \"{id}\"")))
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_adapter_is_handed_no_secret_and_the_guard_both() {
    let manifest: Table = manifest().parse().unwrap_or_default();
    assert_eq!(handed(&manifest, "wireguard-adapter"), Vec::<String>::new());
    assert_eq!(
        handed(&manifest, "wireguard"),
        ["private-key", "preshared-key"]
    );
}
