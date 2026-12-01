use crate::app::App;
use crate::model::Skeleton;
use crate::utils::color::Rgba;
use crate::utils::math::Vector3;

use super::menu_bar::MenuBarAction;
use super::tiling::{
    PendingTilingChanges, TileWindowId, apply_tiling_changes, cleanup_tiled_windows,
};
use super::windows::{SearchBoneAction, WindowType};

pub fn apply_frame_actions(
    app: &mut App,
    menu_action: MenuBarAction,
    search_action: SearchBoneAction,
    mut show_search: bool,
    mut search_query: String,
    mut still_open: Vec<usize>,
    changes: PendingTilingChanges,
    color_updates: Vec<(usize, Rgba)>,
    dimension_updates: Vec<(usize, Vector3)>,
) {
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
    apply_dimension_updates(app, dimension_updates);
}

fn apply_color_updates(app: &mut App, updates: Vec<(usize, Rgba)>) {
    let skeleton = app.human.skeleton_mut();
    for (bone_idx, new_color) in updates {
        if let Some(bone) = skeleton.bones_mut().get_mut(bone_idx) {
            bone.change_color(new_color);
        }
    }
}

fn apply_dimension_updates(app: &mut App, updates: Vec<(usize, Vector3)>) {
    let skeleton = app.human.skeleton_mut();
    for (bone_idx, new_color) in updates {
        if let Some(bone) = skeleton.bones_mut().get_mut(bone_idx) {
            bone.change_dimension(new_color);
        }
    }
}

pub fn collect_windows(
    skeleton: &Skeleton,
    open_bones: &[usize],
    show_search: bool,
    tiled_windows: &[(TileWindowId, usize)],
) -> Vec<WindowType> {
    let mut windows: Vec<(usize, WindowType)> = Vec::new();

    // Get all bone windows and sort by order in tiled_windows
    for (list_idx, &bone_idx) in open_bones.iter().enumerate() {
        if skeleton.bones().get(bone_idx).is_some() {
            let id = TileWindowId::Bone(bone_idx);
            let order = tiled_windows
                .iter()
                .position(|(w_id, _)| *w_id == id)
                .unwrap_or(usize::MAX);
            windows.push((order, WindowType::Bone { list_idx, bone_idx }));
        }
    }

    // Get bone search window and take tis order in tiled_windows
    if show_search {
        let order = tiled_windows
            .iter()
            .position(|(w_id, _)| *w_id == TileWindowId::SearchBone)
            .unwrap_or(usize::MAX);
        windows.push((order, WindowType::SearchBone));
    }

    // Sort the vector by window order in tiled_windows vector
    windows.sort_by_key(|(order, _)| *order);
    // Throw out the order we calculated because it's already sorted now
    windows.into_iter().map(|(_, w)| w).collect()
}

// Function to desable the window dragging when using an item
pub fn no_drag_on_item(ui: &imgui::Ui, dragging_item: &mut bool) {
    if ui.is_item_active() {
        *dragging_item = true;
    }
}
