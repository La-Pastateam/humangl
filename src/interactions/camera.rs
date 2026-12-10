use crate::utils::math::{Angle, Deg, Point3, Vector2, point3, vec2};

// ── Constants ────────────────────────────────────────────────────────────────────

pub const ZOOM_SPEED: f32 = 40.0;

const CENTER: Point3 = point3(0.0, 00.0, 0.0);

// ── Camera ────────────────────────────────────────────────────────────────────

#[derive(Debug)]
pub struct Camera {
    pub active: bool,
    angvel: Vector2,
    sensitivity: f32,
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
            angvel: vec2(0.0, 0.0),
            sensitivity: 1.5,
            yaw,
            pitch,
            target: CENTER,
            radius: 250.0,
        }
    }
}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Camera {
    pub fn yaw(&self) -> Deg {
        self.yaw
    }

    pub fn target(&self) -> Point3 {
        self.target
    }

    pub fn radius(&self) -> f32 {
        self.radius
    }

    pub fn angvel(&self) -> Vector2 {
        self.angvel
    }

    pub fn zoom(&mut self, delta: f32) {
        self.radius = (self.radius + (-delta) * ZOOM_SPEED).clamp(50.0, 500.0);
    }

    pub fn add_angvel(&mut self, delta: Vector2) {
        self.angvel += delta * self.sensitivity;
    }

    pub fn decelerate_angvel(&mut self, k: f32, dt: f32) {
        self.angvel *= (-k * dt).exp();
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
