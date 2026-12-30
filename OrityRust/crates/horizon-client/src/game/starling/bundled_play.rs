// Copyright © 2026 Natzxdev (https://github.com/Natzxdev/OrityRust-Launcher). All Rights Reserved.
//! The built-in mods in play (`bundled_mods`): zoom, and a free camera on Studio's, with the
//! player standing still while it flies.

use super::{Dim, Game, Screen};
use horizon_client::{bundled_mods as mods, keybinds};
use std::time::Duration;
use winit::keyboard::KeyCode;

const ZOOM_FACTOR: f32 = 4.0;
/// The keys that fly the free camera, in the order of `Bundled::held`.
const FLY_KEYS: [KeyCode; 7] = [
    KeyCode::KeyW,
    KeyCode::KeyS,
    KeyCode::KeyD,
    KeyCode::KeyA,
    KeyCode::Space,
    KeyCode::ShiftLeft,
    KeyCode::ControlLeft,
];

#[derive(Default)]
pub(in crate::game) struct Bundled {
    zoom: bool,
    freecam: bool,
    pub(in crate::game) fullbright: bool,
    pub(in crate::game) lights: bool,
    zoom_held: bool,
    /// The free camera is this mod's (Studio's own bars stay away).
    pub(in crate::game) cam: bool,
    cam_dim: Option<Dim>,
    held: [bool; 7],
    /// The touch stick while the camera flies: right, forward, up.
    pub(in crate::game) stick: [f32; 3],
}

impl Bundled {
    pub(in crate::game) fn load() -> Self {
        let Ok(game) = std::env::current_dir() else {
            return Self::default();
        };
        let on = mods::on(&game);
        Self {
            zoom: on(mods::ZOOM),
            freecam: on(mods::FREECAM),
            fullbright: on(mods::FULLBRIGHT),
            lights: on(mods::DYNAMIC_LIGHTS),
            ..Self::default()
        }
    }
}

impl Game<'_> {
    /// The zoom factor while zooming.
    pub(in crate::game) fn bundled_zoom(&self) -> Option<f32> {
        (self.bundled.zoom && self.bundled.zoom_held && self.screen == Screen::Playing)
            .then_some(ZOOM_FACTOR)
    }

    /// A physical key (or a custom button's) going down or up: the mods' own bindings, set in
    /// Options > Controls. True when freecam took it.
    pub(in crate::game) fn bundled_bound_key(
        &mut self,
        physical: KeyCode,
        pressed: bool,
        repeat: bool,
    ) -> bool {
        let name = keybinds::key_name(physical);
        let zoom = name == Some(self.settings.keys.get(mods::ZOOM_BINDING));
        let freecam = name == Some(self.settings.keys.get(mods::FREECAM_BINDING));
        if zoom {
            self.bundled_action(mods::ZOOM_BINDING, pressed);
        }
        // F3+F4 stays the game mode switcher.
        if freecam
            && pressed
            && !repeat
            && !self.keys.raw(&KeyCode::F3)
            && (self.bundled.cam || self.bundled.freecam)
            && self.screen == Screen::Playing
            && self.title.is_none()
        {
            self.bundled_freecam_toggle();
            return true;
        }
        false
    }

    /// One of the mods' mappings held or let go.
    pub(in crate::game) fn bundled_action(&mut self, mapping: &str, down: bool) {
        let playing = self.screen == Screen::Playing && self.title.is_none();
        if mapping == mods::ZOOM_BINDING {
            self.bundled.zoom_held = down && playing;
        } else if mapping == mods::FREECAM_BINDING && down && playing {
            self.bundled_freecam_toggle();
        }
    }

    /// A movement key while the camera flies; true when it is the camera's alone.
    pub(in crate::game) fn bundled_fly_key(&mut self, key: KeyCode, pressed: bool) -> bool {
        let Some(slot) = FLY_KEYS.iter().position(|k| *k == key) else {
            return false;
        };
        self.bundled.held[slot] = pressed && self.bundled.cam;
        pressed && self.bundled.cam && self.screen == Screen::Playing && self.title.is_none()
    }

    pub(in crate::game) fn bundled_freecam_toggle(&mut self) {
        if self.bundled.cam {
            self.bundled_freecam_stop();
            return;
        }
        // Held off where Fullbright is: on another's server it would show what the server hides.
        if !self.bundled.freecam
            || self.settings.fullbright_held
            || self.replay.playing()
            || self.studio.flying()
        {
            return;
        }
        let Some(p) = self.player.as_ref() else {
            return;
        };
        let eye = p.position + glam::DVec3::Y * f64::from(p.dimensions.eye_height);
        let fov = self.settings.fov as f32;
        self.studio.freecam.activate(eye, self.yaw, self.pitch, fov);
        for key in FLY_KEYS {
            self.keys.remove(&key);
        }
        self.bundled.held = [false; 7];
        self.bundled.stick = [0.0; 3];
        self.bundled.cam = true;
        self.bundled.cam_dim = Some(self.dim);
    }

    fn bundled_freecam_stop(&mut self) {
        self.studio.freecam.deactivate();
        self.bundled.cam = false;
        self.bundled.held = [false; 7];
        self.bundled.stick = [0.0; 3];
    }

    /// Once per frame while the camera flies: back to the player on death, another dimension,
    /// a left world or another's server.
    pub(in crate::game) fn bundled_fly(&mut self, elapsed: Duration) {
        if self.player.is_none()
            || self.death_time().is_some()
            || self.bundled.cam_dim != Some(self.dim)
            || self.settings.fullbright_held
            || !self.studio.flying()
        {
            self.bundled_freecam_stop();
            return;
        }
        if self.screen != Screen::Playing || self.dialog_open() {
            self.bundled.held = [false; 7];
            return;
        }
        let [w, s, d, a, up, down, fast] = self.bundled.held.map(|h| f64::from(u8::from(h)));
        let [right, forward, rise] = self.bundled.stick.map(f64::from);
        self.studio.freecam.update_flight_motion(
            (w - s + forward).clamp(-1.0, 1.0),
            (d - a + right).clamp(-1.0, 1.0),
            (up - down + rise).clamp(-1.0, 1.0),
            fast > 0.0,
            elapsed.as_secs_f64().min(0.1),
        );
    }
}
