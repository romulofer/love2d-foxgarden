use super::*;

fn write(root: &Path, file: &str, text: &str) {
    let path = root.join(file);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

#[test]
fn a_project_with_a_games_main_file_is_the_game() {
    let project = tempfile::tempdir().unwrap();
    write(project.path(), "main.lua", "require 'src.game'\n");
    assert!(games_in(project.path()).is_empty(), "nothing says that it is LÖVE's");

    write(project.path(), "conf.lua", "function love.conf(t) end\n");
    write(project.path(), "demo/main.lua", "function love.draw() end\n");
    assert_eq!(games_in(project.path()), [project.path()], "a game in it is a part of it");
}

#[test]
fn the_games_below_a_project_are_its_games() {
    let project = tempfile::tempdir().unwrap();
    write(project.path(), "game/main.lua", "function love.load() end\n");
    write(project.path(), "demo/main.lua", "love.graphics.print('hi')\n");
    write(project.path(), "tools/main.lua", "print('not a game')\n");
    write(project.path(), "src/player.lua", "function love.keypressed() end\n");
    write(project.path(), "examples/2d/showcase/main.lua", "function love.load() end\n");
    write(project.path(), "examples/2d/showcase/inner/main.lua", "function love.load() end\n");
    write(project.path(), "node_modules/a/main.lua", "function love.load() end\n");
    let games = ["demo", "examples/2d/showcase", "game"].map(|game| project.path().join(game));
    assert_eq!(games_in(project.path()), games);
}

#[test]
fn only_a_folder_of_a_game_is_an_entry_point() {
    let project = tempfile::tempdir().unwrap();
    write(project.path(), "examples/showcase/main.lua", "");
    write(project.path(), "examples/showcase/src/states.lua", "");
    write(project.path(), "docs/readme.md", "");
    let is_entry = |path: &str| is_game_entry(project.path(), &project.path().join(path).display().to_string());
    assert!(is_entry("examples/showcase"));
    assert!(is_entry("examples/showcase/src"), "its files run the whole game");
    assert!(!is_entry("examples/showcase/main.lua"), "a file is plain Lua's");
    assert!(!is_entry("docs"));
    assert!(!is_game_entry(project.path(), ""));
    assert!(!is_game_entry(project.path(), "com.example.App"));
}
