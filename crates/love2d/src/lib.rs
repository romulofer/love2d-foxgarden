//! LÖVE (love2d) support for FoxGarden, as an extension on top of Lua.
//!
//! Contributes no language (Lua is `foxgarden-lua`'s). It adds a build tool
//! that runs the game with `love`, and a run marker on the files defining
//! LÖVE's callbacks, which the Lua extension leaves unmarked. The LÖVE API for
//! the language server and a project scaffold are still to come.

use std::path::Path;

use fg_extension::{
    BuildProblem, BuildToolContribution, Capability, CommandSpec, Contributions, Extension, ExtensionManifest, RunSpec, RunTarget,
    CURRENT_SCHEMA_VERSION,
};

mod game;
mod run;

/// The build tool that runs a LÖVE game: there is nothing to build, so it
/// only launches the game folder.
pub const LOVE_TOOL: &str = "love";
/// The language this extension marks files of, `foxgarden-lua`'s id.
const LUA: &str = "lua";

/// Files that say a folder is a LÖVE game: its configuration, and the entry
/// file `love` looks for. A plain Lua project with a `main.lua` matches too;
/// the Lua extension registers first, so its tool keeps such a project, and
/// this one is reached through its own run markers
/// (`Registry::detect_build_tool_of`).
const MARKER_FILES: [&str; 2] = ["conf.lua", run::MAIN_FILE];

pub struct Love2dExtension;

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
            ..Contributions::default()
        }
    }

    fn run_targets(&self, language_id: &str, tree: &tree_sitter::Tree, source: &str, file: &Path) -> Vec<RunTarget> {
        if language_id != LUA {
            return Vec::new();
        }
        game::game_target(tree, source, file)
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
