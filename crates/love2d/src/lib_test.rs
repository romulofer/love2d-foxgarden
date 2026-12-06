use fg_extension::Registry;

use super::*;

#[test]
fn the_manifest_names_the_extension() {
    let manifest = Love2dExtension.manifest();
    assert_eq!(manifest.id, "love2d");
    assert_eq!(manifest.name, "LÖVE");
    assert_eq!(manifest.schema_version, CURRENT_SCHEMA_VERSION);
}

#[test]
fn the_extension_registers() {
    let mut registry = Registry::new();
    registry.register(Box::new(Love2dExtension)).unwrap();
}
