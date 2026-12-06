import { ref } from "vue";

export type SnackbarColor = "success" | "error" | "warning" | "info";

const snackbar = ref({
  show: false,
  message: "",
  color: "success" as SnackbarColor,
});

/**
 * Global snackbar. A single `<CommonSnackbar v-model="snackbar" />` is rendered
 * in `App.vue`, so any component can report a message with `notify()`.
 */
export function useSnackbar() {
  function notify(message: string, color: SnackbarColor = "success"): void {
    snackbar.value = { show: true, message, color };
  }

  return { snackbar, notify };
}
