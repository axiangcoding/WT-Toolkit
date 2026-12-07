<script setup lang="ts">
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { computed, onMounted, onUnmounted, ref, shallowRef, watch } from "vue";
import { useI18n } from "vue-i18n";

import UserSightCard from "../components/card/UserSightCard.vue";
import LoadUserSightDialog from "../components/dialog/LoadUserSightDialog.vue";
import { useSnackbar } from "@/composables/useSnackbar";
import { pickPath } from "@/utils/dialog";
import { get_error_msg } from "../error_msg";
import type { AppSettings, UserSightInfo } from "../schema";

const { t } = useI18n();
const { notify } = useSnackbar();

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
    title: t("app.nav_drawer.wt_sight"),
    disabled: true,
    href: "/wt-sight",
  },
]);

const appSettings = ref<AppSettings>({} as AppSettings);
const userSights = ref<UserSightInfo[]>([]);
const showEmptyState = ref(false);
const pathToLoad = ref("");
const showConfirmSightDialog = ref(false);
const installLoading = ref(false);

let unlistenDragDrop: (() => void) | null = null;

onMounted(async () => {
  try {
    appSettings.value = await invoke<AppSettings>("get_app_config");
  } catch (error) {
    notify(get_error_msg(error), "error");
  }
  await loadUserSights();

  try {
    unlistenDragDrop = await listen<{ paths: string[] }>(
      "tauri://drag-drop",
      (event) => {
        if (!appSettings.value.wt_root_path) {
          notify(t("wt_sight.prepare_wt_root_path"), "warning");
          return;
        }
        const dropped = event.payload.paths?.[0];
        if (dropped) {
          pathToLoad.value = dropped;
        }
      },
    );
  } catch (error) {
    notify(get_error_msg(error), "error");
  }
});

onUnmounted(() => {
  unlistenDragDrop?.();
});

async function loadUserSights() {
  if (!appSettings.value.wt_root_path) {
    showEmptyState.value = true;
    userSights.value = [];
    return;
  }
  showEmptyState.value = false;
  try {
    userSights.value = await invoke<UserSightInfo[]>("get_user_sights");
    countTotalSize();
    notify(t("wt_sight.load_user_sights_success"));
  } catch (error) {
    notify(get_error_msg(error), "error");
  }
}

const sizeInStr = ref("");

function countTotalSize() {
  let totalSize = 0;
  userSights.value.forEach((sight) => {
    totalSize += sight.folder_size / 1024 / 1024;
  });
  if (totalSize > 1024) {
    sizeInStr.value = (totalSize / 1024).toFixed(2) + " GB";
  } else {
    sizeInStr.value = totalSize.toFixed(2) + " MB";
  }
}

async function selectSightPath(directory: boolean) {
  const filters = [
    {
      name: t("wt_sight.file_type.zip_files"),
      extensions: ["zip", "7z"],
    },
    {
      name: t("wt_sight.file_type.all_files"),
      extensions: ["*"],
    },
  ];
  const path = await pickPath({ directory, filters });
  if (path != null) {
    pathToLoad.value = path;
  }
}

watch(pathToLoad, (newVal) => {
  if (newVal) {
    showConfirmSightDialog.value = true;
  }
});

watch(showConfirmSightDialog, (newVal) => {
  if (!newVal) {
    pathToLoad.value = "";
  }
});

const page = ref(1);
const search = shallowRef("");

function filterUserSights(value: string, query: string) {
  if (!query) return true;
  return value.toLowerCase().includes(query.toLowerCase());
}

const deleteSightDialog = ref({
  show: false,
  data: {} as UserSightInfo,
});

function openDeleteSightDialog(sight: UserSightInfo) {
  deleteSightDialog.value = {
    show: true,
    data: sight,
  };
}

async function deleteSight(folderPath: string) {
  try {
    await invoke("delete_folder", { path: folderPath });
  } catch (error) {
    notify(get_error_msg(error), "error");
  }
  deleteSightDialog.value = {
    show: false,
    data: {} as UserSightInfo,
  };
  await loadUserSights();
}

async function startLoadSight() {
  try {
    installLoading.value = true;
    await invoke("install_user_sight", {
      sightPath: pathToLoad.value,
    });
    await loadUserSights();
    pathToLoad.value = "";
    notify(t("wt_sight.install_sight_success"));
  } catch (error) {
    pathToLoad.value = "";
    notify(get_error_msg(error), "error");
  } finally {
    installLoading.value = false;
  }
}
</script>

