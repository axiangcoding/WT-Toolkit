<script setup lang="ts">
import { getVersion } from "@tauri-apps/api/app";
import { openUrl } from "@tauri-apps/plugin-opener";
import { computed, onMounted, ref } from "vue";
import { useI18n } from "vue-i18n";

import BugReportDialog from "./components/dialog/BugReportDialog.vue";
import UpdateDialog from "./components/dialog/UpdateDialog.vue";
import CommonSnackbar from "./components/snackbar/CommonSnackbar.vue";
import { useSnackbar } from "./composables/useSnackbar";
import { useUpdater } from "./composables/useUpdater";

const appVersion = ref("");
const drawer = ref(false);
const feedbackDialog = ref(false);

const { t } = useI18n();
const { snackbar } = useSnackbar();
const { checkForUpdate } = useUpdater();

const homeList = computed(() => [
  {
    icon: "mdi-home",
    title: t("app.nav_drawer.home"),
    to: "/",
  },
]);

const wtTool = computed(() => [
  {
    icon: "mdi-format-paint",
    title: t("app.nav_drawer.wt_skins"),
    to: "/wt-skins",
  },
  {
    icon: "mdi-crosshairs",
    title: t("app.nav_drawer.wt_sight"),
    to: "/wt-sight",
  },
  {
    icon: "mdi-package-variant",
    title: t("app.nav_drawer.wt_ext_cli"),
    to: "/wt-ext-cli",
  },
]);

const appInfo = computed(() => [
  {
    icon: "mdi-cog",
    title: t("app.nav_drawer.settings"),
    to: "/setting",
  },
  // {
  //   icon: "mdi-information",
  //   title: t("app.nav_drawer.about"),
  //   to: "/about",
  // },
]);

const githubUrl = "https://github.com/axiangcoding/WT-Toolkit";

onMounted(async () => {
  appVersion.value = await getVersion();
  await checkForUpdate();
});

async function jumpTo(url: string) {
  await openUrl(url);
}
</script>

<template>
  <v-app>
    <v-app-bar :elevation="2" color="surface-variant">
      <template v-slot:prepend>
        <v-btn icon="mdi-menu" @click="drawer = !drawer"></v-btn>
      </template>

      <v-app-bar-title>
        {{ t("app.title") }}
        <v-chip color="green" variant="flat" rounded>
          v{{ appVersion }}
        </v-chip>
      </v-app-bar-title>

      <template v-slot:append>
        <v-btn prepend-icon="mdi-bug" @click="feedbackDialog = true">
          <template v-slot:prepend>
            <v-icon></v-icon>
          </template>
          {{ t("app.report_bug") }}
        </v-btn>

        <v-btn prepend-icon="mdi-github" @click="jumpTo(githubUrl)">
          {{ t("app.follow") }}
        </v-btn>
      </template>
    </v-app-bar>

    <v-navigation-drawer
      v-model="drawer"
      :location="$vuetify.display.mobile ? 'bottom' : undefined"
      temporary
    >
      <v-list nav active-strategy="single-leaf" color="primary">
        <v-list-item v-for="item in homeList" :key="item.to" :to="item.to">
          <template v-slot:prepend>
            <v-icon :icon="item.icon"></v-icon>
          </template>
          <v-list-item-title>{{ item.title }}</v-list-item-title>
        </v-list-item>

        <v-list-subheader>
          {{ t("app.nav_drawer.sub_header.wt_tools") }}
        </v-list-subheader>
        <v-list-item v-for="item in wtTool" :key="item.to" :to="item.to">
          <template v-slot:prepend>
            <v-icon :icon="item.icon"></v-icon>
          </template>
          <v-list-item-title>{{ item.title }}</v-list-item-title>
        </v-list-item>
        <v-list-subheader>
          {{ t("app.nav_drawer.sub_header.app_info") }}
        </v-list-subheader>
        <v-list-item v-for="item in appInfo" :key="item.to" :to="item.to">
          <template v-slot:prepend>
            <v-icon :icon="item.icon"></v-icon>
          </template>
          <v-list-item-title>{{ item.title }}</v-list-item-title>
        </v-list-item>
      </v-list>
    </v-navigation-drawer>
    <v-main class="align-center justify-center">
      <RouterView />
    </v-main>
  </v-app>
  <BugReportDialog v-model="feedbackDialog" />
  <UpdateDialog />
  <CommonSnackbar v-model="snackbar" />
</template>

<style scoped></style>
