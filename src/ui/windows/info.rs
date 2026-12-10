// ── Structs ─────────────────────────────────────────────────────────────────
struct LayoutMetrics {
    window_size: [f32; 2],
    window_pos: [f32; 2],
    title_pos: [f32; 2],
    separator_y: f32,
    content_start_y: f32,
    badge_h: f32,
    row_h: f32,
    row_gap: f32,
    gap_key_desc: f32,
    pad_x: f32,
    rounding: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct ShortcutEntry {
    pub key: &'static str,
    pub description: &'static str,
}

#[derive(Clone, Debug)]
pub struct InfoWindow {
    title: &'static str,
    info_content: Vec<ShortcutEntry>,
}

// ── Functions ─────────────────────────────────────────────────────────────────

impl InfoWindow {
    pub fn new(ui: &imgui::Ui) -> Self {
        let title = "INFO";

        let info_content = vec![
            ShortcutEntry { key: "Esc", description: "Exit program" },
            ShortcutEntry { key: "I", description: "Toggle Info Window" },
            ShortcutEntry { key: "U", description: "Toggle all UI" },
            ShortcutEntry { key: "M", description: "Toggle Search 3D Model Window" },
            ShortcutEntry { key: "B", description: "Toggle Search Bone Window" },
            ShortcutEntry { key: "A", description: "Toggle Search Anim Window" },
            ShortcutEntry { key: "R", description: "Reset dimensions and colors" },
            ShortcutEntry { key: "Mouse Right Click", description: "Rotate model" },
            ShortcutEntry { key: "Mouse Wheel", description: "Zoom in/out" },
        ];

        Self {
            title,
            info_content,
        }
    }

    fn compute_layout(&self, ui: &imgui::Ui) -> LayoutMetrics {
        let display_size = ui.io().display_size;

        // Define base layout
        let pad_x = 8.0_f32;
        let pad_y = 4.0_f32;
        let gap_key_desc = 12.0_f32;
        let row_gap = 8.0_f32;
        let rounding = 4.0_f32;

        let win_pad_x = 24.0_f32;
        let win_pad_top = 14.0_f32;
        let win_pad_bottom = 16.0_f32;
        let header_to_sep_gap = 8.0_f32;
        let sep_to_content_gap = 14.0_f32;

        let title_size = ui.calc_text_size(self.title);
        let sample_h = ui.calc_text_size("A")[1].max(title_size[1]);
        let badge_h = sample_h + pad_y * 2.0;
        let row_h = badge_h.max(sample_h);

        // Get largest key size
        let max_key_w = self
            .info_content
            .iter()
            .map(|item| ui.calc_text_size(item.key)[0])
            .fold(0.0_f32, f32::max);
        let max_badge_w = (max_key_w + pad_x * 2.0).max(28.0);

        // Compute width of the largest row
        let max_row_w = self
            .info_content
            .iter()
            .map(|item| {
                let desc_w = ui.calc_text_size(item.description)[0];
                max_badge_w + gap_key_desc + desc_w
            })
            .fold(0.0_f32, f32::max);

        // Compute height of the info content block
        let count = self.info_content.len() as f32;
        let total_block_h = if self.info_content.is_empty() {
            sample_h
        } else {
            count * row_h + (count - 1.0).max(0.0) * row_gap
        };

        // Adapted width to maximum content or title width (never more than screen size)
        let desired_w = (max_row_w.max(title_size[0]) + win_pad_x * 2.0)
            .min((display_size[0] - 16.0).max(120.0));

        // Adapted height (never more than screen size)
        let title_y = win_pad_top;
        let sep_h = 1.0_f32;
        let separator_y = title_y + title_size[1] + header_to_sep_gap + sep_h;
        let content_start_y = separator_y + sep_to_content_gap;
        let desired_h = (content_start_y + total_block_h + win_pad_bottom)
            .min((display_size[1] - 16.0).max(100.0));

        let window_size = [desired_w.round(), desired_h.round()];
        let window_pos = [
            ((display_size[0] - window_size[0]) * 0.5).max(0.0).round(),
            ((display_size[1] - window_size[1]) * 0.5).max(0.0).round(),
        ];
        let title_pos = [
            ((window_size[0] - title_size[0]) * 0.5).max(0.0).round(),
            title_y.round(),
        ];

        LayoutMetrics {
            window_size,
            window_pos,
            title_pos,
            separator_y: separator_y.round(),
            content_start_y: content_start_y.round(),
            badge_h: badge_h.round(),
            row_h: row_h.round(),
            row_gap,
            gap_key_desc,
            pad_x,
            rounding,
        }
    }

