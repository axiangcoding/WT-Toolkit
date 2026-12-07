# Architecture

How the parts of WT-Toolkit fit together. Read [AGENTS.md](../../AGENTS.md)
first for the rules; this document explains the machinery behind them.

## 1. Process model

Tauri 2 runs a single native process (Rust) that hosts one webview. The Vue
frontend runs inside the webview and talks to the backend over Tauri's IPC
(`invoke`). Nothing in the frontend can touch the file system or spawn a
process unless the backend exposes a command for it or a capability grants a
plugin API.

```
┌─────────────────────────────── webview ───────────────────────────────┐
│  Vue 3 + Vuetify 4                                                   │
│  pages ─ components ─ composables ─ utils                            │
│      │ invoke()                        │ plugin JS APIs              │
└──────┼─────────────────────────────────┼────────────────────────────┘
       │ IPC (JSON)                      │ IPC, gated by capabilities
┌──────▼─────────────────────────────────▼────────────────────────────┐
│  Rust (src-tauri)                                                   │
│  commands/*  ─ app_state ─ config ─ ret_code ─ tools/fs             │
│  plugins: dialog, opener, process, updater                          │
│      │ std::fs / tokio::process                                     │
└──────┼──────────────────────────────────────────────────────────────┘
       ▼
  game directory (UserSkins, UserSights)      wt_ext_cli executable
```

## 2. Backend (`src-tauri/src`)

### Entry point: `main.rs`

- Registers the plugins: `tauri_plugin_dialog`, `tauri_plugin_opener`,
  `tauri_plugin_process`, `tauri_plugin_updater`.
- In `setup`: resolves the config and log directories with `app.path()`,
  initialises `simplelog` (console at debug, `app.log` at info), makes sure
  `config.json` exists and manages `WrappedState = Mutex<Option<MyState>>`.
- Lists every command in `invoke_handler`. **A command that is not listed here
  cannot be called from the frontend.**

### State and configuration

- `app_state.rs` is the only place that locks the state mutex:
  `read_config`, `write_config`, `wt_root_path`. A poisoned mutex or missing
  state becomes `RetCode::Error`; a blank `wt_root_path` becomes
  `RetCode::WtRootPathNotConfigured`. Commands never see the mutex.
- `config.rs` owns `AppConfig` (four optional strings) and `config.json` in
  `app.path().app_config_dir()`. `configured_path()` trims the value and treats
  `None` and `""` alike, because the default config stores empty strings.

### Error contract: `ret_code.rs`

`RetCode` is a `#[repr]`-like enum serialized as its numeric value. Ranges:
`1..` generic, `2` unsupported platform, `10000..` app settings, `20000..` game
content, `30000..` wt_ext_cli. The frontend turns the number into a localized
message (`src/error_msg.ts` → `error.<code>`).

### Commands

| Command                         | Arguments            | Returns           | Notes                                                              |
| ------------------------------- | -------------------- | ----------------- | ------------------------------------------------------------------ |
| `get_app_config`                | –                    | `AppConfig`       | Clone of the managed config                                        |
| `save_app_config`               | `config`             | `()`              | Writes the file, then the state                                    |
| `update_app_config`             | `key`, `value`       | `()`              | Only `language` is accepted                                        |
| `get_app_config_dir`            | –                    | `String`          | `app.path().app_config_dir()`                                      |
| `get_app_log_dir`               | –                    | `String`          | `app.path().app_log_dir()`                                         |
| `show_folder`                   | `path`               | `()`              | `explorer` / `xdg-open` / `open -R`                                |
| `delete_folder`                 | `path`               | `()`              | Canonicalizes and refuses anything outside the user content dirs   |
| `auto_detected_wt_root_path`    | –                    | `String`          | Fixed list of Steam library paths                                  |
| `auto_detected_wt_setting_path` | –                    | `String`          | Windows only (`%USERPROFILE%\Documents\My Games\WarThunder\Saves`) |
| `install_user_skin`             | `skinPath`           | `()`              | Folder or zip / 7z archive                                         |
| `install_user_sight`            | `sightPath`          | `()`              | Same, for `UserSights`                                             |
| `get_user_skins`                | –                    | `UserSkinInfo[]`  | Walks `UserSkins` (depth <= 10)                                    |
| `get_user_sights`               | –                    | `UserSightInfo[]` | Walks `UserSights` (depth <= 10)                                   |
| `exec_wt_ext_cli`               | `args`, `stdoutFile` | `CmdResult`       | Async; runs the external binary, optional stdout redirect          |

`install_user_*` and `get_user_*` share `install_user_content` and
`scan_user_content` in `war_thunder.rs`; skins and sights differ only in the
folder name and the error codes.

