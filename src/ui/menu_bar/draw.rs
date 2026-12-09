// ── Imports ─────────────────────────────────────────────────────────────────
use imgui::Ui;

use crate::ui::{
    UiSystem,
    menu_bar::bar::MenuBar
};

// ── Structs ─────────────────────────────────────────────────────────────────
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuBarAction {
    None,
    OpenModelSearch,
    OpenBoneSearch,
    OpenAnimationPicker,
    ResetBones,
}

// ── Functions ─────────────────────────────────────────────────────────────────
impl UiSystem {
    pub unsafe fn draw_menu_bar(ui: &Ui, menu_bar: &mut MenuBar) -> MenuBarAction {
        let mut action = MenuBarAction::None;

        let _win_border = ui.push_style_var(imgui::StyleVar::WindowBorderSize(0.0));
        let _frame_border = ui.push_style_var(imgui::StyleVar::FrameBorderSize(0.0));
        let _padding = ui.push_style_var(imgui::StyleVar::WindowPadding([0.0, 0.0]));
        let _background = ui.push_style_color(imgui::StyleColor::WindowBg, [0.05, 0.055, 0.065, 0.98]);
        let _frame_rounding = ui.push_style_var(imgui::StyleVar::FrameRounding(3.0));
        let _item_spacing = ui.push_style_var(imgui::StyleVar::ItemSpacing([0.0, 0.0]));

        let mut last_btn_right_x = 0.0_f32;

        let layout = menu_bar.layout();
        let mut active_popup: Option<String> = None;

        ui.window("Editor")
            .size(menu_bar.layout().size(), imgui::Condition::Always)
            .position(menu_bar.layout().pos(), imgui::Condition::Always)
            .flags(
                imgui::WindowFlags::NO_MOVE
                    | imgui::WindowFlags::NO_COLLAPSE
                    | imgui::WindowFlags::NO_TITLE_BAR
                    | imgui::WindowFlags::NO_RESIZE
                    | imgui::WindowFlags::NO_SCROLLBAR
                    | imgui::WindowFlags::NO_SCROLL_WITH_MOUSE,
            )
            .build(|| {
                for (idx, button) in menu_bar.buttons_mut().iter_mut().enumerate() {
                    let (btn_clicked, btn_hovered, anchor) = button.draw(ui, &layout, idx == 0);
                    last_btn_right_x = ui.item_rect_max()[0];

                    for popup in button.popup_list_mut() {
                        if btn_clicked || btn_hovered {
                            active_popup = Some(popup.id().to_string());
                        }
                        popup.draw(ui, anchor, btn_hovered, btn_clicked, &mut action);
                        if !popup.is_open() {
                            active_popup = None;
                        }
                    }
                }

                *menu_bar.active_popup_mut() = active_popup;
                ui.same_line();

                let help_text = "Press 'i' to toggle info";
                let help_text_w = ui.calc_text_size(help_text)[0];
                let help_text_right_gap = 8.0_f32;
                let min_gap_from_menu = 16.0_f32;

                let pos_x = menu_bar.layout().size()[0] - help_text_w - help_text_right_gap;
                let pos_y = 0.0;

                if pos_x >= last_btn_right_x + min_gap_from_menu {
                    ui.set_cursor_pos([pos_x, pos_y]);
                    ui.text(help_text);
                }
            });

        drop(_item_spacing);
        drop(_frame_rounding);
        drop(_padding);
        drop(_background);
        drop(_frame_border);
        drop(_win_border);

        action
    }
}
