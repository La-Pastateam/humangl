use anyhow::Result;

use crate::model::Skeleton;
use crate::app::App;
use crate::utils::color::Rgba;

use super::setup::UiSystem;
use super::menu_bar::{ MenuBarAction, MenuBarLayout };
use super::tiling::{    PendingTilingChanges, TileWindowId, set_tiling_zone,
                        TilingFrameCtx, cleanup_tiled_windows, TileableWindowSpec,
                        apply_tiling_changes, draw_tileable_window
};

impl UiSystem {
    pub unsafe fn draw_ui(app: &mut App) -> Result<()> {
        if !app.ui_system.show_ui {
            return Ok(());
        }

        let ui: &imgui::Ui = app.ui_system.imgui.frame();
        let display_size = ui.io().display_size;
        let menu_layout = MenuBarLayout::from_display_size(display_size);
        let zones = set_tiling_zone(display_size, menu_layout);
        // -- Menu Bar --------------------------------------------------------------------
        let menu_action = UiSystem::draw_menu_bar(ui, menu_layout);

        // Save some data in app to use them without borrow issues
        let mut show_search = app.ui_system.show_bone_search;
        let mut search_query = app.ui_system.bone_search_query.clone();
        let selected_bone = app.ui_system.selected_bone;
        let open_bones = app.ui_system.open_bone_windows.clone();
        let tiled_windows = app.ui_system.tiled_windows.clone();
        let dragged_window = app.ui_system.dragged_window;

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
        let mut still_open: Vec<usize> = Vec::new();

        // -- Search Bone Window --------------------------------------------------------------------
        let search_action = if show_search {
            draw_search_bone_window(
                ui,
                &app.skeleton,
                &mut show_search,
                &mut search_query,
                selected_bone,
                &tiled_windows,
                dragged_window,
                &mut ctx,
                &mut changes,
            )
        } else {
            SearchBoneAction::None
        };

        // -- Modif Bone Windows --------------------------------------------------------------------
        draw_bone_windows(
            ui,
            &app.skeleton,
            &open_bones,
            &tiled_windows,
            dragged_window,
            &mut ctx,
            &mut changes,
            &mut color_updates,
            &mut still_open,
        );


        // Check if we need to open Search Bone window next frame
        if menu_action == MenuBarAction::OpenBoneSearch {
            show_search = true;
        }

        // Check if we need to open a Bone window and which one
        if let SearchBoneAction::OpenBone(bone_idx) = search_action {
            app.ui_system.selected_bone = bone_idx;
            if !still_open.contains(&bone_idx) {
                still_open.push(bone_idx);
            }
            search_query.clear();
        }

        // Update all vectors and state var
        app.ui_system.show_bone_search = show_search;
        app.ui_system.bone_search_query = search_query;
        app.ui_system.open_bone_windows = still_open;
        cleanup_tiled_windows(app);
        apply_tiling_changes(app, changes);
        apply_color_updates(app, color_updates);

        Ok(())
    }
}



// Draw each Modif Bone window
unsafe fn draw_bone_windows(
    ui: &imgui::Ui,
    skeleton: &Skeleton,
    open_bone_windows: &[usize],
    tiled_windows: &[(TileWindowId, usize)],
    dragged_window: Option<TileWindowId>,
    ctx: &mut TilingFrameCtx<'_>,
    changes: &mut PendingTilingChanges,
    pending_color_update: &mut Vec<(usize, Rgba)>,
    still_open: &mut Vec<usize>,
) {
    let free_size = [ctx.display_size[0] / 6.0, ctx.display_size[1] / 4.0];

    for (i, &bone_idx) in open_bone_windows.iter().enumerate() {
        // Get bone
        let Some(bone) = skeleton.bones().get(bone_idx) else {
            continue;
        };

        // Init var for colors
        let colors = bone.color();
        let mut rgb: [f32; 4] = [
            colors.r as f32 / 255.0,
            colors.g as f32 / 255.0,
            colors.b as f32 / 255.0,
            colors.a as f32 / 255.0,
        ];

        let mut color_changed = false;
        let window_title = format!("Bone: {}##bone_{}", bone.label(), bone_idx);
        let mut is_open = true;

        // Set window spec
        let spec = TileableWindowSpec {
            id: TileWindowId::Bone(bone_idx),
            title: &window_title,
            free_pos: [
                (ctx.display_size[0] / 2.0) + (i as f32 * 20.0),
                (ctx.display_size[1] / 4.0) + (i as f32 * 20.0),
            ],
            free_size,
        };

        // Call the tilable window we want
        draw_tileable_window(
            ui,
            spec,
            &mut is_open,
            tiled_windows,
            dragged_window,
            ctx,
            changes,
            |ui| {
                ui.text("Change color !");
                let picker_id = format!("##picker_{}", bone_idx);
                if ui.color_picker4(&picker_id, &mut rgb) {
                    color_changed = true;
                }
            },
        );

        // Update pending Vectors
        if is_open {
            still_open.push(bone_idx);
        }

        if color_changed {
            pending_color_update.push((
                bone_idx,
                Rgba {
                    r: (rgb[0] * 255.0).round() as u8,
                    g: (rgb[1] * 255.0).round() as u8,
                    b: (rgb[2] * 255.0).round() as u8,
                    a: (rgb[3] * 255.0).round() as u8,
                },
            ));
        }
    }
}


fn apply_color_updates(app: &mut App, updates: Vec<(usize, Rgba)>) {
    for (bone_idx, new_color) in updates {
        if let Some(bone) = app.skeleton.bones_mut().get_mut(bone_idx) {
            bone.change_color(new_color);
        }
    }
}



#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SearchBoneAction {
    None,
    OpenBone(usize),
}

unsafe fn draw_search_bone_window(
    ui: &imgui::Ui,
    skeleton: &Skeleton,
    open: &mut bool,
    search_query: &mut String,
    selected_bone: usize,
    tiled_windows: &[(TileWindowId, usize)],
    dragged_window: Option<TileWindowId>,
    ctx: &mut TilingFrameCtx<'_>,
    changes: &mut PendingTilingChanges,
) -> SearchBoneAction {
    if !*open {
        return SearchBoneAction::None;
    }

    let mut action = SearchBoneAction::None;
    // Get Bone list with id and label
    let bones_list: Vec<(usize, String)> = skeleton
        .bones()
        .iter()
        .enumerate()
        .map(|(idx, b)| (idx, b.label().to_string()))
        .collect();

    // Set window spec
    let spec = TileableWindowSpec {
        id: TileWindowId::SearchBone,
        title: "Search Bone",
        free_pos: [ctx.display_size[0] * 0.25, ctx.display_size[1] * 0.20],
        free_size: [280.0, 340.0],
    };

    // Call the tilable window we want
    draw_tileable_window(
        ui,
        spec,
        open,
        tiled_windows,
        dragged_window,
        ctx,
        changes,
        |ui| {
            ui.input_text("Search", search_query)
                .hint("Type a bone name...")
                .build();

            ui.separator();

            let query = search_query.to_lowercase();
            for (idx, label) in &bones_list {
                if query.is_empty() || label.to_lowercase().contains(&query) {
                    let is_selected = selected_bone == *idx;
                    if ui.selectable_config(label).selected(is_selected).build() {
                        action = SearchBoneAction::OpenBone(*idx);
                    }
                }
            }
        },
    );

    action
}
