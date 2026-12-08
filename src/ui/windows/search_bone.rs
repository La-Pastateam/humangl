// ── Imports ─────────────────────────────────────────────────────────────────
use crate::{
    skeleton::Skeleton,
    ui::{
        tiling::{
            PendingTilingChanges,
            TileWindowId,
            TileableWindowSpec,
            TilingFrameCtx,
            draw_tileable_window
        },
        windows::utils::no_drag_on_item
    }
};

// ── Structs ─────────────────────────────────────────────────────────────────
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchBoneAction {
    None,
    OpenBone(usize),
}

// ── Functions ─────────────────────────────────────────────────────────────────
pub unsafe fn draw_search_bone_window(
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
