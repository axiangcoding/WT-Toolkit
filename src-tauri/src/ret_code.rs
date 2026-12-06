use serde::{Deserialize, Serialize};

/// Error codes returned to the frontend by every `#[tauri::command]`.
///
/// The numeric value is part of the IPC contract: when a new variant is added,
/// `src/error_msg.ts` and both locale files (`error.<code>`) must be updated too.
#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
pub enum RetCode {
    /// Generic internal failure, for example a poisoned state mutex.
    Error = 1,
    UnsupportedPlatform = 2,
    GetAppSettingsFailed = 10000,
    SaveAppSettingsFailed = 10001,
    GetAppLogPathFailed = 10002,
    InvalidSettingKey = 10003,

    AutoDetectedWtRootPathFailed = 20000,
    AutoDetectedWtSettingPathFailed = 20001,
    InstallUserSkinFailed = 20002,
    InstallUserSightFailed = 20003,
    GetUserSkinsFailed = 20004,
    GetUserSightsFailed = 20005,
    WtRootPathNotConfigured = 20006,
    DeleteFolderFailed = 20007,
    ShowFolderFailed = 20008,

    WTExtCliPathNotExist = 30000,
    WTExtCliCommandFailed = 30001,
    WTExtCliOutputWriteFailed = 30002,
}

impl Serialize for RetCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_u32(*self as u32)
    }
}
