use super::*;

fn targets(source: &str) -> Vec<RunTarget> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_lua::LANGUAGE.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    game_target(&tree, source, Path::new("/p/mygame/main.lua"))
}

#[test]
fn the_marker_sits_on_love_load_and_names_the_game_folder() {
    let found = targets("local x = 0\n\nfunction love.update(dt)\n  x = x + dt\nend\n\nfunction love.load()\nend\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 6);
    assert_eq!(found[0].kind, RunKind::Main);
    assert_eq!(found[0].entry_point, "/p/mygame");
    assert_eq!(found[0].label, "mygame");
}

#[test]
fn without_love_load_the_first_callback_is_marked() {
    let found = targets("local t = 0\nlove.draw = function()\nend\nfunction love.update(dt) end\n");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].line, 1);
    assert_eq!(targets("function love:quit()\nend\n")[0].line, 0, "a method callback counts too");
}

#[test]
fn a_file_without_love_callbacks_is_not_a_game() {
    assert!(targets("").is_empty());
    assert!(targets("print('hello')\n").is_empty());
    assert!(targets("local M = {}\nfunction M.load() end\nreturn M\n").is_empty());
    assert!(targets("local lovely = {}\nfunction lovely.load() end\n").is_empty(), "only the `love` table counts");
    assert!(targets("love.graphics.setColor(1, 0, 0)\n").is_empty(), "a call is not a definition");
    assert!(targets("function setup()\n  function love.load() end\nend\n").is_empty(), "only at top level");
}