<template>
  <v-breadcrumbs :items="breadcrumbsItems"></v-breadcrumbs>
  <v-container>
    <v-row>
      <v-col cols="12">
        <v-alert
          icon="mdi-tooltip"
          :title="t('wt_sight.usage.title')"
          variant="tonal"
          closable
          type="info"
        >
          {{ t("wt_sight.usage.content1") }}
        </v-alert>
        <v-divider class="my-1" thickness="0"></v-divider>
        <v-alert
          icon="mdi-alert-box"
          :title="t('wt_sight.disclaimer.title')"
          variant="tonal"
          type="warning"
          closable
        >
          <div>
            {{ t("wt_sight.disclaimer.content1") }}
          </div>
          <strong>
            {{ t("wt_sight.disclaimer.content2") }}
          </strong>
        </v-alert>
      </v-col>

      <v-col cols="12">
        <span class="text-headline-small">
          {{ t("wt_sight.install_sight") }}
        </span>
      </v-col>
      <v-col cols="12">
        <v-card
          border="dashed"
          variant="outlined"
          :disabled="!appSettings.wt_root_path"
        >
          <v-card-title>
            {{ t("wt_sight.select_sight") }}
          </v-card-title>
          <v-card-text>
            <div>{{ t("wt_sight.select_sight_tip1") }}</div>
            <div>
              {{ t("wt_sight.select_sight_tip2") }}
            </div>
            <div>
              {{ t("wt_sight.select_sight_tip3") }}
            </div>
          </v-card-text>
          <v-card-actions>
            <v-btn color="primary" @click="selectSightPath(true)">{{
              t("wt_sight.button.select_folder")
            }}</v-btn>
            <v-btn color="primary" @click="selectSightPath(false)">
              {{ t("wt_sight.button.select_zip_file") }}
            </v-btn>
          </v-card-actions>
        </v-card>
      </v-col>
      <v-col cols="12">
        <span class="text-headline-small">{{
          t("wt_sight.loaded_sight")
        }}</span>
      </v-col>
      <v-col cols="12" v-show="showEmptyState">
        <v-empty-state
          icon="mdi-alert-circle-outline"
          :headline="t('wt_sight.empty_state.title')"
          :title="t('wt_sight.empty_state.content')"
        >
          <template v-slot:media>
            <v-icon color="warning"></v-icon>
          </template>

          <template v-slot:text>
            <div class="">
              {{ t("wt_sight.empty_state.jump_to1") }}
              <v-btn to="setting" color="info" variant="text">
                {{ t("app.nav_drawer.settings") }}
              </v-btn>
              {{ t("wt_sight.empty_state.jump_to2") }}
            </div>
          </template>
        </v-empty-state>
      </v-col>
      <v-col cols="12" v-show="!showEmptyState">
        <v-data-iterator
          :items="userSights"
          :items-per-page="6"
          :search="search"
          :custom-filter="filterUserSights"
          filter-keys="vehicle_id"
          :page="page"
          :sort-by="[{ key: 'vehicle_id', order: 'asc' }]"
        >
          <template v-slot:header>
            <v-toolbar color="surface">
              <v-chip> {{ t("wt_sight.total_space") }} {{ sizeInStr }} </v-chip>

              <v-spacer></v-spacer>
              <v-text-field
                v-model="search"
                density="comfortable"
                :placeholder="t('wt_sight.filter_placeholder')"
                prepend-inner-icon="mdi-magnify"
                style="max-width: 300px"
                variant="outlined"
                clearable
                hide-details
              ></v-text-field>

              <v-btn
                class="mx-2"
                color="primary"
                icon="mdi-refresh"
                @click="loadUserSights"
              ></v-btn>
            </v-toolbar>
          </template>
          <template v-slot:default="{ items }">
            <v-row>
              <v-col v-for="(item, i) in items" :key="i" cols="auto" md="4">
                <UserSightCard
                  :sight-metadata="item.raw"
                  @delete-sight="openDeleteSightDialog"
                />
              </v-col>
            </v-row>
          </template>

          <template v-slot:footer="{ pageCount, prevPage, nextPage }">
            <v-pagination
              v-model="page"
              :length="pageCount"
              @next="nextPage"
              @prev="prevPage"
            ></v-pagination>
          </template>
        </v-data-iterator>
      </v-col>
    </v-row>
  </v-container>
  <v-dialog v-model="deleteSightDialog.show" width="auto">
    <v-card prepend-icon="mdi-alert">
      <template v-slot:title>
        <span class="font-weight-black">
          {{ t("wt_sight.dialog.delete_user_sight") }}
          {{ deleteSightDialog.data.folder_name }}
        </span>
      </template>
      <v-card-title></v-card-title>
      <v-card-text>
        {{ t("wt_sight.dialog.tip1") }}
      </v-card-text>
      <template v-slot:actions>
        <v-btn
          color="error"
          :text="t('wt_sight.dialog.confirm')"
          @click="deleteSight(deleteSightDialog.data.full_path)"
        ></v-btn>
        <v-btn
          :text="t('wt_sight.dialog.cancel')"
          @click="deleteSightDialog.show = false"
        ></v-btn>
      </template>
    </v-card>
  </v-dialog>
  <LoadUserSightDialog
    v-model="showConfirmSightDialog"
    :sight-path="pathToLoad"
    @confirm="startLoadSight"
  />
  <v-overlay
    :model-value="installLoading"
    class="align-center justify-center"
    persistent
  >
    <v-progress-circular
      :size="70"
      :width="7"
      color="primary"
      indeterminate
    ></v-progress-circular>
  </v-overlay>
</template>

<style scoped></style>
