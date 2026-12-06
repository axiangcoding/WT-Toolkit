import { open, save, type OpenDialogOptions } from "@tauri-apps/plugin-dialog";

/**
 * Open a native picker for a single file or directory.
 *
 * Returns `null` when the user cancels. The plugin returns an array when
 * `multiple` is enabled; this helper always asks for a single entry.
 */
export async function pickPath(
  options: Omit<OpenDialogOptions, "multiple">,
): Promise<string | null> {
  return open({ ...options, multiple: false });
}

/** Open a native save dialog. Returns `null` when the user cancels. */
export async function pickSavePath(
  defaultPath?: string,
): Promise<string | null> {
  return save({ defaultPath });
}
