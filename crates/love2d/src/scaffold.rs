//! The new-project template of a LÖVE game: a window with a square that the
//! arrow keys move, which is a game's whole loop (load, update, draw).

use std::path::PathBuf;

use fg_extension::{LocalizedText, ScaffoldContribution, ScaffoldSpec};

use crate::{LOVE_TOOL, LUA};

const MAIN: &str = r#"local player = { x = 0, y = 0, size = 32, speed = 200 }

function love.load()
    player.x = (love.graphics.getWidth() - player.size) / 2
    player.y = (love.graphics.getHeight() - player.size) / 2
end

function love.update(dt)
    if love.keyboard.isDown("left") then
        player.x = player.x - player.speed * dt
    end
    if love.keyboard.isDown("right") then
        player.x = player.x + player.speed * dt
    end
    if love.keyboard.isDown("up") then
        player.y = player.y - player.speed * dt
    end
    if love.keyboard.isDown("down") then
        player.y = player.y + player.speed * dt
    end
end

function love.draw()
    love.graphics.rectangle("fill", player.x, player.y, player.size, player.size)
end

function love.keypressed(key)
    if key == "escape" then
        love.event.quit()
    end
end
"#;

/// A game is handed out as a zip file of this ending.
const GITIGNORE: &str = "*.love\n";

pub(crate) fn contributions() -> Vec<ScaffoldContribution> {
    vec![ScaffoldContribution {
        build_tool_id: LOVE_TOOL.to_string(),
        language_id: LUA.to_string(),
        template_id: String::new(),
        template_name: String::new(),
        has_namespace: false,
        runtime_versions: Vec::new(),
        notes: vec![
            LocalizedText::new("pt-BR", "Para executar o jogo, o LÖVE precisa estar instalado na máquina."),
            LocalizedText::new("en-US", "Running the game needs LÖVE installed on your machine."),
        ],
        runtime_label: Vec::new(),
    }]
}

pub(crate) fn scaffold_files(spec: &ScaffoldSpec) -> Option<Vec<(PathBuf, String)>> {
    (spec.build_tool_id == LOVE_TOOL && spec.language_id == LUA).then(|| {
        vec![
            (PathBuf::from("main.lua"), MAIN.to_string()),
            (PathBuf::from("conf.lua"), conf(&spec.name)),
            (PathBuf::from(".gitignore"), GITIGNORE.to_string()),
        ]
    })
}

/// The game's name is its window's title, and the folder of its saved files.
fn conf(name: &str) -> String {
    let name = name.replace('\\', "\\\\").replace('"', "\\\"");
    format!("function love.conf(t)\n    t.identity = \"{name}\"\n    t.window.title = \"{name}\"\nend\n")
}

#[cfg(test)]
#[path = "scaffold_test.rs"]
mod scaffold_test;
