// Copyright © 2026 Natzxdev and Ority Team (https://github.com/Natzxdev/OrityRust-Launcher).
// SPDX-License-Identifier: MIT

//! The game files downloaded and prepared while the launcher stays open, so the player can go on
//! using it. The same two steps as the game's own setup (`accounts`, then `preparer`); what one
//! leaves unfinished the other takes up.

use crate::accounts::{self, Files};
use crate::preparer::{self, Stage};

/// The foreground service's reason while the preparing runs.
const WORK: &str = "launcher-prepare";

/// What the popup shows.
pub struct View {
    pub title: &'static str,
    pub detail: String,
    /// How far along, where the step can tell.
    pub fraction: Option<f32>,
    pub failed: bool,
    /// The download can be stopped; the preparing that follows cannot.
    pub cancellable: bool,
}

#[derive(Default)]
pub struct Installer {
    active: bool,
    pub hidden: bool,
    holding: bool,
    error: Option<String>,
}

fn resources() -> std::path::PathBuf {
    crate::logging::private_home().join("resources")
}

impl Installer {
    pub fn active(&self) -> bool {
        self.active
    }

    /// Start, or try again after a failure. A second call while it runs only shows the popup.
    pub fn start(&mut self) {
        self.hidden = false;
        if self.active && self.error.is_none() {
            return;
        }
        self.active = true;
        self.error = None;
        // Asked for now, while the app is in front: Android refuses it from the background.
        if !self.holding {
            self.holding = true;
            crate::platform::keep_working(WORK, "Preparing the game", true);
        }
        match accounts::files() {
            Files::Ready => preparer::start(resources()),
            _ => accounts::download_files(),
        }
    }

    fn release(&mut self) {
        if self.holding {
            self.holding = false;
            crate::platform::keep_working(WORK, "", false);
        }
    }

    /// Stop a download; what it fetched stays for the next one.
    pub fn cancel(&mut self) {
        accounts::cancel_download();
        self.active = false;
        self.error = None;
        self.release();
    }

    pub fn close(&mut self) {
        self.active = false;
        self.error = None;
        self.release();
    }

    /// Move on to the next step. True once, when the game is ready to play.
    pub fn poll(&mut self) -> bool {
        if !self.active || self.error.is_some() {
            return false;
        }
        match accounts::files() {
            Files::Checking | Files::Downloading(_) => {}
            Files::Failed(error) => self.fail(error),
            Files::Missing => self.close(),
            Files::Ready => match preparer::stage() {
                Stage::Idle => preparer::start(resources()),
                Stage::Done => {
                    preparer::clear();
                    self.close();
                    return true;
                }
                Stage::Failed(error) => self.fail(error),
                Stage::Java(..) | Stage::Unpacking | Stage::Preparing(_) => {}
            },
        }
        false
    }

    fn fail(&mut self, error: String) {
        self.error = Some(error);
        self.hidden = false;
        self.release();
    }

    pub fn view(&self) -> View {
        let view = |title: &'static str, detail: String, fraction: Option<f32>| View {
            title,
            detail,
            fraction,
            failed: false,
            cancellable: false,
        };
        if let Some(error) = &self.error {
            return View {
                failed: true,
                ..view("Something went wrong", error.clone(), None)
            };
        }
        let share = |done: u64, total: u64| (total > 0).then(|| done as f32 / total as f32);
        match accounts::files() {
            Files::Downloading(p) => View {
                cancellable: true,
                ..view(
                    "Downloading the game",
                    format!(
                        "{} / {} MB  ·  {} / {} file",
                        p.bytes / 1_000_000,
                        p.bytes_total / 1_000_000,
                        p.files,
                        p.files_total
                    ),
                    share(p.bytes, p.bytes_total),
                )
            },
            Files::Checking => View {
                cancellable: true,
                ..view("Checking game files", String::new(), None)
            },
            _ => match preparer::stage() {
                Stage::Java(done, total, _) => view(
                    "Downloading Java",
                    format!("{} / {} MB", done / 1_000_000, total / 1_000_000),
                    share(done, total),
                ),
                Stage::Preparing(line) => view("Preparing the game", line, None),
                _ => view("Preparing the game", String::new(), None),
            },
        }
    }
}
