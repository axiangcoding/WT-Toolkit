// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{fs::File, path::Path, sync::Mutex};

use config::AppConfig;
use log::{info, LevelFilter};
use serde::{Deserialize, Serialize};
use simplelog::{ColorChoice, CombinedLogger, Config, TermLogger, TerminalMode, WriteLogger};
use tauri::Manager;

mod commands {
    pub mod log;
    pub mod os;
    pub mod setting;
    pub mod war_thunder;
    pub mod wt_ext_cli;
}

mod tools {
    pub mod fs;
}

mod app_state;
mod config;
mod ret_code;

type WrappedState = Mutex<Option<MyState>>;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MyState {
    config: AppConfig,
}

fn init_logger(log_file: &Path) -> Result<(), Box<dyn std::error::Error>> {
    CombinedLogger::init(vec![
        TermLogger::new(
            LevelFilter::Debug,
            Config::default(),
            TerminalMode::Mixed,
            ColorChoice::Auto,
        ),
        WriteLogger::new(
            LevelFilter::Info,
            Config::default(),
            File::create(log_file)?,
        ),
    ])?;
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let app_config_dir = app.path().app_config_dir()?;
            let app_log_dir = app.path().app_log_dir()?;
            let log_file = app_log_dir.join("app.log");

            if !app_log_dir.exists() {
                std::fs::create_dir_all(&app_log_dir)?;
            }

            // Logging must never keep the application from starting.
            if let Err(err) = init_logger(&log_file) {
                eprintln!("failed to initialize logger: {err}");
            }

            config::check_and_create_config_file(&app_config_dir)?;
            let config = config::get_config(&app_config_dir)?;

            info!("config dir: {:?}", app_config_dir);
            info!("log dir: {:?}", app_log_dir);

            app.manage(Mutex::new(Some(MyState { config })));

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::os::show_folder,
            commands::os::delete_folder,
            commands::setting::get_app_config,
            commands::setting::save_app_config,
            commands::setting::get_app_config_dir,
            commands::setting::update_app_config,
            commands::log::get_app_log_dir,
            commands::war_thunder::auto_detected_wt_root_path,
            commands::war_thunder::auto_detected_wt_setting_path,
            commands::war_thunder::install_user_skin,
            commands::war_thunder::install_user_sight,
            commands::war_thunder::get_user_skins,
            commands::war_thunder::get_user_sights,
            commands::wt_ext_cli::exec_wt_ext_cli,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
