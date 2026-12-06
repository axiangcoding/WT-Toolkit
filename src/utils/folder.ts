import { invoke } from "@tauri-apps/api/core";

import { get_error_msg } from "@/error_msg";

/**
 * Open a file or folder in the system file manager.
 *
 * Returns `null` on success and a translated error message on failure, so the
 * caller can decide how to surface the problem.
 */
export async function showInFolder(path: string): Promise<string | null> {
  try {
    await invoke("show_folder", { path });
    return null;
  } catch (error) {
    return get_error_msg(error);
  }
}
