<script setup lang="ts">
import { useI18n } from "vue-i18n";

import { useWtExtCli } from "@/composables/useWtExtCli";
import { buildManualArgs } from "@/utils/wt_ext_cli";
import CmdCard from "./CmdCard.vue";

const { t } = useI18n();
const { cmdOutput, loading, exec, cleanOutput } = useWtExtCli();

async function run() {
  await exec(buildManualArgs());
}
</script>

<template>
  <CmdCard
    command="wt_ext_cli help"
    :description="t('wt_ext_cli.cmd_card.help.description')"
    :cmd-output="cmdOutput"
    :loading="loading"
    @execute="run"
    @clean="cleanOutput"
  />
</template>

<style scoped></style>
