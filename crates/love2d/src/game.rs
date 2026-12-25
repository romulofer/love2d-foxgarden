//! Finding whether a Lua file is part of a LÖVE game, and the line its ▶ goes
//! beside.
//!
//! A game is a folder `love` runs; what tells one apart in a Lua file is that
//! it defines LÖVE's callbacks (`function love.load()`, `love.draw =
//! function() ... end`) at top level. The Lua extension leaves exactly those
//! files without a marker, since plain `lua` has no `love` table to run them
//! with.
//!
//! Syntactic, from the tree the editor already parsed, so the marker is there
//! the instant the file opens. Which folder holds the game's `main.lua` is
//! settled at launch (`run::game_dir`), never here: this runs on every edit.

use std::path::Path;

use fg_extension::{RunKind, RunTarget};
use tree_sitter::{Node, Tree};

/// The callback a game starts in, and the line the marker prefers.
const LOAD_CALLBACK: &str = "load";

/// The marker for the game `file` belongs to: on its `love.load` definition,
/// else on its first LÖVE callback. The entry point is the file's folder; the
/// launch looks up from there for the folder holding `main.lua`.
pub(crate) fn game_target(tree: &Tree, source: &str, file: &Path) -> Vec<RunTarget> {
    let root = tree.root_node();
    let mut cursor = root.walk();
    let callbacks: Vec<(Node, &str)> = root
        .named_children(&mut cursor)
        .filter_map(|statement| love_callback(statement, source).map(|name| (statement, name)))
        .collect();
    let Some(&(first, _)) = callbacks.first() else { return Vec::new() };
    let marked = callbacks.iter().find(|(_, name)| *name == LOAD_CALLBACK).map_or(first, |&(statement, _)| statement);
    let Some(folder) = file.parent() else { return Vec::new() };
    vec![target(folder, marked.start_position().row)]
}

/// What runs the game of `folder`, marked on `line`.
pub(crate) fn target(folder: &Path, line: usize) -> RunTarget {
    RunTarget {
        line,
        kind: RunKind::Main,
        entry_point: folder.display().to_string(),
        label: folder.file_name().map(|name| name.to_string_lossy().into_owned()).unwrap_or_else(|| "LÖVE".to_string()),
    }
}

/// The callback `statement` defines, `load` for `function love.load()` or
/// `love.load = function() ... end`; `None` for anything else. The same test
/// the Lua extension uses to leave the file to this one, so every file it
/// drops is picked up here.
fn love_callback<'a>(statement: Node, source: &'a str) -> Option<&'a str> {
    let name = match statement.kind() {
        "function_declaration" => statement.child_by_field_name("name"),
        "assignment_statement" => statement.named_child(0).and_then(|list| list.child_by_field_name("name")),
        _ => None,
    }?;
    if !matches!(name.kind(), "dot_index_expression" | "method_index_expression") {
        return None;
    }
    let table = name.child_by_field_name("table")?;
    if &source[table.byte_range()] != "love" {
        return None;
    }
    let field = name.child_by_field_name("field").or_else(|| name.child_by_field_name("method"))?;
    Some(&source[field.byte_range()])
}

#[cfg(test)]
#[path = "game_test.rs"]
mod game_test;
