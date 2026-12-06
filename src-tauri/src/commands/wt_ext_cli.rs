use std::path::PathBuf;

use log::{debug, error};

use crate::{app_state, config::configured_path, ret_code::RetCode, WrappedState};

#[derive(Debug, serde::Serialize)]
pub struct CmdResult {
    code: i32,
    stdout: Option<String>,
    stderr: Option<String>,
    /// Set when stdout was written to this file instead of being returned.
    stdout_file: Option<String>,
}

/// Run the external `wt_ext_cli` binary with the given arguments.
///
/// `stdout_file` redirects the standard output of a successful run to a file.
/// This is used by commands such as `unpack_raw_blk --stdout`, whose output is
/// the unpacked file itself and can be far too large to send through IPC.
#[tauri::command]
pub async fn exec_wt_ext_cli(
    state: tauri::State<'_, WrappedState>,
    args: Vec<String>,
    stdout_file: Option<String>,
) -> Result<CmdResult, RetCode> {
    let wt_ext_cli_path = get_wt_ext_cli_path(&state)?;
    debug!("args: {:?}", args);

    let mut command = tokio::process::Command::new(wt_ext_cli_path);
    command.args(args);

    #[cfg(target_os = "windows")]
    {
        const CREATE_NO_WINDOW: u32 = 0x08000000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let output = command.output().await.map_err(|e| {
        error!("Failed to execute command: {}", e);
        RetCode::WTExtCliCommandFailed
    })?;

    // A process killed by a signal has no exit code; report it as a failure.
    let code = output.status.code().unwrap_or(-1);
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    debug!("exit code: {}", code);
    debug!("stderr: {}", stderr);

    if let Some(stdout_file) = stdout_file.filter(|_| code == 0) {
        let path = PathBuf::from(&stdout_file);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await.map_err(|e| {
                error!("Failed to create output directory {:?}: {}", parent, e);
                RetCode::WTExtCliOutputWriteFailed
            })?;
        }
        tokio::fs::write(&path, &output.stdout).await.map_err(|e| {
            error!("Failed to write stdout to {:?}: {}", path, e);
            RetCode::WTExtCliOutputWriteFailed
        })?;
        debug!("stdout written to {:?}", path);
        return Ok(CmdResult {
            code,
            stdout: None,
            stderr: Some(stderr),
            stdout_file: Some(stdout_file),
        });
    }

    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    debug!("stdout: {}", stdout);

    Ok(CmdResult {
        code,
        stdout: Some(stdout),
        stderr: Some(stderr),
        stdout_file: None,
    })
}

fn get_wt_ext_cli_path(state: &WrappedState) -> Result<PathBuf, RetCode> {
    let wt_ext_cli_path = configured_path(&app_state::read_config(state)?.wt_ext_cli_path)
        .ok_or(RetCode::WTExtCliPathNotExist)?;

    let executable_name = if cfg!(target_os = "windows") {
        "wt_ext_cli.exe"
    } else {
        "wt_ext_cli"
    };

    let wt_ext_cli_exec_path = wt_ext_cli_path.join(executable_name);

    if !wt_ext_cli_exec_path.exists() {
        error!("{} not found in the specified path", executable_name);
        return Err(RetCode::WTExtCliPathNotExist);
    }

    debug!("wt_ext_cli_exec_path: {:?}", wt_ext_cli_exec_path);

    Ok(wt_ext_cli_exec_path)
}
