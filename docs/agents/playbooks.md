# Playbooks

Step-by-step checklists for the tasks that come up most often. The rules in
[AGENTS.md](../../AGENTS.md) apply to all of them.

## Add a Tauri command

1. **Pick the file** in `src-tauri/src/commands/` (`setting.rs`, `log.rs`,
   `os.rs`, `war_thunder.rs`, `wt_ext_cli.rs`) or add a new module and declare
   it in `main.rs`.
2. **Write the command**:
   ```rust
   #[tauri::command]
   pub fn do_something(path: String, state: tauri::State<WrappedState>) -> Result<Thing, RetCode> {
       let root = app_state::wt_root_path(&state)?;      // no unwrap
       // ... map every failure to a RetCode, log with log::{debug, warn, error}
   }
   ```
   - Sync commands run on the main thread; use `async` plus `tokio` for I/O that
     can block (an async command that borrows `State` must return a `Result`).
   - Arguments are snake_case in Rust; the frontend passes camelCase.
3. **Register it** in `tauri::generate_handler![...]` in `main.rs`.
4. **Error codes**: reuse an existing `RetCode` or add one (see below).
5. **Mirror the payload** in `src/schema.ts` and call
   `invoke<Thing>("do_something", { path })` from the frontend.
6. **Gate**: `yarn verify`. If the command touches the file system, add a unit
   test for the pure decision logic (path guards, parsing) next to the command.

## Add or change a `RetCode`

1. Add the variant to `src-tauri/src/ret_code.rs` with a value in the right
   range (see [architecture.md](architecture.md)).
2. Add `case <code>:` to `src/error_msg.ts`.
3. Add `error.<code>` to `src/locales/en_us.json` **and**
   `src/locales/zh_cn.json`.
4. `yarn verify`.

## Add a page

1. Create `src/pages/X.vue` with `<script setup lang="ts">`. Use `useI18n()`
   for every string and `useSnackbar()` for notifications.
2. Register the route in `src/router.ts` (lazy `import()`).
3. Add the navigation entry in `src/App.vue` (`homeList`, `wtTool` or
   `appInfo`).
4. Add all strings to both locale files under the same key path.
5. Gate: `yarn tsc && yarn lint`, then `yarn tauri dev` and look at the page in
   both languages.

## Add a wt_ext_cli command card

1. Confirm the contract against the real CLI: `wt_ext_cli <sub> --help`, or read
   `src/cli/<sub>.rs` upstream. Note which version introduced each flag.
2. Add a pure `build<Sub>Args(options)` function to `src/utils/wt_ext_cli.ts`
   and extend `src/utils/wt_ext_cli.test.ts`. Update
   `WT_EXT_CLI_MIN_VERSION` if the card needs a newer flag.
3. Create `src/components/wt_ext_cli_cmd_card/<Sub>.vue`: `useWtExtCli()` for
   `cmdOutput` / `loading` / `exec` / `cleanOutput`, `CmdCard` for the layout,
   `pickPath` / `pickSavePath` for paths, `notify` for errors.
4. Register the tab in `src/pages/WTExtCli.vue` and add the strings to both
   locales.
5. Gate: `yarn verify` and
   `WT_EXT_CLI_PATH=/path/to/wt_ext_cli yarn test` (contract test).

## Add or change a permission

1. Edit `src-tauri/capabilities/default.json`. Prefer the narrow permission
   (`dialog:allow-open`) over a set (`dialog:default`).
2. For `opener:allow-open-url`, extend the `allow` list instead of removing the
   scope.
3. Build **and run** the app: a missing permission only fails at runtime, with a
   message like `opener.open_url not allowed`. Watch the terminal for
   `capability` warnings.

## Change i18n text

- Both `en_us.json` and `zh_cn.json` must keep the same key structure. A key
  that exists in only one file silently falls back to English at runtime.
- Content must be the same in both languages: the locales translate, they do not
  add or remove items. Do not add anything that exists for only one language.
- Placeholder names are part of the contract: `t("key", { version })` needs
  `{version}` in both files.
- Run `yarn lint` (Prettier formats JSON) and check the page in both languages.

## Upgrade dependencies

Frontend:

1. Check the target versions (`npm view <pkg> version`) and read the upgrade
   guide for every major bump.
2. Edit `package.json`, then `yarn install` (never edit `yarn.lock` by hand).
3. `yarn verify`, then `yarn build`.
4. TypeScript stays on `6.x` until vue-tsc supports the TypeScript 7
   programmatic API ([vuejs/language-tools#5381](https://github.com/vuejs/language-tools/issues/5381)).

Rust:

1. Edit `src-tauri/Cargo.toml`, then `cargo update` (or `cargo update -p <crate>`
   for a single crate) from `src-tauri`.
2. `yarn rust:fmt && yarn rust:clippy && yarn rust:test`, then `yarn tauri build`.
3. Tauri plugins must be upgraded together with `tauri`; their npm packages
   (`@tauri-apps/plugin-*`) must match the Rust crate major.

## Release

1. Bump `version` in `src-tauri/tauri.conf.json` **and** `src-tauri/Cargo.toml`.
2. Add the release section to `CHANGELOG.md` (the release workflow reads it with
   `mindsers/changelog-reader-action`; the version must match the tag).
3. `yarn verify` and `yarn tauri build`.
4. Tag `vX.Y.Z` and push. The `Release` workflow builds all platforms, signs the
   updater artifacts with `TAURI_PRIVATE_KEY` and publishes a draft release with
   `latest.json`.
5. Publish the draft. Existing installations pick the update up on next start.

## Smoke-test checklist for UI changes

- App starts, the version chip shows the expected version.
- Language switch works and persists.
- Settings: paths can be picked, saved, reopened.
- Skins / sights: list, install from folder and from archive, delete.
- wt_ext_cli page: version chip, tabs, execute with `--help`, output panel.
- No CSP violations or capability errors in the terminal.
