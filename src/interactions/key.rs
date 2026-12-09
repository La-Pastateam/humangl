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
    ToggleSearchModel,
    ResetDimsAndColors,
}

pub fn handle_input(input: PhysicalKey, data: &mut AppData) -> Result<Signal> {
    match input {
        PhysicalKey::Code(KeyCode::KeyU) => Ok(Signal::ToggleUi),
        PhysicalKey::Code(KeyCode::KeyI) => Ok(Signal::ToggleInfo),
        PhysicalKey::Code(KeyCode::KeyB) => Ok(Signal::ToggleSearchBone),
        PhysicalKey::Code(KeyCode::KeyA) => Ok(Signal::ToggleSearchAnim),
        PhysicalKey::Code(KeyCode::KeyM) => Ok(Signal::ToggleSearchModel),
        PhysicalKey::Code(KeyCode::KeyR) => Ok(Signal::ResetDimsAndColors),
        PhysicalKey::Code(KeyCode::Escape) => Ok(Signal::Exit),
        _ => Ok(Signal::Nothing),
    }
}
