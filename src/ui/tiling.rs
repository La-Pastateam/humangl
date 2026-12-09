// ── Imports ─────────────────────────────────────────────────────────────────
use imgui::StyleStackToken;

use super::menu_bar::MenuBarLayout;
use super::setup::UiSystem;
use crate::app::App;

// ── Constants ─────────────────────────────────────────────────────────────────

const TILE_MARGIN_PX: f32 = 25.0;

// ── Structs ─────────────────────────────────────────────────────────────────
pub struct TilingFrameCtx<'a> {
    pub display_size: [f32; 2],
    pub zones: &'a [TilingZone; 2],
    pub slot_in_zone: &'a mut [usize; 2],
    pub mouse_down_left: bool,
}

pub struct TileableWindowSpec<'a> {
    pub id: TileWindowId,
    pub title: &'a str,
    pub free_pos: [f32; 2],
    pub free_size: [f32; 2],
}


pub struct PendingTilingChanges {
    set_zone: Vec<(TileWindowId, usize)>,
    remove: Vec<TileWindowId>,
    next_dragged: Option<TileWindowId>,
}

#[derive(Clone, Copy, Debug)]
pub struct TilingZone {
    id: usize,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TileWindowId {
    SearchAnim,
    SearchBone,
    Bone(usize),
    SearchModel,
}


// ── Functions ─────────────────────────────────────────────────────────────────
impl PendingTilingChanges {
    pub fn new() -> Self {
        Self {
            set_zone: Vec::new(),
            remove: Vec::new(),
            next_dragged: None,
        }
    }
}

impl TilingZone {
    fn contains_window(&self, win_pos: [f32; 2], win_size: [f32; 2], margin: f32) -> bool {
        if self.id == 0 {
            win_pos[0] <= self.x + margin
        } else if self.id == 1 {
            (win_pos[0] + win_size[0]) >= self.x + self.width - margin
        } else {
            false
        }
    }
}

// Init tiling zones
pub fn set_tiling_zone(display_size: [f32; 2], menu_layout: MenuBarLayout) -> [TilingZone; 2] {
    let top_y = menu_layout.bottom_y();
    let usable_h = (display_size[1] - top_y).max(50.0);
    let zone_w = (display_size[0] * 0.20).max(140.0);

    let left_zone = TilingZone {
        id: 0,
        x: 0.0,
        y: top_y,
        width: zone_w,
        height: usable_h,
    };

    let right_zone = TilingZone {
        id: 1,
        x: (display_size[0] - zone_w).max(0.0),
        y: top_y,
        width: zone_w,
        height: usable_h,
    };

    [left_zone, right_zone]
}

// Count number of window in a tiling zone
fn count_in_zone(tiled: &[(TileWindowId, usize)], zone_id: usize) -> usize {
    tiled.iter().filter(|(_, z)| *z == zone_id).count()
}

// Get pos and size of a tiled window
fn compute_tiled_rect(
    zones: &[TilingZone; 2],
    tiled: &[(TileWindowId, usize)],
    zone_id: usize,
    slot_in_zone: &mut [usize; 2],
) -> ([f32; 2], [f32; 2]) {
    // Get the zone
    let zone = zones.iter().find(|z| z.id == zone_id).unwrap_or(&zones[0]);
    // Count how many window in zone
    let z_count = count_in_zone(tiled, zone.id).max(1);
    // Calculate size of window in zone
    let item_h = zone.height / z_count as f32;
    // Calculate position of window in zone
    let slot = slot_in_zone[zone.id];
    let y = zone.y + (slot as f32) * item_h;
    slot_in_zone[zone.id] += 1;

    ([zone.x, y], [zone.width, item_h])
}

// Get next zone id if there is one
fn evaluate_tile_transition(
    zones: &[TilingZone; 2],
    current_zone_id: Option<usize>,
    is_open: bool,
    dragging_window: bool,
    mouse_down_left: bool,
    win_pos: [f32; 2],
    win_size: [f32; 2],
    margin: f32,
) -> Option<usize> {
    if !is_open {
        return None;
    }

    // Get the tiling zone if the window moves in one or is in one
    let matched_zone = zones
        .iter()
        .find(|z| z.contains_window(win_pos, win_size, margin))
        .map(|z| z.id);

    if let Some(cur_zone_id) = current_zone_id {
        // If the window is already in a tiling zone
        let cur_zone = zones
            .iter()
            .find(|z| z.id == cur_zone_id)
            .unwrap_or(&zones[0]);
        // Check if the window is still in the tiling zone and is getting dragged
        if dragging_window && !cur_zone.contains_window(win_pos, win_size, margin) {
            return None;
        }
        // Check if the user let go the window, if it's in a tiling zone different from the base
        // one, get the zone id
        if !mouse_down_left
            && let Some(z_id) = matched_zone
            && z_id != cur_zone_id
        {
            return Some(z_id);
        }
        Some(cur_zone_id)
    } else if !mouse_down_left {
        // If not in a tiling zone at start, but is matching a zone at this frame
        matched_zone
    } else {
        None
    }
}

// Make sure everything is clean in tiled_windows vector
pub fn cleanup_tiled_windows(app: &mut App) {
    let show_anim_search = app.ui_system.show_animation_search;
    let show_bone_search = app.ui_system.show_bone_search;
    let show_model_search = app.ui_system.show_model_search;
    let open_bones = &app.ui_system.open_bone_windows;

    app.ui_system.tiled_windows.retain(|(w_id, _)| match w_id {
        TileWindowId::SearchModel => show_model_search,
        TileWindowId::SearchAnim => show_anim_search,
        TileWindowId::SearchBone => show_bone_search,
        TileWindowId::Bone(idx) => open_bones.contains(idx),
    });

    let mut seen = std::collections::HashSet::new();
    app.ui_system
        .tiled_windows
        .retain(|(w_id, _)| seen.insert(*w_id));
}

// Apply changes in tiled_windows vec if there is any
pub fn apply_tiling_changes(app: &mut App, changes: PendingTilingChanges) {
    app.ui_system.dragged_window = changes.next_dragged;

    // Remove all windows that needs to be removed
    for w_id in changes.remove {
        app.ui_system.tiled_windows.retain(|(id, _)| *id != w_id);
    }

    // Set all windows that needs to be set or changed
    for (w_id, zone_id) in changes.set_zone {
        if let Some(entry) = app
            .ui_system
            .tiled_windows
            .iter_mut()
            .find(|(id, _)| *id == w_id)
        {
            entry.1 = zone_id;
        } else {
            app.ui_system.tiled_windows.push((w_id, zone_id));
        }
    }
}

pub unsafe fn draw_tileable_window(
    ui: &imgui::Ui,
    spec: TileableWindowSpec<'_>,
    is_open: &mut bool,
    tiled_windows: &[(TileWindowId, usize)],
    dragged_window: Option<TileWindowId>,
    ctx: &mut TilingFrameCtx<'_>,
    changes: &mut PendingTilingChanges,
    draw_content: impl FnOnce(&imgui::Ui, &mut bool),
) {
    // Get zone if window is tiled
    let current_zone_id: Option<usize> = tiled_windows
        .iter()
        .find(|(w_id, _)| *w_id == spec.id)
        .map(|(_, z)| *z);

    // Get the size and pos we will use for the first time we open the window
    let mut win_pos = spec.free_pos;
    let mut win_size = spec.free_size;
    let mut dragging_window = false;
    let was_dragged = dragged_window == Some(spec.id);

    let mut builder = ui.window(spec.title).opened(is_open);
    let _style: StyleStackToken<'_>;

    // Check if tiled or free and create appropriate builder
    if let Some(z_id) = current_zone_id {
        let (pos, size) = compute_tiled_rect(ctx.zones, tiled_windows, z_id, ctx.slot_in_zone);
        // If the window wasn't dragged --> tiled window builder
        if !was_dragged {
            builder = builder
                .position(pos, imgui::Condition::Always)
                .size(size, imgui::Condition::Always)
                .flags(imgui::WindowFlags::NO_RESIZE);
        } else {
            // If the window is dragged, force resize
            builder = builder.size(spec.free_size, imgui::Condition::Always);
        }
        _style = UiSystem::set_style_tiled(ui);
    } else {
        // If window not in tiled zone --> free window builder
        builder = builder
            .position(spec.free_pos, imgui::Condition::FirstUseEver)
            .size(spec.free_size, imgui::Condition::FirstUseEver);
        _style = UiSystem::set_style_window(ui);
    }

    // Build the window
    builder.build(|| {
        win_pos = ui.window_pos();
        win_size = ui.window_size();

        let mut dragging_item = false;

        // Content of the window we want to put
        draw_content(ui, &mut dragging_item);

        if ctx.mouse_down_left
            && !dragging_item
            && ui.is_mouse_dragging(imgui::MouseButton::Left)
            && (was_dragged || ui.is_window_hovered() || ui.is_window_focused())
        {
            dragging_window = true;
            changes.next_dragged = Some(spec.id);
        }

    });

    // Get the zone if the window moves in one
    let next_zone_id = evaluate_tile_transition(
        ctx.zones,
        current_zone_id,
        *is_open,
        dragging_window,
        ctx.mouse_down_left,
        win_pos,
        win_size,
        TILE_MARGIN_PX,
    );

    // Store the updates
    match (current_zone_id, next_zone_id) {
        (Some(_), None) => changes.remove.push(spec.id),
        (_, Some(z_id)) if current_zone_id != Some(z_id) => {
            changes.set_zone.push((spec.id, z_id));
        }
        _ => {}
    }

    drop(_style);
}
