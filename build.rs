//! The releases of the image the adapter fronts, read from `plugin.toml`, the one place
//! they are pinned: the release and digest of the service an adapter service `fronts`,
//! or none where no service of the manifest fronts another. The release is the one the
//! image is built on where it names one in `built_on`, and its tag otherwise.

use std::error::Error;
use std::path::Path;

/// The manifest the releases are read from.
const MANIFEST: &str = "plugin.toml";

/// The file the releases are written into, in Cargo's output directory.
const WRITTEN: &str = "fronted.rs";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed={MANIFEST}");
    let manifest: toml::Table = std::fs::read_to_string(MANIFEST)?.parse()?;
    let services: Vec<&toml::Table> = manifest
        .get("service")
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_table)
        .collect();
    let fronted = services
        .iter()
        .find_map(|service| service.get("fronts").and_then(toml::Value::as_str));
    let mut release = String::new();
    if let Some(fronted) = fronted {
        let pinned = services
            .iter()
            .find(|service| service.get("id").and_then(toml::Value::as_str) == Some(fronted))
            .ok_or_else(|| format!("plugin.toml has no service {fronted}"))?;
        let digest = pinned
            .get("digest")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| format!("plugin.toml pins no digest for {fronted}"))?;
        let tag = pinned
            .get("built_on")
            .and_then(|built_on| built_on.get("release"))
            .or_else(|| pinned.get("tag"))
            .and_then(toml::Value::as_str)
            .ok_or_else(|| format!("plugin.toml tags no release for {fronted}"))?;
        release = format!("({tag:?}, {digest:?})");
    }
    std::fs::write(
        Path::new(&std::env::var("OUT_DIR")?).join(WRITTEN),
        format!(
            "/// Each release of the image the adapter fronts, as `plugin.toml` names the release it is built on or tags it, with the digest its recordings were taken from.\npub const RELEASES: &[(&str, &str)] = &[{release}];\n"
        ),
    )?;
    Ok(())
}
