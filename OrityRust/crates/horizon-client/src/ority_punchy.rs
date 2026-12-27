// Copyright © 2026 Natzxdev (https://github.com/Natzxdev/OrityRust-Launcher). All Rights Reserved.
//! OrityPunchy: OrityRust's built-in first-person animation, off unless the launcher turns it on.
//! Both fists show when the hands are empty and punch in turn, and every swing lunges and rolls.

use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

static OFF_HAND_PUNCHES: AtomicBool = AtomicBool::new(true);
static SWINGING: AtomicBool = AtomicBool::new(false);

/// Whether the swing at `swing` (0 at rest) of two empty hands is the off hand's: each new swing
/// takes the other hand, the first one the main hand.
pub fn off_hand_punch(swing: f32) -> bool {
    let swinging = swing > 0.0;
    if swinging && !SWINGING.swap(swinging, Relaxed) {
        OFF_HAND_PUNCHES.fetch_xor(true, Relaxed);
    }
    SWINGING.store(swinging, Relaxed);
    OFF_HAND_PUNCHES.load(Relaxed)
}

/// What OrityPunchy adds to a hand in view space: a slow breath, and for a swing at `attack`
/// (0 to 1) a lunge forward and a roll, deeper for an empty fist than for a held item.
///
/// `tune` is the player's adjustment, -5 to 5 each, 0 as made: hand size, arm length, spread,
/// height, distance and punch strength.
pub fn hand_offset(
    left: bool,
    attack: f32,
    holding: bool,
    ticks: f32,
    tune: [i8; 6],
) -> glam::Mat4 {
    let side = if left { -1.0 } else { 1.0 };
    let hit = (attack * std::f32::consts::PI).sin();
    let snap = (attack.sqrt() * std::f32::consts::PI).sin();
    let breath = (ticks * 0.09).sin() * 0.008;
    let (reach, lift, roll) = if holding {
        (0.08, 0.02, 0.10)
    } else {
        (0.30, 0.10, 0.20)
    };
    glam::Mat4::from_translation(glam::vec3(
        side * f32::from(tune[2]) * 0.05 - side * hit * reach * 0.45 * power(tune),
        f32::from(tune[3]) * 0.05 + breath + hit * lift * power(tune),
        -f32::from(tune[4]) * 0.06 - snap * reach * power(tune),
    )) * glam::Mat4::from_rotation_z(side * hit * roll * power(tune))
}

/// The punch strength's factor on the lunge and roll: none at -5, twice at 5.
fn power(tune: [i8; 6]) -> f32 {
    1.0 + f32::from(tune[5]) * 0.2
}

/// The empty arm's size and length, for after its pose.
pub fn arm_scale(tune: [i8; 6]) -> glam::Mat4 {
    let size = 1.0 + f32::from(tune[0]) * 0.1;
    let length = 1.0 + f32::from(tune[1]) * 0.1;
    glam::Mat4::from_scale(glam::vec3(size, size * length, size))
}
