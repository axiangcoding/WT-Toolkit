use std::path::PathBuf;

use crate::{
    config::{self, AppConfig},
    ret_code::RetCode,
    WrappedState,
};

/// Clone the current application configuration out of the managed state.
///
/// Commands must never panic on a poisoned mutex or a missing state: both are
/// reported to the frontend as [`RetCode::Error`].
pub fn read_config(state: &WrappedState) -> Result<AppConfig, RetCode> {
    let guard = state.lock().map_err(|_| RetCode::Error)?;
    guard
        .as_ref()
        .map(|state| state.config.clone())
        .ok_or(RetCode::Error)
}

/// Replace the application configuration held in the managed state.
pub fn write_config(state: &WrappedState, config: AppConfig) -> Result<(), RetCode> {
    let mut guard = state.lock().map_err(|_| RetCode::Error)?;
    guard.as_mut().ok_or(RetCode::Error)?.config = config;
    Ok(())
}

/// Resolve the configured War Thunder installation directory.
///
/// An unset or blank path is reported as [`RetCode::WtRootPathNotConfigured`] so
/// that no command ever falls back to a path relative to the working directory.
pub fn wt_root_path(state: &WrappedState) -> Result<PathBuf, RetCode> {
    config::configured_path(&read_config(state)?.wt_root_path)
        .ok_or(RetCode::WtRootPathNotConfigured)
}
