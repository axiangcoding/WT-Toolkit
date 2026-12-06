use log::{debug, error};
use tauri::Manager;

use crate::{
    app_state,
    config::{self, AppConfig},
    ret_code::RetCode,
    WrappedState,
};

#[tauri::command]
pub fn get_app_config(state: tauri::State<WrappedState>) -> Result<AppConfig, RetCode> {
    app_state::read_config(&state)
}

#[tauri::command]
pub fn save_app_config(
    app: tauri::AppHandle,
    state: tauri::State<WrappedState>,
    config: AppConfig,
) -> Result<(), RetCode> {
    let app_config_dir = app
        .path()
        .app_config_dir()
        .map_err(|_| RetCode::SaveAppSettingsFailed)?;
    debug!("save config to {:?}", app_config_dir);
    config::save_config(&app_config_dir, &config).map_err(|e| {
        error!("save config error: {}", e);
        RetCode::SaveAppSettingsFailed
    })?;
    debug!("save config to state");
    app_state::write_config(&state, config)
}

#[tauri::command]
pub fn update_app_config(
    app: tauri::AppHandle,
    state: tauri::State<WrappedState>,
    key: String,
    value: String,
) -> Result<(), RetCode> {
    // 从状态中提取配置
    let mut config = app_state::read_config(&state)?;

    // 根据键更新配置
    match key.as_str() {
        "language" => config.language = Some(value),
        _ => return Err(RetCode::InvalidSettingKey),
    }

    // 更新状态中的配置
    app_state::write_config(&state, config.clone())?;

    // 保存应用配置
    let app_config_dir = app
        .path()
        .app_config_dir()
        .map_err(|_| RetCode::SaveAppSettingsFailed)?;
    config::save_config(&app_config_dir, &config).map_err(|e| {
        error!("save config error: {}", e);
        RetCode::SaveAppSettingsFailed
    })?;

    Ok(())
}

#[tauri::command]
pub fn get_app_config_dir(app: tauri::AppHandle) -> Result<String, RetCode> {
    let app_config_dir = app
        .path()
        .app_config_dir()
        .map_err(|_| RetCode::GetAppSettingsFailed)?;
    Ok(app_config_dir.to_string_lossy().to_string())
}
