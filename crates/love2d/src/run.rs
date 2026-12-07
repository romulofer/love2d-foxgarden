//! Running a LÖVE game: the folder `love` is given, the process that launches
//! it, and the error line LÖVE prints when the game fails.
//!
//! There is nothing to compile, so a run starts the game at once.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use fg_extension::{BuildProblem, CommandSpec, ProblemSeverity, RunSpec};

/// The file that makes a folder a LÖVE game: `love <folder>` runs it.
pub(crate) const MAIN_FILE: &str = "main.lua";

/// The LÖVE program inside the macOS app bundle, which installs nothing on
/// `PATH`.
const MACOS_BUNDLE: &str = "/Applications/love.app/Contents/MacOS/love";

/// The game `entry_point` (the folder of a file defining LÖVE callbacks)
/// belongs to: the nearest folder from it up to `project_root` that holds
/// `main.lua`, so a callback file under `src/` runs the whole game. Else the
/// folder itself, and LÖVE says what is missing.
pub(crate) fn game_dir(entry_point: &Path, project_root: &Path) -> PathBuf {
    entry_point
        .ancestors()
        .take_while(|dir| dir.starts_with(project_root))
        .find(|dir| dir.join(MAIN_FILE).is_file())
        .unwrap_or(entry_point)
        .to_path_buf()
}

/// The `love` program: the first on `PATH`, else the macOS app bundle's, else
/// the plain name, so a machine without LÖVE fails with a message that names
/// the program it could not find.
pub(crate) fn love() -> PathBuf {
    love_on(std::env::var_os("PATH").as_deref(), Path::new(MACOS_BUNDLE))
}

pub(crate) fn love_on(path: Option<&OsStr>, macos_bundle: &Path) -> PathBuf {
    let file = if cfg!(windows) { "love.exe" } else { "love" };
    on_path(path, file)
        .or_else(|| (cfg!(target_os = "macos") && macos_bundle.is_file()).then(|| macos_bundle.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("love"))
}

/// `stdbuf`, which makes the game's `print` reach the run panel as it is
/// printed. LÖVE's `print` writes through C's `stdout`, fully buffered on a
/// pipe, and unlike `lua` it takes no `-e` to turn that off before the game
/// starts. GNU coreutils ships it; where it is missing (macOS without
/// coreutils, Windows) output arrives when the game exits.
fn stdbuf_on(path: Option<&OsStr>) -> Option<PathBuf> {
    if cfg!(windows) { None } else { on_path(path, "stdbuf") }
}

fn on_path(path: Option<&OsStr>, file: &str) -> Option<PathBuf> {
    std::env::split_paths(path?).map(|dir| dir.join(file)).find(|candidate| candidate.is_file())
}

/// The process that runs the game `run.entry_point` belongs to. LÖVE's own
/// options go before the game folder and the game's arguments after it, where
/// `love.load` receives them. It starts in the game folder unless the run
/// configuration names another, so the relative paths in LÖVE's error lines
/// resolve against the folder they are relative to.
pub(crate) fn command(project_root: &Path, run: &RunSpec) -> CommandSpec {
    command_with(project_root, run, std::env::var_os("PATH").as_deref(), &love())
}

pub(crate) fn command_with(project_root: &Path, run: &RunSpec, path: Option<&OsStr>, love: &Path) -> CommandSpec {
    let game = game_dir(Path::new(&run.entry_point), project_root);
    let cwd = run.working_dir.clone().unwrap_or_else(|| game.clone());
    let mut spec = match stdbuf_on(path) {
        Some(stdbuf) => CommandSpec::new(stdbuf, cwd).arg("-oL").arg(love.display().to_string()),
        None => CommandSpec::new(love.to_path_buf(), cwd),
    }
    .args(run.vm_arguments())
    .arg(game.display().to_string())
    .args(run.program_arguments());
    for (key, value) in &run.env {
        spec = spec.env(key.clone(), value.clone());
    }
    spec
}

/// The error LÖVE prints when the game fails, loading or running:
/// `Error: main.lua:6: attempt to call local 'x' (a nil value)`, or
/// `Error: Syntax error: src/player.lua:3: '<name>' expected near '='`. The
/// path is relative to the game folder. The stack traceback lines after it
/// name callers, not the fault, so they are left as text; so is an error
/// raised with a value that is not a string (`Error: table: 0x...`).
pub(crate) fn parse_error_line(line: &str) -> Option<BuildProblem> {
    let rest = line.strip_prefix("Error: ")?;
    let rest = rest.strip_prefix("Syntax error: ").unwrap_or(rest);
    // The path may itself hold ": " or ".lua:", so the split is at the first
    // `.lua:<digits>: ` rather than at the first colon.
    let mut search = 0;
    while let Some(found) = rest[search..].find(".lua:") {
        let path_end = search + found + ".lua".len();
        let after = &rest[path_end + 1..];
        let digits = after.chars().take_while(char::is_ascii_digit).count();
        if digits > 0
            && let Some(message) = after[digits..].strip_prefix(": ")
        {
            return Some(BuildProblem {
                path: PathBuf::from(&rest[..path_end]),
                line: after[..digits].parse().ok()?,
                column: 1,
                severity: ProblemSeverity::Error,
                message: message.to_string(),
            });
        }
        search = path_end;
    }
    None
}

#[cfg(test)]
#[path = "run_test.rs"]
mod run_test;
