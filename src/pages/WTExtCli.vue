<script setup lang="ts">
import { openUrl } from "@tauri-apps/plugin-opener";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";

import HelpCmd from "../components/wt_ext_cli_cmd_card/HelpCmd.vue";
import UnpackDxpAndGrpCmd from "../components/wt_ext_cli_cmd_card/UnpackDxpAndGrpCmd.vue";
import UnpackRawBlkCmd from "../components/wt_ext_cli_cmd_card/UnpackRawBlkCmd.vue";
import UnpackVromf from "../components/wt_ext_cli_cmd_card/UnpackVromf.vue";
import VersionCmd from "../components/wt_ext_cli_cmd_card/VersionCmd.vue";
import VromfVersion from "../components/wt_ext_cli_cmd_card/VromfVersion.vue";
import { useSnackbar } from "@/composables/useSnackbar";
import {
  detectWtExtCliVersion,
  useWtExtCliGlobalOptions,
} from "@/composables/useWtExtCli";
import { pickSavePath } from "@/utils/dialog";
import {
  LOG_LEVELS,
  WT_EXT_CLI_MIN_VERSION,
  isSupportedWtExtCliVersion,
} from "@/utils/wt_ext_cli";
import { get_error_msg } from "../error_msg";

const { t } = useI18n();
const { notify } = useSnackbar();
const globalOptions = useWtExtCliGlobalOptions();

const breadcrumbsItems = computed(() => [
  {
    title: t("app.nav_drawer.home"),
    disabled: false,
    href: "/",
  },
  {
    title: t("app.nav_drawer.sub_header.wt_tools"),
    disabled: true,
  },
  {
    title: t("app.nav_drawer.wt_ext_cli"),
    disabled: true,
    href: "/wt-ext-cli",
  },
]);

const wtExtCliVersion = ref("");
const detectedVersion = ref<string | null>(null);
const detectFailed = ref(false);
const versionSupported = computed(() =>
  isSupportedWtExtCliVersion(detectedVersion.value),
);

const commandTab = ref("unpackVromf");

onMounted(async () => {
  try {
    const { raw, version } = await detectWtExtCliVersion();
    wtExtCliVersion.value = raw;
    detectedVersion.value = version;
  } catch (error) {
    detectFailed.value = true;
    notify(get_error_msg(error), "error");
  }
});

async function selectLogPath() {
  const path = await pickSavePath();
  if (path != null) {
    globalOptions.value.logPath = path;
  }
}

function openDownloadPage() {
  openUrl(
    "https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli/releases/latest",
  );
}
</script>

<template>
  <v-breadcrumbs :items="breadcrumbsItems"></v-breadcrumbs>
  <v-container>
    <v-row>
      <v-col cols="12">
        <v-alert
          icon="mdi-tooltip"
          :title="t('wt_ext_cli.usage.title')"
          variant="tonal"
          closable
          type="info"
        >
          <p>
            {{ t("wt_ext_cli.usage.content1") }}
          </p>
          <p>
            {{
              t("wt_ext_cli.usage.content2", {
                version: WT_EXT_CLI_MIN_VERSION,
              })
            }}
          </p>
        </v-alert>
        <v-divider class="my-1" thickness="0"></v-divider>
        <v-alert
          icon="mdi-alert-box"
          :title="t('wt_ext_cli.disclaimer.title')"
          variant="tonal"
          type="warning"
          closable
        >
          <p>
            {{ t("wt_ext_cli.disclaimer.content1") }}
          </p>
          <strong>
            {{ t("wt_ext_cli.disclaimer.content2") }}
          </strong>
        </v-alert>
      </v-col>
      <v-col cols="12">
        {{ t("wt_ext_cli.tool_detected_and_version") }}
        <v-chip color="primary">{{ wtExtCliVersion }}</v-chip>
      </v-col>
      <v-col cols="12" v-if="detectFailed">
        <v-alert
          icon="mdi-alert"
          :title="t('wt_ext_cli.not_detected.title')"
          variant="tonal"
          type="error"
        >
          <p>
            {{ t("wt_ext_cli.not_detected.content") }}
          </p>
          <v-btn color="error" to="/setting">
            {{ t("app.nav_drawer.settings") }}
          </v-btn>
        </v-alert>
      </v-col>
      <v-col cols="12" v-else-if="!versionSupported">
        <v-alert
          icon="mdi-alert"
          :title="t('wt_ext_cli.version_warning.title')"
          variant="tonal"
          type="warning"
        >
          <p>
            {{
              t("wt_ext_cli.version_warning.content", {
                min: WT_EXT_CLI_MIN_VERSION,
              })
            }}
          </p>
          <v-btn color="warning" @click="openDownloadPage">
            {{ t("wt_ext_cli.version_warning.download") }}
          </v-btn>
        </v-alert>
      </v-col>
      <v-col cols="12">
        <v-expansion-panels>
          <v-expansion-panel>
            <v-expansion-panel-title>
              {{ t("wt_ext_cli.global_options.title") }}
            </v-expansion-panel-title>
            <v-expansion-panel-text>
              <v-row density="compact">
                <v-col cols="6">
                  <v-select
                    clearable
                    :label="t('wt_ext_cli.global_options.log_level_label')"
                    :items="LOG_LEVELS"
                    v-model="globalOptions.logLevel"
                  ></v-select>
                </v-col>
                <v-col cols="6">
                  <v-text-field
                    :label="t('wt_ext_cli.global_options.log_path_label')"
                    append-inner-icon="mdi-file"
                    v-model="globalOptions.logPath"
                    @click:append-inner="selectLogPath"
                    clearable
                  >
                  </v-text-field>
                </v-col>
              </v-row>
            </v-expansion-panel-text>
          </v-expansion-panel>
        </v-expansion-panels>
      </v-col>
      <v-col cols="12">
        <v-card>
          <v-tabs v-model="commandTab" color="primary">
            <v-tab value="unpackVromf">
              {{ t("wt_ext_cli.tab.unpack_vromf") }}</v-tab
            >
            <v-tab value="unpackDxpAndGrp">
              {{ t("wt_ext_cli.tab.unpack_dxp_and_grp") }}</v-tab
            >
            <v-tab value="unpackRawBlk">
              {{ t("wt_ext_cli.tab.unpack_raw_blk") }}</v-tab
            >
            <v-tab value="vromfVersion">
              {{ t("wt_ext_cli.tab.vromf_version") }}</v-tab
            >
            <v-tab value="version"> {{ t("wt_ext_cli.tab.version") }}</v-tab>
            <v-tab value="help"> {{ t("wt_ext_cli.tab.help") }}</v-tab>
          </v-tabs>

          <v-card-text>
            <v-tabs-window v-model="commandTab">
              <v-tabs-window-item value="unpackVromf">
                <UnpackVromf />
              </v-tabs-window-item>
              <v-tabs-window-item value="unpackDxpAndGrp">
                <UnpackDxpAndGrpCmd />
              </v-tabs-window-item>
              <v-tabs-window-item value="vromfVersion">
                <VromfVersion />
              </v-tabs-window-item>
              <v-tabs-window-item value="unpackRawBlk">
                <UnpackRawBlkCmd />
              </v-tabs-window-item>
              <v-tabs-window-item value="version">
                <VersionCmd />
              </v-tabs-window-item>
              <v-tabs-window-item value="help">
                <HelpCmd />
              </v-tabs-window-item>
            </v-tabs-window>
          </v-card-text>
        </v-card>
      </v-col>
    </v-row>
  </v-container>
</template>

<style scoped></style>
