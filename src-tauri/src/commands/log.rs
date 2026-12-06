use tauri::Manager;

use crate::ret_code::RetCode;

#[tauri::command]
pub fn get_app_log_dir(app: tauri::AppHandle) -> Result<String, RetCode> {
    let app_log_dir = app
        .path()
        .app_log_dir()
        .map_err(|_| RetCode::GetAppLogPathFailed)?;
    Ok(app_log_dir.to_string_lossy().to_string())
}
