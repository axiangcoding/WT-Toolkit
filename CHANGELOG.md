# Changelog

Change log of WT-ToolKit. All notable changes to this project will be documented in this file.

For version before v0.0.6, the change log is not available.

<!--

## [Unreleased] - ???? [YANKED]

### Added

### Changed

### Removed

### Fixed

-->

## [Unreleased]

### Added

- Dark mode: the interface follows the light / dark appearance setting of the operating system

### Changed

- The toolbars on the user skins and user sights pages use the theme surface colour instead of a fixed white background

## [v0.2.0] - 2026-12-06

### Added

- In-app update dialog, replacing the Tauri v1 built-in updater dialog
- Global options (`--log_level`, `--log_path`) on the wt_ext_cli page, plus a warning when the detected wt_ext_cli is older than v0.6.6
- Support for the latest wt_ext_cli options: `--continue`, `--folder`, `--no_dump_nm`, `--skip_integrity_check`, `--nm`, `--dict`, the `BlkCompact` format and `vromf_version --format`
- Unit tests and a wt_ext_cli contract test; `yarn verify` runs every check (type-check, lint, tests, clippy)
- [AGENTS.md](AGENTS.md) and `docs/agents/`: the guide and playbooks for AI coding agents

### Changed

- **Breaking Change**: Migrated from Tauri 1 to Tauri 2. Permissions are now defined in `src-tauri/capabilities/default.json`, dialog / opener / updater / process are plugins, and a Content Security Policy is enabled
- Upgraded the frontend to Vue 3.5, Vuetify 4, Vite 8, vue-i18n 11, vue-router 5 and TypeScript 6, and the Rust dependencies to their latest releases
- The wt_ext_cli page now requires wt_ext_cli v0.6.6 or newer
- `unpack_raw_blk` takes a single blk file and writes the result to a file chosen by the user
- Removed the QQ group QR code and the Bilibili follow link; bug reports and project updates now go through GitHub only
- Removed the WT Wiki (CN) quick link

### Fixed

- Commands no longer panic on unconfigured paths, unreadable folders, unsupported archives or non-UTF-8 process output
- `delete_folder` is restricted to the `UserSkins` and `UserSights` folders of the configured game directory

## [v0.1.1] - ????

### Fixed

- fix crashing on non-windows systems when auto-dectecting the game setting path

## [v0.1.0] - 2024-07-14

### Added

- Add English and Chinese language support! You can now switch between English and Chinese.
- Add new useful links to the main page

### Changed

- Refactor the code to support multiple languages
- Adjust some text to make it more readable

### Removed

- Hide the about page

### Fixed

## [v0.0.6] - 2024-07-01

### Added

- Added GUI support for [wt_ext_cli](https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli), and some bug fixes.
- Support update checking

### Changed

- Configuration file reading and writing has been refactored for faster reads
- **Breaking Change**: Renamed project name from `wt-helper-app` to `wt-toolkit`, this will cause the configuration file to be reset, please reconfigure the configuration file after the update

### Removed

- Remove useless configuration entries

### Fixed

- Upgraded versions of dependency libraries to improve security

[v0.2.0]: https://github.com/axiangcoding/WT-Toolkit/compare/v0.1.1...v0.2.0
[v0.1.1]: https://github.com/axiangcoding/WT-Toolkit/compare/v0.1.0...v0.1.1
[v0.1.0]: https://github.com/axiangcoding/WT-Toolkit/compare/v0.0.6...v0.1.0
[v0.0.6]: https://github.com/axiangcoding/WT-Toolkit/compare/v0.0.5...v0.0.6
