//! Shader sources, built into the program. With `HELIO_SHADERS` set to the `shaders` folder,
//! development builds read them from disk instead, so a shader edit needs no compile.

use std::borrow::Cow;

macro_rules! embed {
    ($($name:literal),* $(,)?) => {
        const SOURCES: &[(&str, &str)] = &[$(($name, include_str!(concat!("../shaders/", $name, ".wgsl")))),*];
    };
}

embed!(
    "frame",
    "fullscreen",
    "noise",
    "materials",
    "gbuffer",
    "shadow",
    "light",
    "lighting",
    "sky",
    "output",
    "plume",
    "plume_march",
    "taa",
    "glare",
    "meter",
    "bounce",
    "steam_grid",
    "steam_gates",
    "steam_sim",
    "steam_solve",
    "steam_noise",
    "steam_carry",
    "steam_density",
    "steam_read",
    "steam_light",
    "steam_march",
    "steam_composite"
);

pub fn source(name: &str) -> Cow<'static, str> {
    #[cfg(not(target_arch = "wasm32"))]
    if let Ok(dir) = std::env::var("HELIO_SHADERS") {
        let path = std::path::Path::new(&dir).join(name).with_extension("wgsl");
        match std::fs::read_to_string(&path) {
            Ok(text) => return Cow::Owned(text),
            Err(e) => panic!("{}: {e}", path.display()),
        }
    }
    match SOURCES.iter().find(|(n, _)| *n == name) {
        Some((_, text)) => Cow::Borrowed(text),
        None => panic!("no shader named {name}; add it to the list in shaders.rs"),
    }
}
