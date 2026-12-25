//! Which folders of a project are LÖVE games, told by the files in them and
//! without any of them being open.

use std::path::{Path, PathBuf};

use crate::run::{game_dir, MAIN_FILE};

const CONF_FILE: &str = "conf.lua";

/// The games of the project at `project_root`: itself, else the folders right in
/// it that are one (`game/`, or a library's demos), by name.
pub(crate) fn games_in(project_root: &Path) -> Vec<PathBuf> {
    if is_game(project_root) {
        return vec![project_root.to_path_buf()];
    }
    let Ok(entries) = std::fs::read_dir(project_root) else { return Vec::new() };
    let mut games: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).filter(|folder| is_game(folder)).collect();
    games.sort();
    games
}

/// Whether `love` runs `folder`: it holds a `main.lua`, and that file or the
/// `conf.lua` beside it mentions the `love` table, which a plain Lua program
/// does not have.
fn is_game(folder: &Path) -> bool {
    let mentions_love = |name: &str| std::fs::read_to_string(folder.join(name)).is_ok_and(|text| text.contains("love."));
    folder.join(MAIN_FILE).is_file() && (mentions_love(CONF_FILE) || mentions_love(MAIN_FILE))
}

/// Whether `entry_point` is one of this extension's: a folder, in a game with a
/// `main.lua` for `love` to run.
pub(crate) fn is_game_entry(project_root: &Path, entry_point: &str) -> bool {
    let folder = Path::new(entry_point);
    !entry_point.is_empty() && folder.is_dir() && game_dir(folder, project_root).join(MAIN_FILE).is_file()
}

#[cfg(test)]
#[path = "project_test.rs"]
mod project_test;
