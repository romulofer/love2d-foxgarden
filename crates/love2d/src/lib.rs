//! LÖVE (love2d) support for FoxGarden, as an extension on top of Lua.
//!
//! Contributes no language (Lua is `foxgarden-lua`'s). It adds a build tool
//! that runs the game with `love`, a run marker on the files defining LÖVE's
//! callbacks, which the Lua extension leaves unmarked, the LÖVE API for the Lua
//! language server, and the new-project template of a game.

use std::path::{Path, PathBuf};

use fg_extension::{
    BuildProblem, BuildToolContribution, Capability, CommandSpec, Contributions, Extension, ExtensionManifest, RunSpec, RunTarget,
    ScaffoldSpec, CURRENT_SCHEMA_VERSION,
};

mod api;
mod game;
mod project;
mod run;
mod scaffold;

/// The build tool that runs a LÖVE game: there is nothing to build, so it
/// only launches the game folder.
pub const LOVE_TOOL: &str = "love";
/// The language this extension marks files of, `foxgarden-lua`'s id.
const LUA: &str = "lua";

/// Files that say a folder is a LÖVE game: its configuration, and the entry
/// file `love` looks for. A plain Lua project with a `main.lua` matches too;
/// the Lua extension registers first, so its tool keeps such a project (and
/// runs a game's tests too), and this one is reached by what it runs: a game's
/// folder (`Registry::tool_to_run`).
const MARKER_FILES: [&str; 2] = ["conf.lua", run::MAIN_FILE];

/// LÖVE. The new-project template is written in the language of the Lua
/// extension, so a host that runs without that one registers this with
/// [`Love2dExtension::without_scaffold`].
pub struct Love2dExtension {
    scaffold: bool,
}

impl Love2dExtension {
    pub fn new() -> Self {
        Self { scaffold: true }
    }

    /// Everything but the new-project template.
    pub fn without_scaffold() -> Self {
        Self { scaffold: false }
    }
}

impl Default for Love2dExtension {
    fn default() -> Self {
        Self::new()
    }
}

impl Extension for Love2dExtension {
    fn manifest(&self) -> ExtensionManifest {
        ExtensionManifest {
            id: "love2d".to_string(),
            name: "LÖVE".to_string(),
            version: env!("CARGO_PKG_VERSION").to_string(),
            schema_version: CURRENT_SCHEMA_VERSION,
        }
    }

    /// `love` is a program this extension starts.
    fn capabilities(&self) -> Vec<Capability> {
        vec![Capability::ProcessExec]
    }

    fn contributions(&self) -> Contributions {
        Contributions {
            build_tools: vec![BuildToolContribution {
                id: LOVE_TOOL.to_string(),
                display_name: "LÖVE".to_string(),
                marker_files: MARKER_FILES.map(str::to_string).to_vec(),
            }],
            scaffolds: if self.scaffold { scaffold::contributions() } else { Vec::new() },
            ..Contributions::default()
        }
    }

    fn scaffold_files(&self, spec: &ScaffoldSpec) -> Option<Vec<(PathBuf, String)>> {
        if self.scaffold { scaffold::scaffold_files(spec) } else { None }
    }

    fn server_settings(&self, server_id: &str, project_root: &Path) -> Option<String> {
        (server_id == api::LUA_LS && !project::games_in(project_root).is_empty()).then(|| api::SETTINGS.to_string())
    }

    fn run_targets(&self, language_id: &str, tree: &tree_sitter::Tree, source: &str, file: &Path) -> Vec<RunTarget> {
        if language_id != LUA {
            return Vec::new();
        }
        game::game_target(tree, source, file)
    }

    fn run_tool(&self, project_root: &Path, entry_point: &str) -> Option<String> {
        project::is_game_entry(project_root, entry_point).then(|| LOVE_TOOL.to_string())
    }

    fn project_entry_points(&self, project_root: &Path) -> Vec<RunTarget> {
        project::games_in(project_root).iter().map(|folder| game::target(folder, 0)).collect()
    }

    fn run_command(&self, tool_id: &str, project_root: &Path, run: &RunSpec) -> Option<Result<CommandSpec, String>> {
        (tool_id == LOVE_TOOL).then(|| Ok(run::command(project_root, run)))
    }

    fn parse_build_output_line(&self, tool_id: &str, line: &str) -> Option<BuildProblem> {
        (tool_id == LOVE_TOOL).then(|| run::parse_error_line(line)).flatten()
    }
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod lib_test;
