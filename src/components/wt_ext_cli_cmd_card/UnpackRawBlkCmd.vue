<script setup lang="ts">
import { reactive, watch } from "vue";
import { useI18n } from "vue-i18n";

import { useSnackbar } from "@/composables/useSnackbar";
import { useWtExtCli } from "@/composables/useWtExtCli";
import { pickPath, pickSavePath } from "@/utils/dialog";
import { showInFolder } from "@/utils/folder";
import {
  RAW_BLK_FORMATS,
  buildHelpArgs,
  buildUnpackRawBlkArgs,
  rawBlkOutputExtension,
  replaceExtension,
} from "@/utils/wt_ext_cli";
import CmdCard from "./CmdCard.vue";

const { t } = useI18n();
const { notify } = useSnackbar();
const { cmdOutput, loading, exec, cleanOutput } = useWtExtCli();

const cmdArgs = reactive({
  inputFile: null as string | null,
  outputFile: null as string | null,
  format: null as (typeof RAW_BLK_FORMATS)[number] | null,
  nameMap: null as string | null,
  dictionary: null as string | null,
  help: false as boolean | null,
});

// The output path follows the input file and the format until the user picks one.
let outputPickedByUser = false;

function suggestedOutput(): string | null {
  if (!cmdArgs.inputFile) {
    return null;
  }
  return replaceExtension(
    cmdArgs.inputFile,
    rawBlkOutputExtension(cmdArgs.format),
  );
}

watch(
  () => cmdArgs.format,
  () => {
    if (!outputPickedByUser) {
      cmdArgs.outputFile = suggestedOutput();
    }
  },
);

async function run() {
  if (cmdArgs.help) {
    await exec(buildHelpArgs("unpack_raw_blk"));
    return;
  }
  await exec(buildUnpackRawBlkArgs(cmdArgs), {
    stdoutFile: cmdArgs.outputFile,
  });
}

async function selectInputFile() {
  const path = await pickPath({
    directory: false,
    filters: [{ name: "BLK", extensions: ["blk"] }],
  });
  if (path != null) {
    cmdArgs.inputFile = path;
    outputPickedByUser = false;
    cmdArgs.outputFile = suggestedOutput();
  }
}

async function selectOutputFile() {
  const path = await pickSavePath(suggestedOutput() ?? undefined);
  if (path != null) {
    cmdArgs.outputFile = path;
    outputPickedByUser = true;
  }
}

async function selectNameMap() {
  const path = await pickPath({ directory: false });
  if (path != null) {
    cmdArgs.nameMap = path;
  }
}

async function selectDictionary() {
  const path = await pickPath({ directory: false });
  if (path != null) {
    cmdArgs.dictionary = path;
  }
}

async function showOutput() {
  if (!cmdArgs.outputFile) {
    return;
  }
  const error = await showInFolder(cmdArgs.outputFile);
  if (error) {
    notify(error, "error");
  }
}
</script>

<template>
  <CmdCard
    command="wt_ext_cli unpack_raw_blk"
    :description="t('wt_ext_cli.cmd_card.unpack_raw_blk.description')"
    can-show-output
    :show-output-disabled="!cmdArgs.outputFile"
    :execute-disabled="
      !cmdArgs.help && (!cmdArgs.inputFile || !cmdArgs.outputFile)
    "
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
              :label="t('wt_ext_cli.cmd_card.unpack_raw_blk.input_file_label')"
              append-inner-icon="mdi-file"
              v-model="cmdArgs.inputFile"
              @click:append-inner="selectInputFile"
              clearable
            >
            </v-text-field>
          </v-col>
          <v-col cols="6">
            <v-text-field
              :label="t('wt_ext_cli.cmd_card.unpack_raw_blk.output_file_label')"
              append-inner-icon="mdi-file"
              v-model="cmdArgs.outputFile"
              @click:append-inner="selectOutputFile"
              clearable
            >
            </v-text-field>
          </v-col>
          <v-col cols="6">
            <v-select
              clearable
              :label="t('wt_ext_cli.cmd_card.unpack_raw_blk.format_label')"
              :items="RAW_BLK_FORMATS"
              v-model="cmdArgs.format"
            ></v-select>
          </v-col>
          <v-col cols="6">
            <v-switch
              v-model="cmdArgs.help"
              :label="t('wt_ext_cli.cmd_card.unpack_raw_blk.show_help_label')"
              color="primary"
            ></v-switch>
          </v-col>
          <v-col cols="6">
            <v-text-field
              :label="t('wt_ext_cli.cmd_card.unpack_raw_blk.name_map_label')"
              append-inner-icon="mdi-file"
              v-model="cmdArgs.nameMap"
              @click:append-inner="selectNameMap"
              clearable
            >
            </v-text-field>
          </v-col>
          <v-col cols="6">
            <v-text-field
              :label="t('wt_ext_cli.cmd_card.unpack_raw_blk.dictionary_label')"
              append-inner-icon="mdi-file"
              v-model="cmdArgs.dictionary"
              @click:append-inner="selectDictionary"
              clearable
            >
            </v-text-field>
          </v-col>
        </v-row>
      </v-container>
    </template>
  </CmdCard>
</template>

<style scoped></style>
