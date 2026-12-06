import { describe, expect, it } from "vitest";

import {
  WT_EXT_CLI_MIN_VERSION,
  buildGlobalArgs,
  buildHelpArgs,
  buildManualArgs,
  buildUnpackDxpAndGrpArgs,
  buildUnpackRawBlkArgs,
  buildUnpackVromfArgs,
  buildVersionArgs,
  buildVromfVersionArgs,
  compareVersions,
  isSupportedWtExtCliVersion,
  parseWtExtCliVersion,
  rawBlkOutputExtension,
  replaceExtension,
} from "./wt_ext_cli";

describe("buildGlobalArgs", () => {
  it("returns nothing when no option is set", () => {
    expect(buildGlobalArgs({})).toEqual([]);
    expect(buildGlobalArgs({ logLevel: null, logPath: null })).toEqual([]);
  });

  it("returns the global flags", () => {
    expect(
      buildGlobalArgs({ logLevel: "Info", logPath: "C:\\logs\\wt.log" }),
    ).toEqual(["--log_path", "C:\\logs\\wt.log", "--log_level", "Info"]);
  });
});

describe("buildUnpackVromfArgs", () => {
  it("sends only the input when nothing else is set", () => {
    expect(
      buildUnpackVromfArgs({
        inputDirOrFile: "C:\\game\\content.vromfs.bin",
        outputDir: null,
        format: null,
        override: false,
        avif2png: null,
        crlf: false,
        zip: false,
        skipIntegrityCheck: false,
        blkExtension: null,
        folder: null,
        noDumpNm: false,
        continueMode: null,
      }),
    ).toEqual([
      "unpack_vromf",
      "--input_dir_or_file",
      "C:\\game\\content.vromfs.bin",
    ]);
  });

  it("sends every option that is set", () => {
    expect(
      buildUnpackVromfArgs({
        inputDirOrFile: "in.vromfs.bin",
        outputDir: "out",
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
    ).toEqual([
      "unpack_vromf",
      "--input_dir_or_file",
      "in.vromfs.bin",
      "--output_dir",
      "out",
      "--format",
      "BlkCompact",
      "--override",
      "--avif2png",
      "ffmpeg",
      "--crlf",
      "--zip",
      "--skip_integrity_check",
      "--blk_extension",
      "txt",
      "--folder",
      "content",
      "--no_dump_nm",
      "--continue",
      "quiet",
    ]);
  });

  it("omits the required input when it is missing", () => {
    expect(buildUnpackVromfArgs({ inputDirOrFile: null })).toEqual([
      "unpack_vromf",
    ]);
  });
});

describe("buildUnpackRawBlkArgs", () => {
  it("always writes to stdout", () => {
    expect(buildUnpackRawBlkArgs({ inputFile: "a.blk" })).toEqual([
      "unpack_raw_blk",
      "--input_dir",
      "a.blk",
      "--stdout",
    ]);
  });

  it("sends the format, name map and dictionary", () => {
    expect(
      buildUnpackRawBlkArgs({
        inputFile: "a.blk",
        format: "BlkText",
        nameMap: "nm.bin",
        dictionary: "dict.bin",
      }),
    ).toEqual([
      "unpack_raw_blk",
      "--input_dir",
      "a.blk",
      "--stdout",
      "--format",
      "BlkText",
      "--nm",
      "nm.bin",
      "--dict",
      "dict.bin",
    ]);
  });
});

describe("buildUnpackDxpAndGrpArgs", () => {
  it("sends the optional arguments", () => {
    expect(
      buildUnpackDxpAndGrpArgs({
        inputDir: "in",
        outputDir: "out",
        keepSuffix: true,
      }),
    ).toEqual([
      "unpack_dxp_and_grp",
      "--input_dir",
      "in",
      "--output_dir",
      "out",
      "--keep_suffix",
    ]);
  });

  it("omits unset arguments", () => {
    expect(
      buildUnpackDxpAndGrpArgs({ inputDir: "in", keepSuffix: false }),
    ).toEqual(["unpack_dxp_and_grp", "--input_dir", "in"]);
  });
});

describe("buildVromfVersionArgs", () => {
  it("sends the format", () => {
    expect(
      buildVromfVersionArgs({
        inputDirOrFile: "in.vromfs.bin",
        format: "plain",
      }),
    ).toEqual([
      "vromf_version",
      "--input_dir_or_file",
      "in.vromfs.bin",
      "--format",
      "plain",
    ]);
  });
});

describe("simple argument builders", () => {
  it("builds help, version and manual arguments", () => {
    expect(buildHelpArgs("unpack_vromf")).toEqual(["unpack_vromf", "--help"]);
    expect(buildVersionArgs()).toEqual(["--version"]);
    expect(buildManualArgs()).toEqual(["help"]);
  });
});

describe("parseWtExtCliVersion", () => {
  it("reads the version from the CLI output", () => {
    expect(parseWtExtCliVersion("0.6.6 1a2b3c4")).toBe("0.6.6");
    expect(parseWtExtCliVersion("v0.6.7-pre.1 abcdef0\n")).toBe("0.6.7-pre.1");
  });

  it("returns null when there is no version", () => {
    expect(parseWtExtCliVersion("")).toBeNull();
    expect(parseWtExtCliVersion("1a2b3c4")).toBeNull();
  });
});

describe("compareVersions", () => {
  it("compares numeric parts", () => {
    expect(compareVersions("0.6.6", "0.6.6")).toBe(0);
    expect(compareVersions("0.6.7", "0.6.6")).toBe(1);
    expect(compareVersions("0.5.21", "0.6.6")).toBe(-1);
    expect(compareVersions("1.0.0", "0.99.99")).toBe(1);
    expect(compareVersions("0.6", "0.6.0")).toBe(0);
  });

  it("ignores pre-release suffixes", () => {
    expect(compareVersions("0.6.7-pre.1", "0.6.6")).toBe(1);
    expect(compareVersions("0.6.6-pre.1", "0.6.6")).toBe(0);
  });
});

describe("isSupportedWtExtCliVersion", () => {
  it("accepts the minimum version and newer", () => {
    expect(isSupportedWtExtCliVersion(WT_EXT_CLI_MIN_VERSION)).toBe(true);
    expect(isSupportedWtExtCliVersion("0.6.7-pre.1")).toBe(true);
    expect(isSupportedWtExtCliVersion("1.0.0")).toBe(true);
  });

  it("rejects older and unknown versions", () => {
    expect(isSupportedWtExtCliVersion("0.6.5")).toBe(false);
    expect(isSupportedWtExtCliVersion("0.5.21")).toBe(false);
    expect(isSupportedWtExtCliVersion(null)).toBe(false);
  });
});

describe("output path helpers", () => {
  it("picks the extension of the unpacked format", () => {
    expect(rawBlkOutputExtension(null)).toBe("json");
    expect(rawBlkOutputExtension("Json")).toBe("json");
    expect(rawBlkOutputExtension("BlkText")).toBe("blkx");
    expect(rawBlkOutputExtension("BlkCompact")).toBe("blkx");
  });

  it("replaces the extension and keeps the directory", () => {
    expect(replaceExtension("C:\\game\\a.blk", "json")).toBe(
      "C:\\game\\a.json",
    );
    expect(replaceExtension("/home/user/a.blk", "blkx")).toBe(
      "/home/user/a.blkx",
    );
    expect(replaceExtension("C:\\game.dir\\a", "json")).toBe(
      "C:\\game.dir\\a.json",
    );
    expect(replaceExtension("a.b.blk", "json")).toBe("a.b.json");
  });
});
