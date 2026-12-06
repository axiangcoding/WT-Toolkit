<script setup lang="ts">
import { useI18n } from "vue-i18n";

import { useWtExtCli } from "@/composables/useWtExtCli";
import { buildVersionArgs } from "@/utils/wt_ext_cli";
import CmdCard from "./CmdCard.vue";

const { t } = useI18n();
const { cmdOutput, loading, exec, cleanOutput } = useWtExtCli();

async function run() {
  await exec(buildVersionArgs());
}
</script>

<template>
  <CmdCard
    command="wt_ext_cli --version"
    :description="t('wt_ext_cli.cmd_card.version.description')"
    :cmd-output="cmdOutput"
    :loading="loading"
    @execute="run"
    @clean="cleanOutput"
  />
</template>

<style scoped></style>