### Permissions: `capabilities/default.json`

Tauri 2 has no allowlist. Every plugin call from the webview needs a permission
in the capability that applies to the window (`windows: ["main"]`).

| Permission                               | Needed by                                          |
| ---------------------------------------- | -------------------------------------------------- |
| `core:default`                           | `invoke`, `listen`, `getVersion`                   |
| `dialog:allow-open`, `dialog:allow-save` | `pickPath`, `pickSavePath` (`src/utils/dialog.ts`) |
| `opener:allow-open-url` (scoped)         | `openUrl` for external links                       |
| `updater:default`                        | `check`, `downloadAndInstall`                      |
| `process:allow-restart`                  | `relaunch` after an update                         |

Application commands (the table above) are allowed by default; they need no
permission entry.

### Content Security Policy

`tauri.conf.json` sets `app.security.csp` for production and `devCsp` for the
Vite dev server (which additionally needs `ws://localhost:1420`). Inline styles
are allowed (`style-src 'unsafe-inline'`) because Vuetify renders style
attributes; scripts come from `'self'` only. If a CSP change breaks the UI, it
shows up as missing styles or a blank page - run the app, do not only build it.

## 3. Frontend (`src`)

### Bootstrap and shell

- `main.ts` creates Vuetify with the `md3` blueprint and the `system` theme, so
  the UI is light or dark following the operating system, then installs the
  router and i18n. Colours must therefore come from the theme (`surface`,
  `primary`, ...) and never be hard-coded.
- `App.vue` renders the app bar, the navigation drawer, the router view, the
  single global `CommonSnackbar`, `BugReportDialog` and `UpdateDialog`. It
  loads the saved language and starts the update check.

### State

There is no store library. Shared state is a module-level `ref` exposed by a
composable:

| Composable    | State                                                |
| ------------- | ---------------------------------------------------- |
| `useSnackbar` | The global snackbar; call `notify(message, color)`   |
| `useUpdater`  | Update metadata, progress, dialog visibility         |
| `useWtExtCli` | Per-card `cmdOutput` / `loading`, global CLI options |

Everything else is local `ref` / `reactive` state inside a page or component.

### Data flow conventions

- `invoke<T>(name, args)` returns the payload typed by `src/schema.ts`.
- Backend failures arrive as rejected promises whose value is the numeric
  `RetCode`; `get_error_msg(error)` turns it into text.
- Native dialogs go through `pickPath` / `pickSavePath` (`utils/dialog.ts`) so
  every caller handles cancellation the same way.
- `showInFolder(path)` (`utils/folder.ts`) returns an error message or `null`.
- User content pages listen to `tauri://drag-drop` (Tauri 2 name; v1 used
  `tauri://file-drop`) and unregister the listener in `onUnmounted`.

### wt_ext_cli page

`pages/WTExtCli.vue` detects the binary version on mount, warns when it is older
than `WT_EXT_CLI_MIN_VERSION`, hosts the global options panel (`--log_level`,
`--log_path`) and one tab per subcommand. Each card in
`components/wt_ext_cli_cmd_card/` collects arguments, builds them with a pure
function from `utils/wt_ext_cli.ts` and renders the shared `CmdCard` /
`CmdResultPanel`. See [wt-ext-cli.md](wt-ext-cli.md).

## 4. Updater

- Configured under `plugins.updater` in `tauri.conf.json` (public key and the
  `latest.json` endpoint on GitHub Releases).
- `bundle.createUpdaterArtifacts` is `"v1Compatible"` because Tauri 2 creates no
  updater artifacts by default. The v1-compatible format lets installations
  still on Tauri v1 (v0.1.x) update to this release. Switch it to `true` once
  every user is on the v2 updater; the setting is removed in Tauri v3.
- `useUpdater().checkForUpdate()` runs on startup in production builds only. A
  failed check is logged and ignored.
- `UpdateDialog` shows the version and release notes; installing downloads,
  installs and then calls `relaunch()` (Windows exits on its own during
  installation).
- `tauri build` produces signed artifacts and `latest.json` only when
  `TAURI_PRIVATE_KEY` (and `TAURI_KEY_PASSWORD`, if any) are set.

## 5. Build and packaging

- `yarn tauri build` runs `yarn build` (type-check + Vite) and then the Rust
  release build with `tauri/custom-protocol`, followed by the bundler (NSIS and
  WiX on Windows, DMG on macOS, AppImage / deb on Linux).
- Windows installers offer English and Simplified Chinese
  (`bundle.windows.nsis.languages`, `bundle.windows.wix.language`).
- `src-tauri/gen/schemas` is generated by `tauri-build` and git-ignored.
