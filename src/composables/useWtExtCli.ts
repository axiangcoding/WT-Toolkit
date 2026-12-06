import { invoke } from "@tauri-apps/api/core";
import { ref } from "vue";

import { get_error_msg } from "@/error_msg";
import type { CmdResult } from "@/schema";
import {
  buildGlobalArgs,
  buildVersionArgs,
  parseWtExtCliVersion,
  type GlobalOptions,
} from "@/utils/wt_ext_cli";

/**
 * Global options shared by every command card on the wt_ext_cli page.
 * They are prepended to each command because the CLI expects them before the
 * subcommand.
 */
const globalOptions = ref<GlobalOptions>({ logLevel: null, logPath: null });

export function useWtExtCliGlobalOptions() {
  return globalOptions;
}

export interface ExecOptions {
  /** Write the stdout of a successful run to this file instead of returning it. */
  stdoutFile?: string | null;
}

export function useWtExtCli() {
  const cmdOutput = ref<CmdResult>({});
  const loading = ref(false);

  /**
   * Run wt_ext_cli. Backend failures (for example a missing binary) are shown
   * in the output panel just like a failing command, so the UI never gets
   * stuck in the loading state.
   */
  async function exec(
    args: string[],
    options: ExecOptions = {},
  ): Promise<void> {
    loading.value = true;
    try {
      cmdOutput.value = await invoke<CmdResult>("exec_wt_ext_cli", {
        args: [...buildGlobalArgs(globalOptions.value), ...args],
        stdoutFile: options.stdoutFile ?? null,
      });
    } catch (error) {
      cmdOutput.value = { code: -1, stderr: get_error_msg(error) };
    } finally {
      loading.value = false;
    }
  }

  function cleanOutput(): void {
    cmdOutput.value = {};
  }

  return { cmdOutput, loading, exec, cleanOutput };
}

/**
 * Ask the binary for its version. Rejects when wt_ext_cli cannot be run, for
 * example when its path is not configured.
 */
export async function detectWtExtCliVersion(): Promise<{
  raw: string;
  version: string | null;
}> {
  const result = await invoke<CmdResult>("exec_wt_ext_cli", {
    args: [...buildGlobalArgs(globalOptions.value), ...buildVersionArgs()],
    stdoutFile: null,
  });
  const raw = (result.stdout ?? "").trim();
  return { raw, version: parseWtExtCliVersion(raw) };
}
