use anyhow::Result;

use crate::app::App;
use crate::model::Skeleton;
use crate::utils::color::Rgba;
use crate::utils::math::Vector3;

use super::animation_selector::{ draw_search_anim_window, SearchAnimAction};
use super::menu_bar::MenuBarLayout;
use super::setup::UiSystem;
use super::tiling::{
    PendingTilingChanges, TileWindowId, TileableWindowSpec, TilingFrameCtx, draw_tileable_window,
    set_tiling_zone,
};
use super::window_utils::{apply_frame_actions, collect_windows, no_drag_on_item};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchBoneAction {
    None,
    OpenBone(usize),
}

pub enum WindowType {
    Bone { list_idx: usize, bone_idx: usize },
    SearchBone,
    SearchAnim,
}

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

        // Save some data in app to use them without borrow issues
        let mut show_bone_search = app.ui_system.show_bone_search;
        let mut bone_search_query = app.ui_system.bone_search_query.clone();
        let mut show_animation_search = app.ui_system.show_animation_search;
        let mut animation_search_query = app.ui_system.animation_search_query.clone();
        let selected_bone = app.ui_system.selected_bone;
        let open_bones = app.ui_system.open_bone_windows.clone();
        let tiled_windows = app.ui_system.tiled_windows.clone();
        let dragged_window = app.ui_system.dragged_window;

        let windows = collect_windows(
            app.human.skeleton(),
            &open_bones,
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
        let mut search_bone_action = SearchBoneAction::None;
        let mut search_animation_action = SearchAnimAction::None;

        for window in windows {
            match window {
                WindowType::Bone { list_idx, bone_idx } => {
                    draw_bone_window(
                        ui,
                        app.human.skeleton(),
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

                WindowType::SearchBone => {
                    search_bone_action = draw_search_bone_window(
                        ui,
                        app.human.skeleton(),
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
                        app.human.animation().clips(),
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

// Draw each Modif Bone window
unsafe fn draw_bone_window(
    ui: &imgui::Ui,
    skeleton: &Skeleton,
    list_idx: usize,
    bone_idx: usize,
    open_bone_windows: &[usize],
    tiled_windows: &[(TileWindowId, usize)],
    dragged_window: Option<TileWindowId>,
    ctx: &mut TilingFrameCtx<'_>,
    changes: &mut PendingTilingChanges,
    pending_color_update: &mut Vec<(usize, Rgba)>,
    pending_dimension_update: &mut Vec<(usize, Vector3)>,
    still_open: &mut Vec<usize>,
) {
    // Get bone
    let Some(bone) = skeleton.bones().get(bone_idx) else {
        return;
    };

    // Init var for colors
    let colors = bone.color();
    let mut rgb: [f32; 4] = [
        colors.r as f32 / 255.0,
        colors.g as f32 / 255.0,
        colors.b as f32 / 255.0,
        colors.a as f32 / 255.0,
    ];

    //Init var for dimensions
    let dimensions = bone.dimension();
    let mut temp_dim: [f32; 3] = [dimensions.x, dimensions.y, dimensions.z];

    let mut color_changed = false;
    let mut dimension_changed = false;
    let window_title = format!("Bone: {}##bone_{}", bone.label(), bone_idx);
    let mut is_open = true;

    // Set window spec
    let spec = TileableWindowSpec {
        id: TileWindowId::Bone(bone_idx),
        title: &window_title,
        free_pos: [
            (ctx.display_size[0] / 2.0) + (list_idx as f32 * 20.0),
            (ctx.display_size[1] / 4.0) + (list_idx as f32 * 20.0),
        ],
        free_size: [ctx.display_size[0] / 6.0, ctx.display_size[1] / 4.0],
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
        |ui, dragging_item| {
            ui.text("Dimension");
            let dim_id = format!("##dim_{}", bone_idx);
            if ui.input_float3(dim_id, &mut temp_dim).build() {
                dimension_changed = true;
            }
            no_drag_on_item(ui, dragging_item);

            ui.separator();

            ui.text("Color");
            let picker_id = format!("##picker_{}", bone_idx);
            if ui.color_picker4(&picker_id, &mut rgb) {
                color_changed = true;
            }
            no_drag_on_item(ui, dragging_item);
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

    if dimension_changed {
        pending_dimension_update.push((
            bone_idx,
            Vector3 {
                x: temp_dim[0],
                y: temp_dim[1],
                z: temp_dim[2],
            },
        ));
    }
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
        |ui, dragging_item| {
            let _search_width = ui.push_item_width(-1.0);

            ui.input_text("##search_bone", search_query)
                .hint("Type a bone name...")
                .build();
            no_drag_on_item(ui, dragging_item);

            drop(_search_width);

            ui.separator();

            ui.child_window("##search_bone_results")
                .size([0.0, 0.0])
                .build(|| {
                    let query = search_query.to_lowercase();
                    for (idx, label) in &bones_list {
                        if query.is_empty() || label.to_lowercase().contains(&query) {
                            let id_str = format!("##bone_{}", idx);
                            let _id = ui.push_id(id_str);
                            let is_selected = selected_bone == *idx;
                            if ui.selectable_config(label).selected(is_selected).build() {
                                action = SearchBoneAction::OpenBone(*idx);
                            }
                        }
                    }
                });
        },
    );

    if !*open {
        search_query.clear();
    }

    action
}
