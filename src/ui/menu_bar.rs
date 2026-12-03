use imgui::Ui;

use super::setup::UiSystem;

const MENU_BAR_SIZE_PX: f32 = 30.0;

#[derive(Clone, Copy, Debug)]
pub struct MenuBarLayout {
    pos: [f32; 2],
    size: [f32; 2],
}

impl MenuBarLayout {
    pub fn from_display_size(display_size: [f32; 2]) -> Self {
        // Security to make sure we have the right menu bar height so everything is aligned
        let btn_h : f32 = 24.0;
        let min_content_h = btn_h + 4.0;
        let height = MENU_BAR_SIZE_PX.max(min_content_h) + 2.0;

        Self {
            pos: [0.0, 0.0],
            size: [display_size[0], height],
        }
    }

    pub fn bottom_y(&self) -> f32 {
        self.pos[1] + self.size[1]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuBarAction {
    None,
    OpenBoneSearch,
    OpenAnimationPicker,
}

pub struct MenuBarItem<'a> {
    pub label: &'a str,
    pub popup_id: &'a str,
    pub draw_items: fn(&imgui::Ui, &mut MenuBarAction),
}



impl UiSystem {
    pub unsafe fn menu_bar_button(
        ui: &imgui::Ui,
        label: &str,
        is_first: bool,
    ) -> (bool, f32) {
        let btn_h: f32 = 24.0;
        let btn_w: f32 = (ui.calc_text_size(label)[0] + 24.0).max(70.0);
        let top_y = ((MENU_BAR_SIZE_PX - btn_h) * 0.5).max(2.0);

        if is_first {
            ui.set_cursor_pos([12.0, top_y]);
        } else {
            ui.same_line();
            ui.set_cursor_pos([ui.cursor_pos()[0], top_y]);
        }

        let clicked = ui.button_with_size(label, [btn_w, btn_h]);
        let hovered = ui.is_item_hovered();
        let anchor_x = ui.item_rect_min()[0];

        (clicked || hovered, anchor_x)
    }


    pub unsafe fn menu_bar_popup(
        ui: &imgui::Ui,
        layout: MenuBarLayout,
        popup_id: &str,
        anchor_x: f32,
        should_open: bool,
        action: &mut MenuBarAction,
        draw_items: impl FnOnce(&imgui::Ui, &mut MenuBarAction),
    ) {
        if should_open {
            ui.open_popup(popup_id);
        }

        imgui::sys::igSetNextWindowPos(
            imgui::sys::ImVec2 {
                x: anchor_x,
                y: layout.bottom_y() + 2.0,
            },
            imgui::sys::ImGuiCond_Always as i32,
            imgui::sys::ImVec2 { x: 0.0, y: 0.0 },
        );

        let _menu_pad = ui.push_style_var(imgui::StyleVar::WindowPadding([10.0, 8.0]));
        ui.popup(popup_id, || {
            draw_items(ui, action);
        });
        drop(_menu_pad);
    }


    pub unsafe fn draw_menu_bar(ui: &Ui, layout: MenuBarLayout) -> MenuBarAction {
        let mut action = MenuBarAction::None;

        let _padding = ui.push_style_var(imgui::StyleVar::WindowPadding([8.0, 0.0]));
        let _background = ui.push_style_color(imgui::StyleColor::WindowBg, [0.05, 0.055, 0.065, 0.98]);
        let _popup_rounding = ui.push_style_var(imgui::StyleVar::PopupRounding(3.0));
        let _popup_border = ui.push_style_var(imgui::StyleVar::PopupBorderSize(1.0));
        let _frame_rounding = ui.push_style_var(imgui::StyleVar::FrameRounding(3.0));
        let _item_spacing = ui.push_style_var(imgui::StyleVar::ItemSpacing([8.0, 6.0]));
        let _btn_idle = ui.push_style_color(imgui::StyleColor::Button, [0.0, 0.0, 0.0, 0.0]);
        let _btn_hover = ui.push_style_color(imgui::StyleColor::ButtonHovered, [0.0, 0.0, 0.0, 0.0]);
        let _btn_active = ui.push_style_color(imgui::StyleColor::ButtonActive, [1.0, 1.0, 1.0, 0.08]);

        ui.window("Editor")
            .size(layout.size, imgui::Condition::Always)
            .position(layout.pos, imgui::Condition::Always)
            .flags(
                imgui::WindowFlags::NO_MOVE
                    | imgui::WindowFlags::NO_COLLAPSE
                    | imgui::WindowFlags::NO_TITLE_BAR
                    | imgui::WindowFlags::NO_RESIZE
                    | imgui::WindowFlags::NO_SCROLLBAR
                    | imgui::WindowFlags::NO_SCROLL_WITH_MOUSE,
            )
            .build(|| {
                let (open_bones, bones_x) = Self::menu_bar_button(ui, "Bones", true);
                Self::menu_bar_popup(
                    ui,
                    layout,
                    "##bones_dropdown",
                    bones_x,
                    open_bones,
                    &mut action,
                    |ui, act| {
                        if ui.menu_item("Search bone") {
                            *act = MenuBarAction::OpenBoneSearch;
                        }
                    },
                );

                let (open_anim, anim_x) = Self::menu_bar_button(ui, "Animations", false);
                Self::menu_bar_popup(
                    ui,
                    layout,
                    "##animation_dropdown",
                    anim_x,
                    open_anim,
                    &mut action,
                    |ui, act| {
                        if ui.menu_item("Load animation") {
                            *act = MenuBarAction::OpenAnimationPicker;
                        }
                    },
                );
            });

        drop(_btn_active);
        drop(_btn_hover);
        drop(_btn_idle);
        drop(_item_spacing);
        drop(_frame_rounding);
        drop(_popup_border);
        drop(_popup_rounding);
        drop(_padding);
        drop(_background);

        action
    }
}
