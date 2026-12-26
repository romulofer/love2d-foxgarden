//! Which folders of a project are LÖVE games, told by the files in them and
//! without any of them being open.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};

use crate::run::{game_dir, MAIN_FILE};

const CONF_FILE: &str = "conf.lua";

/// How many folders are looked in for games. Without a bound, a project opened
/// on a whole disk would never be done.
const MAX_FOLDERS: usize = 2_000;

/// Folders that hold what was downloaded or built.
const SKIPPED: [&str; 6] = ["node_modules", "lua_modules", "target", "build", "dist", "out"];

/// The games of the project at `project_root`: itself, else the folders below it
/// that are one (`game/`, or a library's `examples/`), by name. What is inside
/// of a game is a part of it.
pub(crate) fn games_in(project_root: &Path) -> Vec<PathBuf> {
    if is_game(project_root) {
        return vec![project_root.to_path_buf()];
    }
    let mut games = Vec::new();
    // The nearer ones first, should there be too many.
    let mut folders = VecDeque::from([project_root.to_path_buf()]);
    let mut left = MAX_FOLDERS;
    while let Some(folder) = folders.pop_front() {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = entry.file_name();
            let is_skipped = name.to_str().is_none_or(|name| name.starts_with('.') || SKIPPED.contains(&name));
            // A link is not followed: it may lead back up.
            if is_skipped || left == 0 || !entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                continue;
            }
            left -= 1;
            let folder = entry.path();
            if is_game(&folder) { games.push(folder) } else { folders.push_back(folder) }
        }
    }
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
