use super::*;

fn spec(entry_point: &Path) -> RunSpec {
    RunSpec {
        entry_point: entry_point.display().to_string(),
        ..RunSpec::default()
    }
}

/// A `PATH` of one directory holding the given programs.
fn path_with(programs: &[&str]) -> (tempfile::TempDir, std::ffi::OsString) {
    let dir = tempfile::tempdir().unwrap();
    for program in programs {
        let file = if cfg!(windows) { format!("{program}.exe") } else { (*program).to_string() };
        std::fs::write(dir.path().join(file), "").unwrap();
    }
    let path = std::env::join_paths([dir.path()]).unwrap();
    (dir, path)
}

#[test]
fn a_callback_file_in_a_subfolder_runs_the_folder_holding_main_lua() {
    let project = tempfile::tempdir().unwrap();
    let game = project.path().join("game");
    std::fs::create_dir_all(game.join("src/states")).unwrap();
    std::fs::write(game.join(MAIN_FILE), "require 'src.states.play'\n").unwrap();
    assert_eq!(game_dir(&game.join("src/states"), project.path()), game);
    assert_eq!(game_dir(&game, project.path()), game);
}

#[test]
fn the_search_for_main_lua_stops_at_the_project_root() {
    let outer = tempfile::tempdir().unwrap();
    std::fs::write(outer.path().join(MAIN_FILE), "").unwrap();
    let project = outer.path().join("project");
    let folder = project.join("src");
    std::fs::create_dir_all(&folder).unwrap();
    assert_eq!(game_dir(&folder, &project), folder, "no main.lua inside the project: the folder itself");
}

#[test]
fn love_on_the_path_is_found_else_the_plain_name() {
    let (dir, path) = path_with(&["love"]);
    let expected = dir.path().join(if cfg!(windows) { "love.exe" } else { "love" });
    let no_bundle = Path::new("/nonexistent/love.app/Contents/MacOS/love");
    assert_eq!(love_on(Some(&path), no_bundle), expected);
    let (_empty, nothing) = path_with(&[]);
    assert_eq!(love_on(Some(&nothing), no_bundle), PathBuf::from("love"));
    assert_eq!(love_on(None, no_bundle), PathBuf::from("love"));
}

#[test]
fn the_game_runs_in_its_folder_with_love_options_before_it_and_game_arguments_after() {
    let project = tempfile::tempdir().unwrap();
    std::fs::write(project.path().join(MAIN_FILE), "").unwrap();
    let (_none, path) = path_with(&[]);
    let run = RunSpec {
        vm_args: "--console".to_string(),
        program_args: "--level 2".to_string(),
        env: vec![("DEBUG".to_string(), "1".to_string())],
        ..spec(project.path())
    };
    let command = command_with(project.path(), &run, Some(&path), Path::new("/usr/bin/love"));
    assert_eq!(command.program, PathBuf::from("/usr/bin/love"));
    let game = project.path().display().to_string();
    assert_eq!(command.args, ["--console", game.as_str(), "--level", "2"]);
    assert_eq!(command.cwd, project.path());
    assert_eq!(command.env, [("DEBUG".to_string(), "1".to_string())]);
}

#[test]
fn a_configured_working_directory_is_kept() {
    let project = tempfile::tempdir().unwrap();
    let (_none, path) = path_with(&[]);
    let run = RunSpec { working_dir: Some(PathBuf::from("/elsewhere")), ..spec(project.path()) };
    assert_eq!(command_with(project.path(), &run, Some(&path), Path::new("love")).cwd, PathBuf::from("/elsewhere"));
}

#[cfg(unix)]
#[test]
fn with_stdbuf_on_the_path_the_game_output_is_line_buffered() {
    let project = tempfile::tempdir().unwrap();
    let (dir, path) = path_with(&["stdbuf"]);
    let command = command_with(project.path(), &spec(project.path()), Some(&path), Path::new("/usr/bin/love"));
    assert_eq!(command.program, dir.path().join("stdbuf"));
    let game = project.path().display().to_string();
    assert_eq!(command.args, ["-oL", "/usr/bin/love", game.as_str()]);
}

#[test]
fn a_runtime_error_names_the_file_relative_to_the_game_folder() {
    let problem = parse_error_line("Error: main.lua:6: attempt to call local 'x' (a nil value)").unwrap();
    assert_eq!(problem.path, PathBuf::from("main.lua"));
    assert_eq!(problem.line, 6);
    assert_eq!(problem.column, 1);
    assert_eq!(problem.severity, ProblemSeverity::Error);
    assert_eq!(problem.message, "attempt to call local 'x' (a nil value)");
}

#[test]
fn a_syntax_error_names_the_file_it_is_in() {
    let problem = parse_error_line("Error: Syntax error: src/player.lua:3: '<name>' expected near '='").unwrap();
    assert_eq!(problem.path, PathBuf::from("src/player.lua"));
    assert_eq!(problem.line, 3);
    assert_eq!(problem.message, "'<name>' expected near '='");
}

#[test]
fn a_path_holding_lua_and_colons_is_split_at_the_line_number() {
    let problem = parse_error_line("Error: my.lua: dir/a.lua:12: boom").unwrap();
    assert_eq!(problem.path, PathBuf::from("my.lua: dir/a.lua"));
    assert_eq!(problem.line, 12);
}

#[test]
fn traceback_and_other_lines_are_not_problems() {
    assert!(parse_error_line("\tmain.lua:6: in function 'update'").is_none());
    assert!(parse_error_line("stack traceback:").is_none());
    assert!(parse_error_line("Error: table: 0x75083050f428").is_none());
    assert!(parse_error_line("hello from load").is_none());
    assert!(parse_error_line("lua: main.lua:3: boom").is_none(), "plain Lua's errors are the Lua tool's");
}
