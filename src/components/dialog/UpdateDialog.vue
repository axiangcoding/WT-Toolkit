<script setup lang="ts">
import { useI18n } from "vue-i18n";

import { useUpdater } from "@/composables/useUpdater";

const { t } = useI18n();
const { update, downloading, progress, error, dialog, installUpdate, dismiss } =
  useUpdater();
</script>

<template>
  <v-dialog v-model="dialog" width="auto" persistent>
    <v-card max-width="520" prepend-icon="mdi-download">
      <template v-slot:title>
        {{ t("updater.title") }}
      </template>
      <v-card-subtitle v-if="update">
        {{
          t("updater.new_version", {
            version: update.version,
            current: update.currentVersion,
          })
        }}
      </v-card-subtitle>
      <v-card-text>
        <div v-if="update?.body" class="update-notes">{{ update.body }}</div>
        <v-progress-linear
          v-if="downloading"
          :model-value="progress"
          color="primary"
          height="10"
          rounded
          class="mt-4"
        ></v-progress-linear>
        <v-alert v-if="error" type="error" class="mt-4" density="compact">
          {{ error }}
        </v-alert>
      </v-card-text>
      <template v-slot:actions>
        <v-btn
          :text="t('updater.later')"
          :disabled="downloading"
          @click="dismiss"
        ></v-btn>
        <v-btn
          color="primary"
          :text="t('updater.install')"
          :loading="downloading"
          @click="installUpdate"
        ></v-btn>
      </template>
    </v-card>
  </v-dialog>
</template>

<style scoped>
.update-notes {
  white-space: pre-wrap;
  max-height: 240px;
  overflow-y: auto;
}
</style>
