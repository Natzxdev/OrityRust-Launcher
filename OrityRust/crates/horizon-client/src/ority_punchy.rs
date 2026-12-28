// Copyright © 2026 Natzxdev (https://github.com/Natzxdev/OrityRust-Launcher). All Rights Reserved.
//! OrityPunchy: OrityRust's built-in first-person animation, off unless the player turns it on.
//! The arm shows under what it holds, and each kind of swing moves its own way.

use glam::{Mat4, vec3};

/// What a swing is made with.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Motion {
    /// An empty hand: a straight jab.
    Fist,
    /// A sword: a sweep across the view.
    Sword,
    /// An axe, pickaxe, shovel, hoe or mace: an overhead chop.
    Tool,
    /// Placing or using what is held: a push forward and down.
    Place,
    /// Any other item.
    Item,
}

/// The motion of a swing with `item` (`minecraft:…`, none for an empty hand); `using` while the
/// use button is held, when a swing places or uses rather than hits.
pub fn motion(item: Option<&str>, using: bool) -> Motion {
    let Some(item) = item else {
        return Motion::Fist;
    };
    if using {
        Motion::Place
    } else if item.ends_with("_sword") {
        Motion::Sword
    } else if ["_axe", "_pickaxe", "_shovel", "_hoe", ":mace"]
        .iter()
        .any(|end| item.ends_with(end))
    {
        Motion::Tool
    } else {
        Motion::Item
    }
}

/// What OrityPunchy adds to a hand in view space for a swing at `attack` (0 to 1), with `lowered`
/// the hand's equip dip and `ticks` the world's time, for the breathing.
///
/// `tune` is the player's adjustment, -5 to 5 each, 0 as made: hand size, arm length, spread,
/// height, distance and animation strength.
#[allow(clippy::too_many_arguments)]
pub fn hand_offset(
    walk: (f32, f32),
    hurt: f32,
    motion: Motion,
    left: bool,
    attack: f32,
    lowered: f32,
    ticks: f32,
    tune: [i8; 6],
) -> Mat4 {
    let side = if left { -1.0 } else { 1.0 };
    let power = 1.0 + f32::from(tune[5]) * 0.2;
    // Out and back over the swing, the second rising fast and settling slowly.
    let hit = (attack * std::f32::consts::PI).sin() * power;
    let snap = (attack.sqrt() * std::f32::consts::PI).sin() * power;
    let breath = (ticks * 0.09).sin() * 0.008;
    let (shift, pitch, yaw, roll) = match motion {
        Motion::Fist => (vec3(-side * hit * 0.14, hit * 0.08, -snap * 0.30), 0.0, 0.0, side * hit * 0.20),
        Motion::Sword => (vec3(-side * snap * 0.28, hit * 0.06, -hit * 0.08), 0.0, side * snap * 0.55, side * hit * 0.55),
        Motion::Tool => (vec3(-side * hit * 0.06, -hit * 0.06, -hit * 0.14), -snap * 0.60, 0.0, side * hit * 0.12),
        Motion::Place => (vec3(-side * hit * 0.08, -hit * 0.07, -snap * 0.24), -hit * 0.20, 0.0, 0.0),
        Motion::Item => (vec3(-side * hit * 0.08, hit * 0.03, -snap * 0.12), -hit * 0.15, 0.0, side * hit * 0.18),
    };
    // Walking swings the hands from side to side and dips them at each step; a blow jolts them
    // back.
    let (walked, bob) = walk;
    let phase = walked * std::f32::consts::PI;
    let shift = shift
        + vec3(
            phase.sin() * bob * 0.6,
            -phase.cos().abs() * bob * 0.5 - hurt * 0.04,
            hurt * 0.10,
        );
    let roll = roll + side * hurt * 0.25;
    // Turned about the hand, not the eye, so it swings where it is.
    let hand = vec3(side * 0.56, -0.52, -0.72);
    let place = vec3(
        side * f32::from(tune[2]) * 0.05,
        f32::from(tune[3]) * 0.05 + breath,
        -f32::from(tune[4]) * 0.06,
    );
    Mat4::from_translation(hand + place + shift)
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_rotation_x(pitch)
        * Mat4::from_rotation_z(roll + side * lowered * 0.25)
        * Mat4::from_translation(-hand)
}

/// The arm's size and length, for after its pose.
pub fn arm_scale(tune: [i8; 6]) -> Mat4 {
    let size = 1.0 + f32::from(tune[0]) * 0.1;
    let length = 1.0 + f32::from(tune[1]) * 0.1;
    Mat4::from_scale(vec3(size, size * length, size))
}

/// The held item's size and place about its hand: the hand's size times the item's own, so 0
/// follows the hand, then the item's own x, y and z.
pub fn item_offset(left: bool, tune: [i8; 6], item: [i8; 4]) -> Mat4 {
    let side = if left { -1.0 } else { 1.0 };
    let size = (1.0 + f32::from(tune[0]) * 0.1) * (1.0 + f32::from(item[0]) * 0.1);
    let hand = vec3(side * 0.56, -0.52, -0.72);
    let shift = vec3(
        side * f32::from(item[1]) * 0.05,
        f32::from(item[2]) * 0.05,
        -f32::from(item[3]) * 0.06,
    );
    Mat4::from_translation(hand + shift)
        * Mat4::from_scale(vec3(size, size, size))
        * Mat4::from_translation(-hand)
}
