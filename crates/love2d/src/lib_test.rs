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

#[test]
fn a_folder_with_main_lua_or_conf_lua_is_a_love_game() {
    let mut registry = Registry::new();
    registry.register(Box::new(Love2dExtension)).unwrap();
    for marker in ["main.lua", "conf.lua"] {
        let game = tempfile::tempdir().unwrap();
        std::fs::write(game.path().join(marker), "").unwrap();
        let tool = registry.detect_build_tool_of(game.path(), "love2d").expect(marker);
        assert_eq!(tool.display_name, "LÖVE");
    }
}

#[test]
fn only_lua_files_are_asked_for_markers() {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_lua::LANGUAGE.into()).unwrap();
    let source = "function love.load() end\n";
    let tree = parser.parse(source, None).unwrap();
    let file = Path::new("/p/main.lua");
    assert_eq!(Love2dExtension.run_targets(LUA, &tree, source, file).len(), 1);
    assert!(Love2dExtension.run_targets("python", &tree, source, file).is_empty());
}

#[test]
fn only_the_love_tool_reads_output_and_launches() {
    let line = "Error: main.lua:2: boom";
    assert!(Love2dExtension.parse_build_output_line(LOVE_TOOL, line).is_some());
    assert!(Love2dExtension.parse_build_output_line("lua", line).is_none());
    assert!(Love2dExtension.run_command("lua", Path::new("/p"), &RunSpec::default()).is_none());
}
