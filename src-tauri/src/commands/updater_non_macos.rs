//! Compatibility surface for platforms where the macOS DMG updater is unavailable.

use serde::Serialize;
use tauri::{AppHandle, State};

use crate::state::AppStateHandle;

const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Default)]
pub struct UpdaterState;

impl UpdaterState {
    pub fn new() -> Self {
        Self
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdateStatus {
    pub available: bool,
    pub version: Option<String>,
    pub current_version: String,
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
pub struct UpdaterSnapshot {
    pub phase: String,
    pub version: Option<String>,
    pub current_version: String,
}

pub fn check_in_background(_app: &AppHandle) {}

#[tauri::command]
pub async fn update_check_now(_app: AppHandle) -> Result<UpdateStatus, String> {
    Ok(UpdateStatus {
        available: false,
        version: None,
        current_version: CURRENT_VERSION.to_string(),
    })
}

#[tauri::command]
pub fn update_state(_app: AppHandle, _state: State<'_, UpdaterState>) -> UpdaterSnapshot {
    UpdaterSnapshot {
        phase: "idle".into(),
        version: None,
        current_version: CURRENT_VERSION.to_string(),
    }
}

#[tauri::command]
pub fn update_ignore(
    _version: String,
    _app: AppHandle,
    _state: State<'_, AppStateHandle>,
) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub async fn update_apply(_app: AppHandle) -> Result<(), String> {
    Err("Automatic updates are only available on macOS".into())
}

pub fn apply_on_exit(_app: &AppHandle) {}

pub fn init_on_startup(_app: &AppHandle) {}

pub fn spawn_periodic(_app: &AppHandle) {}
