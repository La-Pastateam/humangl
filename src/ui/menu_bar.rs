use imgui::{Ui, sys::igCloseCurrentPopup};

use super::setup::UiSystem;

const MENU_BAR_SIZE_PX: f32 = 30.0;
const BASE_DISPLAY_SIZE_X: f32 = 0.0;
const BASE_DISPLAY_SIZE_Y: f32 = 0.0;
// -- Menu Bar Layout --------------------------------------------------------------------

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



// -- Menu Bar Layout --------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct PopupEntry {
    pub label: String,
    pub action: MenuBarAction,
}

#[derive(Clone, Debug)]
pub struct Popup {
    id: String,
    entries: Vec<PopupEntry>,
    hovered_state: bool,
}

impl Popup {
    pub fn new(id: impl Into<String>, entries: Vec<PopupEntry>) -> Self {
        Self {
            id: id.into(),
            entries,
            hovered_state: false,
        }
    }

    pub unsafe fn draw(
        &mut self,
        ui: &Ui,
        anchor: [f32; 2],
        should_open: bool,
        action: &mut MenuBarAction,
    ) {
        if should_open {
            ui.open_popup(self.id.as_str());
        }

        imgui::sys::igSetNextWindowPos(
            imgui::sys::ImVec2 {
                x: anchor[0],
                y: anchor[1],
            },
            imgui::sys::ImGuiCond_Always as i32,
            imgui::sys::ImVec2 { x: 0.0, y: 0.0 },
        );

        let _menu_pad = ui.push_style_var(imgui::StyleVar::WindowPadding([10.0, 8.0]));


        ui.popup(self.id.as_str(), || {
            self.hovered_state = imgui::sys::igIsWindowHovered(
                imgui::sys::ImGuiHoveredFlags_AllowWhenBlockedByActiveItem as i32,
            );

            for entry in &self.entries {
                if ui.menu_item(&entry.label) {
                    *action = entry.action;
                }
            }
        });
        drop(_menu_pad);
    }
}

// -- Menu Bar Layout --------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct Button {
    label: String,
    height: usize,
    width: usize,
    hovered_state: bool,
    popup_list: Vec<Popup>,
}

impl Button {
    pub fn new(label: impl Into<String>, width: usize, height: usize, popup_list: Vec<Popup>) -> Self {
        Self {
            label: label.into(),
            height,
            width,
            hovered_state: false,
            popup_list,
        }
    }
    pub unsafe fn draw(&mut self, ui: &Ui, is_first: bool) -> (bool, [f32; 2]) {
        let btn_h = if self.height > 0 {
            self.height as f32
        } else {
            24.0
        };
        let btn_w = if self.width > 0 {
            self.width as f32
        } else {
            (ui.calc_text_size(&self.label)[0] + 24.0).max(70.0)
        };
        let top_y = ((MENU_BAR_SIZE_PX - btn_h) * 0.5).max(2.0);

        if is_first {
            ui.set_cursor_pos([12.0, top_y]);
        } else {
            ui.same_line();
            ui.set_cursor_pos([ui.cursor_pos()[0], top_y]);
        }

        let clicked = ui.button_with_size(&self.label, [btn_w, btn_h]);
        let hovered = ui.is_item_hovered();
        self.hovered_state = hovered;

        let anchor = [ui.item_rect_min()[0], ui.item_rect_max()[1]];
        (clicked || hovered, anchor)
    }
}






// -- Menu Bar Layout --------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct MenuBar {
    buttons: Vec<Button>,
    layout: MenuBarLayout,
    active_popup: Option<String>,
}

impl MenuBar {
    pub fn new() -> Self{
        let buttons = vec![
            Button::new(
                "Bones",
                0,
                0,
                vec![Popup::new(
                    "##bones_dropdown",
                    vec![PopupEntry {
                        label: "Search bone".to_string(),
                        action: MenuBarAction::OpenBoneSearch,
                    }],
                )],
            ),
            Button::new(
                "Animations",
                0,
                0,
                vec![Popup::new(
                    "##animation_dropdown",
                    vec![PopupEntry {
                        label: "Load animation".to_string(),
                        action: MenuBarAction::OpenAnimationPicker,
                    }],
                )],
            ),
        ];
        let base_display_size: [f32; 2] = [BASE_DISPLAY_SIZE_X, BASE_DISPLAY_SIZE_Y];
        let layout = MenuBarLayout::from_display_size(base_display_size);
        let active_popup = None;

        Self {
            buttons,
            layout,
            active_popup,
        }
    }

    // ── Methods ─────────────────────────────────────────────────────────────────

    pub fn layout(&self) -> MenuBarLayout {
        self.layout
    }

    pub fn layout_mut(&mut self) -> &mut MenuBarLayout {
        &mut self.layout
    }
}











// -- UiSystem --------------------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuBarAction {
    None,
    OpenBoneSearch,
    OpenAnimationPicker,
}

impl UiSystem {
    pub unsafe fn draw_menu_bar(ui: &Ui, menu_bar: &mut MenuBar) -> MenuBarAction {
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
            .size(menu_bar.layout.size, imgui::Condition::Always)
            .position(menu_bar.layout.pos, imgui::Condition::Always)
            .flags(
                imgui::WindowFlags::NO_MOVE
                    | imgui::WindowFlags::NO_COLLAPSE
                    | imgui::WindowFlags::NO_TITLE_BAR
                    | imgui::WindowFlags::NO_RESIZE
                    | imgui::WindowFlags::NO_SCROLLBAR
                    | imgui::WindowFlags::NO_SCROLL_WITH_MOUSE,
            )
            .build(|| {
                for (idx, button) in menu_bar.buttons.iter_mut().enumerate() {
                    let (should_open, anchor) = button.draw(ui, idx == 0);
                    for popup in &mut button.popup_list {
                        if should_open {
                            menu_bar.active_popup = Some(popup.id.clone());
                        }
                        popup.draw(ui, anchor, should_open, &mut action);
                    }
                }
                let mouse_down = ui.is_mouse_down(imgui::MouseButton::Left);

                if let Some(active_id) = menu_bar.active_popup.clone() {
                    for button in &mut menu_bar.buttons {
                        for popup in &mut button.popup_list {
                            if popup.id == active_id {
                                let keep_open = button.hovered_state || popup.hovered_state || mouse_down;
                                if !keep_open {
                                    menu_bar.active_popup = None;
                                    popup.hovered_state = false;
                                    ui.popup(popup.id.as_str(), || {
                                        if !button.hovered_state && !popup.hovered_state && !mouse_down {
                                            igCloseCurrentPopup();
                                        }
                                    });
                                }
                            }
                        }
                    }
                }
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
