<script setup lang="ts">
import { reactive } from "vue";
import { useI18n } from "vue-i18n";

import { useSnackbar } from "@/composables/useSnackbar";
import { useWtExtCli } from "@/composables/useWtExtCli";
import { pickPath } from "@/utils/dialog";
import { showInFolder } from "@/utils/folder";
import {
  AVIF2PNG_CONVERTERS,
  CONTINUE_MODES,
  VROMF_FORMATS,
  buildHelpArgs,
  buildUnpackVromfArgs,
} from "@/utils/wt_ext_cli";
import CmdCard from "./CmdCard.vue";

const { t } = useI18n();
const { notify } = useSnackbar();
const { cmdOutput, loading, exec, cleanOutput } = useWtExtCli();

// v-switch models are `boolean | null` and v-select models follow the item
// union, so the fields use those types.
const cmdArgs = reactive({
  inputDirOrFile: null as string | null,
  outputDir: null as string | null,
  format: null as (typeof VROMF_FORMATS)[number] | null,
  override: false as boolean | null,
  avif2png: null as (typeof AVIF2PNG_CONVERTERS)[number] | null,
  crlf: false as boolean | null,
  zip: false as boolean | null,
  skipIntegrityCheck: false as boolean | null,
  blkExtension: null as string | null,
  folder: null as string | null,
  noDumpNm: false as boolean | null,
  continueMode: null as (typeof CONTINUE_MODES)[number] | null,
  help: false as boolean | null,
});

async function run() {
  if (cmdArgs.help) {
    await exec(buildHelpArgs("unpack_vromf"));
    return;
  }
  await exec(buildUnpackVromfArgs(cmdArgs));
}

async function selectInput(directory: boolean) {
  const path = await pickPath({ directory });
  if (path != null) {
    cmdArgs.inputDirOrFile = path;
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
    command="wt_ext_cli unpack_vromf"
    :description="t('wt_ext_cli.cmd_card.unpack_vromf.description')"
    can-show-output
    :show-output-disabled="!cmdArgs.outputDir"
    :execute-disabled="!cmdArgs.help && !cmdArgs.inputDirOrFile"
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
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.input_file_label')"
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
            <v-text-field
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.output_dir_label')"
              append-inner-icon="mdi-folder"
              v-model="cmdArgs.outputDir"
              @click:append-inner="selectOutputDir"
              clearable
            >
            </v-text-field>
          </v-col>

          <v-col cols="6">
            <v-select
              clearable
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.format_label')"
              :items="VROMF_FORMATS"
              v-model="cmdArgs.format"
            ></v-select>
          </v-col>
          <v-col cols="6">
            <v-select
              clearable
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.avif2png_label')"
              :items="AVIF2PNG_CONVERTERS"
              v-model="cmdArgs.avif2png"
            ></v-select>
          </v-col>
          <v-col cols="6">
            <v-text-field
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.blk_extension_label')"
              v-model="cmdArgs.blkExtension"
              clearable
            >
            </v-text-field>
          </v-col>
          <v-col cols="6">
            <v-text-field
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.folder_label')"
              v-model="cmdArgs.folder"
              clearable
            >
            </v-text-field>
          </v-col>
          <v-col cols="6">
            <v-select
              clearable
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.continue_label')"
              :items="CONTINUE_MODES"
              v-model="cmdArgs.continueMode"
            ></v-select>
          </v-col>
          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.help"
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.show_help_label')"
              color="primary"
            ></v-switch>
          </v-col>

          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.override"
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.override_label')"
              color="primary"
            ></v-switch>
          </v-col>
          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.crlf"
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.crlf_label')"
              color="primary"
            ></v-switch>
          </v-col>
          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.zip"
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.zip_label')"
              color="primary"
            ></v-switch>
          </v-col>
          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.skipIntegrityCheck"
              :label="
                t('wt_ext_cli.cmd_card.unpack_vromf.skip_integrity_check_label')
              "
              color="primary"
            ></v-switch>
          </v-col>
          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.noDumpNm"
              :label="t('wt_ext_cli.cmd_card.unpack_vromf.no_dump_nm_label')"
              color="primary"
            ></v-switch>
          </v-col>
        </v-row>
      </v-container>
    </template>
  </CmdCard>
</template>

<style scoped></style>
