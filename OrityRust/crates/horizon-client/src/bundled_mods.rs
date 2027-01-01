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
pub const PUNCHY: &str = "ority_punchy";

/// Zoom's and Freecam's key mappings, rebound in Options > Controls.
pub const ZOOM_BINDING: &str = "key.orityrust.zoom";
pub const FREECAM_BINDING: &str = "key.orityrust.freecam";

/// Id, name and what it does.
pub const BUNDLED: [(&str, &str, &str); 8] = [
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
    (
        PUNCHY,
        "OrityPunchy",
        "Your arm and punchier swings in first person",
    ),
];

/// One setting of a built-in mod, kept as a `key = "choice"` line in the mod's file.
pub struct Setting {
    pub key: &'static str,
    pub label: &'static str,
    pub choices: &'static [&'static str],
    default: usize,
}

const fn setting(
    key: &'static str,
    label: &'static str,
    choices: &'static [&'static str],
    default: usize,
) -> Setting {
    Setting {
        key,
        label,
        choices,
        default,
    }
}

const ON_OFF: &[&str] = &["On", "Off"];
const ZOOM_SETTINGS: &[Setting] = &[
    setting(
        "power",
        "Zoom power",
        &["2x", "3x", "4x", "6x", "8x", "10x"],
        2,
    ),
    setting("mode", "Zoom key", &["Hold", "Toggle"], 0),
    setting("smooth", "Smooth zoom", ON_OFF, 0),
];
const FREECAM_SETTINGS: &[Setting] = &[setting(
    "speed",
    "Fly speed",
    &["0.25x", "0.5x", "1x", "2x", "3x", "5x"],
    2,
)];
const COORDINATE_SETTINGS: &[Setting] = &[
    setting(
        "corner",
        "Corner",
        &["Top left", "Top right", "Bottom left", "Bottom right"],
        0,
    ),
    setting("facing", "Show facing", ON_OFF, 0),
];

/// The settings of the built-in mod `id`; none for one that is only on or off.
pub fn settings(id: &str) -> &'static [Setting] {
    match id {
        ZOOM => ZOOM_SETTINGS,
        FREECAM => FREECAM_SETTINGS,
        COORDINATES => COORDINATE_SETTINGS,
        _ => &[],
    }
}

/// The choice (its index) of each of `id`'s settings.
pub fn choices(game: &Path, id: &str) -> Vec<usize> {
    let text = std::fs::read_to_string(file(game, id)).unwrap_or_default();
    settings(id)
        .iter()
        .map(|s| {
            let prefix = format!("{} = ", s.key);
            text.lines()
                .find_map(|line| line.strip_prefix(&prefix))
                .and_then(|value| s.choices.iter().position(|c| *c == value.trim_matches('"')))
                .unwrap_or(s.default)
        })
        .collect()
}

/// Moves setting `index` of `id` on to its next choice, in the mod's file.
pub fn next_choice(game: &Path, id: &str, index: usize) -> std::io::Result<()> {
    let (Some(s), Some(&now)) = (settings(id).get(index), choices(game, id).get(index)) else {
        return Ok(());
    };
    let path = file(game, id);
    let text = std::fs::read_to_string(&path)?;
    let prefix = format!("{} = ", s.key);
    let mut out = format!("{prefix}\"{}\"\n", s.choices[(now + 1) % s.choices.len()]);
    for line in text.lines().filter(|line| !line.starts_with(&prefix)) {
        out.push_str(line);
        out.push('\n');
    }
    std::fs::write(path, out)
}

/// The built-in mods still in the game folder `game`, as the in-game Mods page lists them.
pub fn rows(game: &Path) -> Vec<crate::mod_list::Builtin> {
    seed(game);
    BUNDLED
        .iter()
        .filter(|(id, ..)| file(game, id).is_file())
        .map(|&(id, title, _)| crate::mod_list::Builtin {
            id: id.to_owned(),
            title: title.to_owned(),
            settings: settings(id)
                .iter()
                .zip(choices(game, id))
                .map(|(s, choice)| (s.label.to_owned(), s.choices[choice].to_owned()))
                .collect(),
        })
        .collect()
}

/// Whether any built-in mod has been removed from the game folder `game`.
pub fn any_removed(game: &Path) -> bool {
    BUNDLED.iter().any(|&(id, ..)| !file(game, id).is_file())
}

/// Puts the removed built-in mods back, switched off; how many came back.
pub fn restore(game: &Path) -> usize {
    let mut on = crate::mod_list::ModList::load(game);
    let gone: Vec<&str> = BUNDLED
        .iter()
        .map(|&(id, ..)| id)
        .filter(|id| !file(game, id).is_file())
        .collect();
    for &id in &gone {
        // Without its marker, `seed` writes the mod again.
        if let Err(e) = std::fs::remove_file(marker(game, id)) {
            if e.kind() != std::io::ErrorKind::NotFound {
                log::warn!("Restoring {id}: {e}");
            }
        }
        on.enabled.remove(id);
        on.disabled.insert(id.to_owned());
    }
    if !gone.is_empty() {
        on.save(game);
    }
    seed(game);
    gone.iter().filter(|id| file(game, id).is_file()).count()
}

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

/// The file that says `id` was already put in the game folder `game`.
fn marker(game: &Path, id: &str) -> PathBuf {
    game.join(format!(".{id}-seeded"))
}

/// Puts each mod's file in the game folder once: a player who removes one doesn't get it back.
pub fn seed(game: &Path) {
    for (id, name, about) in BUNDLED {
        let marker = marker(game, id);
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
