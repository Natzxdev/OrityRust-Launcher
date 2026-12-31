//! Sorting (`sort`, `sortKey`; #332, `docs/extras.md`), off by default: a small button by a
//! menu's storage slots and one by the inventory's (an optional key sorts the part under the
//! cursor). The clicks come from `inv_sort::plan` and go through the Mouse Tweaks' ordinary slot
//! clicks (`mouse_tweaks.rs`), so they work wherever vanilla's do.
use crate::game::{Game, Screen};
use horizon_client::{
    containers::BlockEntity,
    hud::{HudBatch, rgba},
    inv_sort,
    items::ItemStack,
    keybinds,
    menu::Input,
    stations::hover_name,
};
use winit::{event::MouseButton, keyboard::KeyCode};

/// A sort button's side in GUI pixels: big enough for a finger.
const SORT_BUTTON: f32 = 12.0;
/// From one button to the next.
const SORT_STEP: f32 = SORT_BUTTON + 1.0;

/// What a button does with its slots.
#[derive(Clone, Copy)]
enum SortButton {
    /// In creative order, filling row by row.
    Sort,
    /// The same, filling column by column.
    Columns,
    /// Each item on rows of its own.
    Rows,
    /// Each stack across to the other side: down from the container, up from the inventory.
    Down,
    Up,
}

