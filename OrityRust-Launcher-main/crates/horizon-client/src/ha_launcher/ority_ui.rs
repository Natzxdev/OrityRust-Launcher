// Copyright © 2026 Natzxdev and Ority Team (https://github.com/Natzxdev/OrityRust-Launcher).
// SPDX-License-Identifier: MIT

//! OrityRust Launcher's own look: the accent gradient, the wallpaper, and the Play page's
//! top-three panel and skin doll. Written from scratch for OrityRust Launcher.

use crate::ha_launcher::browser::{self, Kind, Query, Source};
use crate::ha_launcher::client::ui_theme::{self, Face, GradientDirection, Icon, ResolvedTheme, Ui};
use std::cell::RefCell;
use std::io::Read;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::Duration;

static DEFAULT_WALLPAPER: &[u8] = include_bytes!("../../assets/orityrust/default_wallpaper.jpg");

// ---------------------------------------------------------------- accent gradient

/// The chosen theme's accent and its lighter tint: every primary control follows these.
pub fn accent_gradient() -> (u32, u32) {
    let a = ui_theme::active_theme().accent;
    let white = ui_theme::color::hex(0xFFFFFF, 255);
    (a, ui_theme::lerp_color(a, white, 0.62))
}

/// A rounded rectangle filled with a horizontal gradient from `c0` to `c1`.
#[allow(clippy::too_many_arguments)]
pub fn gradient_rounded(ui: &mut Ui<'_>, x: f32, y: f32, w: f32, h: f32, radius: f32, c0: u32, c1: u32) {
    let r = radius.min(w * 0.5).min(h * 0.5).max(0.0);
    if r < 1.0 || w < r * 4.0 || w < 8.0 {
        ui.rounded(x, y, w, h, radius, c0);
        return;
    }
    let cap_l = ui_theme::lerp_color(c0, c1, (r / w).clamp(0.0, 1.0));
    let cap_r = ui_theme::lerp_color(c0, c1, (1.0 - r / w).clamp(0.0, 1.0));
    ui.rounded(x, y, r * 2.0, h, r, cap_l);
    ui.rounded(x + w - r * 2.0, y, r * 2.0, h, r, cap_r);
    ui.fill_gradient(x + r, y, w - r * 2.0, h, GradientDirection::Horizontal, cap_l, cap_r, None, 20);
}

// ---------------------------------------------------------------- wallpaper

type Pixels = (u32, u32, Vec<u8>);

thread_local! {
    static WALLPAPER: RefCell<Option<Option<Pixels>>> = const { RefCell::new(None) };
}

fn decode(bytes: &[u8]) -> Option<Pixels> {
    let img = image::load_from_memory(bytes).ok()?.thumbnail(768, 432).to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

/// `wallpaper.jpg|png|webp` in the game folder, else the one that ships with the app.
fn load_wallpaper(home: &Path) -> Option<Pixels> {
    for ext in ["jpg", "jpeg", "png", "webp"] {
        if let Ok(bytes) = std::fs::read(home.join(format!("wallpaper.{ext}"))) {
            if let Some(p) = decode(&bytes) {
                return Some(p);
            }
        }
    }
    decode(DEFAULT_WALLPAPER)
}

/// The theme's background, the wallpaper over it, a veil for legibility and the chosen gradient on top.
pub fn draw_backdrop(ui: &mut Ui<'_>, w: f32, h: f32, theme: &ResolvedTheme, home: &Path) {
    ui.draw_theme_background(0.0, 0.0, w, h, theme);
    let drawn = WALLPAPER.with(|cell| {
        let mut cell = cell.borrow_mut();
        if cell.is_none() {
            *cell = Some(load_wallpaper(home));
        }
        match cell.as_ref().and_then(|o| o.as_ref()) {
            Some((iw, ih, px)) => {
                let (fw, fh) = (*iw as f32, *ih as f32);
                let k = (w / fw).max(h / fh);
                let (dw, dh) = (fw * k, fh * k);
                ui.image("orityrust-wallpaper", *iw, *ih, px, (w - dw) * 0.5, (h - dh) * 0.5, dw, dh)
            }
            None => false,
        }
    });
    if drawn {
        ui.fill(0.0, 0.0, w, h, ui_theme::color::with_alpha(theme.bg_solid, 0.52));
        ui.fill_gradient(
            0.0,
            0.0,
            w,
            h,
            GradientDirection::DiagonalDown,
            ui_theme::color::with_alpha(theme.gradient_start, 0.50),
            ui_theme::color::with_alpha(theme.gradient_end, 0.72),
            None,
            16,
        );
    }
}

// ---------------------------------------------------------------- Play page: top three

#[derive(Clone)]
pub struct Top {
    pub title: String,
    pub downloads: u64,
    pub icon: Option<Pixels>,
}

struct Tops {
    lists: [Vec<Top>; 3],
    done: [bool; 3],
}

static TOPS: Mutex<Tops> = Mutex::new(Tops {
    lists: [Vec::new(), Vec::new(), Vec::new()],
    done: [false; 3],
});
static STARTED: AtomicBool = AtomicBool::new(false);
static TAB: AtomicUsize = AtomicUsize::new(0);

pub fn set_tab(i: usize) {
    TAB.store(i.min(2), Ordering::Relaxed);
}

/// Starts the one-off lookup of the most downloaded mods, shaders and resource packs.
pub fn ensure_tops() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    std::thread::spawn(|| {
        for (i, kind) in [Kind::Mod, Kind::Shader, Kind::ResourcePack].into_iter().enumerate() {
            let mut q = Query::new("", kind);
            q.limit = 12;
            q.everything = true;
            let found = match i {
                0 => browser::horizon::Registry.search(&q).ok(),
                1 => browser::modrinth::search_shader_packs(&q).ok(),
                _ => browser::modrinth::Modrinth.search(&q).ok(),
            };
            let mut tops = Vec::new();
            if let Some(mut items) = found {
                items.sort_by(|a, b| b.downloads.cmp(&a.downloads));
                items.truncate(3);
                for p in items {
                    let icon = p.icon.as_deref().map(str::trim).filter(|u| !u.is_empty()).and_then(fetch_icon);
                    tops.push(Top { title: p.title.clone(), downloads: p.downloads, icon });
                }
            }
            if let Ok(mut t) = TOPS.lock() {
                t.lists[i] = tops;
                t.done[i] = true;
            }
        }
    });
}

