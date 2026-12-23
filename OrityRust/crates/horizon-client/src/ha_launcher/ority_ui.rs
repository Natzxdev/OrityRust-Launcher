// Copyright © 2026 Natzxdev and Ority Team (https://github.com/Natzxdev/OrityRust-Launcher).
// SPDX-License-Identifier: MIT

//! OrityRust Launcher's own look: the accent gradient, the wallpaper, and the Play page's
//! skin doll. Written from scratch for OrityRust Launcher.

use crate::ha_launcher::client::ui_theme::{
    self, Face, GradientDirection, Icon, ResolvedTheme, Ui,
};
use std::cell::RefCell;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

static GLASS: AtomicBool = AtomicBool::new(true);

/// Liquid glass on (translucent surfaces) or off (solid panels).
pub fn set_glass(on: bool) {
    GLASS.store(on, Ordering::Relaxed);
}

/// A surface's opacity: the glass value, or nearly opaque when glass is off.
pub fn alpha(glass: f32) -> f32 {
    if GLASS.load(Ordering::Relaxed) {
        glass
    } else {
        0.94
    }
}

/// The launcher's UI size: "Auto" (0) is a touch larger than the phone's own density.
pub fn scale_for(percent: u32) -> u32 {
    if percent == 0 { 100 } else { percent }
}

/// The next picture in `<game folder>/wallpapers`; after the last one, back to the default (empty).
pub fn next_wallpaper(home: &Path, current: &str) -> String {
    let mut names: Vec<String> = std::fs::read_dir(home.join("wallpapers"))
        .map(|rd| {
            rd.flatten()
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().to_string();
                    let l = n.to_lowercase();
                    (l.ends_with(".jpg")
                        || l.ends_with(".jpeg")
                        || l.ends_with(".png")
                        || l.ends_with(".webp"))
                    .then_some(n)
                })
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    if names.is_empty() {
        return String::new();
    }
    match names.iter().position(|n| n == current) {
        Some(i) if i + 1 < names.len() => names[i + 1].clone(),
        Some(_) => String::new(),
        None => names[0].clone(),
    }
}

static DEFAULT_WALLPAPER: &[u8] = include_bytes!("../../assets/orityrust/default_wallpaper.jpg");

/// Forces the wallpaper to be read again (after the player imports a new picture).
pub fn reload_wallpaper() {
    BACKDROP.with(|cell| *cell.borrow_mut() = None);
}

/// The most recently modified picture in `wallpapers/`.
fn newest_wallpaper(home: &Path) -> Option<std::path::PathBuf> {
    std::fs::read_dir(home.join("wallpapers"))
        .ok()?
        .flatten()
        .filter(|e| {
            let l = e.file_name().to_string_lossy().to_lowercase();
            l.ends_with(".jpg")
                || l.ends_with(".jpeg")
                || l.ends_with(".png")
                || l.ends_with(".webp")
        })
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .max_by_key(|(time, _)| *time)
        .map(|(_, path)| path)
}

// ---------------------------------------------------------------- accent gradient

/// The chosen theme's accent and its lighter tint: every primary control follows these.
pub fn accent_gradient() -> (u32, u32) {
    let a = ui_theme::active_theme().accent;
    let white = ui_theme::color::hex(0xFFFFFF, 255);
    (a, ui_theme::lerp_color(a, white, 0.62))
}

/// A rounded rectangle filled with a horizontal gradient from `c0` to `c1`.
#[allow(clippy::too_many_arguments)]
pub fn gradient_rounded(
    ui: &mut Ui<'_>,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    c0: u32,
    c1: u32,
) {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    if r < 1.0 || w < r * 4.0 || w < 8.0 {
        ui.rounded(x, y, w, h, radius, c0);
        return;
    }
    let cap_l = ui_theme::lerp_color(c0, c1, (r / w).clamp(0.0, 1.0));
    let cap_r = ui_theme::lerp_color(c0, c1, (1.0 - r / w).clamp(0.0, 1.0));
    ui.rounded(x, y, r * 2.0, h, r, cap_l);
    ui.rounded(x + w - r * 2.0, y, r * 2.0, h, r, cap_r);
    ui.fill_gradient(
        x + r,
        y,
        w - r * 2.0,
        h,
        GradientDirection::Horizontal,
        cap_l,
        cap_r,
        None,
        8,
    );
}

// ---------------------------------------------------------------- wallpaper

type Pixels = (u32, u32, Vec<u8>);

struct Backdrop {
    choice: String,
    tint: u64,
    base: Option<Pixels>,
    baked: Option<Pixels>,
    key: String,
    /// Blurred, darkened copy behind the glass panels of every menu but Home.
    frost: Option<Pixels>,
    frost_key: String,
}

thread_local! {
    static BACKDROP: RefCell<Option<Backdrop>> = const { RefCell::new(None) };
    static DOLL: RefCell<Option<(u64, Pixels)>> = const { RefCell::new(None) };
}

