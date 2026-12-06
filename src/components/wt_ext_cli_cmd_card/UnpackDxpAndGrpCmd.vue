<script setup lang="ts">
import { reactive } from "vue";
import { useI18n } from "vue-i18n";

import { useSnackbar } from "@/composables/useSnackbar";
import { useWtExtCli } from "@/composables/useWtExtCli";
import { pickPath } from "@/utils/dialog";
import { showInFolder } from "@/utils/folder";
import { buildHelpArgs, buildUnpackDxpAndGrpArgs } from "@/utils/wt_ext_cli";
import CmdCard from "./CmdCard.vue";

const { t } = useI18n();
const { notify } = useSnackbar();
const { cmdOutput, loading, exec, cleanOutput } = useWtExtCli();

const cmdArgs = reactive({
  inputDir: null as string | null,
  outputDir: null as string | null,
  keepSuffix: false as boolean | null,
  help: false as boolean | null,
});

async function run() {
  if (cmdArgs.help) {
    await exec(buildHelpArgs("unpack_dxp_and_grp"));
    return;
  }
  await exec(buildUnpackDxpAndGrpArgs(cmdArgs));
}

async function selectInputDir() {
  const path = await pickPath({ directory: true });
  if (path != null) {
    cmdArgs.inputDir = path;
  }
}

async function selectOutputDir() {
  const path = await pickPath({ directory: true });
  if (path != null) {
    cmdArgs.outputDir = path;
  }
}

async function showOutput() {
  if (!cmdArgs.outputDir) {
    return;
  }
  const error = await showInFolder(cmdArgs.outputDir);
  if (error) {
    notify(error, "error");
  }
}
</script>

<template>
  <CmdCard
    command="wt_ext_cli unpack_dxp_and_grp"
    :description="t('wt_ext_cli.cmd_card.unpack_dxp_and_grp.description')"
    can-show-output
    :show-output-disabled="!cmdArgs.outputDir"
    :execute-disabled="!cmdArgs.help && !cmdArgs.inputDir"
    :cmd-output="cmdOutput"
    :loading="loading"
    @execute="run"
    @clean="cleanOutput"
    @show-output="showOutput"
  >
    <template #args>
      <v-container>
        <v-row density="compact">
          <v-col cols="6">
            <v-text-field
              :label="
                t('wt_ext_cli.cmd_card.unpack_dxp_and_grp.input_dir_label')
              "
              append-inner-icon="mdi-folder"
              v-model="cmdArgs.inputDir"
              @click:append-inner="selectInputDir"
              clearable
            >
            </v-text-field>
          </v-col>
          <v-col cols="6">
            <v-text-field
              :label="
                t('wt_ext_cli.cmd_card.unpack_dxp_and_grp.output_dir_label')
              "
              append-inner-icon="mdi-folder"
              v-model="cmdArgs.outputDir"
              @click:append-inner="selectOutputDir"
              clearable
            >
            </v-text-field>
          </v-col>
          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.keepSuffix"
              :label="
                t('wt_ext_cli.cmd_card.unpack_dxp_and_grp.keep_suffix_label')
              "
              color="primary"
            ></v-switch>
          </v-col>
          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.help"
              :label="
                t('wt_ext_cli.cmd_card.unpack_dxp_and_grp.show_help_label')
              "
              color="primary"
            ></v-switch>
          </v-col>
        </v-row>
      </v-container>
    </template>
  </CmdCard>
</template>

<style scoped></style>
