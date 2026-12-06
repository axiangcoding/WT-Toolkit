/** Result of a `wt_ext_cli` run, returned by the `exec_wt_ext_cli` command. */
export interface CmdResult {
  code?: number;
  stdout?: string;
  stderr?: string;
  /** Set when stdout was written to this file instead of being returned. */
  stdout_file?: string;
}

/** Shape of `config.json` (see `src-tauri/src/config.rs`). */
export interface AppSettings {
  wt_root_path: string;
  wt_setting_path: string;
  wt_ext_cli_path: string;
  language: string;
}

/** Installed user skin, returned by the `get_user_skins` command. */
export interface UserSkinInfo {
  vehicle_id: string;
  skin_name: string;
  full_path: string;
  resources: string[];
  folder_size: number;
}

/** Installed user sight, returned by the `get_user_sights` command. */
export interface UserSightInfo {
  vehicle_id: string;
  folder_name: string;
  full_path: string;
  sight_names: string[];
  folder_size: number;
}
