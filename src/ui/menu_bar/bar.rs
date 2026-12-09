// ── Imports ─────────────────────────────────────────────────────────────────
use crate::ui::menu_bar::{
    MenuBarLayout,
    button::Button,
    draw::MenuBarAction,
    popup::{
        Popup,
        PopupEntry
    }
};

// ── Constants ─────────────────────────────────────────────────────────────────
const BASE_DISPLAY_SIZE_X: f32 = 0.0;
const BASE_DISPLAY_SIZE_Y: f32 = 0.0;

// ── Structs ─────────────────────────────────────────────────────────────────
#[derive(Clone, Debug)]
pub struct MenuBar {
    buttons: Vec<Button>,
    layout: MenuBarLayout,
    active_popup: Option<String>,
}

// ── Functions ─────────────────────────────────────────────────────────────────
impl MenuBar {
    pub fn new() -> Self{
        let buttons = vec![
            Button::new(
                "3D Model",
                0,
                0,
                vec![Popup::new(
                    "##model_dropdown",
                    vec![
                        PopupEntry {
                            label: "Change model",
                            action: MenuBarAction::OpenModelSearch,
                        }
                    ]
                )]
            ),
            Button::new(
                "Bones",
                0,
                0,
                vec![Popup::new(
                    "##bones_dropdown",
                    vec![
                    PopupEntry {
                        label: "Search bone",
                        action: MenuBarAction::OpenBoneSearch,
                    },
                    PopupEntry {
                        label: "Reset bones",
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
                        label: "Load animation",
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

    pub fn buttons(&self) -> &Vec<Button> {
        &self.buttons
    }

    pub fn buttons_mut(&mut self) -> &mut Vec<Button> {
        &mut self.buttons
    }

    pub fn active_popup(&self) -> &Option<String> {
        &self.active_popup
    }

    pub fn active_popup_mut(&mut self) -> &mut Option<String> {
        &mut self.active_popup
    }
}
