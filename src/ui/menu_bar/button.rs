// ── Imports ─────────────────────────────────────────────────────────────────
use imgui::Ui;

use crate::ui::menu_bar::{
    MenuBarLayout,
    popup::Popup
};

// ── Structs ─────────────────────────────────────────────────────────────────
#[derive(Clone, Debug)]
pub struct Button {
    label: &'static str,
    height: usize,
    width: usize,
    hovered_state: bool,
    popup_list: Vec<Popup>,
}

// ── Functions ─────────────────────────────────────────────────────────────────
impl Button {
    pub fn new(label: &'static str, width: usize, height: usize, popup_list: Vec<Popup>) -> Self {
        Self {
            label: label,
            height,
            width,
            hovered_state: false,
            popup_list,
        }
    }
    pub unsafe fn draw(&mut self, ui: &Ui, menu_bar_layout: &MenuBarLayout, is_first: bool) -> (bool, bool, [f32; 2]) {
        let btn_h = menu_bar_layout.size()[1];
        let btn_w = if self.width > 0 {
            self.width as f32
        } else {
            (ui.calc_text_size(&self.label)[0] + 24.0).max(70.0)
        };

        if is_first {
            ui.set_cursor_pos([0.0, 0.0]);
        } else {
            ui.same_line();
            ui.set_cursor_pos([ui.cursor_pos()[0], 0.0]);
        }

        let dark_bg = [0.02, 0.022, 0.028, 0.99];

        let _rounding = ui.push_style_var(imgui::StyleVar::FrameRounding(0.0));
        let _btn_hovered_bg = ui.push_style_color(imgui::StyleColor::ButtonHovered, dark_bg);
        let _btn_idle = ui.push_style_color(imgui::StyleColor::Button, [0.0, 0.0, 0.0, 0.0]);
        let _btn_active = ui.push_style_color(imgui::StyleColor::ButtonActive, [1.0, 1.0, 1.0, 0.08]);

        let _btn_popup_hovered_bg = if self.popup_list.iter().any(|p| p.is_open()) {
            Some(ui.push_style_color(imgui::StyleColor::Button, dark_bg))
        } else {
            None
        };

        let clicked = ui.button_with_size(&self.label, [btn_w, btn_h]);

        drop(_btn_popup_hovered_bg);
        drop(_btn_active);
        drop(_btn_idle);
        drop(_btn_hovered_bg);
        drop(_rounding);

        let hovered = ui.is_item_hovered();
        self.hovered_state = hovered;

        let anchor = [ui.item_rect_min()[0], ui.item_rect_max()[1]];
        (clicked, hovered, anchor)
    }

    // ── Methods ─────────────────────────────────────────────────────────────────
    pub fn popup_list(&self) -> &Vec<Popup> {
        &self.popup_list
    }

    pub fn popup_list_mut(&mut self) -> &mut Vec<Popup> {
        &mut self.popup_list
    }

}