fn decode(bytes: &[u8]) -> Option<Pixels> {
    let img = image::load_from_memory(bytes)
        .ok()?
        .thumbnail(768, 432)
        .to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

/// The chosen picture in `wallpapers/`, else `wallpaper.jpg|png|webp` in the game folder, else the default.
fn load_wallpaper(home: &Path, choice: &str) -> Option<Pixels> {
    if !choice.is_empty() {
        let path = if choice == "@newest" {
            newest_wallpaper(home)
        } else {
            Some(home.join("wallpapers").join(choice))
        };
        if let Some(Ok(bytes)) = path.map(std::fs::read) {
            if let Some(p) = decode(&bytes) {
                return Some(p);
            }
        }
    }
    for ext in ["jpg", "jpeg", "png", "webp"] {
        if let Ok(bytes) = std::fs::read(home.join(format!("wallpaper.{ext}"))) {
            if let Some(p) = decode(&bytes) {
                return Some(p);
            }
        }
    }
    decode(DEFAULT_WALLPAPER)
}

fn unpack(c: u32) -> [f32; 3] {
    [
        (c & 0xff) as f32,
        ((c >> 8) & 0xff) as f32,
        ((c >> 16) & 0xff) as f32,
    ]
}

fn fnv(parts: &[u64]) -> u64 {
    parts.iter().fold(1469598103934665603u64, |a, c| {
        (a ^ *c).wrapping_mul(1099511628211)
    })
}

/// Bakes a readability veil and the theme's gradient into the picture once, so a frame is a single image.
fn bake(base: &Pixels, theme: &ResolvedTheme) -> Pixels {
    let (w, h, px) = (base.0 as usize, base.1 as usize, &base.2);
    let veil = unpack(theme.bg_solid);
    let (g0, g1) = (unpack(theme.gradient_start), unpack(theme.gradient_end));
    let mut out = Vec::with_capacity(px.len());
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            let t = (x as f32 / w as f32 + y as f32 / h as f32) * 0.5;
            let ga = 0.04 * t;
            let mut rgb = [0u8; 3];
            for k in 0..3 {
                let mut v = px[i + k] as f32;
                v += (veil[k] - v) * 0.08;
                v += (g0[k] + (g1[k] - g0[k]) * t - v) * ga;
                rgb[k] = v.clamp(0.0, 255.0) as u8;
            }
            out.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
        }
    }
    (base.0, base.1, out)
}

/// Half-size, three box blurs, darkened: what shows through the glass.
fn frost(src: &Pixels) -> Pixels {
    let (w, h) = ((src.0 / 2).max(1) as usize, (src.1 / 2).max(1) as usize);
    let sw = src.0 as usize;
    let mut px = vec![255u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (i, j) = ((y * w + x) * 4, (y * 2 * sw + x * 2) * 4);
            for k in 0..3 {
                px[i + k] = (u32::from(src.2[j + k]) * 7 / 10) as u8;
            }
        }
    }
    let radius = 5usize;
    for _ in 0..3 {
        for horizontal in [true, false] {
            let from = px.clone();
            for y in 0..h {
                for x in 0..w {
                    let (at, len) = if horizontal { (x, w) } else { (y, h) };
                    let (lo, hi) = (at.saturating_sub(radius), (at + radius).min(len - 1));
                    let mut sum = [0u32; 3];
                    for n in lo..=hi {
                        let j = if horizontal {
                            (y * w + n) * 4
                        } else {
                            (n * w + x) * 4
                        };
                        for k in 0..3 {
                            sum[k] += u32::from(from[j + k]);
                        }
                    }
                    let count = (hi - lo + 1) as u32;
                    for k in 0..3 {
                        px[(y * w + x) * 4 + k] = (sum[k] / count) as u8;
                    }
                }
            }
        }
    }
    (w as u32, h as u32, px)
}

/// A glass pane's colour: translucent `tint`, or nearly opaque when glass is off.
pub fn pane(tint: u32, glass: f32) -> u32 {
    ui_theme::color::hex(tint, (alpha(glass) * 255.0) as u8)
}

/// The theme's background with the wallpaper over it (tinted once, drawn as one image per frame).
pub fn draw_backdrop(
    ui: &mut Ui<'_>,
    w: f32,
    h: f32,
    theme: &ResolvedTheme,
    home: &Path,
    choice: &str,
    frosted: bool,
) {
    let tint = fnv(&[
        theme.bg_solid as u64,
        theme.gradient_start as u64,
        theme.gradient_end as u64,
    ]);
    let chash = fnv(&choice.bytes().map(u64::from).collect::<Vec<_>>());
    BACKDROP.with(|cell| {
        let mut cell = cell.borrow_mut();
        let stale = cell.as_ref().map(|b| b.choice != choice).unwrap_or(true);
        if stale {
            let base = load_wallpaper(home, choice);
            *cell = Some(Backdrop {
                choice: choice.to_string(),
                tint: 0,
                base,
                baked: None,
                key: String::new(),
                frost: None,
                frost_key: String::new(),
            });
        }
        if cell.as_ref().is_none_or(|b| b.base.is_none()) {
            ui.draw_theme_background(0.0, 0.0, w, h, theme);
        }
        if let Some(b) = cell.as_mut() {
            if b.baked.is_none() || b.tint != tint {
                b.baked = b.base.as_ref().map(|p| bake(p, theme));
                b.tint = tint;
                b.key = format!("orityrust-wallpaper-{tint:x}-{chash:x}");
                b.frost = b.baked.as_ref().map(frost);
                b.frost_key = format!("orityrust-frost-{tint:x}-{chash:x}");
            }
            let (picture, key) = if frosted {
                (&b.frost, &b.frost_key)
            } else {
                (&b.baked, &b.key)
            };
            if let Some((iw, ih, px)) = picture {
                let (fw, fh) = (*iw as f32, *ih as f32);
                let k = (w / fw).max(h / fh);
                let (dw, dh) = (fw * k, fh * k);
                if !ui.image_sharp(key, *iw, *ih, px, (w - dw) * 0.5, (h - dh) * 0.5, dw, dh) {
                    ui.draw_theme_background(0.0, 0.0, w, h, theme);
                }
            }
        }
    });
}

