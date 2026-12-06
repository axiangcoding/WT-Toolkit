use std::{
    fs,
    path::{Path, PathBuf},
};

use log::{debug, warn};
use walkdir::WalkDir;

use crate::{app_state, ret_code::RetCode, tools, WrappedState};

/// Kind of user content that lives inside the War Thunder installation directory.
#[derive(Debug, Clone, Copy)]
enum UserContentKind {
    Skin,
    Sight,
}

impl UserContentKind {
    /// Folder inside the game directory that holds this kind of content.
    fn folder_name(self) -> &'static str {
        match self {
            UserContentKind::Skin => "UserSkins",
            UserContentKind::Sight => "UserSights",
        }
    }

    fn install_failed(self) -> RetCode {
        match self {
            UserContentKind::Skin => RetCode::InstallUserSkinFailed,
            UserContentKind::Sight => RetCode::InstallUserSightFailed,
        }
    }

    fn list_failed(self) -> RetCode {
        match self {
            UserContentKind::Skin => RetCode::GetUserSkinsFailed,
            UserContentKind::Sight => RetCode::GetUserSightsFailed,
        }
    }
}

#[tauri::command]
pub fn auto_detected_wt_root_path() -> Result<String, RetCode> {
    let paths_to_scan: Vec<PathBuf>;

    if cfg!(target_os = "windows") {
        paths_to_scan = vec![
            PathBuf::from("C:\\Program Files\\Steam\\steamapps\\common\\War Thunder"),
            PathBuf::from("D:\\Program Files\\Steam\\steamapps\\common\\War Thunder"),
            PathBuf::from("E:\\Program Files\\Steam\\steamapps\\common\\War Thunder"),
            PathBuf::from("F:\\Program Files\\Steam\\steamapps\\common\\War Thunder"),
            PathBuf::from("G:\\Program Files\\Steam\\steamapps\\common\\War Thunder"),
            PathBuf::from("H:\\Program Files\\Steam\\steamapps\\common\\War Thunder"),
        ];
    } else if cfg!(target_os = "linux") {
        paths_to_scan = vec![
            PathBuf::from("/home/user/.local/share/Steam/steamapps/common/War Thunder"),
            PathBuf::from("/usr/local/share/Steam/steamapps/common/War Thunder"),
        ];
    } else if cfg!(target_os = "macos") {
        paths_to_scan = vec![PathBuf::from(
            "/Users/user/Library/Application Support/Steam/steamapps/common/War Thunder",
        )];
    } else {
        paths_to_scan = vec![];
    }

    for path in paths_to_scan {
        if check_is_folder_contains_wt_launcher(&path) {
            return Ok(path.to_string_lossy().to_string());
        }
    }
    Err(RetCode::AutoDetectedWtRootPathFailed)
}

#[tauri::command]
pub fn auto_detected_wt_setting_path() -> Result<String, RetCode> {
    if !cfg!(target_os = "windows") {
        return Err(RetCode::UnsupportedPlatform);
    }
    let user_profile =
        std::env::var("USERPROFILE").map_err(|_| RetCode::AutoDetectedWtSettingPathFailed)?;
    let path = Path::new(&user_profile)
        .join("Documents")
        .join("My Games")
        .join("WarThunder")
        .join("Saves");
    if path.exists() {
        return Ok(path.to_string_lossy().to_string());
    }
    Err(RetCode::AutoDetectedWtSettingPathFailed)
}

#[tauri::command]
pub fn install_user_skin(
    skin_path: String,
    state: tauri::State<WrappedState>,
) -> Result<(), RetCode> {
    install_user_content(&skin_path, &state, UserContentKind::Skin)
}

#[tauri::command]
pub fn install_user_sight(
    sight_path: String,
    state: tauri::State<WrappedState>,
) -> Result<(), RetCode> {
    install_user_content(&sight_path, &state, UserContentKind::Sight)
}

