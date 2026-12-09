// ── Imports ─────────────────────────────────────────────────────────────────
use std::collections::HashMap;

use crate::{
    skeleton::Body3D,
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
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SearchModelAction {
    None,
    OpenModel(String),
}

// ── Functions ─────────────────────────────────────────────────────────────────

pub unsafe fn draw_search_model_window(
    ui: &imgui::Ui,
    models: &HashMap<String, Body3D>,
    open: &mut bool,
    search_query: &mut String,
    tiled_windows: &[(TileWindowId, usize)],
    dragged_window: Option<TileWindowId>,
    ctx: &mut TilingFrameCtx<'_>,
    changes: &mut PendingTilingChanges,
) -> SearchModelAction {
    if !*open {
        return SearchModelAction::None;
    }

    let mut action = SearchModelAction::None;

    // Set window spec
    let spec = TileableWindowSpec {
        id: TileWindowId::SearchModel,
        title: "Search 3D Model",
        free_pos: [ctx.display_size[0] * 0.3, ctx.display_size[1] * 0.25],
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

            ui.input_text("##search_3d_model", search_query)
                .hint("Type a model name...")
                .build();
            no_drag_on_item(ui, dragging_item);

            drop(_search_width);

            ui.separator();

            ui.child_window("##search_3d_model_results")
                .size([0.0, 0.0])
                .build(|| {
                    let query = search_query.to_lowercase();

                    for (name, body) in models {
                        if query.is_empty() || name.to_lowercase().contains(&query) {
                            let id_str = format!("##model_{}", name);
                            let _id = ui.push_id(id_str);
                            if ui.selectable_config(name).build() {
                                action = SearchModelAction::OpenModel(name.clone());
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