fn fetch_icon(url: &str) -> Option<Pixels> {
    let agent = ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(8))
        .timeout(Duration::from_secs(12))
        .build();
    let resp = agent.get(url).call().ok()?;
    let mut bytes = Vec::new();
    resp.into_reader().take(2_000_000).read_to_end(&mut bytes).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.thumbnail(64, 64).to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

fn count(n: u64) -> String {
    match n {
        1_000_000.. => format!("{:.1}M", n as f64 / 1_000_000.0),
        1_000.. => format!("{:.1}K", n as f64 / 1_000.0),
        _ => n.to_string(),
    }
}

/// What a tap on the panel means; the caller turns it into its own actions.
#[derive(Clone, Copy)]
pub enum HomeHit {
    Tab(usize),
    Browse(usize),
    Manage,
}

/// The tabbed top-three panel in `(x, y, w, h)`; returns its tap targets.
pub fn draw_home_panel(ui: &mut Ui<'_>, x: f32, y: f32, w: f32, h: f32) -> Vec<([f32; 4], HomeHit)> {
    let th = ui_theme::active_theme();
    let mut hits = Vec::new();
    let tab = TAB.load(Ordering::Relaxed).min(2);
    let names = ["Mods", "Shaders", "Resource packs"];
    let icons = [Icon::NavMods, Icon::NavShaders, Icon::NavPacks];
    let blurbs = ["Add new mods to your game.", "Give your world a new look.", "Restyle every block and sound."];
    let (g0, g1) = accent_gradient();

    // tabs
    let mut tx = x;
    for (i, name) in names.iter().enumerate() {
        let tw = ui.measure(Face::Medium, 12.0, name) + 38.0;
        let selected = i == tab;
        if selected {
            gradient_rounded(ui, tx, y, tw, 26.0, 13.0, g0, g1);
        } else {
            ui.rounded(tx, y, tw, 26.0, 13.0, ui_theme::color::with_alpha(th.surface_bright, 0.5));
        }
        let fg = if selected { th.on_accent } else { th.text_muted };
        ui.icon(icons[i], tx + 9.0, y + 5.0, 16.0, fg);
        ui.text(Face::Medium, 12.0, tx + 28.0, y + 5.0, fg, name);
        hits.push(([tx, y, tw, 26.0], HomeHit::Tab(i)));
        tx += tw + 8.0;
    }

    // panel
    let py = y + 34.0;
    let ph = (h - 34.0).max(60.0);
    ui.rounded(x, py, w, ph, 16.0, ui_theme::color::with_alpha(th.surface_dim, 0.45));
    ui.border(x, py, w, ph, 16.0, ui_theme::color::hex(0xFFFFFF, 40));
    ui.icon(icons[tab], x + 12.0, py + 10.0, 20.0, th.accent);
    ui.text(Face::SemiBold, 13.5, x + 38.0, py + 8.0, th.text_primary, names[tab]);
    ui.text(Face::Regular, 10.5, x + 38.0, py + 25.0, th.text_muted, blurbs[tab]);
    let (bw1, bw2) = (70.0, 64.0);
    let bx2 = x + w - 12.0 - bw2;
    let bx1 = bx2 - 8.0 - bw1;
    gradient_rounded(ui, bx1, py + 10.0, bw1, 26.0, 13.0, g0, g1);
    ui.centered_fit(Face::Medium, 12.0, [bx1, py + 13.0, bw1, 20.0], th.on_accent, "Browse");
    ui.rounded(bx2, py + 10.0, bw2, 26.0, 13.0, ui_theme::color::with_alpha(th.surface_bright, 0.7));
    ui.centered_fit(Face::Medium, 12.0, [bx2, py + 13.0, bw2, 20.0], th.text_primary, "Manage");
    hits.push(([bx1, py + 10.0, bw1, 26.0], HomeHit::Browse(tab)));
    hits.push(([bx2, py + 10.0, bw2, 26.0], HomeHit::Manage));

    // the three
    let cy = py + 44.0;
    let ch = (py + ph - 10.0 - cy).max(36.0);
    let gap = 8.0;
    let cw = ((w - 24.0 - gap * 2.0) / 3.0).max(40.0);
    let tops = TOPS.lock().map(|t| (t.lists[tab].clone(), t.done[tab])).unwrap_or_default();
    if tops.0.is_empty() {
        let text = if tops.1 { "Nothing to show right now" } else { "Loading the most downloaded…" };
        ui.text(Face::Regular, 11.5, x + 14.0, cy + ch * 0.35, th.text_muted, text);
    }
    for (n, top) in tops.0.iter().enumerate() {
        let cx = x + 12.0 + n as f32 * (cw + gap);
        ui.rounded(cx, cy, cw, ch, 12.0, ui_theme::color::with_alpha(th.surface_bright, 0.42));
        ui.border(cx, cy, cw, ch, 12.0, ui_theme::color::hex(0xFFFFFF, 30));
        let badge = format!("#{}", n + 1);
        let tall = ch >= 84.0;
        let isz = if tall { (ch - 46.0).clamp(28.0, 44.0) } else { (ch - 14.0).clamp(24.0, 40.0) };
        let (ix, iy) = if tall { (cx + (cw - isz) * 0.5, cy + 18.0) } else { (cx + 8.0, cy + (ch - isz) * 0.5) };
        match &top.icon {
            Some((iw, ih, px)) => {
                ui.image(&format!("orityrust-top-{tab}-{n}"), *iw, *ih, px, ix, iy, isz, isz);
            }
            None => {
                ui.rounded(ix, iy, isz, isz, 10.0, ui_theme::color::with_alpha(th.accent, 0.35));
                ui.icon(icons[tab], ix + isz * 0.2, iy + isz * 0.2, isz * 0.6, th.text_primary);
            }
        }
        gradient_rounded(ui, cx + 4.0, cy + 4.0, 22.0, 13.0, 6.5, g0, g1);
        ui.centered_fit(Face::SemiBold, 8.5, [cx + 4.0, cy + 5.0, 22.0, 11.0], th.on_accent, &badge);
        let dl_text = format!("{} downloads", count(top.downloads));
        if tall {
            let name = ui.fit_text(Face::SemiBold, 11.0, &top.title, cw - 12.0);
            ui.text(Face::SemiBold, 11.0, cx + 6.0, cy + ch - 28.0, th.text_primary, &name);
            let dl = ui.fit_text(Face::Regular, 9.5, &dl_text, cw - 12.0);
            ui.text(Face::Regular, 9.5, cx + 6.0, cy + ch - 14.0, th.text_muted, &dl);
        } else {
            let tx = ix + isz + 8.0;
            let name = ui.fit_text(Face::SemiBold, 11.0, &top.title, (cx + cw - tx - 6.0).max(20.0));
            ui.text(Face::SemiBold, 11.0, tx, cy + ch * 0.5 - 15.0, th.text_primary, &name);
            let dl = ui.fit_text(Face::Regular, 9.5, &dl_text, (cx + cw - tx - 6.0).max(20.0));
            ui.text(Face::Regular, 9.5, tx, cy + ch * 0.5 + 2.0, th.text_muted, &dl);
        }
        hits.push(([cx, cy, cw, ch], HomeHit::Browse(tab)));
    }
    hits
}

