// ── Imports ─────────────────────────────────────────────────────────────────
use imgui::Ui;

use crate::ui::menu_bar::draw::MenuBarAction;

// ── Constants ─────────────────────────────────────────────────────────────────
const GAP_BETWEEN_POPUP_ENTRIES: f32 = 4.0;

// ── Structs ─────────────────────────────────────────────────────────────────
#[derive(Clone, Debug)]
pub struct PopupEntry {
    pub label: &'static str,
    pub action: MenuBarAction,
}

#[derive(Clone, Debug)]
pub struct Popup {
    id: &'static str,
    entries: Vec<PopupEntry>,
    is_open: bool,
    grace_frames: u8,
}

// ── Functions ─────────────────────────────────────────────────────────────────
impl Popup {
    pub fn new(id: &'static str, entries: Vec<PopupEntry>) -> Self {
        Self {
            id: id,
            entries,
            is_open: false,
            grace_frames: 0,
        }
    }

    pub unsafe fn draw(
        &mut self,
        ui: &Ui,
        anchor: [f32; 2],
        btn_hovered: bool,
        btn_clicked: bool,
        action: &mut MenuBarAction,
    ) {
        if btn_hovered || btn_clicked {
            self.is_open = true;
            self.grace_frames = 0;
        }

        if !self.is_open {
            return;
        }

        let mut win_hovered = false;
        let pad_x = 12.0_f32;
        let max_text_w = self
            .entries
            .iter()
            .map(|e| ui.calc_text_size(&e.label)[0])
            .fold(0.0_f32, f32::max);
        let row_w = (max_text_w + pad_x * 2.0).max(20.0);
        let row_h = 22.0_f32;

        let _popup_bg = ui.push_style_color(imgui::StyleColor::WindowBg, [0.02, 0.022, 0.028, 0.99]);
        let _popup_pad = ui.push_style_var(imgui::StyleVar::WindowPadding([pad_x, 8.0]));
        let _popup_border = ui.push_style_var(imgui::StyleVar::WindowBorderSize(0.0));
        let _popup_rounding = ui.push_style_var(imgui::StyleVar::WindowRounding(0.0));
        let _popup_spacing = ui.push_style_var(imgui::StyleVar::ItemSpacing([0.0, 0.0]));

        ui.window(self.id)
            .position([anchor[0], anchor[1] - 1.0], imgui::Condition::Always)
            .flags(
                imgui::WindowFlags::NO_TITLE_BAR
                    | imgui::WindowFlags::NO_RESIZE
                    | imgui::WindowFlags::NO_MOVE
                    | imgui::WindowFlags::NO_COLLAPSE
                    | imgui::WindowFlags::ALWAYS_AUTO_RESIZE,
            )
            .build(|| {
                win_hovered = ui.is_window_hovered();

                for (idx, entry) in self.entries.iter().enumerate() {
                    if idx > 0 {
                        ui.dummy([0.0, GAP_BETWEEN_POPUP_ENTRIES]);
                    }
                    let row_y = ui.cursor_pos()[1];

                    let clicked_row = ui.selectable_config(&format!("##{}", entry.label))
                        .size([row_w, row_h])
                        .build();

                    ui.set_cursor_pos([pad_x, row_y]);
                    ui.text(&entry.label);

                    if clicked_row {
                        *action = entry.action;
                        self.is_open = false;
                    }
                }
            });

        drop(_popup_spacing);
        drop(_popup_rounding);
        drop(_popup_border);
        drop(_popup_pad);
        drop(_popup_bg);

        if btn_hovered || win_hovered || ui.is_mouse_down(imgui::MouseButton::Left) {
            self.grace_frames = 0;
        } else {
            self.grace_frames = self.grace_frames.saturating_add(1);
            if self.grace_frames > 15 {
                self.is_open = false;
                self.grace_frames = 0;
            }
        }
    }

    // ── Methods ─────────────────────────────────────────────────────────────────

    pub fn id(&self) ->  &'static str{
        self.id
    }

    pub fn is_open(&self) -> bool {
        self.is_open
    }
}

