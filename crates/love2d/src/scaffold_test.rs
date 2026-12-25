use super::*;

fn spec(name: &str) -> ScaffoldSpec {
    ScaffoldSpec {
        build_tool_id: LOVE_TOOL.to_string(),
        language_id: LUA.to_string(),
        name: name.to_string(),
        ..ScaffoldSpec::default()
    }
}

#[test]
fn a_new_game_is_one_that_love_runs() {
    let project = tempfile::tempdir().unwrap();
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_lua::LANGUAGE.into()).unwrap();
    for (file, text) in scaffold_files(&spec("breakout")).unwrap() {
        if file.extension().is_some_and(|extension| extension == "lua") {
            assert!(!parser.parse(&text, None).unwrap().root_node().has_error(), "{}", file.display());
        }
        std::fs::write(project.path().join(file), text).unwrap();
    }
    assert_eq!(crate::project::games_in(project.path()), [project.path()]);
    let conf = std::fs::read_to_string(project.path().join("conf.lua")).unwrap();
    assert!(conf.contains("t.window.title = \"breakout\""), "{conf}");
}

#[test]
fn a_name_with_quotes_stays_one_string() {
    assert!(conf(r#"my "game""#).contains(r#"t.identity = "my \"game\""#));
}

#[test]
fn another_kind_of_project_is_not_loves_to_write() {
    let other = ScaffoldSpec { build_tool_id: "maven".to_string(), ..spec("x") };
    assert_eq!(scaffold_files(&other), None);
}
