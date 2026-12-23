// Copyright © 2026 Modification by Natzxdev and Ority team (https://github.com/Natzxdev/OrityRust-Launcher) from Starling (https://github.com/starling-client/starling).
// Licensed under the PolyForm Shield License 1.0.0 with the Starling Additional Terms (see LICENSE); code that predates that licence stays MIT (see LICENSES/).
//! Explicit, scrollable selections. Values never cycle on repeated button taps.
use super::{
    Launcher,
    pages::{Action, button_rounded},
};
use crate::ha_launcher::catalog::RendererMode;
use crate::ha_launcher::client::android_display::DisplayOption;
use crate::ha_launcher::client::ui_theme::{Face, Ui, color::with_alpha};

pub(super) enum Kind {
    Display(DisplayOption),
    DisplayHz,
    CacheBudget,
    WorkerLimit,
    Renderer,
    RenderScale,
    Profile,
    InputHost,
    UiScale,
    ControlProfile,
}
pub(super) struct Chooser {
    title: &'static str,
    help: &'static str,
    device: Option<String>,
    choices: Vec<(String, String, Action, bool)>,
    /// OrityRust: a Delete at the right of a choice (a profile's), by its index.
    deletes: Vec<Option<Action>>,
    pub scroll: f32,
}
impl Launcher {
    pub(super) fn open_chooser(&mut self, kind: Kind) {
        crate::ha_launcher::platform::hide();
        self.catalog.editing = None;
        let device = if matches!(kind, Kind::Renderer) {
            self.renderer.as_ref().map(|r| {
                format!(
                    "GPU: {} / {} {}",
                    r.info.name, r.info.driver, r.info.driver_info
                )
            })
        } else {
            None
        };
        let c = &self.catalog.config;
        let mut deletes = Vec::new();
        let (title, help, choices) = match kind {
            Kind::Display(option) => {
                let current = option.value(&c.game_settings(&self.home));
                (
                    option.name(),
                    "Saved for the selected game instance.",
                    (0..=option.max())
                        .map(|value| (
                            option.choice_name(value).into(),
                            String::new(),
                            Action::ChooseDisplay(option, value),
                            current == value,
                        ))
                        .collect(),
                )
            }
            Kind::CacheBudget => (
                "Reusable RAM cache",
                "Decoded sounds (80%) and empty mesh buffers (20%). Recreated at the same quality. Smaller budgets can increase CPU work. Not total RAM/VRAM. Applies on next Play.",
                [0, 16, 32, 64, 128, 256]
                    .into_iter()
                    .map(|mib| {
                        (
                            if mib == 0 {
                                "Engine default (80 MiB)".into()
                            } else {
                                format!("{mib} MiB")
                            },
                            String::new(),
                            Action::ChooseCacheBudget(mib),
                            c.cache_budget_mib == mib,
                        )
                    })
                    .collect(),
            ),
            Kind::WorkerLimit => (
                "Chunk worker limit",
                "Ceiling for generation and meshing workers, not all app threads. Lower values can reduce CPU contention but slow loading. Applies on next Play.",
                (0..=64u32)
                    .map(|limit| {
                        (
                            if limit == 0 {
                                "No additional limit".into()
                            } else {
                                format!("{limit} worker(s)")
                            },
                            String::new(),
                            Action::ChooseWorkerLimit(limit),
                            c.worker_limit == limit,
                        )
                    })
                    .collect(),
            ),
            Kind::DisplayHz => (
                "Display refresh rate",
                "An Android display preference, not a game FPS cap. Unsupported rates may be ignored.",
                crate::ha_launcher::device_preferences::DISPLAY_RATES
                    .into_iter()
                    .map(|hz| {
                        (
                            if hz == 0 {
                                "System default".into()
                            } else {
                                format!("{hz} Hz")
                            },
                            String::new(),
                            Action::ChooseDisplayHz(hz),
                            c.device.display_hz == hz,
                        )
                    })
                    .collect(),
            ),
            Kind::RenderScale => {
                let current = c.game_render_scale(&self.home).percent();
                let mut choices: Vec<_> = crate::ha_launcher::display::RenderScale::PRESETS
                    .into_iter()
                    .map(|percent| {
                        (
                            format!("{percent}%"),
                            if percent == 100 {
                                "Native resolution".into()
                            } else if percent > 100 {
                                "Higher 3D rendering resolution".into()
                            } else {
                                "Lower 3D rendering resolution".into()
                            },
                            Action::ChooseRenderScale(crate::ha_launcher::display::RenderScale::new(percent)),
                            current == percent,
                        )
                    })
                    .collect();
                choices.push((
                    "Custom percentage...".into(),
                    "Enter a value from 25 to 200".into(),
                    Action::Field("render_scale"),
                    false,
                ));
                (
                    "Client resolution",
                    "Small screens retain a usable menu size.",
                    choices,
                )
            }
            Kind::InputHost => (
                "Input mode",
                "Mouse mode uses a physical keyboard. Touch mode keeps the Android keyboard.",
                crate::ha_launcher::catalog::InputHost::ALL
                    .into_iter()
                    .map(|mode| {
                        (
                            mode.label().into(),
                            String::new(),
                            Action::ChooseInputHost(mode),
                            c.input_host == mode,
                        )
                    })
                    .collect(),
            ),
            Kind::Renderer => (
                "Rendering mode",
                "Uses the system GPU driver. Applies on the next game launch.",
                vec![
                    (
                        "OpenGL ES / experimental".into(),
                        "For older GPUs. Requires ES 3.0+ and sufficient driver limits.".into(),
                        Action::ChooseRenderer(RendererMode::OpenGl),
                        c.renderer == RendererMode::OpenGl,
                    ),
                    (
                        "Vulkan / GPU batching".into(),
                        "Optimized Vulkan pipeline with per-page draw batching and high-throughput chunk streaming.".into(),
                        Action::ChooseRenderer(RendererMode::Vulkan),
                        c.renderer == RendererMode::Vulkan,
                    ),
                    (
                        "Vulkan / compatibility".into(),
                        "Standard Vulkan rendering path with direct per-section draws."
                            .into(),
                        Action::ChooseRenderer(RendererMode::VulkanCompatibility),
                        c.renderer == RendererMode::VulkanCompatibility,
                    ),
                ],
            ),
            Kind::Profile => {
                let mut ids = vec![0, c.profile];
                ids.extend(
                    std::fs::read_dir(self.home.join("profiles"))
                        .into_iter()
                        .flatten()
                        .flatten()
                        .filter(|e| e.path().is_dir())
                        .filter_map(|e| {
                            e.file_name()
                                .to_str()?
                                .strip_prefix("profile-")?
                                .parse::<u32>()
                                .ok()
                        }),
                );
                ids.sort_unstable();
                ids.dedup();
                let next = ids.last().copied().unwrap_or(0).checked_add(1);
                // Every profile but the game folder itself (0) can be deleted.
                deletes = ids
                    .iter()
                    .map(|&id| (id != 0).then_some(Action::DeleteProfile(id)))
                    .collect();
                let mut choices: Vec<_> = ids
                    .into_iter()
                    .map(|id| {
                        (
                            // As the Play page counts them: Profile 1 is the game folder (0).
                            format!("Profile {}", id + 1),
                            if id == 0 {
                                "Default profile".into()
                            } else {
                                "Separate saves, mods and packs".into()
                            },
                            Action::ChooseProfile(id),
                            id == c.profile,
                        )
                    })
                    .collect();
                if let Some(id) = next {
                    choices.push((
                        "Create profile".into(),
                        format!("Create Profile {}", id + 1),
                        Action::ChooseProfile(id),
                        false,
                    ));
                }
                (
                    "Choose profile",
                    "Each profile keeps its own game settings and saves.",
                    choices,
                )
            }
            Kind::UiScale => (
                "Launcher UI scale",
                "Adapts the launcher to your phone's DPI. Increase or decrease if touch controls and text feel too small or too large.",
                [
                    (
                        0u32,
                        "Auto (Phone DPI)",
                        "Automatically matches your display's DPI density",
                    ),
                    (85, "85% (Compact)", "Fits more rows on screen"),
                    (100, "100% (Default DPI)", "Standard phone DPI scaling"),
                    (115, "115% (Large)", "Larger buttons, cards and text"),
                    (
                        130,
                        "130% (Extra Large)",
                        "Maximum touch comfort on high-DPI phones",
                    ),
                ]
                .into_iter()
                .map(|(pct, title, desc)| {
                    (
                        title.into(),
                        desc.into(),
                        Action::ChooseUiScale(pct),
                        c.ui_scale_percent == pct,
                    )
                })
                .collect(),
            ),
            Kind::ControlProfile => {
                let game_home = c.game_home(&self.home);
                let touch = crate::ha_launcher::client::touch::Settings::load_from(
                    &game_home.join("horizon-touch.json"),
                );
                let style = touch.control_style;
                let presets = crate::ha_launcher::client::touch::Settings::list_presets(&game_home, style);
                let choices = presets
                    .into_iter()
                    .enumerate()
                    .map(|(idx, meta)| {
                        let active = touch.preset_id.eq_ignore_ascii_case(&meta.id);
                        let mut title = meta.name.clone();
                        if meta.is_default {
                            title.push_str("  [Protected Default]");
                        }
                        let sub = format!(
                            "{}  •  controls/{}/{}.json",
                            meta.description,
                            style.storage_subdir(),
                            meta.id
                        );
                        (title, sub, Action::ChooseControlProfile(idx as u32), active)
                    })
                    .collect();
                (
                    match style {
                        crate::ha_launcher::client::touch::ControlStyle::Mcpe => "MCPE Control Presets",
                        crate::ha_launcher::client::touch::ControlStyle::GoyControl => {
                            "GoyControl Control Presets"
                        }
                    },
                    match style {
                        crate::ha_launcher::client::touch::ControlStyle::Mcpe => {
                            "Independent MCPE presets stored in controls/mcpe/. Default is protected."
                        }
                        crate::ha_launcher::client::touch::ControlStyle::GoyControl => {
                            "Independent GoyControl presets stored in controls/goycontrol/. Default is protected."
                        }
                    },
                    choices,
                )
            }
        };
        self.chooser = Some(Chooser {
            title,
            help,
            choices,
            deletes,
            device,
            scroll: 0.0,
        });
    }
}
impl Chooser {
    pub(super) fn confirm_delete(name: String) -> Self {
        Self {
            title: "Remove add-on?",
            help: "Deletes only the selected file from this profile. This cannot be undone.",
            device: Some(name),
            choices: vec![
                (
                    "Remove".into(),
                    String::new(),
                    Action::ConfirmDeleteLocal,
                    false,
                ),
                ("Cancel".into(), String::new(), Action::Dismiss, true),
            ],
            deletes: Vec::new(),
            scroll: 0.0,
        }
    }
    /// OrityRust: deleting profile `id` (its folder: worlds, mods, packs, settings) asks first;
    /// Cancel goes back to the profiles.
    pub(super) fn confirm_delete_profile(id: u32) -> Self {
        Self {
            title: "Delete profile?",
            help: "Deletes its worlds, mods, packs and settings. This cannot be undone.",
            device: Some(format!("Profile {}", id + 1)),
            choices: vec![
                (
                    "Delete".into(),
                    format!("Delete Profile {} for good", id + 1),
                    Action::ConfirmDeleteProfile(id),
                    false,
                ),
                (
                    "Cancel".into(),
                    "Back to the profiles".into(),
                    Action::Profile,
                    true,
                ),
            ],
            deletes: Vec::new(),
            scroll: 0.0,
        }
    }
    pub(super) fn navigation(&self, width: f32) -> Vec<([f32; 4], Action)> {
        self.choices
            .iter()
            .enumerate()
            .map(|(i, (_, _, action, _))| {
                (
                    [
                        32.0,
                        137.0 + i as f32 * 84.0 - self.scroll,
                        width - 64.0,
                        76.0,
                    ],
                    *action,
                )
            })
            .collect()
    }
    pub(super) fn viewport(&self, height: f32) -> [f32; 3] {
        [
            137.0,
            height - 100.0,
            (self.choices.len() as f32 * 84.0 - (height - 237.0)).max(0.0),
        ]
    }
    pub fn draw(&mut self, ui: &mut Ui, targets: &mut Vec<([f32; 4], Action)>, modal_anim: f32) {
        let (w, h) = (ui.w, ui.h);
        let theme = crate::ha_launcher::ority_ui::glass_theme();
        let slide = (1.0 - modal_anim.clamp(0.0, 1.0)) * 16.0;
        targets.clear();
        crate::ha_launcher::ority_ui::draw_cached_backdrop(ui, w, h);
        let title_w = ui.measure(Face::SemiBold, 24.0, self.title);
        ui.text(
            Face::SemiBold,
            24.0,
            (w - title_w) * 0.5,
            24.0 + slide,
            theme.text_primary,
            self.title,
        );
        let help = ui.fit_text(Face::Regular, 13.0, self.help, w - 48.0);
        let help_w = ui.measure(Face::Regular, 13.0, &help);
        ui.text(
            Face::Regular,
            13.0,
            (w - help_w) * 0.5,
            60.0 + slide,
            theme.text_muted,
            &help,
        );
        if let Some(device) = &self.device {
            ui.hint_line(24.0, 82.0 + slide, w - 48.0, device, theme.accent);
        }
        let top = 108.0 + slide;
        let bottom = h - 70.0;
        let columns = if w >= 700.0 { 3 } else { 2 };
        let (gap, tile_h) = (12.0, 108.0);
        let tile_w = (w - 48.0 - gap * (columns - 1) as f32) / columns as f32;
        let rows = self.choices.len().div_ceil(columns);
        self.scroll = self.scroll.clamp(
            0.0,
            (rows as f32 * (tile_h + gap) - (bottom - top)).max(0.0),
        );
        ui.set_clip(Some([0.0, top, w, (bottom - top).max(1.0)]));
        for (i, (label, detail, action, selected)) in self.choices.iter().enumerate() {
            let x = 24.0 + (i % columns) as f32 * (tile_w + gap);
            let y = top + (i / columns) as f32 * (tile_h + gap) - self.scroll;
            if y + tile_h < top || y > bottom {
                continue;
            }
            let fill = if *selected {
                theme.surface_selected
            } else {
                theme.surface
            };
            let edge = if *selected {
                theme.accent
            } else {
                theme.border
            };
            ui.rounded(x, y, tile_w, tile_h, 20.0, fill);
            ui.stroke_rounded(
                x,
                y,
                tile_w,
                tile_h,
                20.0,
                if *selected { 1.8 } else { 1.0 },
                edge,
            );
            if *selected {
                ui.rounded(x + 16.0, y + 10.0, 28.0, 4.0, 2.0, theme.accent);
            }
            let name = ui.fit_text(Face::SemiBold, 15.0, label, tile_w - 32.0);
            ui.text(
                Face::SemiBold,
                15.0,
                x + 16.0,
                y + 22.0,
                theme.text_primary,
                &name,
            );
            let has_delete = self.deletes.get(i).copied().flatten().is_some();
            let most = if has_delete { 2 } else { 3 };
            let mut lines: Vec<String> = Vec::new();
            let mut line = String::new();
            for word in detail.split_whitespace() {
                let next = if line.is_empty() {
                    word.to_owned()
                } else {
                    format!("{line} {word}")
                };
                if !line.is_empty() && ui.measure(Face::Regular, 11.5, &next) > tile_w - 32.0 {
                    lines.push(std::mem::replace(&mut line, word.to_owned()));
                } else {
                    line = next;
                }
            }
            lines.push(line);
            let cut = lines.len() > most;
            lines.truncate(most);
            if cut && let Some(last) = lines.last_mut() {
                last.push('…');
            }
            for (n, text) in lines.iter().enumerate() {
                let text = ui.fit_text(Face::Regular, 11.5, text, tile_w - 32.0);
                ui.text(
                    Face::Regular,
                    11.5,
                    x + 16.0,
                    y + 46.0 + n as f32 * 17.0,
                    theme.text_muted,
                    &text,
                );
            }
            if let Some(c) = ui.clip_rect([x, y, tile_w, tile_h]) {
                targets.push((c, *action));
            }
            // After the tile's own target: the last one under a finger wins.
            if let Some(delete) = self.deletes.get(i).copied().flatten() {
                let r = [x + tile_w - 90.0, y + tile_h - 36.0, 80.0, 28.0];
                ui.rounded(r[0], r[1], r[2], r[3], 10.0, with_alpha(theme.danger, 0.16));
                ui.border(r[0], r[1], r[2], r[3], 10.0, theme.danger);
                ui.centered_fit(Face::Medium, 12.0, r, theme.danger, "Delete");
                if let Some(c) = ui.clip_rect(r) {
                    targets.push((c, delete));
                }
            }
        }
        ui.set_clip(None);
        button_rounded(
            ui,
            targets,
            [(w - 220.0) * 0.5, h - 58.0, 220.0, 44.0],
            "Cancel",
            Action::Dismiss,
            false,
            10.0,
        );
    }
}
