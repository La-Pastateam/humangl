// ── Imports ─────────────────────────────────────────────────────────────────
use crate::{
    app::App, skeleton::Skeleton, ui::{
        menu_bar::draw::MenuBarAction, tiling::{
            PendingTilingChanges,
            TileWindowId,
            apply_tiling_changes,
            cleanup_tiled_windows
        }, windows::{
            draw::WindowType,
            search_animation::SearchAnimAction,
            search_bone::SearchBoneAction,
            search_model::SearchModelAction
        }
    }, utils::{
        color::Rgba,
        math::Vector3
    }
};

// ── Functions ─────────────────────────────────────────────────────────────────
pub fn apply_frame_actions(
    app: &mut App,
    menu_action: MenuBarAction,
    search_model_action: SearchModelAction,
    mut show_model_search: bool,
    mut model_search_query: String,
    search_bone_action: SearchBoneAction,
    mut show_bone_search: bool,
    mut bone_search_query: String,
    search_animation_action: SearchAnimAction,
    mut show_animation_search: bool,
    mut animation_search_query: String,
    mut still_open: Vec<usize>,
    changes: PendingTilingChanges,
    color_updates: Vec<(usize, Rgba)>,
    dimension_updates: Vec<(usize, Vector3)>,
) {
    match menu_action {
        MenuBarAction::OpenModelSearch => {
            // Check if we need to open Search Bone window next frame
            show_model_search = true;
        }
        MenuBarAction::OpenBoneSearch => {
            // Check if we need to open Search Bone window next frame
            show_bone_search = true;
        }
        MenuBarAction::OpenAnimationPicker => {
            // Check if we need to open Search Animation window next frame
            show_animation_search = true;
        }
        MenuBarAction::ResetBones => {
            app.bodies.get_current_body_mut().skeleton_mut().reset_bones();
        }
        MenuBarAction::None => {}
    }


    // Check if we need to change 3D model and which one
    if let SearchModelAction::OpenModel(name) = search_model_action {
        *app.bodies.current_mut() = name;
        model_search_query.clear();
    }

    // Check if we need to open a Bone window and which one
    if let SearchBoneAction::OpenBone(bone_idx) = search_bone_action {
        app.ui_system.selected_bone = bone_idx;
        if !still_open.contains(&bone_idx) {
            still_open.push(bone_idx);
        }
        bone_search_query.clear();
    }

    // Check if we need to play/stop an animation
    match search_animation_action {
        SearchAnimAction::None => {}
        SearchAnimAction::PlayAnim(anim_name) => {
            app.bodies
                .get_current_body_mut()
                .mut_animation()
                .change_to(Some(anim_name));
            animation_search_query.clear();
        }
        SearchAnimAction::StopAnim => {
            app.bodies.get_current_body_mut().mut_animation().change_to(None);
            animation_search_query.clear();
        }
    }

    // Update all vectors and state var
    app.ui_system.show_model_search = show_model_search;
    app.ui_system.model_search_query = model_search_query;
    app.ui_system.show_bone_search = show_bone_search;
    app.ui_system.bone_search_query = bone_search_query;
    app.ui_system.open_bone_windows = still_open;
    app.ui_system.show_animation_search = show_animation_search;
    app.ui_system.animation_search_query = animation_search_query;
    cleanup_tiled_windows(app);
    apply_tiling_changes(app, changes);
    apply_color_updates(app, color_updates);
    apply_dimension_updates(app, dimension_updates);
}

fn apply_color_updates(app: &mut App, updates: Vec<(usize, Rgba)>) {
    let skeleton = app.bodies.get_current_body_mut().skeleton_mut();
    for (bone_idx, new_color) in updates {
        if let Some(bone) = skeleton.bones_mut().get_mut(bone_idx) {
            bone.change_color(new_color);
        }
    }
}

fn apply_dimension_updates(app: &mut App, updates: Vec<(usize, Vector3)>) {
    let skeleton = app.bodies.get_current_body_mut().skeleton_mut();
    for (bone_idx, new_dim) in updates {
        if let Some(bone) = skeleton.bones_mut().get_mut(bone_idx) {
            bone.change_dimension(new_dim);
        }
    }
}

pub fn collect_windows(
    skeleton: &Skeleton,
    open_bones: &[usize],
    show_model_search: bool,
    show_bone_search: bool,
    show_animation_search: bool,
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

    // Get model search window and take tis order in tiled_windows
    if show_model_search {
        let order = tiled_windows
            .iter()
            .position(|(w_id, _)| *w_id == TileWindowId::SearchModel)
            .unwrap_or(usize::MAX);
        windows.push((order, WindowType::SearchModel));
    }

    // Get bone search window and take tis order in tiled_windows
    if show_bone_search {
        let order = tiled_windows
            .iter()
            .position(|(w_id, _)| *w_id == TileWindowId::SearchBone)
            .unwrap_or(usize::MAX);
        windows.push((order, WindowType::SearchBone));
    }
    // Get animation search window and take its order in tiled_windows
    if show_animation_search {
        let order = tiled_windows
            .iter()
            .position(|(w_id, _)| *w_id == TileWindowId::SearchAnim)
            .unwrap_or(usize::MAX);
        windows.push((order, WindowType::SearchAnim));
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

