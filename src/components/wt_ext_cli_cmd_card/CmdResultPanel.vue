<script setup lang="ts">
import { computed } from "vue";
import { useI18n } from "vue-i18n";

import type { CmdResult } from "@/schema";

const props = defineProps<{
  cmdOutput: CmdResult;
  loading: boolean;
}>();

const { t } = useI18n();

const consoleText = computed(
  () => props.cmdOutput.stdout || props.cmdOutput.stderr || "",
);
</script>

<template>
  <v-list>
    <v-list-item>
      <v-list-item-title>
        {{ t("wt_ext_cli.cmd_card.label.exec_result") }}
      </v-list-item-title>
      <v-chip v-if="cmdOutput.code === 0" variant="elevated" color="success">
        {{ t("wt_ext_cli.cmd_card.label.exec_success") }}
      </v-chip>
      <v-chip
        v-else-if="cmdOutput.code != null"
        variant="elevated"
        color="error"
      >
        {{ t("wt_ext_cli.cmd_card.label.exec_error") }}
      </v-chip>
      <v-progress-linear
        v-if="loading"
        color="primary"
        indeterminate
        striped
        height="10"
      ></v-progress-linear>
    </v-list-item>
    <v-list-item v-if="cmdOutput.stdout_file">
      <v-list-item-title>
        {{ t("wt_ext_cli.cmd_card.label.output_file") }}
      </v-list-item-title>
      <code>{{ cmdOutput.stdout_file }}</code>
    </v-list-item>
    <v-list-item>
      <v-list-item-title>
        {{ t("wt_ext_cli.cmd_card.label.console_output") }}
      </v-list-item-title>
      <v-code class="console-box border-success">{{ consoleText }}</v-code>
    </v-list-item>
  </v-list>
</template>

<style scoped></style>
