/**
 * Argument builders for the external `wt_ext_cli` binary.
 *
 * The CLI contract is defined by `src/cli/*.rs` in
 * https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli.
 * These builders are verified against v0.6.6 and are covered by unit tests.
 * To re-check them against a real binary, run
 * `WT_EXT_CLI_PATH=/path/to/wt_ext_cli yarn test`.
 *
 * Keep every builder pure: no imports from Vue or Tauri APIs.
 */

/** Lowest `wt_ext_cli` version that supports every flag exposed by this GUI. */
export const WT_EXT_CLI_MIN_VERSION = "0.6.6";

/** Output formats accepted by `unpack_vromf --format` (case-sensitive). */
export const VROMF_FORMATS = ["Json", "BlkText", "BlkCompact", "Raw"] as const;
/** Output formats accepted by `unpack_raw_blk --format` (case-sensitive). */
export const RAW_BLK_FORMATS = ["Json", "BlkText", "BlkCompact"] as const;
/** Output formats accepted by `vromf_version --format`. */
export const VROMF_VERSION_FORMATS = ["json", "plain"] as const;
/** Values accepted by the global `--log_level` flag. */
export const LOG_LEVELS = ["Trace", "Debug", "Info", "Warn", "Error"] as const;
/** Values accepted by `unpack_vromf --continue`. */
export const CONTINUE_MODES = ["standard", "quiet"] as const;
/** Values accepted by `unpack_vromf --avif2png`. */
export const AVIF2PNG_CONVERTERS = ["imagemagick", "ffmpeg"] as const;

/** Global options that must be placed before the subcommand. */
export interface GlobalOptions {
  logLevel?: (typeof LOG_LEVELS)[number] | null;
  logPath?: string | null;
}

/**
 * Required inputs are `string | null`: a null value simply omits the flag, so
 * the CLI reports the missing argument. The UI disables Execute in that case.
 */
export interface UnpackVromfOptions {
  inputDirOrFile: string | null;
  outputDir?: string | null;
  format?: string | null;
  override?: boolean | null;
  avif2png?: string | null;
  crlf?: boolean | null;
  zip?: boolean | null;
  skipIntegrityCheck?: boolean | null;
  blkExtension?: string | null;
  folder?: string | null;
  noDumpNm?: boolean | null;
  continueMode?: string | null;
}

export interface UnpackRawBlkOptions {
  /** A single raw/binary blk file (directories are not supported by the CLI). */
  inputFile: string | null;
  format?: string | null;
  nameMap?: string | null;
  dictionary?: string | null;
}

export interface UnpackDxpAndGrpOptions {
  inputDir: string | null;
  outputDir?: string | null;
  keepSuffix?: boolean | null;
}

export interface VromfVersionOptions {
  inputDirOrFile: string | null;
  format?: string | null;
}

function pushValue(
  args: string[],
  flag: string,
  value: string | null | undefined,
): void {
  if (value !== null && value !== undefined && value !== "") {
    args.push(flag, value);
  }
}

export function buildGlobalArgs(options: GlobalOptions): string[] {
  const args: string[] = [];
  pushValue(args, "--log_path", options.logPath);
  pushValue(args, "--log_level", options.logLevel);
  return args;
}

export function buildUnpackVromfArgs(options: UnpackVromfOptions): string[] {
  const args = ["unpack_vromf"];
  pushValue(args, "--input_dir_or_file", options.inputDirOrFile);
  pushValue(args, "--output_dir", options.outputDir);
  pushValue(args, "--format", options.format);
  if (options.override) {
    args.push("--override");
  }
  // Only pass the converter when the user picked one: the CLI validates that
  // the tool is installed as soon as the flag is present.
  pushValue(args, "--avif2png", options.avif2png);
  if (options.crlf) {
    args.push("--crlf");
  }
  if (options.zip) {
    args.push("--zip");
  }
  if (options.skipIntegrityCheck) {
    args.push("--skip_integrity_check");
  }
  pushValue(args, "--blk_extension", options.blkExtension);
  pushValue(args, "--folder", options.folder);
  if (options.noDumpNm) {
    args.push("--no_dump_nm");
  }
  pushValue(args, "--continue", options.continueMode);
  return args;
}

/**
 * `unpack_raw_blk` always writes to stdout here and the backend saves the
 * bytes to the file chosen by the user. The CLI's own `--output_dir` mode
 * rewrites the file extension and cannot handle the `BlkCompact` format.
 */
export function buildUnpackRawBlkArgs(options: UnpackRawBlkOptions): string[] {
  const args = ["unpack_raw_blk"];
  pushValue(args, "--input_dir", options.inputFile);
  args.push("--stdout");
  pushValue(args, "--format", options.format);
  pushValue(args, "--nm", options.nameMap);
  pushValue(args, "--dict", options.dictionary);
  return args;
}

export function buildUnpackDxpAndGrpArgs(
  options: UnpackDxpAndGrpOptions,
): string[] {
  const args = ["unpack_dxp_and_grp"];
  pushValue(args, "--input_dir", options.inputDir);
  pushValue(args, "--output_dir", options.outputDir);
  if (options.keepSuffix) {
    args.push("--keep_suffix");
  }
  return args;
}

export function buildVromfVersionArgs(options: VromfVersionOptions): string[] {
  const args = ["vromf_version"];
  pushValue(args, "--input_dir_or_file", options.inputDirOrFile);
  pushValue(args, "--format", options.format);
  return args;
}

/** Arguments that print the help of a subcommand. */
export function buildHelpArgs(subcommand: string): string[] {
  return [subcommand, "--help"];
}

export function buildVersionArgs(): string[] {
  return ["--version"];
}

/** Arguments that print the top-level help. */
export function buildManualArgs(): string[] {
  return ["help"];
}

/** File extension used for the unpacked output of `unpack_raw_blk`. */
export function rawBlkOutputExtension(format?: string | null): string {
  return format === "BlkText" || format === "BlkCompact" ? "blkx" : "json";
}

/** Replace the extension of a path, keeping the directory and the file stem. */
export function replaceExtension(filePath: string, extension: string): string {
  const separator = Math.max(
    filePath.lastIndexOf("/"),
    filePath.lastIndexOf("\\"),
  );
  const nameStart = separator + 1;
  // Only a dot inside the file name counts; a leading dot is part of the name.
  const dot = filePath.lastIndexOf(".");
  const stem = dot <= nameStart ? filePath : filePath.slice(0, dot);
  return `${stem}.${extension}`;
}

/** Extract a `major.minor.patch[-suffix]` version from `--version` output. */
export function parseWtExtCliVersion(output: string): string | null {
  const match = /\d+\.\d+\.\d+(?:[-+][0-9A-Za-z.-]+)?/.exec(output);
  return match ? match[0] : null;
}

/** Compare two semver-like versions; pre-release suffixes are ignored. */
export function compareVersions(a: string, b: string): number {
  const partsA = a.split(/[-+]/)[0].split(".").map(Number);
  const partsB = b.split(/[-+]/)[0].split(".").map(Number);
  for (let i = 0; i < 3; i++) {
    const diff = (partsA[i] ?? 0) - (partsB[i] ?? 0);
    if (diff !== 0) {
      return Math.sign(diff);
    }
  }
  return 0;
}

export function isSupportedWtExtCliVersion(version: string | null): boolean {
  return (
    version !== null && compareVersions(version, WT_EXT_CLI_MIN_VERSION) >= 0
  );
}