// ---------------------------------------------------------------- shared by every launcher menu

/// The active theme with its surfaces turned into Ority's neutral glass (launcher menus only).
pub fn glass_theme() -> ResolvedTheme {
    let mut th = ui_theme::active_theme();
    th.surface = pane(0x0E1A30, 0.42);
    th.surface_dim = pane(0x0A1224, 0.36);
    th.surface_bright = pane(0x8FC4FF, 0.20);
    th.border = ui_theme::color::hex(0xD8ECFF, 90);
    th
}

/// The wallpaper the last launcher page drew, for full-screen menus that have no game folder.
pub fn draw_cached_backdrop(ui: &mut Ui<'_>, w: f32, h: f32) {
    ui.draw_theme_background(0.0, 0.0, w, h, &ui_theme::active_theme());
    BACKDROP.with(|cell| {
        if let Some(b) = cell.borrow().as_ref()
            && let Some((iw, ih, px)) = &b.frost
        {
            let (fw, fh) = (*iw as f32, *ih as f32);
            let k = (w / fw).max(h / fh);
            let (dw, dh) = (fw * k, fh * k);
            ui.image_sharp(
                &b.frost_key,
                *iw,
                *ih,
                px,
                (w - dw) * 0.5,
                (h - dh) * 0.5,
                dw,
                dh,
            );
        }
    });
}

// ---------------------------------------------------------------- skin doll

fn doll_signature(doll: &[([f32; 4], u32)]) -> u64 {
    let step = (doll.len() / 48).max(1);
    let mut parts = vec![doll.len() as u64];
    for (r, c) in doll.iter().step_by(step) {
        parts.push(*c as u64);
        parts.push((r[0] as u64) << 16 | (r[1] as u64));
    }
    fnv(&parts)
}

fn raster_doll(doll: &[([f32; 4], u32)]) -> Pixels {
    let (w, h) = (160usize, 200usize);
    let mut px = vec![0u8; w * h * 4];
    for ([x, y, rw, rh], c) in doll {
        let (x0, y0) = (x.max(0.0) as usize, y.max(0.0) as usize);
        let (x1, y1) = (
            ((x + rw).ceil().max(0.0) as usize).min(w),
            ((y + rh).ceil().max(0.0) as usize).min(h),
        );
        let rgba = [
            (c & 0xff) as u8,
            ((c >> 8) & 0xff) as u8,
            ((c >> 16) & 0xff) as u8,
            (c >> 24) as u8,
        ];
        for yy in y0..y1 {
            for xx in x0..x1 {
                let i = (yy * w + xx) * 4;
                px[i..i + 4].copy_from_slice(&rgba);
            }
        }
    }
    (w as u32, h as u32, px)
}

/// The wardrobe's doll (160 x 200 px), rasterised once and drawn as one image, centred in `(x, y, w, h)`.
pub fn draw_doll(ui: &mut Ui<'_>, doll: &[([f32; 4], u32)], x: f32, y: f32, w: f32, h: f32) {
    let th = ui_theme::active_theme();
    if doll.is_empty() {
        ui.icon(
            Icon::NavSkins,
            x + w * 0.5 - 22.0,
            y + h * 0.5 - 28.0,
            44.0,
            th.text_muted,
        );
        ui.centered_fit(
            Face::Regular,
            10.5,
            [x + 6.0, y + h * 0.5 + 24.0, w - 12.0, 16.0],
            th.text_muted,
            "Skin loading…",
        );
        return;
    }
    let sig = doll_signature(doll);
    DOLL.with(|cell| {
        let mut cell = cell.borrow_mut();
        if cell.as_ref().map(|(s, _)| *s != sig).unwrap_or(true) {
            *cell = Some((sig, raster_doll(doll)));
        }
        if let Some((s, (iw, ih, px))) = cell.as_ref() {
            let scale = ((w - 16.0) / *iw as f32)
                .min((h - 16.0) / *ih as f32)
                .max(0.1);
            let (dw, dh) = (*iw as f32 * scale, *ih as f32 * scale);
            ui.image(
                &format!("orityrust-doll-{s:x}"),
                *iw,
                *ih,
                px,
                x + (w - dw) * 0.5,
                y + (h - dh) * 0.5,
                dw,
                dh,
            );
        }
    });
}
