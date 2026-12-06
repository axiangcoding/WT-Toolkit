# AGENTS.md

Instructions for AI coding agents (and humans) working in this repository. Read
this file completely before changing anything: it is the contract for how code
is written, checked and shipped here.

Deeper reference material lives in [`docs/agents/`](docs/agents/):

| Document                                       | Read it when                                                                                             |
| ---------------------------------------------- | -------------------------------------------------------------------------------------------------------- |
| [architecture.md](docs/agents/architecture.md) | You need to know how frontend, backend, permissions, config and the updater fit together                 |
| [playbooks.md](docs/agents/playbooks.md)       | You are adding a command, a page, a wt_ext_cli card, i18n text or a permission, or upgrading / releasing |
| [wt-ext-cli.md](docs/agents/wt-ext-cli.md)     | You touch anything related to the external `wt_ext_cli` unpacker                                         |

## 1. What this project is

WT-Toolkit is a desktop app for War Thunder players with two jobs:

1. Manage user skins (`UserSkins`) and user sights (`UserSights`) inside the game
   directory: list, install from a folder / zip / 7z, delete.
2. Provide a GUI for the external `wt_ext_cli` binary, the BLK / VROMF unpacker
   maintained by [Warthunder-Open-Source-Foundation](https://github.com/Warthunder-Open-Source-Foundation/wt_ext_cli).

Stack: **Tauri 2** (Rust 2021) backend, **Vue 3 + Vuetify 4 + TypeScript**
frontend, Vite 8, vue-i18n 11, vue-router 5, Vitest 5. The UI is bilingual
(`en_us`, `zh_cn`). Package manager: **Yarn 1 (classic)** through Corepack.

## 2. Commands

| Task                       | Command                                                 |
| -------------------------- | ------------------------------------------------------- |
| Install frontend deps      | `yarn install`                                          |
| Run the app in development | `yarn tauri dev`                                        |
| Type-check app and tests   | `yarn tsc`                                              |
| Prettier check / fix       | `yarn lint` / `yarn format`                             |
| Unit tests                 | `yarn test`                                             |
| Rust fmt / clippy / tests  | `yarn rust:fmt` / `yarn rust:clippy` / `yarn rust:test` |
| **All gates**              | `yarn verify`                                           |
| Production build           | `yarn tauri build`                                      |
| wt_ext_cli contract test   | `WT_EXT_CLI_PATH=/path/to/wt_ext_cli yarn test`         |

Prerequisites: Node >= 22.12 (Vite 8), Rust >= 1.94 (Tauri plugins), the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for the
platform, and Yarn 1 as pinned by the `packageManager` field.

## 3. Repository map

```
AGENTS.md                      this file
docs/agents/                   architecture, playbooks, wt_ext_cli contract
index.html                     Vite entry
vite.config.ts                 Vite + Vitest config (port 1420, "@" -> src)
package.json, yarn.lock        frontend dependencies and scripts
src/
  main.ts                      bootstrap (Vuetify blueprint, router, i18n)
  App.vue                      shell: app bar, drawer, global snackbar, update dialog
  router.ts                    routes (memory history)
  i18n.ts                      vue-i18n instance
  error_msg.ts                 RetCode number -> localized message
  schema.ts                    TypeScript mirrors of the Rust command payloads
  locales/*.json               every UI string; the two files must stay in sync
  pages/                       Home, WTSkins, WTSights, WTExtCli, Setting, About
  components/
    card/                      skin / sight / link / function cards
    dialog/                    confirm, bug report and update dialogs
    snackbar/                  CommonSnackbar (single instance in App.vue)
    wt_ext_cli_cmd_card/       one component per subcommand + shared CmdCard
  composables/                 useSnackbar, useUpdater, useWtExtCli
  utils/                       pure helpers: wt_ext_cli arguments, dialog, folder
src-tauri/
  Cargo.toml, Cargo.lock       Rust dependencies
  tauri.conf.json              Tauri v2 config (window, CSP, bundle, updater)
  capabilities/default.json    permissions granted to the main window
  src/
    main.rs                    builder, plugins, setup (logger, config, state)
    app_state.rs               read / write the managed configuration
    config.rs                  config.json load / save
    ret_code.rs                numeric error codes (part of the IPC contract)
    commands/                  one file per command group
    tools/fs.rs                copy folder, decompress zip / 7z
```

## 4. How the pieces fit (one-minute version)

- The webview never touches the file system directly. Every privileged
  operation is a `#[tauri::command]` in `src-tauri/src/commands/`, called from
  the frontend with `invoke`.
- Commands return `Result<T, RetCode>`. `RetCode` serializes to a number,
  `src/error_msg.ts` maps it to `error.<code>` in the locale files.
- Plugin APIs (`@tauri-apps/plugin-dialog`, `-opener`, `-updater`, `-process`)
  are gated by `src-tauri/capabilities/default.json`. A call without a matching
  permission fails at runtime.
- `wt_ext_cli` is an external executable selected by the user in Settings. Its
  arguments are produced by the pure functions in `src/utils/wt_ext_cli.ts`;
  the `exec_wt_ext_cli` command runs it and can redirect stdout to a file.
- Settings live in `<app config dir>/config.json`, logs in `<app log dir>/app.log`.
- On startup (production builds only) the updater checks GitHub Releases and
  shows `UpdateDialog`.

## 5. Rules that must never be broken

1. **Commands never panic.** No `unwrap`, `expect`, slice indexing or `?` on an
   `Option` for anything that depends on user input, the file system or the
   external process. Return a `RetCode`. A panic aborts the IPC call and leaves
   the UI stuck in its loading state.
2. **A new `RetCode` is a four-place change**: `ret_code.rs`, `error_msg.ts`,
   `src/locales/en_us.json` and `src/locales/zh_cn.json` (`error.<code>`).
3. **Every user-visible string goes through `t()`** and exists with the same key
   path in both locale files. No hard-coded UI text.
4. **Capabilities are least-privilege.** Add a permission only when a frontend
   call needs it, and keep `opener:allow-open-url` scoped to the URLs the app
   actually opens.
5. **IPC naming**: arguments are camelCase in TypeScript and snake_case in Rust;
   response shapes are mirrored in `src/schema.ts`. Update both sides together.
6. **File-system blast radius.** The app writes only to (a) its config and log
   directories, (b) paths the user picked in a native dialog, (c)
   `<wt_root>/UserSkins` and `<wt_root>/UserSights`. `delete_folder` refuses
   anything outside (c); do not weaken `is_deletable_user_content`.
7. **`wt_ext_cli` arguments come only from `src/utils/wt_ext_cli.ts`.** Before
   changing a flag, check the real CLI (`wt_ext_cli <sub> --help` or upstream
   `src/cli/*.rs`), update the unit tests and `WT_EXT_CLI_MIN_VERSION`, and run
   the contract test against a real binary. See [wt-ext-cli.md](docs/agents/wt-ext-cli.md).
8. **Dependencies.** Lockfiles are committed and only ever changed by the
   package manager (`yarn`, `cargo`). TypeScript is pinned to 6.x on purpose:
   vue-tsc needs the programmatic API that TypeScript 7 does not ship. Do not
   add a dependency when a few lines of code do the job.
9. **No secrets.** The updater public key in `tauri.conf.json` is public; the
   private key exists only as the `TAURI_PRIVATE_KEY` CI secret. Never put keys,
   tokens or machine-specific absolute paths into code, tests or docs.
10. **Keep diffs focused.** Do not reformat or "improve" code unrelated to the
    task, and do not change UI behaviour that was not requested.
11. **Content is language-neutral.** The two locales are translations of the same
    content. Never add an item that exists for only one language (region-specific
    links, QR codes, contact channels); feedback and project links go through
    GitHub.

## 6. Common tasks

Short recipes; the full checklists are in [playbooks.md](docs/agents/playbooks.md).

- **Add a Tauri command**: write it in the matching `commands/*.rs` file, return
  `Result<_, RetCode>`, register it in `main.rs`, add the TS type to
  `src/schema.ts`, call it with `invoke<...>("name", { camelCaseArgs })`.
- **Add a page**: create `src/pages/X.vue`, register the route in `router.ts`,
  add a nav entry in `App.vue`, add every string to both locales.
- **Add a wt_ext_cli card**: add a builder to `src/utils/wt_ext_cli.ts` with
  unit tests, create the component using `CmdCard` and `useWtExtCli`, register
  the tab in `WTExtCli.vue`, add the strings, run the contract test.
- **Change permissions**: edit `src-tauri/capabilities/default.json`, then build
  and run the app - a missing permission only shows up at runtime.
- **Upgrade dependencies**: see the playbook; never edit lockfiles by hand.
- **Release**: bump `version` in `tauri.conf.json` and `Cargo.toml`, update
  `CHANGELOG.md`, tag `vX.Y.Z`.

## 7. Definition of done

1. `yarn verify` passes: type-check (app + tests), Prettier, Vitest, `cargo fmt
--check`, `cargo clippy -- -D warnings`, `cargo test`.
2. UI change: `yarn tauri build` succeeds and the affected page was smoke-tested
   in both languages - or the final report says plainly that it was not.
3. wt_ext_cli argument change: the contract test was run against a real binary -
   or the final report says plainly that it was not.
4. Permission or CSP change: the app starts and the affected API works.
5. User-visible change: `CHANGELOG.md` has an entry under the unreleased version.
6. The final report lists what was verified, what was not, and every decision
   that was made on the user's behalf.

## 8. Gotchas

- `@click` on a Vuetify component that has no other attribute (for example
  `<v-icon @click="...">`) fails `yarn tsc`: the prop types are "weak". Add a
  prop such as `icon="mdi-..."` or use `<v-btn icon="mdi-...">` instead.
- Native attributes on components are limited to the allowlist in
  `tsconfig.json` (`vueCompilerOptions.htmlAttributes` / `dataAttributes`).
  Extend the list when a new one is needed.
- Vuetify 4 renames: `text-h5` -> `text-headline-small`, `<v-row dense>` ->
  `density="compact"`, `<v-row justify="end">` -> `class="justify-end"`. See the
  [Vuetify upgrade guide](https://vuetifyjs.com/en/getting-started/upgrade-guide/).
- `v-switch` models are `boolean | null`; `v-select` models must match the item
  union (`(typeof ITEMS)[number] | null`).
- Browser code has no Node types (`"types": []`). Only `*.test.ts` files, checked
  by `tsconfig.test.json`, may use Node APIs.
- The update check is skipped in development (`import.meta.env.DEV`). Updater
  artifacts require `bundle.createUpdaterArtifacts` (currently `"v1Compatible"`
  for users still on Tauri v1) and `TAURI_PRIVATE_KEY` in the environment.
- `unpack_raw_blk` must run with `--stdout`; its `--output_dir` mode is broken for
  the `BlkCompact` format. See [wt-ext-cli.md](docs/agents/wt-ext-cli.md).
- The Rust toolchain must be MSVC on Windows; the WebView2 SDK is downloaded
  during the first build.

## 9. When in doubt

- Read the upstream source (Tauri docs, wt_ext_cli `src/cli/*.rs`) instead of
  guessing an API.
- Prefer the smallest change that satisfies the request.
- If a gate fails, fix the cause; never loosen a gate to make it pass.
- Decide autonomously and document the decision, unless the choice is
  destructive or genuinely ambiguous.
