use anyhow::{Result, ensure};
use std::collections::HashMap;

use crate::skeleton::body3d::Body3D;

#[derive(Debug)]
pub struct Bodies {
    bodies: HashMap<String, Body3D>,
    current: String,
}

// ── Associated Functions ─────────────────────────────────────────────────────────────────

impl Bodies {
    pub fn new(bodies: HashMap<String, Body3D>, current: impl Into<String>) -> Result<Self> {
        let current = current.into();
        ensure!(
            bodies.contains_key(&current),
            "Le body {current} n'existe pas !"
        );
        Ok(Self { bodies, current })
    }
}

// ── Methods ─────────────────────────────────────────────────────────────────

impl Bodies {
    pub fn bodies(&self) -> &HashMap<String, Body3D> {
        &self.bodies
    }

    pub fn bodies_mut(&mut self) -> &mut HashMap<String, Body3D> {
        &mut self.bodies
    }

    pub fn current(&self) -> &String {
        &self.current
    }

    pub fn current_mut(&mut self) -> &mut String {
        &mut self.current
    }

    pub fn get_current_body(&self) -> &Body3D {
        self.bodies.get(&self.current).unwrap_or_else(|| {
            panic!(
                "Le body courant « {} » est introuvable (devrait être garanti par Bodies::new)",
                self.current
            )
        })
    }

    pub fn get_current_body_mut(&mut self) -> &mut Body3D {
        self.bodies.get_mut(&self.current).unwrap_or_else(|| {
            panic!(
                "Le body courant « {} » est introuvable (devrait être garanti par Bodies::new)",
                self.current
            )
        })
    }
}