    unsafe fn draw_content(&self, ui: &imgui::Ui, layout: &LayoutMetrics) {
        let win_pos = ui.window_pos();

        // Start draw list
        let draw_list = ui.get_window_draw_list();

        for (idx, info) in self.info_content.iter().enumerate() {
            // Calculate size and position of the row
            let key_size = ui.calc_text_size(info.key);
            let desc_size = ui.calc_text_size(info.description);

            let badge_w = (key_size[0] + layout.pad_x * 2.0).max(28.0);
            let row_w = badge_w + layout.gap_key_desc + desc_size[0];

            let row_x = ((layout.window_size[0] - row_w) * 0.5).max(0.0).round();
            let row_y = (layout.content_start_y + idx as f32 * (layout.row_h + layout.row_gap)).round();

            // Screen coordonates of the rectangle around the key
            let box_min = [win_pos[0] + row_x, win_pos[1] + row_y];
            let box_max = [box_min[0] + badge_w, box_min[1] + layout.badge_h];

            // Background color and rounding for the rectangle around the key
            draw_list
                .add_rect(box_min, box_max, [0.16, 0.18, 0.23, 1.0])
                .rounding(layout.rounding)
                .filled(true)
                .build();
            draw_list
                .add_rect(box_min, box_max, [0.45, 0.50, 0.60, 0.85])
                .rounding(layout.rounding)
                .thickness(1.0)
                .build();

            // Centered text of the Key
            let key_pos = [
                (box_min[0] + (badge_w - key_size[0]) * 0.5).round(),
                (box_min[1] + (layout.badge_h - key_size[1]) * 0.5).round(),
            ];
            draw_list.add_text(key_pos, [0.95, 0.96, 0.98, 1.0], info.key);

            // Description text
            let desc_x = row_x + badge_w + layout.gap_key_desc;
            let desc_y = (row_y + (layout.badge_h - desc_size[1]) * 0.5).round();
            ui.set_cursor_pos([desc_x, desc_y]);
            ui.text(info.description);
        }
    }

    pub unsafe fn draw_window(&self, ui: &imgui::Ui) {
        let data_layout = self.compute_layout(ui);

        let _background = ui.push_style_color(imgui::StyleColor::WindowBg, [0.05, 0.055, 0.065, 0.99]);

        ui.window("INFO")
            .size(data_layout.window_size, imgui::Condition::Always)
            .position(data_layout.window_pos, imgui::Condition::Always)
            .flags(
                imgui::WindowFlags::NO_MOVE
                    | imgui::WindowFlags::NO_COLLAPSE
                    | imgui::WindowFlags::NO_TITLE_BAR
                    | imgui::WindowFlags::NO_RESIZE
                    | imgui::WindowFlags::NO_SCROLLBAR
                    | imgui::WindowFlags::NO_SCROLL_WITH_MOUSE,
            )
            .build(|| {
                ui.set_cursor_pos(data_layout.title_pos);
                ui.text(self.title);

                ui.set_cursor_pos([0.0, data_layout.separator_y]);
                ui.separator();

                self.draw_content(ui, &data_layout);
        });

        drop(_background);
    }
}
