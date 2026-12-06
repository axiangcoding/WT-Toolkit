use std::{fs, path::Path, process::Command};

use log::error;
use tauri::State;

use crate::{app_state, ret_code::RetCode, WrappedState};

/// Folders inside the War Thunder installation directory whose contents this
/// application is allowed to delete.
const USER_CONTENT_DIRS: [&str; 2] = ["UserSkins", "UserSights"];

/// A path may only be deleted when it is strictly inside one of the user
/// content folders, never the folder itself and never anything outside the
/// configured game directory.
fn is_deletable_user_content(wt_root: &Path, target: &Path) -> bool {
    USER_CONTENT_DIRS.iter().any(|dir| {
        let base = wt_root.join(dir);
        target != base && target.starts_with(&base)
    })
}

#[tauri::command]
pub fn show_folder(path: String) -> Result<(), RetCode> {
    #[cfg(target_os = "windows")]
    let spawn_result = Command::new("explorer").arg(&path).spawn();
    #[cfg(target_os = "linux")]
    let spawn_result = Command::new("xdg-open").arg(&path).spawn();
    #[cfg(target_os = "macos")]
    let spawn_result = Command::new("open").args(["-R", &path]).spawn();
    #[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
    let spawn_result: std::io::Result<std::process::Child> = Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "unsupported platform",
    ));

    spawn_result.map(|_| ()).map_err(|err| {
        error!("Failed to open path {:?}: {}", path, err);
        RetCode::ShowFolderFailed
    })
}

#[tauri::command]
pub fn delete_folder(path: String, state: State<WrappedState>) -> Result<(), RetCode> {
    let wt_root = app_state::wt_root_path(&state)?;
    // Canonicalize both sides so that symlinks, `..` segments and 8.3 short
    // names cannot be used to escape the user content folders.
    let wt_root = fs::canonicalize(&wt_root).map_err(|err| {
        error!("Failed to resolve War Thunder root {:?}: {}", wt_root, err);
        RetCode::DeleteFolderFailed
    })?;
    let target = fs::canonicalize(&path).map_err(|err| {
        error!("Failed to resolve path {:?}: {}", path, err);
        RetCode::DeleteFolderFailed
    })?;

    if !is_deletable_user_content(&wt_root, &target) {
        error!(
            "Refusing to delete {:?}: outside the user content folders",
            target
        );
        return Err(RetCode::DeleteFolderFailed);
    }

    fs_extra::dir::remove(&target).map_err(|err| {
        error!("Failed to delete folder {:?}: {}", target, err);
        RetCode::DeleteFolderFailed
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_folders_inside_user_content_dirs() {
        let root = Path::new("C:\\Games\\War Thunder");
        assert!(is_deletable_user_content(
            root,
            &root.join("UserSkins").join("my_skin")
        ));
        assert!(is_deletable_user_content(
            root,
            &root.join("UserSights").join("my_sight").join("nested")
        ));
    }

    #[test]
    fn rejects_content_dirs_themselves_and_everything_else() {
        let root = Path::new("C:\\Games\\War Thunder");
        assert!(!is_deletable_user_content(root, &root.join("UserSkins")));
        assert!(!is_deletable_user_content(root, &root.join("UserSights")));
        assert!(!is_deletable_user_content(root, root));
        assert!(!is_deletable_user_content(
            root,
            &Path::new("C:\\Games\\War Thunder\\UserSkinsBackup").join("my_skin")
        ));
        assert!(!is_deletable_user_content(
            root,
            Path::new("C:\\Windows\\System32")
        ));
    }
}
