<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import { openUrl } from "@tauri-apps/plugin-opener";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";

import { useSnackbar } from "@/composables/useSnackbar";
import { pickPath } from "@/utils/dialog";
import { showInFolder } from "@/utils/folder";
import { get_error_msg } from "../error_msg";
import type { AppSettings } from "../schema";

const { t } = useI18n();
const { notify } = useSnackbar();

const breadcrumbsItems = computed(() => [
  {
    title: t("app.nav_drawer.home"),
    disabled: false,
    href: "/",
  },
  {
    title: t("app.nav_drawer.sub_header.app_info"),
    disabled: true,
  },
  {
    title: t("app.nav_drawer.settings"),
    disabled: true,
    href: "/setting",
  },
]);

const appSettings = ref<AppSettings>({} as AppSettings);

onMounted(async () => {
  try {
    appSettings.value = await invoke<AppSettings>("get_app_config");
  } catch (error) {
    notify(get_error_msg(error), "error");
  }
});

async function saveSettings() {
  try {
    await invoke("save_app_config", { config: appSettings.value });
    notify(t("setting.save_setting_success"));
  } catch (error) {
    notify(get_error_msg(error), "error");
  }
}

async function selectWTInstallPath() {
  const path = await pickPath({
    directory: true,
    defaultPath: appSettings.value.wt_root_path || undefined,
  });
  if (path != null) {
    appSettings.value.wt_root_path = path;
  }
}

async function autoSelectWTInstallPath() {
  try {
    appSettings.value.wt_root_path = await invoke<string>(
      "auto_detected_wt_root_path",
    );
    notify(t("setting.auto_detected_wt_root_path_success"));
  } catch (error) {
    notify(get_error_msg(error), "error");
  }
}

async function selectWTSettingPath() {
  const path = await pickPath({
    directory: true,
    defaultPath: appSettings.value.wt_setting_path || undefined,
  });
  if (path != null) {
    appSettings.value.wt_setting_path = path;
  }
}

async function autoSelectWTSettingPath() {
  try {
    appSettings.value.wt_setting_path = await invoke<string>(
      "auto_detected_wt_setting_path",
    );
    notify(t("setting.auto_detected_wt_setting_path_success"));
  } catch (error) {
    notify(get_error_msg(error), "error");
  }
}

async function openSettingFolder() {
  const path = await invoke<string>("get_app_config_dir");
  await showFolder(path);
}

async function openLogFolder() {
  const path = await invoke<string>("get_app_log_dir");
  await showFolder(path);
}

async function showFolder(path: string) {
  const error = await showInFolder(path);
  if (error) {
    notify(error, "error");
  }
}

function openWTExtCliDownloadPage() {
  openUrl(
    "https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli/releases/latest",
  );
}

async function selectWTExtCliPath() {
  const path = await pickPath({
    directory: true,
    defaultPath: appSettings.value.wt_ext_cli_path || undefined,
  });
  if (path != null) {
    appSettings.value.wt_ext_cli_path = path;
  }
}
</script>

<template>
  <v-breadcrumbs :items="breadcrumbsItems"></v-breadcrumbs>

  <v-container>
    <v-row>
      <v-col cols="12">
        <v-text-field
          v-model="appSettings.wt_root_path"
          :label="t('setting.wt_root_path.label')"
          :placeholder="t('setting.wt_root_path.placeholder')"
          type="text"
          variant="outlined"
          clearable
          readonly
        >
          <template v-slot:append>
            <v-container>
              <v-row>
                <v-col cols="auto">
                  <v-btn color="warning" @click="autoSelectWTInstallPath">
                    {{ t("setting.button.auto_detect") }}
                    <v-tooltip activator="parent" location="bottom">
                      {{ t("setting.wt_root_path.auto_detect_tooltip") }}
                    </v-tooltip>
                  </v-btn>
                </v-col>
                <v-col cols="auto">
                  <v-btn color="primary" @click="selectWTInstallPath">
                    {{ t("setting.button.manual_select") }}
                  </v-btn>
                </v-col>
                <v-col cols="auto">
                  <v-btn
                    color="info"
                    :disabled="!appSettings.wt_root_path"
                    @click="showFolder(appSettings.wt_root_path)"
                  >
                    {{ t("setting.button.open_folder") }}
                  </v-btn>
                </v-col>
              </v-row>
            </v-container>
          </template>
        </v-text-field>
      </v-col>
      <v-col cols="12">
        <v-text-field
          v-model="appSettings.wt_setting_path"
          :label="t('setting.wt_setting_path.label')"
          :placeholder="t('setting.wt_setting_path.placeholder')"
          type="text"
          variant="outlined"
          clearable
          readonly
        >
          <template v-slot:append>
            <v-container>
              <v-row>
                <v-col cols="auto">
                  <v-btn color="warning" @click="autoSelectWTSettingPath">
                    {{ t("setting.button.auto_detect") }}
                    <v-tooltip activator="parent" location="bottom">
                      {{ t("setting.wt_setting_path.auto_detect_tooltip") }}
                    </v-tooltip>
                  </v-btn>
                </v-col>
                <v-col cols="auto">
                  <v-btn color="primary" @click="selectWTSettingPath">
                    {{ t("setting.button.manual_select") }}
                  </v-btn>
                </v-col>
                <v-col cols="auto">
                  <v-btn
                    color="info"
                    :disabled="!appSettings.wt_setting_path"
                    @click="showFolder(appSettings.wt_setting_path)"
                  >
                    {{ t("setting.button.open_folder") }}</v-btn
                  >
                </v-col>
              </v-row>
            </v-container>
          </template>
        </v-text-field>
      </v-col>
      <v-col cols="12">
        <v-text-field
          v-model="appSettings.wt_ext_cli_path"
          :label="t('setting.wt_ext_cli_path.label')"
          :placeholder="t('setting.wt_ext_cli_path.placeholder')"
          type="text"
          variant="outlined"
          clearable
          readonly
        >
          <template v-slot:append>
            <v-container>
              <v-row>
                <v-col cols="auto">
                  <v-btn color="warning" @click="openWTExtCliDownloadPage">
                    {{ t("setting.button.download_from_github") }}
                    <v-tooltip activator="parent" location="bottom">
                      {{ t("setting.button.download_from_github") }}
                    </v-tooltip>
                  </v-btn>
                </v-col>
                <v-col cols="auto">
                  <v-btn color="primary" @click="selectWTExtCliPath">
                    {{ t("setting.button.select_folder") }}</v-btn
                  >
                </v-col>
                <v-col cols="auto">
                  <v-btn
                    color="info"
                    :disabled="!appSettings.wt_ext_cli_path"
                    @click="showFolder(appSettings.wt_ext_cli_path)"
                  >
                    {{ t("setting.button.open_folder") }}</v-btn
                  >
                </v-col>
              </v-row>
            </v-container>
          </template>
        </v-text-field>
      </v-col>
      <v-col cols="12">
        <v-container>
          <v-row class="justify-end">
            <v-col cols="auto">
              <v-btn color="success" @click="saveSettings">
                {{ t("setting.button.save") }}
              </v-btn>
            </v-col>
            <v-col cols="auto">
              <v-btn color="info" @click="openSettingFolder">
                {{ t("setting.button.open_cfg_folder") }}
              </v-btn>
            </v-col>
            <v-col cols="auto">
              <v-btn color="info" @click="openLogFolder">
                {{ t("setting.button.open_log_folder") }}
              </v-btn>
            </v-col>
          </v-row>
        </v-container>
      </v-col>
    </v-row>
  </v-container>
</template>

<style scoped></style>