impl Game<'_> {
    /// The buttons of the open screen, with the extra or the mod on: their
    /// corner (from the screen's), what each does and the slots it works on.
    /// A container (chest-like ones only) has the three sorts and "take all"
    /// by its title, and "put all" by the "Inventory" label; the inventory
    /// alone has the three sorts, beside the slots on the creative screen.
    fn sort_buttons(&self) -> Vec<((f32, f32), SortButton, Vec<usize>)> {
        use SortButton::{Columns, Down, Rows, Sort, Up};
        let creative = self.creative_inventory_open();
        if !(self.settings.extras.sort || self.bundled.sort)
            || !(self.screen == Screen::Inventory || creative)
            || self.station.is_some()
            || self.mount_active()
        {
            return Vec::new();
        }
        let main: Vec<usize> = (9..36).collect();
        if creative {
            return [Sort, Columns, Rows]
                .into_iter()
                .enumerate()
                .map(|(i, kind)| ((177.0, 54.0 + SORT_STEP * i as f32), kind, main.clone()))
                .collect();
        }
        let chest_like = if self.remote.is_some() {
            if !self.remote_storage_open() {
                return Vec::new();
            }
            true
        } else {
            match self.container_kind() {
                None => false,
                Some(BlockEntity::Chest(_)) => {
                    self.chest_rows().is_some() || self.container_block_is_shulker()
                }
                Some(_) => return Vec::new(),
            }
        };
        let container: Vec<usize> = self
            .slots()
            .into_iter()
            .filter(|s| (300..500).contains(s))
            .collect();
        let line = self.screen_height() - 96.0;
        // Right to left from the panel's edge.
        let x = |from_right: usize| 157.0 - SORT_STEP * from_right as f32;
        let mut buttons = Vec::new();
        if chest_like && !container.is_empty() {
            for (i, kind) in [Down, Rows, Columns, Sort].into_iter().enumerate() {
                buttons.push(((x(i), 4.0), kind, container.clone()));
            }
            buttons.push(((x(0), line), Up, main));
        } else {
            for (i, kind) in [Rows, Columns, Sort].into_iter().enumerate() {
                buttons.push(((x(i), line), kind, main.clone()));
            }
        }
        buttons
    }
    /// The buttons: bordered squares with their picture, lighter under the
    /// cursor.
    pub(in crate::game) fn draw_sort_buttons(&self, batch: &mut HudBatch, ox: f32, oy: f32) {
        let atlas = &self.gui.atlas;
        let dark = rgba(55, 55, 55, 255);
        for ((x, y), kind, _) in self.sort_buttons() {
            let (x, y) = (ox + x, oy + y);
            let (cx, cy) = self.cursor;
            let hovered = cx >= x && cx < x + SORT_BUTTON && cy >= y && cy < y + SORT_BUTTON;
            let face = if hovered {
                rgba(220, 220, 220, 255)
            } else {
                rgba(160, 160, 160, 255)
            };
            batch.fill(atlas, x, y, SORT_BUTTON, SORT_BUTTON, dark);
            batch.fill(
                atlas,
                x + 1.0,
                y + 1.0,
                SORT_BUTTON - 2.0,
                SORT_BUTTON - 2.0,
                face,
            );
            // Left, top, width, height within the button.
            let bars: &[[f32; 4]] = match kind {
                SortButton::Sort => &[[3., 3., 6., 1.], [3., 5., 5., 1.], [3., 7., 4., 1.]],
                SortButton::Columns => &[[4., 3., 1., 6.], [7., 3., 1., 6.]],
                SortButton::Rows => &[[3., 4., 6., 1.], [3., 7., 6., 1.]],
                SortButton::Down => &[
                    [5., 2., 2., 5.],
                    [3., 5., 6., 1.],
                    [4., 6., 4., 1.],
                    [3., 9., 6., 1.],
                ],
                SortButton::Up => &[
                    [5., 5., 2., 5.],
                    [3., 6., 6., 1.],
                    [4., 5., 4., 1.],
                    [3., 2., 6., 1.],
                ],
            };
            for &[bx, by, w, h] in bars {
                batch.fill(atlas, x + bx, y + by, w, h, dark);
            }
        }
    }
    /// A left press on a button does what it shows (true).
    pub(in crate::game) fn sort_press(&mut self) -> bool {
        let Some(r) = self.renderer.as_ref() else {
            return false;
        };
        let batch = self.interface_batch([r.config.width, r.config.height]);
        let (ox, oy) = if self.creative_inventory_open() {
            Self::creative_origin(&batch)
        } else {
            self.inventory_origin(&batch)
        };
        let (cx, cy) = self.cursor;
        let hit = self.sort_buttons().into_iter().find(|((x, y), ..)| {
            let (x, y) = (ox + x, oy + y);
            cx >= x && cx < x + SORT_BUTTON && cy >= y && cy < y + SORT_BUTTON
        });
        let Some((_, kind, slots)) = hit else {
            return false;
        };
        match kind {
            SortButton::Sort => self.sort_slots(&slots, None),
            SortButton::Columns => {
                let mut down = slots;
                let first = down.iter().copied().min().unwrap_or(0);
                down.sort_by_key(|&s| ((s - first) % 9, (s - first) / 9));
                self.sort_slots(&down, None);
            }
            SortButton::Rows => self.sort_slots(&slots, Some(9)),
            // A shift-click each, as vanilla moves them.
            SortButton::Down | SortButton::Up => {
                if self.carried.is_none() {
                    for slot in slots {
                        if self.slot_view(slot).is_some() {
                            self.tweak_click(slot, 0, Input::QuickMove);
                        }
                    }
                }
            }
        }
        true
    }
    /// The sort key: sorts the part under the cursor (the container when
    /// the cursor is over no slot).
    pub(in crate::game) fn sort_key_press(&mut self, key: KeyCode) -> bool {
        keybinds::key_name(key).is_some_and(|name| self.sort_input(name))
    }
    pub(in crate::game) fn sort_mouse_press(&mut self, button: MouseButton) -> bool {
        self.sort_input(&keybinds::mouse_name(button))
    }
    fn sort_input(&mut self, name: &str) -> bool {
        let e = &self.settings.extras;
        if !(e.sort || self.bundled.sort) || e.sort_key != name || self.recipe_search_focused() {
            return false;
        }
        let buttons = self.sort_buttons();
        let hovered = self.inventory_target().0;
        let slots = buttons
            .iter()
            .find(|(.., slots)| hovered.is_some_and(|h| slots.contains(&h)))
            .or(buttons.first())
            .map(|(.., slots)| slots.clone());
        let Some(slots) = slots else {
            return false;
        };
        self.sort_slots(&slots, None);
        true
    }
    /// Sorts `slots` with ordinary left clicks (needs an empty hand); with
    /// `line`, each item starts a line of that many.
    fn sort_slots(&mut self, slots: &[usize], line: Option<usize>) {
        if self.carried.is_some() {
            return;
        }
        let views: Vec<Option<ItemStack>> = slots.iter().map(|&s| self.slot_view(s)).collect();
        let clicks = {
            let rank = |s: &ItemStack| {
                let order = self.creative_screen.order_of(s).unwrap_or(usize::MAX);
                (order, hover_name(&self.pack.names, s))
            };
            let max = |s: &ItemStack| self.max_stack(s);
            inv_sort::plan_lines(&views, &rank, &max, line)
        };
        for i in clicks {
            self.tweak_click(slots[i], 0, Input::Pickup);
        }
    }
}
