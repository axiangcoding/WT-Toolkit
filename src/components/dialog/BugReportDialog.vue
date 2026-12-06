<script setup lang="ts">
import { openUrl } from "@tauri-apps/plugin-opener";
import { useI18n } from "vue-i18n";

const show = defineModel<boolean>();

const { t } = useI18n();

function openIssues() {
  openUrl("https://github.com/axiangcoding/WT-Toolkit/issues");
}
</script>

<template>
  <v-dialog v-model="show" width="auto">
    <v-card max-width="450" prepend-icon="mdi-bug">
      <template v-slot:title> {{ t("bug_report.title") }} </template>
      <v-card-text>
        {{ t("bug_report.tip1") }}
      </v-card-text>
      <v-card-actions>
        <v-btn :text="t('bug_report.confirm')" @click="show = false"></v-btn>
        <v-btn
          color="primary"
          prepend-icon="mdi-open-in-new"
          :text="t('bug_report.open_github')"
          @click="openIssues"
        ></v-btn>
      </v-card-actions>
    </v-card>
  </v-dialog>
</template>

<style scoped></style>
