use imgui::Ui;


use super::setup::UiSystem;

const MENU_BAR_SIZE_PX: f32 = 30.0;
const BASE_DISPLAY_SIZE_X: f32 = 0.0;
const BASE_DISPLAY_SIZE_Y: f32 = 0.0;
const GAP_BETWEEN_POPUP_ENTRIES: f32 = 4.0;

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



// -- Popup --------------------------------------------------------------------
#[derive(Clone, Debug)]
pub struct PopupEntry {
    pub label: String,
    pub action: MenuBarAction,
}

#[derive(Clone, Debug)]
pub struct Popup {
    id: String,
    entries: Vec<PopupEntry>,
    is_open: bool,
    grace_frames: u8,
}

impl Popup {
    pub fn new(id: impl Into<String>, entries: Vec<PopupEntry>) -> Self {
        Self {
            id: id.into(),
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

        ui.window(self.id.as_str())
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
}

// -- Button --------------------------------------------------------------------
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
    pub unsafe fn draw(&mut self, ui: &Ui, menu_bar_layout: &MenuBarLayout, is_first: bool) -> (bool, bool, [f32; 2]) {
        let btn_h = menu_bar_layout.size[1];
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

        let _btn_popup_hovered_bg = if self.popup_list.iter().any(|p| p.is_open) {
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

}






// -- Menu Bar --------------------------------------------------------------------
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
                    vec![
                    PopupEntry {
                        label: "Search bone".to_string(),
                        action: MenuBarAction::OpenBoneSearch,
                    },
                    PopupEntry {
                        label: "Reset bones".to_string(),
                        action: MenuBarAction::ResetBones,
                    }
                    ]),
                ],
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
    ResetBones,
}

impl UiSystem {
    pub unsafe fn draw_menu_bar(ui: &Ui, menu_bar: &mut MenuBar) -> MenuBarAction {
        let mut action = MenuBarAction::None;

        let _win_border = ui.push_style_var(imgui::StyleVar::WindowBorderSize(0.0));
        let _frame_border = ui.push_style_var(imgui::StyleVar::FrameBorderSize(0.0));
        let _padding = ui.push_style_var(imgui::StyleVar::WindowPadding([0.0, 0.0]));
        let _background = ui.push_style_color(imgui::StyleColor::WindowBg, [0.05, 0.055, 0.065, 0.98]);
        let _frame_rounding = ui.push_style_var(imgui::StyleVar::FrameRounding(3.0));
        let _item_spacing = ui.push_style_var(imgui::StyleVar::ItemSpacing([0.0, 0.0]));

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
                    let (btn_clicked, btn_hovered, anchor) = button.draw(ui, &menu_bar.layout, idx == 0);
                    for popup in &mut button.popup_list {
                        if btn_clicked || btn_hovered {
                            menu_bar.active_popup = Some(popup.id.clone());
                        }
                        popup.draw(ui, anchor, btn_hovered, btn_clicked, &mut action);
                        if !popup.is_open && menu_bar.active_popup.as_deref() == Some(popup.id.as_str()) {
                            menu_bar.active_popup = None;
                        }
                    }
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
