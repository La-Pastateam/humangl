// ── Imports ─────────────────────────────────────────────────────────────────
use anyhow::Result;

use crate::{
    app::App, ui::{
        UiSystem, menu_bar::MenuBarLayout, tiling::{
            PendingTilingChanges,
            TilingFrameCtx,
            set_tiling_zone
        }, windows::{
            bone::draw_bone_window, info::InfoWindow, search_animation::{
                SearchAnimAction,
                draw_search_anim_window
            }, search_bone::{
                SearchBoneAction,
                draw_search_bone_window
            }, search_model::{SearchModelAction, draw_search_model_window}, utils::{
                apply_frame_actions,
                collect_windows
            }
        }
    }, utils::{
        color::Rgba,
        math::Vector3
    }
};

// ── Structs ─────────────────────────────────────────────────────────────────
pub enum WindowType {
    Bone { list_idx: usize, bone_idx: usize },
    SearchModel,
    SearchBone,
    SearchAnim,
}

// ── Functions ─────────────────────────────────────────────────────────────────
impl UiSystem {
    pub unsafe fn draw_ui(app: &mut App) -> Result<()> {
        let ui: &imgui::Ui = app.ui_system.imgui.frame();

        if !app.ui_system.show_ui {
            return Ok(());
        }

        let display_size = ui.io().display_size;
        let menu_layout = MenuBarLayout::from_display_size(display_size);
        *app.ui_system.menu_bar.layout_mut() = menu_layout;
        let zones = set_tiling_zone(display_size, app.ui_system.menu_bar.layout());
        // -- Menu Bar --------------------------------------------------------------------
        let menu_action = UiSystem::draw_menu_bar(ui, &mut app.ui_system.menu_bar);

        // -- Info Window --------------------------------------------------------------------
        if app.ui_system.show_help_window {
            let info_window = InfoWindow::new(ui);
            info_window.draw_window(ui);
        }

        // -- Tileable Windows --------------------------------------------------------------------
        // Save some data in app to use them without borrow issues
        let mut show_model_search = app.ui_system.show_model_search;
        let mut model_search_query = app.ui_system.model_search_query.clone();
        let mut show_bone_search = app.ui_system.show_bone_search;
        let mut bone_search_query = app.ui_system.bone_search_query.clone();
        let mut show_animation_search = app.ui_system.show_animation_search;
        let mut animation_search_query = app.ui_system.animation_search_query.clone();
        let selected_bone = app.ui_system.selected_bone;
        let open_bones = app.ui_system.open_bone_windows.clone();
        let tiled_windows = app.ui_system.tiled_windows.clone();
        let dragged_window = app.ui_system.dragged_window;

        let windows = collect_windows(
            app.bodies.get_current_body().skeleton(),
            &open_bones,
            show_model_search,
            show_bone_search,
            show_animation_search,
            &tiled_windows,
        );

        // Prepare an array to save how many window in each tiling zone
        let mut slot_in_zone = [0; 2];
        // Use TilingFrameContext struct to have less args in function
        // and make it more readable
        let mut ctx = TilingFrameCtx {
            display_size,
            zones: &zones,
            slot_in_zone: &mut slot_in_zone,
            mouse_down_left: ui.is_mouse_down(imgui::MouseButton::Left),
        };

        // Vec to store pending updates
        let mut changes = PendingTilingChanges::new();
        let mut color_updates: Vec<(usize, Rgba)> = Vec::new();
        let mut dimension_updates: Vec<(usize, Vector3)> = Vec::new();
        let mut still_open: Vec<usize> = Vec::new();
        let mut search_model_action = SearchModelAction::None;
        let mut search_bone_action = SearchBoneAction::None;
        let mut search_animation_action = SearchAnimAction::None;

        for window in windows {
            match window {
                WindowType::Bone { list_idx, bone_idx } => {
                    draw_bone_window(
                        ui,
                        app.bodies.get_current_body().skeleton(),
                        list_idx,
                        bone_idx,
                        &open_bones,
                        &tiled_windows,
                        dragged_window,
                        &mut ctx,
                        &mut changes,
                        &mut color_updates,
                        &mut dimension_updates,
                        &mut still_open,
                    );
                }

                WindowType::SearchModel => {
                    search_model_action = draw_search_model_window(
                        ui,
                        app.bodies.bodies(),
                        &mut show_model_search,
                        &mut model_search_query,
                        &tiled_windows,
                        dragged_window,
                        &mut ctx,
                        &mut changes,
                    );
                }

                WindowType::SearchBone => {
                    search_bone_action = draw_search_bone_window(
                        ui,
                        app.bodies.get_current_body().skeleton(),
                        &mut show_bone_search,
                        &mut bone_search_query,
                        selected_bone,
                        &tiled_windows,
                        dragged_window,
                        &mut ctx,
                        &mut changes,
                    );
                }

                WindowType::SearchAnim => {
                    search_animation_action = draw_search_anim_window(
                        ui,
                        app.bodies.get_current_body().animation().clips(),
                        &mut show_animation_search,
                        &mut animation_search_query,
                        &tiled_windows,
                        dragged_window,
                        &mut ctx,
                        &mut changes,
                    );
                }
            }
        }

        apply_frame_actions(
            app,
            menu_action,
            search_model_action,
            show_model_search,
            model_search_query,
            search_bone_action,
            show_bone_search,
            bone_search_query,
            search_animation_action,
            show_animation_search,
            animation_search_query,
            still_open,
            changes,
            color_updates,
            dimension_updates,
        );

        Ok(())
    }
}
