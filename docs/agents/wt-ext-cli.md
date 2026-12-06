# wt_ext_cli integration

WT-Toolkit is the official GUI of
[`wt_ext_cli`](https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli),
the BLK / VROMF unpacker built on the
[`wt_blk`](https://crates.io/crates/wt_blk) parser. The binary is **not**
bundled: the user downloads it and selects its folder in Settings.

This document is the contract between the GUI and the CLI. It was verified
against **v0.6.6** (latest stable release at the time of writing).

## 1. Where the integration lives

| Piece                               | File                                                       |
| ----------------------------------- | ---------------------------------------------------------- |
| Argument builders, version parsing  | `src/utils/wt_ext_cli.ts` (pure, unit-tested)              |
| Unit tests                          | `src/utils/wt_ext_cli.test.ts`                             |
| Contract test against a real binary | `src/utils/wt_ext_cli.contract.test.ts`                    |
| Process runner                      | `src-tauri/src/commands/wt_ext_cli.rs` (`exec_wt_ext_cli`) |
| Cards                               | `src/components/wt_ext_cli_cmd_card/*.vue`                 |
| Page, version check, global options | `src/pages/WTExtCli.vue`                                   |

`exec_wt_ext_cli` runs `<wt_ext_cli_path>/wt_ext_cli[.exe]` with the given
arguments (hidden console window on Windows), returns
`{ code, stdout, stderr, stdout_file }` and, when `stdoutFile` is set and the
exit code is 0, writes the raw stdout bytes to that file instead of returning
them through IPC.

## 2. CLI contract (v0.6.6)

Global options must come **before** the subcommand:

| Flag          | Values                                    | Notes                           |
| ------------- | ----------------------------------------- | ------------------------------- |
| `--log_path`  | path                                      | Writes the traced log to a file |
| `--log_level` | `Trace`, `Debug`, `Info`, `Warn`, `Error` | Default `Warn`                  |
| `--crashlog`  | –                                         | Maximum log level plus logfile  |

### `unpack_vromf`

Unpacks a `.vromfs.bin` file, or every `*vromfs.bin` file in a folder (no
recursion), into `<output_dir>/<vromf name>_u/...`.

| Flag                        | Values / type                                                           | Since               | GUI field             |
| --------------------------- | ----------------------------------------------------------------------- | ------------------- | --------------------- |
| `-i`, `--input_dir_or_file` | file or folder, **required**                                            | –                   | input (file / folder) |
| `-o`, `--output_dir`        | folder                                                                  | –                   | output dir            |
| `--format`                  | `Json`, `BlkText`, `BlkCompact`, `Raw` (case-sensitive, default `Json`) | `BlkCompact`: 0.6.2 | format                |
| `--override`                | flag                                                                    | –                   | switch                |
| `--avif2png`                | `imagemagick`, `ffmpeg`                                                 | –                   | select                |
| `--crlf`                    | flag                                                                    | –                   | switch                |
| `--zip`                     | flag; `output_dir` becomes a zip file                                   | –                   | switch                |
| `--skip_integrity_check`    | flag                                                                    | 0.5.6               | switch                |
| `--blk_extension`           | string                                                                  | 0.4.5               | text                  |
| `--folder`                  | subfolder or file inside the vromf                                      | 0.5.20              | text                  |
| `--no_dump_nm`              | flag; `nm.txt` is dumped by default since 0.6.3                         | 0.6.3               | switch                |
| `--continue`                | `standard`, `quiet`                                                     | 0.6.4               | select                |

`--avif2png` is only sent when the user picks a converter: the CLI validates
that the tool is installed as soon as the flag is present.

### `unpack_raw_blk`

Unpacks **one** raw / binary blk file. Despite the flag name, directories are
not implemented upstream (`Directories as input are not implemented yet`).

| Flag                 | Values / type                                             | Since               | GUI field   |
| -------------------- | --------------------------------------------------------- | ------------------- | ----------- |
| `-i`, `--input_dir`  | single blk file, **required**                             | –                   | input file  |
| `-o`, `--output_dir` | file path; the extension is replaced by `.json` / `.blkx` | –                   | not used    |
| `--nm`               | name map file                                             | 0.5.10              | name map    |
| `--dict`             | ZSTD dictionary file                                      | 0.6.6               | dictionary  |
| `--stdout`           | flag; write the result to stdout                          | 0.5.8               | always sent |
| `--stdin`            | flag; read from stdin                                     | 0.5.8               | not used    |
| `--format`           | `Json`, `BlkText`, `BlkCompact` (default `Json`)          | `BlkCompact`: 0.6.2 | format      |

**Why the GUI always uses `--stdout` and writes the file itself:** with
`--output_dir` the CLI rewrites the extension of the chosen path and, in
v0.6.6, panics for `BlkCompact` (`Unrecognized format: BlkCompact`). `--stdout`
works for all three formats; the backend saves the bytes to the file the user
picked.

Files extracted from a vromf with `--format Raw` usually need `--nm` (the `nm`
file next to them) and `--dict` (the `<hash>.dict` file); without them the CLI
fails with `File type: SLIM_ZST_DICT marked as having dictionary, but none was
passed`.

### `unpack_dxp_and_grp`

| Flag                 | Values / type        | GUI field  |
| -------------------- | -------------------- | ---------- |
| `-i`, `--input_dir`  | folder, **required** | input dir  |
| `-o`, `--output_dir` | folder               | output dir |
| `--keep_suffix`      | flag                 | switch     |

### `vromf_version`

| Flag                        | Values / type                    | Since  | GUI field           |
| --------------------------- | -------------------------------- | ------ | ------------------- |
| `-i`, `--input_dir_or_file` | file or folder, **required**     | –      | input (file/folder) |
| `-f`, `--format`            | `json`, `plain` (default `json`) | 0.5.17 | select              |

### Other subcommands

- `help` - top-level help (the GUI's Help tab).
- `--version` - prints `wt_ext_cli v<version> <commit>`.
- `hash` - prints the commit URL; `get_instruction_manual` - opens the manual in
  the browser. Neither is exposed in the GUI.
- `diff_yup`, `update_check` - hidden upstream, not exposed.
- `repack_vromf` and `--export_meta` exist only in the v0.6.7 pre-release and
  are deliberately **not** exposed until a stable release ships them.

## 3. Version policy

`WT_EXT_CLI_MIN_VERSION` in `src/utils/wt_ext_cli.ts` is the lowest version
that supports every flag the GUI can send (currently `0.6.6`, because of
`--dict`). The page parses `--version`, and when the detected version is older
it shows a warning with a link to the releases page; commands that use
unsupported flags then fail with a clap error in the output panel.

## 4. Verifying a change

```bash
# unit tests only
yarn test

# unit tests + contract test against a real binary
WT_EXT_CLI_PATH=/path/to/wt_ext_cli yarn test
```

The contract test runs `--version`, the help commands and every builder with
all options set (using input paths that do not exist) and fails if the CLI
reports an argument error. It is skipped when `WT_EXT_CLI_PATH` is unset.

A manual end-to-end check that needs no game files:

```bash
wt_ext_cli unpack_vromf -i aces.vromfs.bin -o out --format Raw --continue quiet
wt_ext_cli unpack_raw_blk -i out/aces.vromfs.bin_u/settings.blk --stdout --format Json \
  --nm out/aces.vromfs.bin_u/nm --dict out/aces.vromfs.bin_u/<hash>.dict > settings.json
```

`aces.vromfs.bin` is available in the upstream repository under `test_data/`.

## 5. When the CLI changes

1. Read the upstream `src/cli/*.rs` and the release notes; flags are added
   often and help texts lag behind the implementation.
2. Update the builders, the tables above, the unit tests and
   `WT_EXT_CLI_MIN_VERSION`.
3. Run the contract test with the new binary.
4. Update the `wt_ext_cli.usage.content2` string in `en_us.json` if the minimum
   version changed.
