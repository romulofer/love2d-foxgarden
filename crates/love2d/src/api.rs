//! LÖVE's API for the Lua language server, which ships a description of it and
//! only has to be told to read it.

/// The id of `foxgarden-lua`'s language server.
pub(crate) const LUA_LS: &str = "lua-language-server";

/// What the server is told in a LÖVE project: LÖVE's functions and types are
/// those of the library it brings (`${3rd}`), and the language is LuaJIT's, which
/// LÖVE runs. Without `checkThirdParty` it would ask the user the same instead.
/// A `.luarc.json` of the project wins over each of these.
pub(crate) const SETTINGS: &str = r#"{
    "Lua": {
        "runtime": { "version": "LuaJIT" },
        "workspace": { "library": ["${3rd}/love2d/library"], "checkThirdParty": false }
    }
}"#;
