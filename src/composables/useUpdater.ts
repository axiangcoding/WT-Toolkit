import { relaunch } from "@tauri-apps/plugin-process";
import { check, type Update } from "@tauri-apps/plugin-updater";
import { ref, shallowRef } from "vue";

// Shared state: the dialog lives in App.vue but the check can be started anywhere.
const update = shallowRef<Update | null>(null);
const checking = ref(false);
const downloading = ref(false);
const progress = ref(0);
const error = ref<string | null>(null);
const dialog = ref(false);

export function useUpdater() {
  /** Check the update endpoint once. Does nothing in development builds. */
  async function checkForUpdate(): Promise<void> {
    // Development builds are not signed and must never be replaced by a release.
    if (import.meta.env.DEV) {
      return;
    }
    checking.value = true;
    error.value = null;
    try {
      const available = await check();
      if (available) {
        update.value = available;
        dialog.value = true;
      }
    } catch (err) {
      // A failed check must not disturb the user: log it and carry on.
      console.warn("update check failed", err);
    } finally {
      checking.value = false;
    }
  }

  /** Download and install the available update, then restart the app. */
  async function installUpdate(): Promise<void> {
    if (!update.value) {
      return;
    }
    downloading.value = true;
    error.value = null;
    progress.value = 0;
    let contentLength = 0;
    let downloaded = 0;
    try {
      await update.value.downloadAndInstall((event) => {
        switch (event.event) {
          case "Started":
            contentLength = event.data.contentLength ?? 0;
            break;
          case "Progress":
            downloaded += event.data.chunkLength;
            progress.value =
              contentLength > 0
                ? Math.min(100, (downloaded / contentLength) * 100)
                : 0;
            break;
          case "Finished":
            progress.value = 100;
            break;
        }
      });
      // Windows exits during install; macOS and Linux need an explicit restart.
      await relaunch();
    } catch (err) {
      error.value = String(err);
    } finally {
      downloading.value = false;
    }
  }

  /** Dismiss the dialog and release the update resource. */
  async function dismiss(): Promise<void> {
    dialog.value = false;
    const current = update.value;
    update.value = null;
    if (current) {
      await current.close().catch(() => undefined);
    }
  }

  return {
    update,
    checking,
    downloading,
    progress,
    error,
    dialog,
    checkForUpdate,
    installUpdate,
    dismiss,
  };
}
