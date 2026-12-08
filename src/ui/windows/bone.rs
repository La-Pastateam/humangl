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
    },
    utils::{
        color::Rgba,
        math::Vector3
    }
};

// ── Functions ─────────────────────────────────────────────────────────────────
pub unsafe fn draw_bone_window(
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
    let mut rgba = [
        colors.r as f32 / 255.0,
        colors.g as f32 / 255.0,
        colors.b as f32 / 255.0,
        colors.a as f32 / 255.0,
    ];

    //Init var for dimensions
    let dimensions = bone.dimension();
    let mut temp_dim = [dimensions.x, dimensions.y, dimensions.z];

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
            // ── Dimensions ─────────────────────────────────────
            ui.text("Dimension");

            let axis_labels = ["X", "Y", "Z"];
            let avail_w = ui.content_region_avail()[0];
            let gap = 6.0_f32;
            let label_w = 12.0_f32;
            let field_w = ((avail_w - gap * 2.0 - label_w * 3.0) / 3.0).max(34.0);

            for (axis, (label, val)) in axis_labels.iter().zip(temp_dim.iter_mut()).enumerate() {
                if axis > 0 {
                    ui.same_line_with_spacing(0.0, gap);
                }
                ui.align_text_to_frame_padding();
                ui.text_disabled(label);
                ui.same_line_with_spacing(0.0, 3.0);

                let _w = ui.push_item_width(field_w);
                let s = format!("##dim_{}_{}", bone_idx, axis);
                if ui.input_float(s, val).build() {
                    dimension_changed = true;
                }
                drop(_w);
                no_drag_on_item(ui, dragging_item);
            }

            let id = format!("Reset##dim_{}", bone_idx);
            let reset_dimensions = ui.button(id);

            no_drag_on_item(ui, dragging_item);

            let base_dimension = bone.base_dimension();

            if reset_dimensions {
                temp_dim = [
                    base_dimension.x,
                    base_dimension.y,
                    base_dimension.z,
                ];

                dimension_changed = true;
            }

            ui.spacing();
            ui.separator();
            ui.spacing();

            // ── Colors ───────────────────────────
            ui.text("Color");

            let avail_w = ui.content_region_avail()[0];
            let col_gap = 8.0_f32;
            let label_gap = 4.0_f32;
            let label_w = 14.0_f32;

            let ch_w = ((avail_w - col_gap - label_w * 2.0 - label_gap * 2.0) * 0.5).max(36.0);

            let rgba_pairs: [([&str; 2], [usize; 2]); 2] = [
                (["R", "G"], [0, 1]),
                (["B", "A"], [2, 3]),
            ];

            for (row_idx, (pair_labels, pair_indices)) in rgba_pairs.iter().enumerate() {
                if row_idx > 0 {
                    ui.spacing();
                }

                for (col_idx, (ch_label, &ch_idx)) in pair_labels.iter().zip(pair_indices.iter()).enumerate() {
                    if col_idx > 0 {
                        ui.same_line_with_spacing(0.0, col_gap);
                    }

                    ui.align_text_to_frame_padding();
                    ui.text_disabled(ch_label);
                    ui.same_line_with_spacing(0.0, label_gap);

                    let _w = ui.push_item_width(ch_w);
                    let s = format!("##rgba_{}_{}", bone_idx, ch_idx);
                    let mut byte_val = (rgba[ch_idx] * 255.0).round();
                    if ui.input_float(s, &mut byte_val).build() {
                        rgba[ch_idx] = byte_val.clamp(0.0, 255.0) / 255.0;
                        color_changed = true;
                    }
                    drop(_w);
                    no_drag_on_item(ui, dragging_item);
                }
            }

            ui.spacing();

            let color_btn_h = 24.0_f32;
            let btn_label = format!("##color_btn_{}", bone_idx);
            let popup_id = format!("##color_popup_{}", bone_idx);

            let clicked_swatch = ui
                .color_button_config(btn_label, rgba)
                .size([avail_w, color_btn_h])
                .alpha(true)
                .build();

            if clicked_swatch {
                ui.open_popup(&popup_id);
            }
            no_drag_on_item(ui, dragging_item);

            let _popup_pad = ui.push_style_var(imgui::StyleVar::WindowPadding([8.0, 8.0]));
            ui.popup(&popup_id, || {
                let picker_w = avail_w.clamp(140.0, 200.0);
                let _w = ui.push_item_width(picker_w);
                if ui
                    .color_picker4_config(format!("##picker_{}", bone_idx), &mut rgba)
                    .alpha(true)
                    .flags(
                        imgui::ColorEditFlags::NO_SIDE_PREVIEW
                            | imgui::ColorEditFlags::NO_SMALL_PREVIEW
                            | imgui::ColorEditFlags::PICKER_HUE_BAR,
                    )
                    .build()
                {
                    color_changed = true;
                }
                drop(_w);
            });
            drop(_popup_pad);


            let id = format!("Reset##color_{}", bone_idx);
            let reset_colors = ui.button(id);

            no_drag_on_item(ui, dragging_item);

            let base_color = bone.base_color();

            if reset_colors {
                rgba = [
                    base_color.r as f32 / 255.0,
                    base_color.g as f32 / 255.0,
                    base_color.b as f32 / 255.0,
                    base_color.a as f32 / 255.0,
                ];

                color_changed = true;
            }
        },
     );

    // Update pending Vectors
    if is_open {
        still_open.push(bone_idx);
    }

    if color_changed {
        pending_color_update.push((bone_idx, Rgba::rgba_from_f32(rgba)));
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
