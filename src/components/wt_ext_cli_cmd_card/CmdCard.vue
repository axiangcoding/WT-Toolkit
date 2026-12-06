<script setup lang="ts">
import { useI18n } from "vue-i18n";

import type { CmdResult } from "@/schema";
import CmdResultPanel from "./CmdResultPanel.vue";

defineProps<{
  /** Command line shown in the header chip, e.g. `wt_ext_cli unpack_vromf`. */
  command: string;
  description: string;
  /** Render the "show output" button for commands that write to a location. */
  canShowOutput?: boolean;
  showOutputDisabled?: boolean;
  executeDisabled?: boolean;
  cmdOutput: CmdResult;
  loading: boolean;
}>();

defineEmits<{
  execute: [];
  clean: [];
  showOutput: [];
}>();

const { t } = useI18n();
</script>

<template>
  <v-list>
    <v-list-item>
      <v-list-item-title>
        {{ t("wt_ext_cli.cmd_card.label.command") }}
      </v-list-item-title>
      <v-chip color="primary">{{ command }}</v-chip>
    </v-list-item>
    <v-list-item>
      <v-list-item-title>
        {{ t("wt_ext_cli.cmd_card.label.description") }}
      </v-list-item-title>
      {{ description }}
    </v-list-item>
    <v-list-item>
      <v-list-item-title>
        {{ t("wt_ext_cli.cmd_card.label.args") }}
      </v-list-item-title>
      <slot name="args">
        {{ t("wt_ext_cli.cmd_card.label.none") }}
      </slot>
    </v-list-item>
  </v-list>
  <div class="d-flex ga-2">
    <v-btn
      color="primary"
      :disabled="executeDisabled"
      @click="$emit('execute')"
    >
      {{ t("wt_ext_cli.cmd_card.button.execute") }}
    </v-btn>
    <v-btn color="warning" @click="$emit('clean')">
      {{ t("wt_ext_cli.cmd_card.button.clean_output") }}
    </v-btn>
    <v-btn
      v-if="canShowOutput"
      color="info"
      :disabled="showOutputDisabled"
      @click="$emit('showOutput')"
    >
      {{ t("wt_ext_cli.cmd_card.button.show_output") }}
    </v-btn>
  </div>

  <v-divider class="my-3"></v-divider>

  <CmdResultPanel :cmd-output="cmdOutput" :loading="loading" />
</template>

<style scoped></style>
