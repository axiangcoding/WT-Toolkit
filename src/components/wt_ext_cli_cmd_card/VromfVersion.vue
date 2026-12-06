<script setup lang="ts">
import { reactive } from "vue";
import { useI18n } from "vue-i18n";

import { useWtExtCli } from "@/composables/useWtExtCli";
import { pickPath } from "@/utils/dialog";
import {
  VROMF_VERSION_FORMATS,
  buildHelpArgs,
  buildVromfVersionArgs,
} from "@/utils/wt_ext_cli";
import CmdCard from "./CmdCard.vue";

const { t } = useI18n();
const { cmdOutput, loading, exec, cleanOutput } = useWtExtCli();

const cmdArgs = reactive({
  inputDirOrFile: null as string | null,
  format: null as (typeof VROMF_VERSION_FORMATS)[number] | null,
  help: false as boolean | null,
});

async function run() {
  if (cmdArgs.help) {
    await exec(buildHelpArgs("vromf_version"));
    return;
  }
  await exec(buildVromfVersionArgs(cmdArgs));
}

async function selectInput(directory: boolean) {
  const path = await pickPath({ directory });
  if (path != null) {
    cmdArgs.inputDirOrFile = path;
  }
}
</script>

<template>
  <CmdCard
    command="wt_ext_cli vromf_version"
    :description="t('wt_ext_cli.cmd_card.vromf_version.description')"
    :execute-disabled="!cmdArgs.help && !cmdArgs.inputDirOrFile"
    :cmd-output="cmdOutput"
    :loading="loading"
    @execute="run"
    @clean="cleanOutput"
  >
    <template #args>
      <v-container>
        <v-row density="compact">
          <v-col cols="6">
            <v-text-field
              :label="t('wt_ext_cli.cmd_card.vromf_version.input_file_label')"
              v-model="cmdArgs.inputDirOrFile"
              clearable
            >
              <template #append-inner>
                <v-btn
                  variant="text"
                  density="compact"
                  icon="mdi-folder"
                  @click="selectInput(true)"
                ></v-btn>
                <v-btn
                  variant="text"
                  density="compact"
                  icon="mdi-file"
                  @click="selectInput(false)"
                ></v-btn>
              </template>
            </v-text-field>
          </v-col>
          <v-col cols="6">
            <v-select
              clearable
              :label="t('wt_ext_cli.cmd_card.vromf_version.format_label')"
              :items="VROMF_VERSION_FORMATS"
              v-model="cmdArgs.format"
            ></v-select>
          </v-col>
          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.help"
              :label="t('wt_ext_cli.cmd_card.vromf_version.show_help_label')"
              color="primary"
            ></v-switch>
          </v-col>
        </v-row>
      </v-container>
    </template>
  </CmdCard>
</template>

<style scoped></style>
