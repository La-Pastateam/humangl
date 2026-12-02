use crate::utils::math::{Angle, Deg, Point3, point3};

// ── Constants ────────────────────────────────────────────────────────────────────

const CENTER: Point3 = point3(0.0, 80.0, 0.0);

// ── Camera ────────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct Camera {
    active: bool,
    yaw: Deg,
    pitch: Deg,
    target: Point3,
    radius: f32,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl Camera {
    pub fn new(yaw: Deg, pitch: Deg) -> Self {
        Self {
            active: false,
            yaw,
            pitch,
            target: CENTER,
            radius: 250.0,
        }
    }
}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Camera {
    pub fn active(&self) -> bool {
        self.active
    }

    pub fn yaw(&self) -> Deg {
        self.yaw
    }

    pub fn target(&self) -> Point3 {
        self.target
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn add_yaw(&mut self, delta: Deg) {
        self.yaw += delta;
        self.yaw = self.yaw.normalize();
    }

    pub fn add_pitch(&mut self, delta: Deg) {
        self.pitch += delta;
        self.pitch = self.pitch.normalize();
    }

    pub fn eye(&self) -> Point3 {
        let x = self.target.x - self.radius * self.pitch.cos() * self.yaw.sin();
        let y = self.target.y - self.radius * self.pitch.sin();
        let z = self.target.z - self.radius * self.pitch.cos() * self.yaw.cos();

        Point3 { x, y, z }
    }
}
