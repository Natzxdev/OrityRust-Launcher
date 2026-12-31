// Copyright © 2026 Natzxdev (https://github.com/Natzxdev/OrityRust-Launcher). All Rights Reserved.
//! OrityRust's built-in mods: each is a file among the game's mods that the player can move or
//! delete, is off until turned on, and runs only while its file is there. The features are part
//! of the game, so nothing is compiled.

use std::path::{Path, PathBuf};

pub const ZOOM: &str = "ority_zoom";
pub const FREECAM: &str = "ority_freecam";
pub const FULLBRIGHT: &str = "ority_fullbright";
pub const DYNAMIC_LIGHTS: &str = "ority_dynamic_lights";
pub const COORDINATES: &str = "ority_coordinates";
pub const NO_BREAK_PARTICLES: &str = "ority_no_break_particles";
pub const INVENTORY_SORT: &str = "ority_inventory_sort";

/// Zoom's and Freecam's key mappings, rebound in Options > Controls.
pub const ZOOM_BINDING: &str = "key.orityrust.zoom";
pub const FREECAM_BINDING: &str = "key.orityrust.freecam";

/// Id, name and what it does.
pub const BUNDLED: [(&str, &str, &str); 7] = [
    (ZOOM, "Ority Zoom", "Hold its key (C), set in Controls"),
    (
        FREECAM,
        "Ority Freecam",
        "Its key (F4), set in Controls; off on other servers",
    ),
    (
        FULLBRIGHT,
        "Ority Fullbright",
        "Sees in the dark; off on other servers",
    ),
    (
        DYNAMIC_LIGHTS,
        "Ority Dynamic Lights",
        "Held and dropped lights shine",
    ),
    (
        COORDINATES,
        "Ority Coordinates",
        "Position and facing on screen",
    ),
    (
        NO_BREAK_PARTICLES,
        "Ority No Break Particles",
        "No block debris; lighter on the phone",
    ),
    (
        INVENTORY_SORT,
        "Ority Inventory Sort",
        "Sort buttons in the inventory",
    ),
];

/// The file of the built-in mod `id` in the game folder `game`.
pub fn file(game: &Path, id: &str) -> PathBuf {
    game.join(crate::mod_list::NATIVE_DIR)
        .join(format!("{id}.omod"))
}

/// The built-in mods turned on whose files are there.
pub fn on(game: &Path) -> impl Fn(&str) -> bool {
    let list = crate::mod_list::ModList::load(game);
    let game = game.to_owned();
    move |id| list.enabled.contains(id) && !list.disabled.contains(id) && file(&game, id).is_file()
}

/// Puts each mod's file in the game folder once: a player who removes one doesn't get it back.
pub fn seed(game: &Path) {
    for (id, name, about) in BUNDLED {
        let marker = game.join(format!(".{id}-seeded"));
        if marker.exists() {
            continue;
        }
        let target = file(game, id);
        let text = format!(
            "name = \"{name}\"\ndescription = \"{about}\"\nauthor = \"Natzxdev\"\n\
             license = \"All Rights Reserved\"\n\n\
             Copyright (c) 2026 Natzxdev. All rights reserved.\n\
             Remove this file to remove the mod.\n"
        );
        let written = std::fs::create_dir_all(game.join(crate::mod_list::NATIVE_DIR))
            .and_then(|()| std::fs::write(target, text))
            .and_then(|()| std::fs::write(marker, b""));
        if let Err(e) = written {
            log::warn!("Adding {name} to the mods: {e}");
        }
    }
}
