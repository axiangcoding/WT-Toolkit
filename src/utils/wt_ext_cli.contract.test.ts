/**
 * Contract test: checks the argument builders against a real `wt_ext_cli`
 * binary. It is skipped unless `WT_EXT_CLI_PATH` points to the executable.
 *
 *   WT_EXT_CLI_PATH=/path/to/wt_ext_cli yarn test
 *
 * Every command is run with inputs that do not exist, so the CLI fails on the
 * missing file - but only after its arguments were accepted.
 */
import { spawnSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join } from "node:path";

import { describe, expect, it } from "vitest";

import {
  buildGlobalArgs,
  buildHelpArgs,
  buildManualArgs,
  buildUnpackDxpAndGrpArgs,
  buildUnpackRawBlkArgs,
  buildUnpackVromfArgs,
  buildVersionArgs,
  buildVromfVersionArgs,
  isSupportedWtExtCliVersion,
  parseWtExtCliVersion,
} from "./wt_ext_cli";

const binary = process.env.WT_EXT_CLI_PATH;
const describeContract = binary ? describe : describe.skip;

/** Argument errors reported by clap. A file error is expected and fine. */
const ARGUMENT_ERROR =
  /error: (unexpected argument|invalid value|a value is required|unexpected value)/i;

function run(args: string[]) {
  const result = spawnSync(binary as string, args, { encoding: "utf8" });
  return {
    status: result.status,
    output: `${result.stdout ?? ""}${result.stderr ?? ""}`,
  };
}

describeContract("wt_ext_cli contract", () => {
  it("reports a supported version", () => {
    const { status, output } = run([
      ...buildGlobalArgs({ logLevel: "Warn" }),
      ...buildVersionArgs(),
    ]);
    expect(status).toBe(0);
    expect(isSupportedWtExtCliVersion(parseWtExtCliVersion(output))).toBe(true);
  });

  it("prints the manual and the help of every subcommand", () => {
    for (const args of [
      buildManualArgs(),
      buildHelpArgs("unpack_vromf"),
      buildHelpArgs("unpack_raw_blk"),
      buildHelpArgs("unpack_dxp_and_grp"),
      buildHelpArgs("vromf_version"),
    ]) {
      const { status, output } = run(args);
      expect(status, `${args.join(" ")}\n${output}`).toBe(0);
    }
  });

  it.each([
    [
      "unpack_vromf",
      buildUnpackVromfArgs({
        inputDirOrFile: "missing.vromfs.bin",
        outputDir: "missing-out",
        format: "BlkCompact",
        override: true,
        avif2png: "ffmpeg",
        crlf: true,
        zip: true,
        skipIntegrityCheck: true,
        blkExtension: "txt",
        folder: "content",
        noDumpNm: true,
        continueMode: "quiet",
      }),
    ],
    [
      "unpack_raw_blk",
      buildUnpackRawBlkArgs({
        inputFile: "missing.blk",
        format: "BlkCompact",
        nameMap: "missing-nm.bin",
        dictionary: "missing-dict.bin",
      }),
    ],
    [
      "unpack_dxp_and_grp",
      buildUnpackDxpAndGrpArgs({
        inputDir: "missing-in",
        outputDir: "missing-out",
        keepSuffix: true,
      }),
    ],
    [
      "vromf_version",
      buildVromfVersionArgs({
        inputDirOrFile: "missing.vromfs.bin",
        format: "plain",
      }),
    ],
  ])("accepts the arguments built for %s", (_name, args) => {
    const { output } = run([
      ...buildGlobalArgs({
        logLevel: "Error",
        logPath: join(tmpdir(), "wt-ext-cli-contract.log"),
      }),
      ...args,
    ]);
    expect(output).not.toMatch(ARGUMENT_ERROR);
  });
});
