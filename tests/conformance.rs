//! Every conformance recording, held to the one judge the core reads recordings with, and
//! the contracts the adapter says it speaks.

use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn every_case_the_manifest_declares_passes_the_judge_the_core_reads_recordings_with() {
    assert_eq!(
        lemonfiber_plugin::conformance::unpassed(&root()),
        Vec::<String>::new()
    );
}

#[test]
fn the_adapter_says_it_speaks_each_contract_exactly_as_the_manifest_names_it() {
    assert_eq!(
        lemonfiber_plugin::conformance::unsaid(
            &root(),
            "wireguard-adapter",
            &wireguard_adapter::adapter::about().speaks
        ),
        Vec::<String>::new()
    );
}
