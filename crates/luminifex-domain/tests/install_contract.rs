//! `fexarium.json` at the root is what the installer reads: it must agree with
//! the project, or a release cannot be installed.

use std::path::Path;

#[test]
fn the_install_contract_agrees_with_the_project() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let text = std::fs::read_to_string(root.join("fexarium.json")).unwrap();
    let contract: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(contract["version"], env!("CARGO_PKG_VERSION"));
    assert_eq!(contract["check"]["expect_prefix"], "luminifex ");
    assert_eq!(
        contract["data_dirs"],
        serde_json::json!(["%LOCALAPPDATA%\\Fexarium\\Luminifex"])
    );
}
