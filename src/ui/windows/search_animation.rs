// ── Imports ─────────────────────────────────────────────────────────────────
use std::collections::HashMap;

use crate::{
    animation::AnimationClip,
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
pub enum SearchAnimAction {
    None,
    PlayAnim(String),
    StopAnim,
}

// ── Functions ─────────────────────────────────────────────────────────────────
pub unsafe fn draw_search_anim_window(
    ui: &imgui::Ui,
    animations: &HashMap<String, AnimationClip>,
    open: &mut bool,
    search_query: &mut String,
    tiled_windows: &[(TileWindowId, usize)],
    dragged_window: Option<TileWindowId>,
    ctx: &mut TilingFrameCtx<'_>,
    changes: &mut PendingTilingChanges,
) -> SearchAnimAction {
    if !*open {
        return SearchAnimAction::None;
    }

    let mut action = SearchAnimAction::None;

    // Set window spec
    let spec = TileableWindowSpec {
        id: TileWindowId::SearchAnim,
        title: "Search Animation",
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

            ui.input_text("##search_animation", search_query)
                .hint("Type an animation name...")
                .build();
            no_drag_on_item(ui, dragging_item);

            drop(_search_width);

            ui.separator();

            ui.child_window("##search_animation_results")
                .size([0.0, 0.0])
                .build(|| {
                    let query = search_query.to_lowercase();

                    if query.is_empty() || "no animation".contains(&query) {
                        let _id = ui.push_id("##stop_animation");
                        if ui.selectable_config("Stop animation").build() {
                            action = SearchAnimAction::StopAnim;
                        }
                    }

                    for (name, clip) in animations {
                        let label = clip.name();
                        if query.is_empty() || label.to_lowercase().contains(&query) {
                            let id_str = format!("##animation_{}", name);
                            let _id = ui.push_id(id_str);
                            if ui.selectable_config(label).build() {
                                action = SearchAnimAction::PlayAnim(name.clone());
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

