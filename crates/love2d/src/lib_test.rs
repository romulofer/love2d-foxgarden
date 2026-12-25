use fg_extension::Registry;

use super::*;

#[test]
fn the_manifest_names_the_extension() {
    let manifest = Love2dExtension::new().manifest();
    assert_eq!(manifest.id, "love2d");
    assert_eq!(manifest.name, "LÖVE");
    assert_eq!(manifest.schema_version, CURRENT_SCHEMA_VERSION);
}

#[test]
fn the_extension_registers() {
    let mut registry = Registry::new();
    registry.register(Box::new(Love2dExtension::without_scaffold())).unwrap();
}

#[test]
fn a_folder_with_main_lua_or_conf_lua_is_a_love_game() {
    let mut registry = Registry::new();
    registry.register(Box::new(Love2dExtension::without_scaffold())).unwrap();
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
    assert_eq!(Love2dExtension::new().run_targets(LUA, &tree, source, file).len(), 1);
    assert!(Love2dExtension::new().run_targets("python", &tree, source, file).is_empty());
}

#[test]
fn only_the_love_tool_reads_output_and_launches() {
    let line = "Error: main.lua:2: boom";
    assert!(Love2dExtension::new().parse_build_output_line(LOVE_TOOL, line).is_some());
    assert!(Love2dExtension::new().parse_build_output_line("lua", line).is_none());
    assert!(Love2dExtension::new().run_command("lua", Path::new("/p"), &RunSpec::default()).is_none());
}

#[test]
fn a_game_runs_with_love_in_any_project_and_by_any_run_configuration() {
    let mut registry = Registry::new();
    registry.register(Box::new(Love2dExtension::without_scaffold())).unwrap();
    let project = tempfile::tempdir().unwrap();
    let game = project.path().join("examples/showcase");
    std::fs::create_dir_all(&game).unwrap();
    std::fs::write(game.join("main.lua"), "function love.draw() end\n").unwrap();
    let entry = game.display().to_string();
    assert!(registry.detect_build_tool_of(project.path(), "love2d").is_none(), "nothing of LÖVE's at the top");
    for asked in [None, Some("love2d")] {
        assert_eq!(registry.tool_to_run(project.path(), &entry, asked).unwrap().id, LOVE_TOOL);
    }
}

#[test]
fn a_game_is_run_without_any_of_its_files_open() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join("main.lua"), "function love.draw() end\n").unwrap();
    let found = Love2dExtension::new().project_entry_points(project.path());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].entry_point, project.path().display().to_string());
}

#[test]
fn only_the_lua_server_is_told_of_love_and_only_for_a_game() {
    let project = tempfile::tempdir().unwrap();
    assert_eq!(Love2dExtension::new().server_settings(api::LUA_LS, project.path()), None);
    std::fs::write(project.path().join("main.lua"), "function love.draw() end\n").unwrap();
    assert!(Love2dExtension::new().server_settings(api::LUA_LS, project.path()).unwrap().contains("love2d"));
    assert_eq!(Love2dExtension::new().server_settings("jedi", project.path()), None);
}

#[test]
fn the_new_project_template_is_offered_unless_the_host_leaves_it_out() {
    assert_eq!(Love2dExtension::new().contributions().scaffolds.len(), 1);
    assert!(Love2dExtension::without_scaffold().contributions().scaffolds.is_empty());
}