/// Install a user skin or sight from a folder or an archive (zip / 7z).
///
/// The source is copied into `<wt_root>/<UserSkins|UserSights>/<folder name>`;
/// an existing folder is never overwritten.
fn install_user_content(
    source: &str,
    state: &WrappedState,
    kind: UserContentKind,
) -> Result<(), RetCode> {
    let fail = kind.install_failed();
    let wt_root_path = app_state::wt_root_path(state)?;
    let source_pb = PathBuf::from(source);
    if !source_pb.exists() {
        warn!("{:?} path not exists: {:?}", kind.folder_name(), source_pb);
        return Err(fail);
    }

    // 如果目标文件夹不存在，则创建
    let base_path = wt_root_path.join(kind.folder_name());
    if !base_path.exists() {
        debug!(
            "{:?} folder not found, creating: {:?}",
            kind.folder_name(),
            base_path
        );
        fs::create_dir_all(&base_path).map_err(|err| {
            warn!("Create {:?} folder failed: {:?}", base_path, err);
            fail
        })?;
    }

    // 如果是文件夹，则判断文件夹下是否有 .blk 文件，如果有，则复制这个文件夹到游戏目录下
    // `temp_dir` is declared here so the extraction directory lives until the copy is done.
    let temp_dir;
    let content_folder = if source_pb.is_dir() {
        source_pb
    } else {
        // 处理压缩文件
        temp_dir = tempfile::tempdir().map_err(|err| {
            warn!("Create temp dir failed: {:?}", err);
            fail
        })?;
        tools::fs::decompress_file(&source_pb, temp_dir.path()).map_err(|err| {
            warn!("Decompress {:?} failed: {}", source_pb, err);
            fail
        })?;

        // 查找解压后的文件夹
        let extracted_folder = fs::read_dir(temp_dir.path())
            .map_err(|err| {
                warn!("Read temp dir failed: {:?}", err);
                fail
            })?
            .filter_map(Result::ok)
            .map(|entry| entry.path())
            .find(|path| path.is_dir());
        match extracted_folder {
            Some(folder) => folder,
            None => {
                warn!("Extracted folder not found in {:?}", source_pb);
                return Err(fail);
            }
        }
    };

    if !check_is_folder_contains_blk_file(&content_folder) {
        warn!("Folder not contains blk file: {:?}", content_folder);
        return Err(fail);
    }

    let folder_name = content_folder.file_name().ok_or_else(|| {
        warn!("Folder has no name: {:?}", content_folder);
        fail
    })?;
    let new_path = base_path.join(folder_name);
    if new_path.exists() {
        warn!("Folder already exists: {:?}", new_path);
        return Err(fail);
    }

    tools::fs::copy_folder(&content_folder, &new_path).map_err(|err| {
        warn!(
            "Copy {:?} to {:?} failed: {:?}",
            content_folder, new_path, err
        );
        fail
    })
}

#[derive(Debug, serde::Serialize)]
pub struct UserSkinInfo {
    vehicle_id: String,
    skin_name: String,
    full_path: String,
    resources: Vec<String>,
    folder_size: u64,
}

#[tauri::command]
pub fn get_user_skins(state: tauri::State<WrappedState>) -> Result<Vec<UserSkinInfo>, RetCode> {
    let wt_root_path = app_state::wt_root_path(&state)?;
    let folders = scan_user_content(UserContentKind::Skin, &wt_root_path)?;
    Ok(folders
        .into_iter()
        .map(|folder| UserSkinInfo {
            vehicle_id: folder
                .blk_files
                .first()
                .map(|path| file_stem(path))
                .unwrap_or_default(),
            skin_name: folder.relative_path,
            full_path: folder.full_path,
            resources: folder.resources,
            folder_size: folder.folder_size,
        })
        .collect())
}

#[derive(Debug, serde::Serialize)]
pub struct UserSightInfo {
    vehicle_id: String,
    folder_name: String,
    full_path: String,
    sight_names: Vec<String>,
    folder_size: u64,
}

