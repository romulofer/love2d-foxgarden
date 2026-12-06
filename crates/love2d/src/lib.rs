//! LÖVE (love2d) support for FoxGarden, as an extension on top of Lua.
//!
//! A scaffold: it contributes no language (Lua is `foxgarden-lua`'s) and
//! nothing else yet. Running a game with `love`, the LÖVE API for the language
//! server and a project scaffold are still to come.

use fg_extension::{Contributions, Extension, ExtensionManifest, CURRENT_SCHEMA_VERSION};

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

    fn contributions(&self) -> Contributions {
        Contributions::default()
    }
}

#[cfg(test)]
#[path = "lib_test.rs"]
mod lib_test;
