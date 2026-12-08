use anyhow::Result;
use winit::keyboard::{KeyCode, PhysicalKey};

use crate::app::AppData;

pub enum Signal {
    Exit,
    Nothing,
    ToggleUi,
    ToggleInfo,
    ToggleSearchBone,
    ToggleSearchAnim,
}

pub fn handle_input(input: PhysicalKey, data: &mut AppData) -> Result<Signal> {
    match input {
        PhysicalKey::Code(KeyCode::KeyU) => Ok(Signal::ToggleUi),
        PhysicalKey::Code(KeyCode::KeyI) => Ok(Signal::ToggleInfo),
        PhysicalKey::Code(KeyCode::KeyB) => Ok(Signal::ToggleSearchBone),
        PhysicalKey::Code(KeyCode::KeyA) => Ok(Signal::ToggleSearchAnim),
        PhysicalKey::Code(KeyCode::Escape) => Ok(Signal::Exit),
        _ => Ok(Signal::Nothing),
    }
}