#[tauri::command]
pub fn get_user_sights(state: tauri::State<WrappedState>) -> Result<Vec<UserSightInfo>, RetCode> {
    let wt_root_path = app_state::wt_root_path(&state)?;
    let folders = scan_user_content(UserContentKind::Sight, &wt_root_path)?;
    Ok(folders
        .into_iter()
        .map(|folder| UserSightInfo {
            vehicle_id: file_stem(Path::new(&folder.full_path)),
            folder_name: folder.relative_path,
            full_path: folder.full_path,
            sight_names: folder
                .blk_files
                .iter()
                .map(|path| file_stem(path))
                .collect(),
            folder_size: folder.folder_size,
        })
        .collect())
}

/// One installed user content folder that contains at least one `.blk` file.
struct UserContentFolder {
    /// Path relative to the content base folder, e.g. `vehicle_a/sub`.
    relative_path: String,
    full_path: String,
    blk_files: Vec<PathBuf>,
    resources: Vec<String>,
    folder_size: u64,
}

/// Walk the user content folder and collect every directory that directly
/// contains at least one `.blk` file.
fn scan_user_content(
    kind: UserContentKind,
    wt_root_path: &Path,
) -> Result<Vec<UserContentFolder>, RetCode> {
    let fail = kind.list_failed();
    let base_path = wt_root_path.join(kind.folder_name());
    if !base_path.exists() {
        warn!("{:?} folder not found: {:?}", kind.folder_name(), base_path);
        return Err(fail);
    }

    let mut folders = Vec::new();
    // Unreadable entries are skipped instead of aborting the whole listing.
    for entry in WalkDir::new(&base_path)
        .min_depth(1)
        .max_depth(10)
        .into_iter()
        .filter_map(Result::ok)
    {
        if !entry.file_type().is_dir() {
            continue;
        }

        let mut blk_files = Vec::new();
        let mut resources = Vec::new();
        for inner_entry in WalkDir::new(entry.path())
            .min_depth(1)
            .max_depth(1)
            .into_iter()
            .filter_map(Result::ok)
        {
            if !inner_entry.file_type().is_file() {
                continue;
            }
            match inner_entry.path().extension() {
                Some(ext) if ext == "blk" => blk_files.push(inner_entry.path().to_path_buf()),
                Some(_) => resources.push(inner_entry.path().to_string_lossy().to_string()),
                None => {}
            }
        }

        if blk_files.is_empty() {
            continue;
        }

        let relative_path = entry
            .path()
            .strip_prefix(&base_path)
            .unwrap_or(entry.path())
            .to_string_lossy()
            .to_string();
        let full_path = entry.path().to_string_lossy().to_string();
        let folder_size = fs_extra::dir::get_size(entry.path()).unwrap_or_else(|err| {
            warn!("Get size of {:?} failed: {:?}", entry.path(), err);
            0
        });

        folders.push(UserContentFolder {
            relative_path,
            full_path,
            blk_files,
            resources,
            folder_size,
        });
    }
    Ok(folders)
}

fn file_stem(path: &Path) -> String {
    path.file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_default()
}

// Check if the folder contains the War Thunder launcher
// TODO: Maybe not working on Linux and MacOS
fn check_is_folder_contains_wt_launcher(path: &Path) -> bool {
    if !path.exists() {
        return false;
    }
    if !path.is_dir() {
        return false;
    }
    let launcher_names = ["launcher.exe"];

    for name in launcher_names {
        let launcher_path = path.join(name);
        if launcher_path.exists() {
            return true;
        }
    }
    false
}

fn check_is_folder_contains_blk_file(path: &Path) -> bool {
    if !path.exists() {
        return false;
    }
    if !path.is_dir() {
        return false;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return false;
    };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension() {
                if ext == "blk" {
                    return true;
                }
            }
        }
    }
    false
}
