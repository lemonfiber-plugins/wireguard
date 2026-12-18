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

/// The digest of the image the service of the plugin's own id runs, which the adapter
/// fronts.
fn own_digest(manifest: &Table) -> Option<String> {
    let id = manifest.get("plugin")?.get("id")?.as_str()?;
    manifest
        .get("service")?
        .as_array()?
        .iter()
        .find(|service| service.get("id").and_then(Value::as_str) == Some(id))?
        .get("digest")?
        .as_str()
        .map(str::to_owned)
}

#[test]
fn the_adapter_names_the_image_of_the_guard_it_fronts() {
    let named: Vec<String> = wireguard_adapter::adapter::about()
        .releases
        .into_iter()
        .map(|release| release.digest)
        .collect();
    let own = own_digest(&manifest().parse().unwrap_or_default());
    assert_eq!(own.as_deref(), Some(wireguard_adapter::adapter::DIGEST));
    assert_eq!(named, own.into_iter().collect::<Vec<_>>());
}