// ---------------------------------------------------------------- skin doll

/// The wardrobe's rendered doll (160 x 200 px runs) centred in `(x, y, w, h)`.
pub fn draw_doll(ui: &mut Ui<'_>, doll: &[([f32; 4], u32)], x: f32, y: f32, w: f32, h: f32) {
    let th = ui_theme::active_theme();
    ui.rounded(x, y, w, h, 16.0, ui_theme::color::with_alpha(th.surface_dim, 0.45));
    ui.border(x, y, w, h, 16.0, ui_theme::color::hex(0xFFFFFF, 40));
    if doll.is_empty() {
        ui.icon(Icon::NavSkins, x + w * 0.5 - 22.0, y + h * 0.5 - 28.0, 44.0, th.text_muted);
        ui.centered_fit(Face::Regular, 10.5, [x + 6.0, y + h * 0.5 + 24.0, w - 12.0, 16.0], th.text_muted, "Skin loading…");
        return;
    }
    let scale = ((w - 16.0) / 160.0).min((h - 16.0) / 200.0).max(0.1);
    let (ox, oy) = (x + (w - 160.0 * scale) * 0.5, y + (h - 200.0 * scale) * 0.5);
    for ([bx, by, bw, bh], col) in doll {
        ui.rounded(ox + bx * scale, oy + by * scale, bw * scale, bh * scale, 0.0, *col);
    }
}
