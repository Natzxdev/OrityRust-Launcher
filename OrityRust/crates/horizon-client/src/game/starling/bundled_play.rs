// Copyright © 2026 Natzxdev (https://github.com/Natzxdev/OrityRust-Launcher). All Rights Reserved.
//! The built-in mods in play (`bundled_mods`): zoom, and a free camera on Studio's, with the
//! player standing still while it flies.

use super::{Dim, Game, Screen};
use horizon_client::{
    bundled_mods as mods,
    extras::Corner,
    extras_hud::{self, Corners},
    hud::HudBatch,
    keybinds,
};
use std::time::Duration;
use winit::keyboard::KeyCode;

#[derive(Default)]
pub(in crate::game) struct Bundled {
    zoom: bool,
    freecam: bool,
    pub(in crate::game) fullbright: bool,
    pub(in crate::game) lights: bool,
    zoom_held: bool,
    zoom_factor: f32,
    zoom_toggles: bool,
    pub(in crate::game) zoom_smooth: bool,
    cam_speed: f64,
    /// The free camera's speed before this mod's was put on it, for Studio.
    studio_speed: f64,
    coords_corner: usize,
    coords_facing: bool,
    /// The free camera is this mod's (Studio's own bars stay away).
    pub(in crate::game) cam: bool,
    cam_dim: Option<Dim>,
    coords: bool,
    pub(in crate::game) no_break_particles: bool,
    pub(in crate::game) sort: bool,
    pub(in crate::game) punchy: bool,
    /// The touch stick while the camera flies: right, forward, up.
    pub(in crate::game) stick: [f32; 3],
}

impl Bundled {
    pub(in crate::game) fn load() -> Self {
        let Ok(game) = std::env::current_dir() else {
            return Self::default();
        };
        let on = mods::on(&game);
        // Each in `mods::settings`' order.
        let zoom = mods::choices(&game, mods::ZOOM);
        let freecam = mods::choices(&game, mods::FREECAM);
        let coords = mods::choices(&game, mods::COORDINATES);
        let number = |id: &str, chosen: &[usize]| -> f64 {
            mods::settings(id)[0].choices[chosen[0]]
                .trim_end_matches('x')
                .parse()
                .unwrap_or(1.0)
        };
        Self {
            zoom_factor: number(mods::ZOOM, &zoom) as f32,
            zoom_toggles: zoom[1] == 1,
            zoom_smooth: zoom[2] == 0,
            cam_speed: number(mods::FREECAM, &freecam),
            coords_corner: coords[0],
            coords_facing: coords[1] == 0,
            zoom: on(mods::ZOOM),
            freecam: on(mods::FREECAM),
            fullbright: on(mods::FULLBRIGHT),
            lights: on(mods::DYNAMIC_LIGHTS),
            coords: on(mods::COORDINATES),
            no_break_particles: on(mods::NO_BREAK_PARTICLES),
            sort: on(mods::INVENTORY_SORT),
            punchy: on(mods::PUNCHY),
            ..Self::default()
        }
    }
}

impl Game<'_> {
    /// The zoom factor while zooming.
    pub(in crate::game) fn bundled_zoom(&self) -> Option<f32> {
        (self.bundled.zoom && self.bundled.zoom_held && self.screen == Screen::Playing)
            .then_some(self.bundled.zoom_factor)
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
        if zoom && !repeat {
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
            if !self.bundled.zoom_toggles {
                self.bundled.zoom_held = down && playing;
            } else if down && playing {
                self.bundled.zoom_held = !self.bundled.zoom_held;
            }
        } else if mapping == mods::FREECAM_BINDING && down && playing {
            self.bundled_freecam_toggle();
        }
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
        if self.player.is_none() {
            return;
        }
        let Some((eye, yaw, pitch)) = self.camera_view(1.0) else {
            return;
        };
        let fov = self.settings.fov.clamp(1.0, 179.0);
        self.studio.freecam.activate(eye, yaw, pitch, fov);
        let studio = &mut self.studio.freecam;
        self.bundled.studio_speed = studio.base_speed;
        studio.base_speed *= self.bundled.cam_speed;
        // Whatever the player was doing stops here.
        self.keys.freeze(true);
        self.left = false;
        self.right = false;
        self.bundled.stick = [0.0; 3];
        self.bundled.cam = true;
        self.bundled.cam_dim = Some(self.dim);
    }

    /// The built-in mods read again, for the Mods page and for play.
    pub(in crate::game) fn refresh_builtins(&mut self) {
        self.settings.mods.builtins = mods::rows(&Self::game_dir());
        if self.bundled.cam {
            self.bundled_freecam_stop();
        }
        self.bundled = Bundled::load();
    }

    /// Built-in mod `i`'s setting `j`, pressed on the Mods page.
    pub(in crate::game) fn next_builtin_setting(&mut self, i: usize, j: usize) {
        if let Some(m) = self.settings.mods.builtins.get(i) {
            if let Err(e) = mods::next_choice(&Self::game_dir(), &m.id, j) {
                log::warn!("Saving a setting of {}: {e}", m.title);
            }
        }
        self.refresh_builtins();
    }

    fn bundled_freecam_stop(&mut self) {
        self.studio.freecam.deactivate();
        self.studio.freecam.base_speed = self.bundled.studio_speed;
        self.bundled.cam = false;
        self.keys.freeze(false);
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
        // A screen over the game gets the keys back, such as Shift-click in the inventory.
        let flying = self.screen == Screen::Playing && !self.dialog_open();
        self.keys.freeze(flying);
        if !flying {
            return;
        }
        // Keys and touch buttons alike, held for the camera while the player is frozen.
        let [w, s, d, a, up, down, fast] = [
            KeyCode::KeyW,
            KeyCode::KeyS,
            KeyCode::KeyD,
            KeyCode::KeyA,
            KeyCode::Space,
            KeyCode::ShiftLeft,
            KeyCode::ControlLeft,
        ]
        .map(|key| f64::from(u8::from(self.keys.pressed(&key))));
        let [right, forward, rise] = self.bundled.stick.map(f64::from);
        self.studio.freecam.update_flight_motion(
            (w - s + forward).clamp(-1.0, 1.0),
            (d - a + right).clamp(-1.0, 1.0),
            (up - down + rise).clamp(-1.0, 1.0),
            fast > 0.0,
            elapsed.as_secs_f64().min(0.1),
        );
    }

    /// The Coordinates mod: where the player is and faces, in the corner chosen.
    pub(in crate::game) fn bundled_hud(&self, b: &mut HudBatch, corners: &mut Corners) {
        let Some(p) = self.player.as_ref() else {
            return;
        };
        let corner = Corner::ALL[self.bundled.coords_corner % Corner::ALL.len()];
        // The debug screen has the top left.
        if !self.bundled.coords || (self.debug && corner == Corner::TopLeft) || self.title.is_some()
        {
            return;
        }
        let facing = ["South", "West", "North", "East"]
            [((self.yaw.rem_euclid(360.0) / 90.0).round() as usize) % 4];
        let at = format!(
            "XYZ {} {} {}",
            p.position.x.floor(),
            p.position.y.floor(),
            p.position.z.floor()
        );
        let facing = format!("Facing {facing}");
        let lines = [(at.as_str(), 0x00ff_ffff), (facing.as_str(), 0x00ff_ffff)];
        let shown = if self.bundled.coords_facing { 2 } else { 1 };
        extras_hud::draw_lines(b, &self.gui.atlas, corners, corner, &lines[..shown]);
    }
}
