// ── Constants ─────────────────────────────────────────────────────────────────
const MENU_BAR_SIZE_PX: f32 = 30.0;

// ── Structs ─────────────────────────────────────────────────────────────────
#[derive(Clone, Copy, Debug)]
pub struct MenuBarLayout {
    pos: [f32; 2],
    size: [f32; 2],
}

// ── Functions ─────────────────────────────────────────────────────────────────
impl MenuBarLayout {
    pub fn from_display_size(display_size: [f32; 2]) -> Self {
        // Security to make sure we have the right menu bar height so everything is aligned
        let btn_h : f32 = 24.0;
        let min_content_h = btn_h + 4.0;
        let height = MENU_BAR_SIZE_PX.max(min_content_h) + 2.0;

        Self {
            pos: [0.0, 0.0],
            size: [display_size[0], height],
        }
    }

    pub fn bottom_y(&self) -> f32 {
        self.pos[1] + self.size[1]
    }

    // ── Methods ─────────────────────────────────────────────────────────────────

    pub fn size(&self) -> [f32; 2] {
        self.size
    }

    pub fn pos(&self) -> [f32; 2] {
        self.pos
    }
}
