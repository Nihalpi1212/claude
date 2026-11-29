# Pigment and PhotoCraft

Pigment is a free, open-source image editor based on
[PhotoCraft](https://github.com/storytold/photocraft) by the ArtCraft team and the PhotoCraft
contributors (MIT OR Apache-2.0). This page says what Pigment changed, which upstream revision it
is built on, and how to bring in a later upstream revision without losing the rebrand.

- **Upstream revision:** `057297bb0b0872244ac0910e640db8d87e46572f` (PhotoCraft's `main` on
  19 November 2026), PhotoCraft workspace version 0.23.1. Pigment 0.5.0 was built on `abb30df`
  ([below](#upstream-after-the-import)). The current revision is always in [`UPSTREAM-REVISION`](../UPSTREAM-REVISION); the version
  Pigment names in `--version` and About is `UPSTREAM_VERSION` in
  [`crates/format/src/brand.rs`](../crates/format/src/brand.rs), followed by `UPSTREAM_REVISION`, the
  first 7 characters of `UPSTREAM-REVISION` (upstream's version moves slowly while its tree moves fast;
  a test checks the two agree).
- **Pigment's version:** 0.5.0 (`[workspace.package] version` in `Cargo.toml`). It follows the
  JavaScript Pigment 0.1 to 0.4 (an Electron app, released up to `pigment-v0.4.0`), which this
  version replaces. `pigment --version`, `pigment-cli --version` and Help › About print
  `Pigment 0.5.0 (based on PhotoCraft 0.23.1+057297b)`.
- **Pigment's repository:** <https://github.com/Nihalpi1212/claude> (the app lives in `pigment/`).
  Issues: <https://github.com/Nihalpi1212/claude/issues>. Releases: tags `pigment-vX.Y.Z`, assets
  `pigment-*`, at <https://github.com/Nihalpi1212/claude/releases>.

## Upstream after the import

Pigment 0.5.0 was built on upstream `abb30df` (15 November 2026). PhotoCraft kept moving fast: by
19 November its `main` was at `057297b`, 1,856 files changed (about 132,000 lines added and 282,000
removed), most of it the interface rebuilt on the craft framework (`craft::ui`, `craft::menu`,
`craft::automation`, `craft::settings`, `craft::update`, `craft::theme_store`) from craft-libs
`18ffc07`. Pigment merged `057297b` after the 0.5.0 release, before the 0.6 work (the packages
listed on the [parity page](parity/README.md#the-06-packages)), following
[Merging a later upstream revision](#merging-a-later-upstream-revision): one commit with upstream's
change alone, then one per area that put Pigment's hooks back on the new code. The hook tables on
this page name the places they have now.

**After `057297b`.** Upstream kept moving while Pigment ported the JavaScript Pigment's features for
0.6: on 29 November PhotoCraft's `main` was at `cf0753a` (17,282 commits), with 2,113 files changed
since `057297b` (+149,877 and −34,200 lines). None of it is in Pigment 0.6.0, which is built on
`057297b` as `UPSTREAM-REVISION` says; it was not merged for the release, so that the 0.6 ports
could be finished, hunted for bugs and reviewed on one base. As after 0.5.0, the merge is planned as
its own step after the release, following
[Merging a later upstream revision](#merging-a-later-upstream-revision); the hook tables on this
page are the list of places to put back.

What the framework changed for Pigment's promises, and what Pigment does about it:

- **Updates.** Help › Check for Updates and its result window are craft-update's `Updater`
  (`crates/ui-egui/src/updates_ui.rs`); Pigment's `check` opens the releases page instead of
  `Updater::check_now`, and nothing calls `Updater::check_at_start` (the once-per-launch check) or
  `craft::update::self_update::finish` (`--finish-update`). Upstream's `apps/photocraft/src/updates.rs`
  and `crates/engine/src/cmd/updates_cmds.rs` are gone; the releases link lives in
  `crates/engine/src/build_info.rs` (`RELEASES`).
- **Agents.** The connection file, token, probe and the ArtCraft Launcher's switch moved into
  `craft::automation::agents`; Pigment's gate stays `crates/automation/src/agent_link.rs` (below),
  the app builds `AgentSwitch::fixed(false, false)` instead of upstream's `AgentSwitch::watch`
  (which polls the launcher's files), and Preferences › AI Integrations is Pigment's switch above
  the framework's `AgentsPage` drawn with `mcp_flag(true)` in Pigment's words
  ([below](#ai-agents-and-mcp)).
- **Settings.** Preferences are saved in `config.toml` (`craft::settings::SettingsStore`); a
  `preferences.json` of Pigment 0.5.0 is read once while no `config.toml` exists, with its
  `connectAgents`, `controlPort` and agent folders, and never written again.
- **Themes.** The framework keeps themes in the folder the Craft apps share
  (`ArtCraft/themes`, or `$CRAFT_SUITE_DIR`); Pigment opens its own, `Themes` in its settings
  folder (`SuiteDir::at`, `crates/ui-egui/src/app/framework.rs::open_suite`,
  `app/prefs.rs::THEME_FOLDER`).
- **Words that live in craft-libs.** The framework's agents page named the ArtCraft Launcher in
  `agents.intro` and `agents.off`; Pigment overrides those two rows
  (`prefs/prefs_ui/agents.rs::pigment_words`). The rest of the framework's words come from the same
  craft-i18n catalogs `build.rs` rebrands, and its host name is "Pigment"
  (`app/framework.rs`, `AppInfo`), so "When Pigment is closed", "About Pigment" and the alerts'
  titles name Pigment.
- **The version line** names the upstream revision too:
  `Pigment 0.5.0 (based on PhotoCraft 0.23.1+057297b)`, since upstream's version 0.23.1 now names
  two very different trees.

The [parity page](parity/README.md) measures Pigment 0.6.0: the audit of `abb30df` for the entries
the 0.6 ports did not touch (checked again by sample on `057297b`), and the ports' entries checked
against their code. PhotoCraft's own documents in `docs/` and `book/` came with the merge and
describe `057297b` without Pigment's additions.

Decisions on upstream's new product-name strings (the rebrand script wrote all of them; these are
the ones that needed a choice):

| String | Where | Decision |
|---|---|---|
| "PhotoCraft Basics", the new default actions set | `crates/engine/src/cmd/actions_edit_cmds/library_commands.rs` (`BASICS_SET`) | "Default Actions", Photoshop's and the JavaScript Pigment's name, with Photoshop's actions ([below](#default-actions-and-insert-conditional)); it was "Pigment Basics" until U2. To go back, set `BASICS_SET` to `"Pigment Basics"` (the rebrand script maps upstream's "PhotoCraft Basics" there) |
| A CUBE LUT's creator line, `write_cube_export("PhotoCraft", …)` | `crates/engine/src/cmd/file_cmds/export.rs` | "Pigment", as 0.5.0 wrote |
| "PhotoCraft Manages Colors" (print dialog) | `crates/ui-egui/src/dialogs/file_ui/print.rs` | "Pigment Manages Colors"; the stored id `photocraftManages` stays |
| "{n} steps have no PhotoCraft equivalent yet" (Actions panel, `.atn` import) | `crates/ui-egui/src/panels/actions/files.rs`, `crates/engine/src/cmd/atn_cmds.rs` | "Pigment" |
| The open and save type "PhotoCraft" with `pcraft` | `crates/ui-egui/src/file_dialog/filters.rs` (moved there from the app's `services.rs`) | "Pigment" with `pigment` first, then `pcraft` |
| The framework's host name, viewport title, `os_window::APP_ID`, the screen picker's owner | `app/framework.rs`, `apps/photocraft/src/main.rs`, `os_window.rs` | Pigment's name and id; the host id stays `photocraft` (an internal key) |
| Raw warnings "… not applied by PhotoCraft" | `crates/raw/src/shared.rs` | "Pigment" |
| "Save Full-Size Composite in .pcraft Files" (upstream moved the label into a table) | `prefs/prefs_ui/fields.rs` (`label_override`) | ".pigment", as 0.5.0 said and as the rebranded catalogs translate it |
| craft-update's `App::website()` (getartcraft.com) and suite apps | craft-libs | not called by Pigment |
| The built-in theme name "ArtCraft" (`craft.artcraft`), shown as a theme chip's tooltip and accessible name in Preferences › Interface | craft-libs (`craft-theme`, the theme store's `AppearancePage`) | left: craft-libs offers no override; Pigment's menus call it "Pro (Medium Gray)" ([below](#classification-of-the-remaining-upstream-names)) |

Labels of Pigment's own features (Generative Fill…, Generative Expand, …) are 0.5.0's. Upstream's
AGENTS.md rule 10 ("Our features use our own names") arrived with this revision; whether it applies
to them is a question for the project's owner, and ids never change either way.

Everything in PhotoCraft's docs (`docs/*.md` other than this page, the release notes and
`docs/parity/`, `book/`) describes PhotoCraft as it was at the upstream revision; read "PhotoCraft"
there as "Pigment" unless it names the upstream project. The user guide (`docs/user/`) is the
exception: it is rewritten for Pigment ([below](#the-user-guide)).

[`AGENTS.md`](../AGENTS.md) is PhotoCraft's agent guide: its engineering rules (Rust only, no panics or `unsafe` in shipped code, hostile input, clean room,
asset and licence policy) apply to Pigment; its process rules (pull requests, issues, contributor
credits, the suite's naming) are PhotoCraft's own.

## What Pigment changed: the rebrand

The rebrand keeps every crate, package and module name (`photocraft-*`, `photocraft_*`,
`PhotocraftApp`), the native format's content, id and markers, command ids and environment variables
(`PHOTOCRAFT_*`), so upstream changes still apply. What a user sees is Pigment's.

### Renamed

| What | PhotoCraft | Pigment |
|---|---|---|
| Product name in the interface, messages, logs, CLI help, MCP, the web build's page | PhotoCraft | Pigment |
| Desktop binary (`[[bin]]` of package `photocraft`) | `photocraft` | `pigment` |
| CLI binary (`[[bin]]` of package `photocraft-cli`) | `photocraft-cli` | `pigment-cli` |
| Version | 0.23.1 | 0.5.0, shown as `Pigment 0.5.0 (based on PhotoCraft 0.23.1+057297b)` |
| Application id (Wayland/X11 app id, desktop entry, AppStream, MIME icon, macOS bundle id, Flatpak id) | `ai.storyteller.photocraft` | `io.github.nihalpi1212.pigment` |
| Packaging files | `packaging/linux/ai.storyteller.photocraft.*`, `packaging/linux/flatpak/ai.storyteller.photocraft*.yml`, `packaging/windows/photocraft.wxs`, `photocraft.en-us.wxl` | `…/io.github.nihalpi1212.pigment.*`, `packaging/windows/pigment.wxs`, `pigment.en-us.wxl` |
| Windows installer | UpgradeCode `D9660F32-…`, component GUID `A6DE41B7-…`, `Program Files\ArtCraft\PhotoCraft`, `Software\PhotoCraft`, ProgIds `Photocraft.*`, publisher Learning Machines LLC | new UpgradeCode `E3B35B0C-7545-464E-928A-546E924AC29F` and component GUID `267EC2F2-849F-4160-8162-83687268DDAB`, `Program Files\Pigment` (`Programs\Pigment` per user), `Software\Pigment`, ProgIds `Pigment.*`, `pigment.exe`, `pigment-cli.exe`, publisher "Pigment contributors" |
| Windows AppUserModelID | none set by PhotoCraft (Windows derives it from the exe) | none, so it follows `pigment.exe` |
| Release asset names | `photocraft-<ver>-…`, `photocraft-cli-<ver>-…` | `pigment-<ver>-…`, `pigment-cli-<ver>-…` |
| macOS app | `PhotoCraft.app` | `Pigment.app` (executable `Pigment`, volume `Pigment`; the CLI's signing identifier `io.github.nihalpi1212.pigment-cli`) |
| FreeBSD and Linux trees | `bin/photocraft`, `share/doc/photocraft`, `photocraft-<ver>-freebsd-<arch>.tar.gz` | `bin/pigment`, `share/doc/pigment`, `pigment-<ver>-freebsd-<arch>.tar.gz`; deb/rpm package `pigment` |
| Settings, logs, Data Recovery, presets folder | `Photocraft` (`~/.config/photocraft`, `%APPDATA%\Photocraft`, `~/Library/Application Support/Photocraft`; recovery in `%LOCALAPPDATA%\Photocraft` and `$XDG_STATE_HOME/photocraft`) | `Pigment` (`~/.config/pigment`, `%APPDATA%\Pigment`, `~/Library/Application Support/Pigment`; `%LOCALAPPDATA%\Pigment`, `$XDG_STATE_HOME/pigment`); nothing is read from PhotoCraft's or ArtCraft's folders |
| Brush and preset library in the settings folder | `Presets` | `Preset Library` (see [the clash check](#the-settings-folder-and-pigment-0104)) |
| Themes (Preferences › Interface, the theme editor) | the folder the Craft apps share: `~/.config/ArtCraft/themes`, `%LOCALAPPDATA%\ArtCraft\themes`, `~/Library/Application Support/ArtCraft/themes`, or `$CRAFT_SUITE_DIR` | `Themes` in Pigment's settings folder (`SuiteDir::at`); `CRAFT_SUITE_DIR` is not read |
| Portable mode | `portable.txt` beside the exe, `PhotoCraftData` | `portable.txt`, `PigmentData` |
| Log file | `logs/photocraft.log` (`photocraft.1.log` …), lock `photocraft.lock` | `logs/pigment.log` (`pigment.1.log` …), lock `pigment.lock` |
| Native file extension | `.pcraft` | `.pigment` (MIME `application/x-pigment`, "Pigment Image"; macOS type `io.github.nihalpi1212.pigment.document`); `.pcraft` still opens and can still be saved |
| Pigment 0.1–0.4 documents | — | a `.pigment` ZIP with `document.json` and `layers/<id>.png` is recognised by content and converted ([below](#documents-from-pigment-0104)) |
| Shortcut set and actions | "PhotoCraft Defaults", "PhotoCraft Actions", "PhotoCraft Basics" | "Pigment Defaults", "Pigment Actions", "Default Actions" (Photoshop's set name; see the row above) |
| MCP server | `serverInfo.name` `photocraft` | `pigment` (title and instructions say Pigment) |
| Agent consent | the ArtCraft Launcher's switch, behind the suite's `AI-MCP` flag | Pigment's own preference ([below](#ai-agents-and-mcp)) |
| Windows version resources | ProductName PhotoCraft, CompanyName Learning Machines LLC | ProductName Pigment, CompanyName "Pigment contributors", copyright naming both |
| App icon | the engraved nine-tailed fox on blue | Pigment's palette-and-brush icon (the JavaScript app's `build/icon.svg`, [`assets/app-icon/`](../assets/app-icon/README.md)): hicolor PNGs, `.ico`, `.icns`, the runtime icons, the brand mark, the MSI art (drawn from it by `package.ps1`) |
| Help menu, About, start screen links | ArtCraft Discord, getartcraft.com, `storytold/photocraft` | Report an Issue, Pigment on GitHub, Pigment Releases, PhotoCraft (upstream project) |
| About (the framework's, `crates/ui-egui/src/dialogs/credits.rs::about_info`) | "Part of ArtCraft", Discord button | no community button; `Pigment 0.5.0 (based on PhotoCraft 0.23.1+057297b)`, "Pigment is based on PhotoCraft by the ArtCraft team and the PhotoCraft contributors (MIT OR Apache-2.0)", with the upstream contributors list kept |
| Interface translations | craft-i18n's `photocraft.tsv` and `common.tsv`, embedded raw | the same catalogs, rebranded by `crates/ui-egui/build.rs` as it embeds them |
| README, NOTICE, ATTRIBUTION.md | PhotoCraft's | Pigment's README; NOTICE and ATTRIBUTION.md keep upstream's text with Pigment's lines added |
| `docs/brand/` (ArtCraft's name, wordmark and logos) | shipped, under a trademark licence that tells forks to remove them | removed |

The command ids behind the links stay PhotoCraft's: `help.reportIssue` opens Pigment's issue
tracker, `help.github` Pigment's repository, `help.website` Pigment's releases and
`help.artcraftWebsite` the upstream project (`crates/engine/src/shell_commands.rs`,
`crates/ui-egui/src/links.rs`). `help.discord` is gone: PhotoCraft had five link commands and
Pigment has four links, and a second "Report an Issue" entry would only duplicate one.

### Documents from Pigment 0.1–0.4

Pigment 0.5 saves PhotoCraft's native format unchanged (craft-pcraft-format's `manifest.json`, tiles
and markers) under the `.pigment` extension, so `.pigment` and `.pcraft` files are the same format
and PhotoCraft opens Pigment's files once renamed. A `.pigment` file from the JavaScript app is a
ZIP with `document.json` and `layers/<id>.png` and no `manifest.json`.
`photocraft_format::brand::is_legacy_pigment` recognises one by its content, whatever it is called,
and every open path (File › Open and Open As, Place, Open Recent, the CLI, MCP, scripts) reaches
`crates/io/src/legacy_pigment/` before any other importer. Its `import` converts the document
("Opening documents from Pigment 0.1–0.4" below says what). One that cannot be read at all fails
with `IoError::LegacyPigment`, whose message is "This Pigment 0.4 file is damaged: " and the reason.
The opened document keeps its file (`ImportResult::source_read_only` is false) and carries an
import report (`Metadata::import_conversion`, source format `pigment-0.1-0.4`) that says where it
came from and lists what was approximated or left out. In the interface, the first File › Save over
a file that is still a Pigment 0.1–0.4 document asks "Save in the new Pigment format? Pigment 0.4
will no longer be able to open this file." (Save / Save As… / Cancel, with "Don't show again",
which the framework's prompt keeps only with Save; `crates/ui-egui/src/dialogs/legacy_save_prompt.rs`,
a framework `StandardPrompt`). The engine's `file.save` (scripts, agents,
the CLI) and a Save step of an action being played write without asking.

### The settings folder and Pigment 0.1–0.4

Electron names the JavaScript app's userData folder after its product name, `Pigment`: on Windows
`%APPDATA%\Pigment` and on macOS `~/Library/Application Support/Pigment`, the folders Pigment 0.5
uses for its settings (on Linux Electron uses `~/.config/Pigment`, Pigment 0.5 `~/.config/pigment`,
two folders on case-sensitive file systems). What each writes there:

| Pigment 0.1–0.4 (`src/main/*.js` and Electron itself) | Pigment 0.5 (PhotoCraft's files) |
|---|---|
| `settings.json`, `recent.json`, `ai-credentials.json`, `presets/` (`<kind>.json` and `<kind>/<name>`) | `config.toml` (the preferences since the `057297b` merge; `config.toml.bak`, the last copy that parsed, and `config.broken-<time>.toml` for a damaged one set aside), `preferences.json` (Pigment 0.5.0's preferences: read once into `config.toml`, never written again), `Themes/` (`selection.json`, `selection.lock`, `library/<theme>.json`), `ai.json` and, on Linux, `ai-keys.json` (generative AI, Pigment's own), `ui.ron`, `gpu-compositor.json`, `gpu-starting.json`, `instance.lock`, `instance.json`, `agent-connection.json`, `agent-control.token`, `recovery-migration.lock`, `logs/` (`pigment.log`, `pigment.lock`, `rotate.lock`), `Recovery/` (macOS; Windows keeps it in `%LOCALAPPDATA%\Pigment`), `Presets` → `Preset Library/` (`index.json`, `actions.json`, `patterns.json` and tip bitmaps) |
| Electron and Chromium: `Preferences`, `Local State`, `Cache/`, `Code Cache/`, `GPUCache/`, `DawnGraphiteCache/`, `DawnWebGPUCache/`, `Local Storage/`, `Session Storage/`, `IndexedDB/`, `blob_storage/`, `Shared Dictionary/`, `SharedStorage`, `Network Persistent State`, `TransportSecurity`, `Trust Tokens`, `Cookies`, `Crashpad/` | — |

One name clashed: PhotoCraft's `Presets` folder and the JavaScript app's `presets` are the same
folder on the case-insensitive file systems Windows and macOS use by default, and both write
`<name>.json` files there with different contents. Pigment 0.5 names its folder `Preset Library`
(`PRESETS_DIR` in `apps/photocraft/src/services.rs`). Nothing else shares a name: Chromium's
`Preferences` has no extension, PhotoCraft's `preferences.json` has one, and Electron writes no
`logs`, `Recovery` or `ui.ron`. `com.pigmentapp.app` and `io.github.nihalpi1212.pigment` are
different application ids, and Pigment 0.5 reads none of the JavaScript app's files.

The `057297b` merge added `config.toml` (and its `.bak` and `.broken-…` copies) and `Themes/`:
neither name is one the JavaScript app or Electron writes. The framework's settings library can
also keep presets in `presets/<kind>/` and named settings profiles in `profiles/` beside
`config.toml` (`craft::settings::PresetFolder::new`, `Profiles`); Pigment calls neither at this
revision. `presets/` is the JavaScript app's folder: if a later merge starts using
`PresetFolder::new(config_dir, …)`, give it another folder (or `PresetFolder::in_settings`), as
`Preset Library` does for PhotoCraft's own presets.

**Install locations do clash.** The JavaScript app's installers used the same places Pigment 0.5's
use by default, so installing 0.5 there replaces 0.4 instead of installing beside it:

- Windows: electron-builder's assisted NSIS installer put Pigment 0.4 in
  `%LOCALAPPDATA%\Programs\Pigment` (for one user) or `C:\Program Files\Pigment` (for everyone),
  the folders the MSI picks for "Only for me" and "Everyone". The MSI then writes `pigment.exe` over
  0.4's `Pigment.exe` (Windows names ignore case), and 0.4's uninstaller later deletes the whole
  folder, Pigment 0.5's files included. Both also add a Start menu shortcut named `Pigment`.
- macOS: both DMGs hold `Pigment.app`; dragging 0.5 to Applications replaces 0.4.
- Linux: the AppImages have different file names and can be kept side by side.

The README, the install page of the user guide and the 0.5.0 release notes tell Windows users to
uninstall 0.4 before installing 0.5, or to install 0.5 in another folder to keep both (the MSI's
folder page, or another folder on macOS). Pigment 0.5 opens 0.4's `.pigment` documents, so nothing
needs exporting first. Changing the default install folder or the app bundle name is left as a decision
for a later release.

Edit › Presets › Migrate Presets reads the JavaScript app's `presets/` folder and `settings.json`
(read only: nothing there is written, moved or deleted); see "Migrate Presets from Pigment 0.4" below.

There are no separate fonts, plug-ins, scripts or templates folders: PhotoCraft reads system fonts,
loads plug-ins and scripts from where the user opens them, and keeps templates in its presets.

### AI agents and MCP

PhotoCraft lets agents use the open window only behind the suite's `AI-MCP` feature flag
(`ArtCraft/flags.toml` or `CRAFT_FLAGS`, read by `craft::automation::agents::mcp_flag`) and the
ArtCraft Launcher's switch (the launcher's app list, read by `agents::launcher_allows("photocraft")`
and watched by `AgentSwitch::watch`). Pigment reads neither: `agent_link::mcp_flag()` and
`agent_link::launcher_allows_agents()` in `crates/automation/src/agent_link.rs` are always false,
`agents_allowed_now` is the framework's rule with those two answers (so Pigment's switch alone), the
app builds `AgentSwitch::fixed(false, false)` (`apps/photocraft/src/main.rs`) and never starts the
watch, and the gate is Pigment's own preference, **Preferences › AI Integrations › Let AI apps use
this window** (`connectAgents`, also turned on by a Control Port saved in older preferences).
Allow Agent Control off still refuses agents. The connection file and token
(`agent-connection.json`, `agent-control.token` in the settings folder) are the framework's
(`craft::automation::agents`), written only while the switch is on; their `app` field reads the
version line.

The page (`crates/ui-egui/src/prefs/prefs_ui/agents.rs::page`, drawn from `custom_rows.rs`) is
Pigment's switch, then the framework's `AgentsPage` drawn with `mcp_flag(true)`, so that its two
agent folders and **When Pigment is closed** show, with its words `agents.intro` and `agents.off`
replaced by Pigment's (`pigment_words`: they named the ArtCraft Launcher), then generative AI's rows:
**AI Accounts…** and **Allow agents to run AI commands** (`ai_ui::preferences_rows`). Only the
person's click changes that permission, as in AI Accounts. `sync_agent_link` lets agents in on
`connect_agents` alone and never consults the app's `AgentSwitch`.

**Default: off.** That is what PhotoCraft gives a user without the launcher (no app list counts as
no), and it keeps the command line and the MCP server usable as upstream intends: `pigment-cli mcp`
serves a headless session with the folders given to it, exactly as before; with the switch on it
uses the open window and, while the app is closed, does what **When Pigment is closed** says
(start it, a headless session, or an error). `pigment --control` and `pigment-cli mcp --bridge` work
as before, whatever the switch. `pigment-cli` always calls its MCP server `pigment`
(`agent_link::SERVER_NAME`, read by `server/conventions.rs`).
Upstream's `pigment-cli mcp` asks `craft::automation::agents::mcp_flag()` before it reaches the open
window (and links `craft` for that alone); Pigment's asks only `--headless`
(`apps/photocraft-cli/src/automation.rs`) and its `Cargo.toml` has no `craft` dependency.

### Updates and the network

Pigment never downloads or installs anything and makes no network request on its own:

- **Check for Updates** (`help.checkForUpdates`) opens the releases page in the browser
  (`updates_ui::check` in `crates/ui-egui/src/updates_ui.rs`, through `links::open`); it is always
  enabled (`menus/state.rs`), and fetches nothing. The release window's Check Now and Check Again
  call the same `check`.
- The once-per-launch check is gone: upstream's checker is craft-update's `Updater`, kept in
  `updates_ui.rs` for its result window, and nothing calls `Updater::check_now` or
  `Updater::check_at_start`; `updates_ui::tick` only reads the last update's record, a local file
  that only craft-update's own installer writes, so Pigment never finds one
  (`self-update-done.txt` and `logs/self-update-error.txt` in craft-update's `Paths::for_app`:
  `pigment` in the per-user data folder, `Pigment` on macOS and Windows).
  **Automatically Check for Updates** is hidden from Preferences
  (`prefs::HIDDEN_UNTIL_IMPLEMENTED`; the setting still loads and saves). The release window is
  pointed at Pigment's repository and ids (`UPDATE_APP` in `crates/ui-egui/src/lib.rs`). The
  Windows update helper (`--finish-update`, `craft::update::self_update::finish`) is not wired into
  `apps/photocraft/src/main.rs`, and the app's `craft-update` dependency is kept only so that
  `Cargo.toml` and `Cargo.lock` stay upstream's.
- The AppImage carries no update information and no `.zsync`; the Flatpaks lost
  `--talk-name=org.freedesktop.Flatpak` and the ArtCraft Launcher folder
  (`--filesystem=xdg-data/ArtCraft/versions:ro`). The network stays for printing to a CUPS server and
  the `--control` server.

#### Outgoing endpoints

Every place in the shipped code that can reach another machine, and what Pigment does with it:

| Endpoint | Where | In PhotoCraft | In Pigment |
|---|---|---|---|
| GitHub releases API (`api.github.com/repos/storytold/photocraft/releases`) and release downloads | craft-update's `Updater` (`check_now`, `check_at_start`) in `crates/ui-egui/src/updates_ui.rs` | checked once per launch and from Help › Check for Updates; the installer downloads and runs updates | not called: the menu and the release window open <https://github.com/Nihalpi1212/claude/releases> |
| Windows self-update helper (`--finish-update`) | `craft::update::self_update::finish`, called from upstream's `main.rs` | finishes a downloaded update | not wired in |
| ArtCraft Launcher app list and suite flags | `craft::automation::agents::{launcher_allows, mcp_flag}` and `AgentSwitch::watch`, which polls them (local files under the launcher's data folder, `ArtCraft/flags.toml`, `CRAFT_FLAGS`) | decides whether agents may use the window | never read; `AgentSwitch::fixed(false, false)` |
| Font downloads: Google Fonts and Noto families, the craft-i18n language packs (`cdn.jsdelivr.net`, `raw.githubusercontent.com`, `notofonts.github.io`, `github.com/storytold/craft-i18n/releases`) | `craft-font-store`, linked through `craft-font-manager` | linked; PhotoCraft calls no install path at `057297b`, and the store downloads only after the person turns it on (`enable_network`, refused for agents) | not called (no installer is built, nothing turns downloads on); the font catalog only reads the suite's installed fonts, `~/.local/share/craft-fonts` (`Craft Fonts` on macOS and Windows, or `$CRAFT_FONT_STORE`) |
| Release pages in error messages and the release window | `crates/engine/src/build_info.rs` (`RELEASES`), `crates/engine/src/error.rs` | `storytold/photocraft/releases` | Pigment's releases; opened only when the user clicks |
| Help, About and start-screen links; contributor profiles (`github.com/<login>`) in About › Contributors; Learn (`pigment/docs/user` on GitHub) | `crates/ui-egui/src/links.rs`, `dialogs/credits.rs`, `canvas/start_screen.rs` | Discord, getartcraft.com, `storytold/photocraft` | Pigment's issues, repository and releases, and the upstream project; opened in the browser only when clicked |
| Printing (IPP to a printer or CUPS server, `lp`/`lpstat`, Avahi) | `crates/ipp`, the print commands | when the user prints | unchanged |
| Control server, MCP bridge, single-instance hand-off, agent connection | `craft::automation::{server, agents}` (built in `apps/photocraft/src/main.rs`), `crates/automation/src/{bridge,live,agent_link}.rs`, `apps/photocraft/src/single_instance.rs` | loopback (`127.0.0.1`) only | unchanged, loopback only |
| Web build: its own WebAssembly parts and served fonts | `apps/photocraft-web-boot`, `crates/text` (`fonts/manifest.txt`) | same origin as the page | unchanged (the web build is not part of Pigment's releases) |
| Telemetry, crash reports, model downloads | — | none: crash and start-up reports are local files and dialogs, fonts are system, embedded or already installed in the suite's font store, the face-detection weights are bundled | none |
| Packaging and developer tooling: appimagetool and its runtime, nfpm, cargo-fuzz, corpora (`cargo xtask corpus`) | `packaging/`, `xtask/` | pinned, SHA-256 checked downloads | unchanged; never part of the app |

### Not renamed (internal identifiers, kept for upstream merges)

- Crate and package names, Rust paths and types (`photocraft_engine`, `PhotocraftApp`), the source
  folders `apps/photocraft*`, the web build's binary `photocraft-web`, its DOM ids, script names and
  browser storage keys (`photocraft.preferences`, `photocraft.presets`), and the WiX element ids
  (`PhotocraftExe`, `PhotocraftFiles`, …).
- The native format: craft-pcraft-format's `EXTENSION` (`pcraft`), its manifest and markers, the
  format id `pcraft` in the command API (`document.save {format: "pcraft"}`, `file.package`), MCP
  resource URIs (`photocraft://document`, `photocraft://commands`), the MIME type
  `application/x-photocraft` and the macOS type `ai.storyteller.photocraft.document` for `.pcraft`.
- Markers other files carry and PhotoCraft reads back: the XMP toolkit `PhotoCraft` that Camera Raw
  sidecars carry (`is_photocraft_xmp`), the built-in profile descriptions (`Dot Gain 20%-compatible
  (gamma 1.732, PhotoCraft)`, `PhotoCraft Coated CMYK`), the hidden font-face aliases
  (`.PhotoCraft-face-…`), the case-sensitivity probe file.
- Environment variables (`PHOTOCRAFT_GPU`, `PHOTOCRAFT_NEW_INSTANCE`, `PHOTOCRAFT_BUILD_SHA`, …),
  except the six that choose a folder, a port or a token, which are Pigment's own so that one set
  for an installed PhotoCraft never shares its settings, single-instance lock, control port or
  agent access with Pigment: `PIGMENT_CONFIG_DIR` (`crates/automation/src/app_dirs.rs`),
  `PIGMENT_CONTROL_PORT` (`apps/photocraft/src/launch_args.rs`, `apps/photocraft-cli/src/args.rs`),
  `PIGMENT_CONTROL_TOKEN` and `PIGMENT_CONTROL_TOKEN_FILE` (`crates/automation/src/args.rs`),
  `PIGMENT_AUTOMATION_READ_ROOT` and `PIGMENT_AUTOMATION_WRITE_ROOT` (`launch_args.rs`); the
  `PHOTOCRAFT_*` names of those six are not read. PhotoCraft's docs and `book/` still use the old
  names. Of the framework's folder variables, `CRAFT_SUITE_DIR` (the themes the Craft apps share)
  is not read, since Pigment keeps its themes in its own folder; `CRAFT_FONT_STORE` (the suite's
  installed fonts, which every app's font list reads and none writes here) is read as upstream
  reads it.
- The library crates' log targets (`photocraft_engine::…`). The desktop binary is `pigment`, so
  its own modules log as `pigment::…` (`RUST_LOG=pigment=debug`); the default filter
  (`apps/photocraft/src/logging.rs`) shows `info` for both `photocraft*` and `pigment*`. A second
  instance's log is `pigment-<pid>.log`.
- The id the ArtCraft Launcher would know PhotoCraft by (`LAUNCHER_APP_ID` in
  `crates/automation/src/agent_link.rs`), unused, and the framework's host id `photocraft`
  (`AppInfo` in `crates/ui-egui/src/app/framework.rs`), an internal key; its name is "Pigment".
- Comments, PhotoCraft's docs, `book/`, changelogs and roadmap, the contributor credits
  (`contributors/`, Help › About › Contributors), `NOTICE`'s upstream text, `ATTRIBUTION.md`'s rows
  and the licence files.

### Classification of the remaining upstream names

`rg -n -i 'photocraft|artcraft|storyteller|getartcraft|storytold' pigment --glob '!target'` after
the rebrand (counts of matching lines, 2026-11-15):

| Kind | Matches | Decision |
|---|---|---|
| All matches | 35,906 lines | |
| PhotoCraft's own docs and book (`docs/*.md` but this page and the release notes, `book/`) | 7,414 | keep (upstream history) |
| Comments in Rust code | 1,308 lines | keep (internal) |
| Crate, package, module and type identifiers in Rust code (`photocraft_*`, `photocraft-*`, `PhotocraftApp`, `photocraft::` log targets) | ~25,700 lines | keep (internal) |
| Environment variables `PHOTOCRAFT_*` (code, scripts, docs) | 577 | keep (internal interface) |
| `Cargo.toml` and `Cargo.lock` (package names, `storytold/craft-libs`, `storytold/egui` and other dependency sources) | 511 | keep (internal names, dependencies) |
| `PhotoCraft` as a word in Rust code outside comments | 30 lines | keep: the XMP toolkit marker and its tests, profile descriptions documents carry, the font-face alias and case probe, the upstream link, credit and version line (`brand.rs`, `links.rs`, `shell_commands.rs`), the copyright in the Windows resources, the catalog rebrand (`build.rs`), the example plug-in's author, developer tooling (`xtask`), tests of those (including the test that the embedded catalogues name neither) |
| `ArtCraft` in Rust code outside comments | 5 lines (2026-11-27) | keep: the credit line in About, tests that the launcher and its Flatpak folder are gone (`agents_tests.rs`, `tests/it/flatpak_updates.rs`) |
| The name of the craft framework's built-in theme `craft.artcraft`, "ArtCraft" (craft-theme's `themes/artcraft.json`, linked since `057297b`) | 1 (in craft-libs) | not changed, and not changeable from Pigment at craft-libs `18ffc07`: Preferences › Interface's theme chips (the framework's `AppearancePage`, drawn in `prefs/prefs_ui/custom_rows.rs`) take each built-in theme's own name as the chip's tooltip and accessible name, and the page has no name override, so that one chip reads "ArtCraft". Pigment's own Appearance menu and theme commands call the theme "Pro (Medium Gray)" (`theme.rs`, `AppTheme::palette_label`). A fix needs a name override in craft-libs' page or Pigment's own page instead of the framework's: a question for the project's owner |
| Packaging (`packaging/`) | 147 lines | keep: environment variables, `-p photocraft` package names, `apps/photocraft*` paths, WiX element ids (`PhotocraftExe`, …), the web build's `photocraft-web` file names and `photocraft-parts` marker, `.pcraft`'s own types (`application/x-photocraft`, `ai.storyteller.photocraft.document`, "PhotoCraft Document"), the craft-i18n and craft-fonts sources, credits and comments, the ArtCraft Launcher's own install-policy mode in `check-install-policy.ps1` (unused by Pigment) |
| README, NOTICE, ATTRIBUTION.md, this page, the release notes | 204 | keep: credits, upstream links, upstream notice and asset rows |
| `AGENTS.md`, `ROADMAP.md`, `SECURITY.md`, `Dockerfile`, `xtask/`, `scorecard/`, `perf/`, `tests/`, `examples/` | 169 | keep (upstream guides, roadmap and developer tooling) |
| `contributors/` | 1 | keep (credits) |
| User-visible strings, catalogues (rebranded at build time), packaging names, icons, links | 0 left in Pigment's tree (the framework's theme name above is in craft-libs) | changed to Pigment |

### The user guide

`docs/user/` is the guide Help › Learn and the README link to. Upstream publishes it at
getartcraft.com for PhotoCraft; in Pigment every page is rewritten for Pigment: the product name,
Pigment's downloads (unsigned, the three published platforms), its issue tracker instead of
Discord, its settings and log folders (`pigment.log`), the `.pigment` type in the file dialogs,
`verified: 0.5.0` (`0.6.0` on the pages checked again for 0.6.0) after checking each page against the
code, and the PhotoCraft fixes the old pages told people to update for described as included.
Pigment's own pages are `guides/open-pigment-0-4-documents.md`, `guides/use-generative-ai.md` and,
for the 0.6 ports, `guides/manage-presets.md`, `guides/blur-sharpen-and-correct-lenses.md`,
`guides/paint-fill-and-draw-shapes.md` and `guides/use-actions.md`; the 0.6 ports also added
sections to upstream's adjustment, selection, type, open-and-save and export pages. The file names of the
upstream pages are kept (`faq/is-photocraft-free.md`, `troubleshooting/photocraft-does-not-start.md`)
so that upstream's changes still land on the right file. `docs/user/AGENTS.md` keeps upstream's
rules with a Pigment paragraph at the top. At a merge, read upstream's changes to these pages and
carry over by hand what applies to Pigment, instead of taking them as they are.

`docs/parity/README.md` (where Pigment stands against Photoshop) and `docs/RELEASE-NOTES-*.md` are
Pigment's own.

## What Pigment added

Pigment's own features live in files of their own. Where they hook into an upstream file, the hook
is a line or two marked `// Pigment: …` (or `# Pigment: …`), and every one is listed here, so a
merge knows what to keep.

### Generative AI

The JavaScript Pigment's AI features rebuilt on PhotoCraft; the contract is
[`docs/generative-ai.md`](generative-ai.md). New files: `crates/engine/src/generative.rs`,
`crates/engine/src/generative/mock.rs`, `crates/engine/src/cmd/ai_cmds.rs` and
`crates/engine/src/cmd/ai_cmds/` (`region.rs`, `fill.rs`, `expand.rs`, `generate.rs`,
`background.rs`, `describe.rs`, `tests.rs`), this page's section and `docs/generative-ai.md`; the
provider crate `crates/genai` (package `pigment-genai`, with its tests in `crates/genai/tests/it/`;
Sign in with ChatGPT is its `src/chatgpt.rs` and `tests/it/chatgpt.rs`),
`crates/automation/src/genai.rs`, `apps/photocraft-cli/src/ai.rs` and
`apps/photocraft-cli/tests/it/ai.rs`; the interface `crates/ui-egui/src/ai_ui.rs` and
`crates/ui-egui/src/ai_ui/` (`generate.rs`, `accounts.rs`, `describe.rs`, `task_bar.rs`, and the
Assistant's `assistant.rs` and `assistant_tools.rs`) with its tests in
`crates/ui-egui/tests/it/ai.rs` and `crates/ui-egui/tests/it/ai_assistant.rs`.

| Upstream file | Hook |
|---|---|
| `crates/engine/src/lib.rs` | `pub mod generative;`, `pub use cmd::ai_cmds;`, the `Session` field `generative` (its `set_generative` and `generative` live in `generative.rs`) |
| `crates/engine/src/cmd.rs` | `pub mod ai_cmds;` and `v.extend(crate::ai_cmds::specs());` at the end of `build()` |
| `crates/engine/src/error.rs` | the `EngineError::Generative { kind, message }` variant |
| `crates/engine/src/cmd/actions_cmds.rs` | `recorded()` skips `ai_cmds::unrecorded` steps, so an `ai.*` step that may send is never recorded into an action |
| `crates/engine/src/jobs.rs` | `independent_of_document` keeps `VIEW_EDITS` (the `view.*` commands that edit the Document: guides, slices, the ruler origin) out of what a running job lets through, so they wait as other edits do and an AI request's paid answer is not discarded as "the document changed while it ran" |
| `crates/engine/Cargo.toml` | the `testgen` feature (the mock backend for other crates' tests) |
| `Cargo.toml` (workspace) | `pigment-genai = { path = "crates/genai" }` in `[workspace.dependencies]` (`Cargo.lock` gains it, `keyring` and keyring's macOS and Windows dependencies) |
| `crates/automation/Cargo.toml` | the `pigment-genai` dependency |
| `crates/automation/src/lib.rs` | `pub mod genai;` |
| `crates/automation/src/headless.rs` | `untrusted()` builds its session with `genai::session(Caller::Agent)`, `trusted_local()` with `genai::session(Caller::CommandLine { allow_ai: false })` |
| `apps/photocraft-cli/Cargo.toml` | the `pigment-genai` dependency; `rustix` (termios) under the Unix dependencies, for `ai set-key`'s no-echo prompt, and with `pty` under the Unix dev-dependencies for its test |
| `apps/photocraft-cli/src/args.rs` | the `Ai(crate::ai::AiArgs)` subcommand and `run`'s `--allow-ai` |
| `apps/photocraft-cli/src/lib.rs` | `mod ai;`, `Command::Ai(a) => ai::run(a, out, err)`, and `ai::hint(&e)` printed after a failed command's error (an `ai.*` step refused for the agreement or a key names `pigment-cli ai consent` or `ai set-key`) |
| `apps/photocraft-cli/src/document.rs` | `run_cmds` calls `crate::ai::install(&mut h, a)?` (refuses an `ai.*` step without `--allow-ai`, installs the backend that may send with it) |
| `apps/photocraft-cli/tests/it/main.rs` | `mod ai;` |
| `apps/photocraft-cli/tests/it/man_and_completions.rs` | the man pages `ai` and its subcommands add |
| `crates/ui-egui/Cargo.toml` | `pigment-genai` under the not-wasm target dependencies; the engine's `testgen` feature in the dev-dependencies |
| `crates/ui-egui/src/lib.rs` | `pub mod ai_ui;` and the `PhotocraftApp` field `ai: ai_ui::AiUi` |
| `crates/ui-egui/src/app.rs` | `ai: Default::default()` in `PhotocraftApp::new` |
| `crates/ui-egui/src/app/frame.rs` | `crate::ai_ui::show(self, ui)` right after `crate::dialogs::run(self, ui)` in `ui_body` (the windows, AI Accounts, and the Assistant's turn, moved on once a frame; egui windows over the hosted dialogs, not hosted dialogs themselves, so the Assistant reads the dialog host through `PhotocraftApp::dialog_count()`) |
| `crates/ui-egui/src/app/commands.rs` | `crate::ai_ui::gate(self, id, &params)?` after the automation check in `run_command_at_depth` (agents need "Allow agents to run AI commands") |
| `crates/ui-egui/src/control.rs` | `handle` runs `dispatch` inside `crate::ai_ui::as_agent` (generic over upstream's `Reply`) |
| `crates/ui-egui/src/menus/items.rs` | `is_live` asks `ai_ui::handles`; `menu_rows` adds `ai_ui::menu_items` (framework `craft::menu::Row`s) to the extras and asks `ai_ui::place_after` after `PLACE_AFTER` |
| `crates/ui-egui/src/menus/state.rs` | `is_enabled` asks `ai_ui::is_enabled` for the shell's AI commands (after `crate::analysis::handles`); `checked` asks `ai_ui::checked` (Window › Assistant's check mark, the native menus too) |
| `crates/ui-egui/src/menus/invoke.rs` | `crate::ai_ui::menu(app, id, params)` in `invoke_early_commands` (the windows, AI Accounts, Remove Background, Describe, Window › Assistant) |
| `crates/ui-egui/src/jobs_ui.rs` | `on_event` gives `ai_ui::on_job_event` the events first; the progress `dialog` leaves `ai.*` jobs to the status bar (no modal) |
| `crates/ui-egui/src/canvas/document_display.rs` | `crate::ai_ui::task_bars(app, ui, rect, space)` in `canvas_controls`, after the Frame tool's task bar, for the active document only (one bar per window; the bars are framework `TaskBar`s anchored to document points) |
| `crates/ui-egui/src/tools/crop_task_bar.rs` | `crate::ai_ui::crop_task_bar_item(app, ui)` inside the framework `TaskBar`'s body, in the slot kept for Generative Expand (before `preset_list`) |
| `crates/ui-egui/src/canvas/canvas_tool_menu.rs` | the `Generative Fill…` row of `SELECTION_MENU` (and its doc line); upstream dropped the test that listed the menu's rows, so `tests/it/ai.rs::menus_put_each_feature_in_its_photoshop_place` checks that it follows Content-Aware Fill |
| `crates/ui-egui/src/prefs/prefs_ui/agents.rs` | `page` takes `&ai_ui::PrefsAi` and calls `ai_ui::preferences_rows` after the framework's `AgentsPage`: AI Accounts… (opened by `ai_ui::show` on the next pass) and "Allow agents to run AI commands" |
| `crates/ui-egui/src/prefs/prefs_ui/custom_rows.rs` | the field `PrefsCustom.ai: ai_ui::PrefsAi` (`PrefsAi::of(app)`), handed to `agents::page` |
| `crates/ui-egui/tests/it/main.rs` | `mod ai;` and `mod ai_assistant;` (not on wasm), in upstream's regrouped module list |
| `apps/photocraft/src/main.rs` | `photocraft_ui_egui::ai_ui::install(&mut app, &dir)` with the settings folder, after `background_jobs` |
| `xtask/src/layers.rs` | `pigment-genai` in the layers table (L6), and the two orderings that let `automation` and `ui-egui` (also L6) depend on it |

At an upstream merge: if PhotoCraft adds generative commands of its own (through craft-ai-client),
either alias ours to them or keep ours and hide theirs, and record the choice here.

Sign in with ChatGPT (experimental, chat models only) added no hook of its own: it lives in
`pigment-genai` and in AI Accounts (`ai_ui/accounts.rs`), and `pigment-cli ai sign-in` and
`sign-out` are two more names on the man-page line above. Its dependencies (`sha2`, `getrandom`,
`chrono`) were in `Cargo.lock` already. It rests on an OpenAI flow that is not documented as
stable and was never checked against the live service; if it stops working, set
`pigment_genai::chatgpt::ENABLED` to `false` (`crates/genai/src/chatgpt.rs`): AI Accounts loses the
row, a stored sign-in is ignored, API keys are untouched, and the tests still pass.

### Opening documents from Pigment 0.1–0.4

The importer for the `.pigment` files of the JavaScript app, in `crates/io/src/legacy_pigment/`
(Pigment's own folder): `mod.rs` (the document and the import report), `container.rs` (the ZIP,
`document.json`, the size limits and the budget nested documents share), `layers.rs` (the layer
tree, masks, advanced blending, bit depth and image modes of the pixels), `adjust.rs` (adjustment
layers, with the app's Color Lookup looks), `gradient.rs` (the app's gradient model: midpoints,
smoothness, the five interpolation methods, noise), `paint.rs` (fills, shapes, vector masks and the
patterns they use), `styles.rs` (layer styles), `text.rs` (type layers), `smart.rs` (smart objects
and their sources), `filters.rs` (smart filters: the app's filter kinds and `adjust:<kind>` as
PhotoCraft commands with their parameters), `path.rs`, `blend.rs`, `info.rs` (File Info as an XMP
packet), `tests.rs`, `layer_kinds_tests.rs` and `text_smart_tests.rs`. Its fixtures were written by
the JavaScript app's own writer: `crates/io/tests/fixtures/pigment-0.4/` with `make-fixtures.mjs`,
`make-fixtures-layers.mjs`, `make-fixtures-l3.mjs` and a README that names the commits; next to
each fixture with adjustment, fill or shape layers, vector masks, styles, blending or smart objects
is `<name>.png`, the app's own picture of it, and the tests compare the opened document's picture
with it.

**Converted exactly** (the same settings): the document (size, resolution, the image modes Bitmap,
Grayscale, Duotone, Indexed Color and RGB, 8, 16 and 32 bits per channel, the profile the
unfinished 0.5 wrote), raster layers and groups (name, visibility, opacity, fill opacity, blend
mode, locks, clipping, folding), layer masks with density and feather (the mask is the PNG's alpha,
as the app masked with it), the bottom "Background" as the Background, adjustment layers (every
kind the app had), fill layers (solid, gradient with its geometry, pattern), shape layers (path
operations, fill, stroke with alignment, caps, joins and dashes, live rectangles, ellipses,
triangles, polygons, stars and lines where PhotoCraft has them; a pattern-filled shape is a pattern
fill layer with a vector mask), vector masks (Reveal All as an inverted path), layer styles (all
ten effects, several drop shadows, inner shadows, overlays and strokes, contours, Hide All
Effects), advanced blending (channels, knockout, the four options, Blend If with split points),
type layers as editable PhotoCraft type (0.4's rich text: runs over UTF-16 units become runs over
UTF-8 bytes, every character attribute PhotoCraft has, paragraph alignment, indents, spacing, auto
leading and hyphenation, point type, paragraph boxes, type on a path, stacked vertical type; 0.1–0.3's
one `font` read as 0.4 read it; sizes, leading and shifts from pixels to points), smart objects (a
nested document opened by this importer up to 8 deep and kept as a `.pcraft` source, as Convert to
Smart Object makes it; an image source keeps its PNG; instances sharing a source share one
`SmartContentsId`; the transform, Disable Smart Filters, Stack Mode), smart filters PhotoCraft has
(the table in `filters.rs`), colour labels and link sets, the selection, saved channels, guides
with their colours and the ruler origin, saved paths and the work path, the global light, and File
Info with the camera data.

**Approximated** (converted, drawn a little differently; each layer named in the import report):
adjustments PhotoCraft computes as Photoshop does, some effects, type (laid out by PhotoCraft's type
engine; the first baseline and the alignment of point type are placed where the app drew them,
measured with that engine; a stroke on the characters becomes an outside Stroke effect of half its
width, which is what showed under the glyphs' fill), turned and scaled smart objects (bicubic, the
app used the canvas's smoothing), smart filters (PhotoCraft's filters), CMYK and Lab documents in
RGB (the JavaScript app kept RGB pixels with a mode flag), Multichannel in RGB with its inks as spot
channels. 0.4's "vertical" type was horizontal type turned a quarter by its matrix and stays so.

**Reported as not converted** (a line each in the import warnings and the report): Color and
Vibrance, Clarity and Dehaze and Grain (kept as `pcJS` blocks that draw nothing until PhotoCraft has
them), smart filters PhotoCraft has no counterpart for, type settings it lacks (lists, hanging
punctuation, justification spacing, hyphenation settings, tab stops, No Break, Fractional Widths
off), a stroke on a pattern-filled shape, smart objects nested more than 8 deep, pieces missing from
a damaged file. The active layer is not carried: `ImportResult` has no place for it.

The file holds no pixels for type and smart objects. Type is drawn by
`text_import::prepare_within` (as for a PSD without type pixels). Smart objects are drawn by the
engine's own renderer, with its filters: `photocraft_io::legacy_pigment::set_smart_object_renderer`
takes `smart_cmds::refresh_layer_with`, run under a job context that a watcher thread cancels when
the import's interrupt is cancelled, installed by `crates/engine/src/legacy_pigment_render.rs` (Pigment's
own file) from `jobs::import_options` and `file_cmds::open::import_result_for_open`, which the app's
open paths call first, and from automation's `files::open_with_options` and
`files::open_bytes_with_options`, which the CLI, MCP and the headless sessions open through. Without
it (photocraft-io alone) the source is placed without its filters, and the import warnings and
report say so. Each placement is priced against the document's 2 GiB of pixel memory before it is
drawn, by the tiles of its unclipped placed stage, and charged once drawn; one that does not fit
stays undrawn, reported.

| Upstream file | Hook |
|---|---|
| `crates/io/src/lib.rs` | `pub mod legacy_pigment;`, the `IoError::LegacyPigment(String)` variant, `Route::LegacyPigment` with its line in `route`, `import_stages` (two) and `import_preflight` |
| `crates/io/Cargo.toml` | `craft-zip` under `[dependencies]` (it was a dev-dependency; `Cargo.lock` is unchanged) |
| `crates/engine/src/lib.rs` | `pub mod legacy_pigment_render;` (public for automation's open paths) |
| `crates/engine/src/jobs.rs` | one line at the top of `import_options`: `crate::legacy_pigment_render::install();` |
| `crates/engine/src/cmd/file_cmds/open.rs` | the same line in `import_result_for_open` |
| `crates/engine/src/cmd/smart_cmds/rendering.rs` | `refresh_layer_with`, `refresh_layer` under a caller's `JobCtx` (a cancellable smart object drawn when a 0.1–0.4 document opens) |
| `crates/engine/src/cmd/smart_cmds.rs` | `pub use rendering::refresh_layer_with;` |
| `crates/automation/src/files.rs` | one line at the top of `open_bytes_with_options` and of `open_with_options`: `photocraft_engine::legacy_pigment_render::install();`; and `&& !photocraft_format::brand::is_legacy_pigment(bytes)` on the native shortcut of `open_bytes_with_options`, so a 0.1–0.4 document named `.pcraft` (MCP's and `serve`'s workspace folders) is imported as `route` imports it |
| `crates/automation/tests/it/main.rs` | `mod legacy_pigment;` |
| `apps/photocraft-cli/tests/it/main.rs` | `mod legacy_pigment;` |
| `crates/ui-egui/src/app/files.rs` | `save_in_place` asks `legacy_save_prompt::intercept` first; its old body is `save_in_place_unasked`, which `replay_save` calls for a played Save (an action's Save step does not ask) |
| `crates/ui-egui/src/dialogs.rs` | `pub mod legacy_save_prompt;`; `legacy_save_prompt::answer` as the last row of `PROMPTS` (the framework prompt's answer: Save, Save As… or Cancel); `legacy_save_prompt::PREF` in `dont_show_again_keys()`, so the remembered "Don't show again" stays in `Preferences.dialogs` where `alerts::dismissed` reads it |
| `crates/ui-egui/src/lib.rs` | `pub use dialogs::legacy_save_prompt;` |
| `crates/ui-egui/tests/it/main.rs` | `mod legacy_pigment;` |
| `docs/user/guides/index.md` | the links to `open-pigment-0-4-documents.md` and `use-generative-ai.md`, and to the 0.6 pages `blur-sharpen-and-correct-lenses.md`, `paint-fill-and-draw-shapes.md`, `manage-presets.md` and `use-actions.md` (Pigment's own pages); the rest of `docs/user/` is rewritten for Pigment ([the user guide](#the-user-guide)) |

### Adjustment presets

The JavaScript Pigment's adjustment presets (its Preset menu above every adjustment editor, the
built-in lists and Photoshop's preset files), rebuilt on PhotoCraft. The model is
`crates/engine/src/presets/adjustments.rs` (a preset is a name and the params of
`image.adjustments.<kind>`; the built-ins of Levels, Curves, Exposure, Brightness/Contrast,
Threshold, Hue/Saturation, Black & White, Channel Mixer and HDR Toning are the app's, generated in
code; saved under `presets.adjustments` in `config.toml` are the user's presets, the built-ins
deleted and the names given). The commands are `adjustment.presets.list`, `get`, `save`, `edit`
(rename, delete), `reset`, `load` and `export`, in `crates/engine/src/cmd/adjust_preset_cmds.rs`
with their tests in `crates/engine/src/cmd/adjust_preset_cmds/tests.rs`; none is journaled
(applying a preset is setting the dialog or layer to its params). Photoshop's files are
`crates/io/src/adjust_map/preset_files.rs` (`.alv`, `.acv`, `.ahu`, `.cha`, `.asv`, `.blw`: each
the PSD adjustment block of its kind, read and written through `adjust_map::parse` and
`adjust_map::write`, so no upstream encoder changed visibility) with its tests in
`crates/io/src/adjust_map/preset_files/tests.rs` and the fixtures the JavaScript app's own writers
made, `crates/io/tests/fixtures/adjust-presets/` (`make-fixtures.mjs` and a README that names the
commit).

The Preset row above every adjustment editor (Image › Adjustments dialogs and an adjustment layer's
Properties) is `crates/ui-egui/src/dialogs/adjust_editors/preset_row.rs` with its tests in
`preset_row/tests.rs`: the framework's `NamedPresetRow` around a `PresetPicker` (Default, the
built-ins, the user's groups, "Custom" when the settings match none, the app's `sameSettings` rule;
New…, Rename…, Delete, Load… and Save… of Photoshop's file for the six kinds that have one) and a
"Reset Presets" button. The Adjustments panel's presets (Photoshop's "Adjustment Presets" groups,
and "Your Presets" saved from the selected adjustment layers) are
`crates/engine/src/presets/adjustments/panel.rs` and `crates/engine/src/cmd/adjust_preset_cmds/panel.rs`
(`layer.adjustmentPreset`, journaled, one history step; `layer.saveAdjustmentPreset` and
`layer.deleteAdjustmentPreset`, not journaled), tested in `panel_tests.rs` beside it. Their
interface is `crates/ui-egui/src/panels/adjustment_presets.rs` (tests in
`adjustment_presets/tests.rs`): a section of collapsible groups under the Adjustments panel's grid,
one button per preset; hovering a button previews the preset on the canvas, built by the engine's
`panel::preview` exactly as the command builds it; the Properties panel menu's Save Adjustment
Preset… asks for a name and saves the selected adjustment layers.

| Upstream file | Hook |
|---|---|
| `crates/io/src/adjust_map.rs` | `pub mod preset_files;` beside `mod encode;` (a child module, so it reads the block helpers it shares with `parse`) |
| `crates/io/src/lib.rs` | `pub use adjust_map::preset_files as adjust_presets;` beside `ADJUSTMENT_KEYS` |
| `crates/engine/src/presets.rs` | `pub mod adjustments;`; the `PresetState` field `adjustments` and its `Default`; the `Persisted` field `adjustments` (a `Value`, read entry by entry by `AdjustmentPresets::load`), its line in `to_json` and in `load_presets_json`, and the three lines that load it |
| `crates/engine/src/cmd.rs` | `pub mod adjust_preset_cmds;` and `v.extend(adjust_preset_cmds::specs());` after `adjust_cmds::specs()` in `build()` |
| `crates/automation/src/workspace.rs` | `adjustment.presets.load` (a `path` without `data` reads the disk) and `adjustment.presets.export` (a `path` writes there) in `command_uses_ambient_path`, so agents reach files only through their workspace |
| `crates/ui-egui/src/dialogs/adjust_editors.rs` | `pub mod preset_row;`; the `AdjustAsk::Preset` variant; the `EditorSetup` fields `presets` and `presets_rev` and their `Default` |
| `crates/ui-egui/src/dialogs/adjust_dialog.rs` | `build_setup`: the two `EditorSetup` fields; `shared_editor`: `preset_row::in_dialog` before the editor (two lines); `answer_asks`: `preset_row::follow_dialog` first, and the `AdjustAsk::Preset` arm |
| `crates/ui-egui/src/dialogs/adjust_editors/session.rs` | `layer_editor`: `preset_row::in_properties` before the editor, a pick committed through `commit` (one history step) |
| `crates/ui-egui/src/panels.rs` | `pub(crate) mod adjustment_presets;` |
| `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/app.rs` | the `PhotocraftApp` field `adjust_panel_hover` (the hovered panel preset) and its `None` |
| `crates/ui-egui/src/canvas/display.rs` | `display_doc_live`: the hovered panel preset's document, after the blend-mode preview |
| `crates/ui-egui/src/panels/properties/adjustments.rs` | the grid's pick is kept, `adjustment_presets::section` is drawn, then the pick runs |
| `crates/ui-egui/src/panels/registry.rs` | the Properties entry's `rows`, `states` and `run` (Save Adjustment Preset…; upstream's Properties menu has no rows) |
| `crates/ui-egui/src/dialogs.rs` | `adjustment_presets::SAVE_FAMILY` in `PARAM_FAMILIES` (the name dialog of Save Adjustment Preset…) |
| `crates/ui-egui/tests/it/tone_targets.rs` | `names` (the dialog's channel dropdowns) leaves out the Preset row's picker |

### Auto Color Correction Options

Photoshop's Auto Color Correction Options, as the JavaScript Pigment had them: the four algorithms
(Enhance Monochromatic Contrast, Enhance Per Channel Contrast, Find Dark & Light Colors, Enhance
Brightness and Contrast), Snap Neutral Midtones, the shadow and highlight clipping and the three
target colours. The algorithms are `crates/algo/src/tone/auto_options.rs`, ported line for line from
the app's `adjust-tonal.js` and checked against its own results on synthetic images
(`auto_options/js-cases.json`, written by `make-cases.mjs` with the app's functions; a README names
the commit). The engine side is `crates/engine/src/cmd/auto_options_cmds.rs` (tests beside it):
`Preferences.adjustments` (`autoOptions`, clamped as Photoshop's fields, and `autoOptionsSaved`, in
`config.toml`'s `[adjustments]`), `image.adjustments.autoOptions` (read, save as defaults, reset; not
journaled), `image.adjustments.auto` (the Levels, Curves or Brightness/Contrast settings Auto gives
for a layer, read as `image.adjustments.blackWhite.auto` reads it; nothing changes), and Image ›
Auto Tone, Auto Contrast and Auto Color with options: explicit option params (recorded by Actions),
else the saved clipping and targets with each command's own algorithm, else upstream's own Auto,
unchanged. The Levels and Curves eyedroppers map the sample to the target colours
(`crates/engine/src/adjust_params/targets.rs`, tests in `targets/tests.rs`); with Photoshop's default
targets they are upstream's eyedroppers exactly.

| Upstream file | Hook |
|---|---|
| `crates/algo/src/tone.rs` | `pub mod auto_options;` after `pub mod auto_levels;` |
| `crates/engine/src/prefs.rs` | the `Preferences` field `adjustments` (its type lives in `auto_options_cmds.rs`; its serde clamps the clips and refuses bad algorithms and colours, so `prefs.set` needs no validator) |
| `crates/engine/src/cmd.rs` | `pub mod auto_options_cmds;` and `v.extend(auto_options_cmds::specs());` after the adjustment presets' |
| `crates/engine/src/cmd/edit_cmds.rs` | `auto_adjust` takes the params and first calls `auto_options_cmds::auto_adjust` (which steps aside when no options apply); the three Image › Auto specs take `AUTO_PARAMS` (the option keys) instead of `"{}"` |
| `crates/engine/src/adjust_params.rs` | `pub mod targets;`; `eyedropper_from_params` and `layer_eyedropper` call `targets::adjustment_eyedropper_with` with `targets::of_param` (the `eyedropper.targets` param, else the saved targets) |

The interface is `crates/ui-egui/src/dialogs/adjust_editors/auto_row.rs` (the controls, drawn around the framework's
editors, which Pigment cannot change) and `crates/ui-egui/src/dialogs/auto_options_ui.rs` (the host side and the
dialog; tests in `auto_options_ui/tests.rs`). Levels keeps the framework's Auto button: its "Auto" edit is taken out of
the pass and the host keeps it (nothing saved or chosen this session) or replaces it with Auto Color Correction Options'
result, as one edit. Curves and Brightness/Contrast get an Auto button, and Levels and Curves an Options… button, in a
row below the editor (**a choice recorded**: Photoshop puts them beside the Channel select, inside the framework's
panel). Alt-click on Auto and Options… open the options dialog, a framework parameter dialog stacked over the
adjustment dialog (or alone over an adjustment layer's Properties) that previews Auto in its parent on every change;
Cancel puts the parent back, OK keeps it and saves the options when Save as defaults is ticked (else they stay for the
app session). The Levels and Curves eyedropper row is Pigment's copy of the framework's `TonePickerRow` (same labels,
icons and canvas pass-through) that also reports a double-click: the Color Picker for that target colour, then "Save
the new target colors as defaults?" (Yes saves; No keeps them for the session; "Don't show again" with Yes saves later
ones without asking).

| Upstream file | Hook |
|---|---|
| `crates/ui-egui/src/dialogs/adjust_editors.rs` | `pub mod auto_row;`; the `AdjustAsk::AutoOptions` variant; in `show`, the `brightnessContrast` arm draws Auto after the editor, the `levels` and `curves` arms draw `auto_row::pickers` instead of passing `.pickers(…)` (and Levels its `pickers_unavailable`) to the panel, Levels hands its Auto to `auto_row::levels_auto`, and both draw `auto_row::buttons` after the panel |
| `crates/ui-egui/src/dialogs/adjust_dialog.rs` | `answer_asks`: the `AdjustAsk::AutoOptions` arm, and `auto_options_ui::answer_target` first in the colour answers' loop; `pick`: the eyedropper takes `auto_options_ui::targets` through `targets::adjustment_eyedropper_with` |
| `crates/ui-egui/src/dialogs/adjust_editors/session.rs` | `layer_editor`: the `AdjustAsk::AutoOptions` arm (Auto committed through `commit`, one history step) |
| `crates/ui-egui/src/dialogs/layer_picker.rs` | `sample_at`: `auto_options_ui::with_targets` adds the session's target colours to the eyedropper |
| `crates/ui-egui/src/dialogs.rs` | `pub mod auto_options_ui;`; `auto_options_ui::FAMILY` in `PARAM_FAMILIES`; `auto_options_ui::take` last in `TAKERS`; `auto_options_ui::answer_prompt` in `PROMPTS`; `auto_options_ui::PREF` in `dont_show_again_keys` |
| `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/app.rs` | the `PhotocraftApp` field `auto_options` (the session's options, the open dialog) and its `Default` |

### Curve Display Options and Curves' Show Clipping

Photoshop's Curves › Curve Display Options and Show Clipping, as the JavaScript Pigment had them. The six options are
stored in `Preferences.adjustments.curvesDisplay` (`crates/engine/src/cmd/auto_options_cmds/curves_display.rs`, tests
beside it): Show Amount of per colour mode (Pigment/Ink % for CMYK, Light for the others, as Photoshop defaults), the
grid, Channel Overlays, Histogram, Baseline and Intersection Line; the JavaScript app's `adjust.curvesDisplay` keys are
read too. The interface is `crates/ui-egui/src/dialogs/adjust_editors/curves_display.rs` (the controls under the
framework's Curves panel) and `crates/ui-egui/src/dialogs/curves_display_ui.rs` (the options dialog, the state; tests in
`curves_display_ui_tests.rs`). The Curves dialog gets a row under the panel with **Show Clipping** (dialog only; off in
each new dialog) and **Curve Display Options…**; Properties has **Curves Display Options…** in its panel menu on a
Curves layer, as Photoshop does. While Show Clipping is on, or Alt is held, a drag of the shown curve's first or last
point's input shows upstream's Levels clipping display (`levels_clipping.rs`) for the Levels whose input levels are
each curve's end points; the gesture's end clears it. **A choice recorded**: the framework's curve graph (pinned
craft-libs) draws only the histogram option, so Show Histogram works (off hands the panel no histograms) and the other
five rows of the options dialog are shown disabled with a note, keeping what is saved until the framework has props for
them (a craft-libs change, asked of the project's owner; Pigment does not fork craft-libs or redraw Curves).

| Upstream file | Hook |
|---|---|
| `crates/ui-egui/src/dialogs/adjust_editors.rs` | `pub mod curves_display;`; the `AdjustAsk::CurvesDisplay` variant; `EditorSetup.curves_display` and its `Default`; in the `curves` arm, the panel's histograms go through `curves_display::histograms`, and after the panel `curves_display::controls` and (dialog only) `curves_display::clipping` on the pass's edit |
| `crates/ui-egui/src/dialogs/adjust_dialog.rs` | `build_setup`: the `curves_display` field; `answer_asks`: `curves_display_ui::follow_dialog` first, and the `AdjustAsk::CurvesDisplay` arm |
| `crates/ui-egui/src/dialogs/adjust_editors/session.rs` | `layer_editor`: the setup's `curves_display` (Show Histogram in Properties) |
| `crates/ui-egui/src/levels_clipping.rs` | `dialog` accepts `curves`; `request` reads the open kind's params and turns Curves into Levels with `curves_display::clipping_levels` (the test `curves_show_the_clipping_of_their_end_points` is added to `levels_clipping_tests.rs`) |
| `crates/ui-egui/src/dialogs.rs` | `pub mod curves_display_ui;`; `curves_display_ui::FAMILY` in `PARAM_FAMILIES` |
| `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/app.rs` | the `PhotocraftApp` field `curves_display` (the open options dialog, Show Clipping's dialog) and its `Default` |

Pigment's own files changed: `auto_options_cmds.rs` (`pub mod curves_display;`, the `AdjustmentPrefs` field
`curves_display`), `panels/adjustment_presets.rs` (the Properties menu row `PropertiesCommand::CurvesDisplayOptions`).

### On-image adjustment tools and the new eyedroppers

Photoshop's targeted adjustment tool (the hand) in Curves, Hue/Saturation and Black & White, Hue/Saturation's range
eyedroppers (pick, Add to Sample, Subtract from Sample) and Exposure's black, gray and white eyedroppers, as the
JavaScript Pigment had them. The engine half is `crates/engine/src/adjust_params/on_image.rs` (tests beside it): pure
functions over a sample (`exposure_eyedropper`, `hue_saturation_eyedropper`, `on_image_curves`, `on_image_hue_sat`,
`on_image_black_white`; the range maths is a port of the JavaScript app's `rangeForColor`, `addHueToRange` and
`subtractHueFromRange`) and the params that reach them: Exposure's `"eyedropper"`, Hue/Saturation's
`"rangeEyedropper"` and `"edit"` (the range the dialog edits), and `"onImage":{"at"|"color","drag":[dx,dy],"hue",
"channel"}` on Curves, Hue/Saturation and Black & White, through `image.adjustments.*`, `layer.newAdjustmentLayer.*`
and `layer.setAdjustment` (which samples below the layer). A mask, channel or Quick Mask target is refused: the tools
read colour. A Smart Filter records the resolved settings, not the tool keys.

| Upstream file | Hook |
|---|---|
| `crates/engine/src/adjust_params.rs` | `pub mod on_image;` |
| `crates/engine/src/cmd.rs` | `layer.setAdjustment`: `on_image::layer` before upstream's `layer_eyedropper`; `layer.newAdjustmentLayer.*` and `image.adjustments.*`: `on_image::image` when upstream's eyedropper resolved nothing; the Smart Filter record drops the tool keys (`on_image::strip`); the params strings of `exposure`, `hueSaturation`, `curves`, `blackWhite` and `layer.setAdjustment` name the new keys |
| `crates/ui-egui/src/dialogs.rs` | `pub mod adjust_on_image;` |
| `crates/ui-egui/src/dialogs/adjust_editors.rs` | `EditorSetup.on_image` and its `Default`; the `curves`, `hueSaturation` and `blackWhite` arms call `adjust_on_image::row` after the editor, the `exposure` arm `adjust_on_image::exposure_pickers` after the sliders; Hue/Saturation's shown range is host-kept (`.range(shown_range)`, then `keep_range`) so a sample can show the range it picked |
| `crates/ui-egui/src/dialogs/adjust_dialog.rs` | `build_setup`: the `on_image` field; `picker_applies` and `pick`: an `exposure` arm first (`exposure_applies`, `pick_exposure`) |
| `crates/ui-egui/src/dialogs/adjust_editors/session.rs` | `layer_editor` setup: `on_image: adjust_on_image::properties_view(app, id)` |
| `crates/ui-egui/src/dialogs/layer_picker.rs` | `armed`: an Exposure layer takes the three eyedroppers in RGB and Grayscale |
| `crates/ui-egui/src/dialogs/canvas_input.rs` | `DialogPick::OnImage`; `armed` asks `adjust_on_image::armed_properties` (no dialog) and `armed_dialog` (the adjustment dialog) first; `follows_drag`, `release` and `cursor` arms |
| `crates/ui-egui/src/canvas/tools/dialog.rs` | the `OnImage` press, drag (the travel measured on screen) and `takes_every_move`/`samples` arms |
| `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/app.rs` | the `PhotocraftApp` field `on_image` (the Properties tool and the press in progress) and its `Default` |

The interface is `crates/ui-egui/src/dialogs/adjust_on_image.rs` (tests in `adjust_on_image_tests.rs`): a row under
the editor with the hand (Curves, Hue/Saturation, Black & White) and Hue/Saturation's Eyedropper, Add to Sample and
Subtract from Sample, and Exposure's three eyedroppers under its sliders. **A choice recorded**: Pigment cannot draw
inside the framework's editors, so the tools sit in a row below each editor (Photoshop has Hue/Saturation's there too;
Curves' hand is in its left tool column, Black & White's at the top). The hand's cursor is the framework's `hand` icon
with the move badge (no new SVG). In the dialog each drag step edits the dialog's value (OK is the one history step);
in Properties the drag previews and the release is one `layer.setAdjustment`.

### Color and Vibrance, Clarity and Dehaze, Grain

The JavaScript Pigment 0.4's newer adjustment layers (Photoshop's Camera Raw controls as live layers): three
`Adjustment` variants with Image › Adjustments and Layer › New Adjustment Layer commands (`colorVibrance`
temperature/tint/vibrance/saturation −100..100, `clarityDehaze` clarity/dehaze −100..100, `grain`
amount/size/roughness 0..100 and seed 1..99999), editors in the dialogs and Properties, three buttons after the
Adjustments panel's grid and the seven Adjustments panel presets that use them.

- **Evaluation** is `crates/compose/src/adjust_extra.rs` (tests and the JavaScript app's own results in
  `adjust_extra/`). Color and Vibrance: Camera Raw's white-balance gains (copied from
  `photocraft_algo::camera_raw::white_balance_gains`, since compose does not depend on algo; an engine test keeps the
  two equal), normalised by luminance, in linear light, then the Vibrance adjustment's Vibrance and Saturation.
  Clarity and Dehaze and Grain are ports of the app's `clarityDehaze` (a fixed 24 px neighbourhood, white haze) and
  `grain`/`grainNoise` (value noise fixed to the document position); they match the app within a level.
- **The neighbourhood.** The compositor renders each tile (and the one-tile path) grown by the summed margins of the
  visible Clarity and Dehaze layers (`stack_margin`, `grow`, `with_margin`; not past an edge of the canvas) and cuts it
  back, so tiles, bands and parts of the canvas equal the whole image (all three places that apply an adjustment:
  plain, clipped, Blend If). Downsampled proxies and one-colour-area shortcuts are turned off while Grain or Clarity
  and Dehaze is visible. Destructive Clarity and Dehaze reads each tile's neighbours from the untouched surface
  (`crates/engine/src/pixels/newer.rs`). The GPU has programs for Color and Vibrance (the Vibrance kernel with gains)
  and Grain (kernel 18, `pigment_grain`); its planner refuses Clarity and Dehaze, so the stack composites on the CPU.
- **Files.** PSD: a private `pcAd` block (`crates/io/src/adjust_map/pcad.rs`: `PCAD\0\0\0\x01` then the adjustment's
  JSON) on a layer with no pixels, which other apps show as an empty layer; the export says so per layer. `.pcraft`
  stores the variants as it stores every adjustment. `.pigment` 0.4 layers open live
  (`crates/doc/src/adjust_pigment.rs`, called by `legacy_pigment/adjust.rs`), and the `pcJS` blocks an earlier Pigment
  0.5 build kept them in turn live when a PSD or `.pcraft` holding them opens.

| Upstream file | Hook |
|---|---|
| `crates/doc/src/adjust.rs` | the three variants (`Grain.seed` defaults to 1), their labels, `spatial_margin`, `CLARITY_DEHAZE_MARGIN` |
| `crates/doc/src/lib.rs` | `pub mod adjust_pigment;` |
| `crates/compose/src/lib.rs` | `pub mod adjust_extra;` |
| `crates/compose/src/adjust.rs` | one `apply_depth_mode` arm calling `adjust_extra::apply` |
| `crates/compose/src/render.rs` | `render_tiled_with_alloc`: the margin, the effect clip and preparation over the grown rect, both composite paths through `adjust_extra::with_margin` |
| `crates/compose/src/uniform.rs` | `per_pixel`: not for `adjust_extra::positional` kinds |
| `crates/compose/src/proxy.rs` | `proxy_faithful`: false while `adjust_extra::has_positional` |
| `crates/gpu/src/plan.rs` | `mod pigment_lower;` (`plan/pigment_lower.rs`) |
| `crates/gpu/src/plan/lower.rs` | one `adjustment_program` arm; `Program` is `pub(super)` |
| `crates/gpu/src/plan/planner.rs` | `adjust`: refuses a set Clarity and Dehaze |
| `crates/gpu/src/compose.wgsl` | Vibrance (kind 9) applies gains first when `p2.w` is set; kind 18 and its `pigment_*` functions |
| `crates/gpu/tests/it/parity.rs` | `mod pigment;` (`parity/pigment.rs`) |
| `crates/format/src/convert.rs` | the adjustment of a loaded layer goes through `adjust_pigment::upgrade` |
| `crates/io/src/adjust_map.rs` | `pub mod pcad;`; `ADJUSTMENT_KEYS` has `pcAd` (17 keys); a `parse_any` arm and a `write` arm |
| `crates/io/src/psd_export.rs` | the notice for the three kinds |
| `crates/io/src/psd_import.rs` | an unknown-key `pcJS` block goes through `adjust_pigment::upgrade` (no warning then) and its block is not kept |
| `crates/io/tests/it/adjust_blend_roundtrip.rs` | the three kinds in the round-trip list and its exhaustiveness guard |
| `crates/engine/src/adjust_params.rs` | `pub mod newer;`; a `from_params` arm and a `to_params` arm |
| `crates/engine/src/cmd/adjust_params.rs` | three `adjustment_kind` arms |
| `crates/engine/src/cmd.rs` | three rows of the `ADJ` table |
| `crates/engine/src/pixels.rs` | `mod newer;`; `adjust_surface` reads tiles from a copy of the surface when the kind has a margin; `adjusted_with_transfer` calls `newer::apply_around` first |
| `crates/ui-egui/src/dialogs/adjust_editors.rs` | `pub mod newer;`; `KINDS` (17); three `AdjustValue` variants; one `show` arm |
| `crates/ui-egui/src/dialogs/adjust_editors/values.rs` | a `from_params` arm, three `kind_name` arms, a `write_params` arm |
| `crates/ui-egui/src/panels/properties/adjustments.rs` | the three buttons (`adjustment_presets::newer_buttons`) after the grid |
| `crates/ui-egui/src/dialogs/adjust_preview.rs` | `pub(crate) mod tests` (Pigment's preview test reuses its documents) |
| `crates/ui-egui/src/dialogs/adjust_preview/tests.rs`, `crates/ui-egui/tests/it/gpu_tests/adjust_preview_gpu.rs` | `KINDS` is 17; samples for the three; they preview on the CPU proxy in Grayscale (`GRAY_COLOUR`); the two preview-against-command tests leave Clarity and Dehaze out (their targets are masked; Pigment's own test compares it unmasked); the GPU tests skip a preview the planner refuses (Clarity and Dehaze) |
| `crates/ui-egui/src/menus/items.rs` | placement through `adjust_editors::newer::place_after` (Image › Adjustments after Selective Color…, Layer › New Adjustment Layer after Color Lookup…) |

Pigment's own files changed: `presets/adjustments.rs` (`KINDS` + the three), `presets/adjustments/panel.rs` (the seven
panel presets, in the JavaScript order), `legacy_pigment/{adjust,filters,layer_kinds_tests}.rs` (the live arm, smart
filters, the fixtures' tighter bounds), `panels/adjustment_presets.rs` (`newer_buttons`).

### HDR Toning's methods, Match Color's statistics, Replace Color's preview, a solid fill in Properties

Four rows of the JavaScript Pigment 0.4 that PhotoCraft lacked.

- **HDR Toning's Method menu**: Local Adaptation (upstream's, unchanged), Equalize Histogram, Exposure and Gamma and
  Highlight Compression, as `image.adjustments.hdrToning`'s `"method"` (`localAdaptation` by default; the
  JavaScript app's ids `local-adaptation`, … are read too). The three new methods are ports of the app's `toneMap`
  branches (`crates/algo/src/tone/hdr_methods.rs`; they match the app's own output within a level,
  `hdr_methods/js-cases.json`): they decode to linear light (a 32-bit document is linear already) and encode the result.
  **Followed the code, not the spec**: the method is an argument of `hdr_toning_with`, not a field of upstream's
  `HdrToning`, which Merge to HDR Pro and its checked replay build. Exposure acts on Highlight Compression too, as it did
  in the JavaScript app (Photoshop's has no settings). The eight built-in HDR presets name `"method":"localAdaptation"`.
- **Match Color's Load Statistics… and Save Statistics…**: `image.adjustments.matchColor` takes
  `"sourceStatistics":{"mean":[L,a,b],"std":[L,a,b]}` in place of a source document (so an action plays back with no
  source open), and `image.adjustments.matchColor.statistics` (not journaled) computes a source's statistics (the
  active document's when it is given nothing, as every `image.adjustments.*` command runs on `{}`) or reads
  and writes the JavaScript app's file (`{"format":"pigment-match-color-statistics","version":1,"name","mean","std"}`).
  The JavaScript app's L\*a\*b\* is D65 and PhotoCraft's D50: the file keeps D65, the parameter is D50, converted
  through linear sRGB (`crates/engine/src/cmd/adjust_cmds/match_statistics.rs`; a file the app wrote,
  `match_statistics/js-statistics.json`, loads as PhotoCraft's own statistics of the same pixels).

| Upstream file | Hook |
|---|---|
| `crates/algo/src/tone.rs` | `pub mod hdr_methods;` |
| `crates/engine/src/cmd/adjust_cmds.rs` | `pub mod match_statistics;`; `match_color` reads `match_statistics::given` first; `hdr_toning` reads `method` and calls `hdr_methods::hdr_toning_with`; the two params strings; `specs()` chains `match_statistics::specs()` |
| `crates/automation/src/workspace.rs` | `image.adjustments.matchColor.statistics` with a `path` in `command_uses_ambient_path` |
| `crates/ui-egui/src/dialogs/filter_dialog.rs` | `mod pigment;` and `pigment_pump`; the builder takes its rows from `pigment::params_for` (Match Color's Source menu gains the loaded statistics); `command_params` calls `pigment::command_params_of` (loaded statistics as `sourceStatistics`) |
| `crates/ui-egui/src/dialogs/filter_dialog/rows.rs` | `custom_rows`: an HDR Toning arm (`pigment::hdr_toning`); one line at the end of `match_color` and of `replace_color` |
| `crates/ui-egui/src/dialogs.rs` | `run`: `filter_dialog::pigment_pump` after `reconcile_match_color` |
| `crates/ui-egui/src/dialogs/color_range_ui.rs` | `proxy_mask` is `pub(crate)` |
| `crates/ui-egui/src/panels.rs` | `pub(crate) mod solid_fill_props;` |
| `crates/ui-egui/src/panels/layer_props_ui.rs` | `properties`: `solid_fill_props::section` before the gradient branch |

The interface is `crates/ui-egui/src/dialogs/filter_dialog/pigment.rs` (tests beside it) and
`crates/ui-egui/src/panels/solid_fill_props.rs`:

- HDR Toning's dialog opens with A2's Preset row (`preset_row::params_row`, the params-based form of the row) and the
  Method menu; the Local Adaptation rows are shown for it only, Exposure and Gamma are enabled for the methods that use
  them, and Equalize Histogram shows a note instead. The dialog has no Toning Curve row (upstream's spec parser makes
  none for `curve`; presets carry one through).
- Match Color's Load Statistics… and Save Statistics… sit under the source layer; a loaded file is "Statistics:
  {name}" in the Source menu, its numbers under the buttons.
- Replace Color's preview is the Color Range proxy's (`color_range_ui::proxy_mask` with the params Replace Color
  matches with), Selection or Image, laid out as Color Range's dialog lays its preview; a press on it samples through
  `rows::replace_color_sample`, as the canvas does.
- A Solid Color fill layer's Properties show a Color section with its swatch first; a click runs
  `layer.layerContentOptions`, which opens the layer's Color Picker (live preview, Cancel, OK as one step). **A choice
  recorded**: the step keeps upstream's history name "Solid Color", not Photoshop's "Modify Fill Layer" (an upstream
  engine string).

The rows reach the app through private fields (`__hdrPresetAsk`, `__statisticsAsk`, `__previewPick`) that the pump
answers before the dialogs run, and read what it prepares from the egui context's data.

Pigment's own files changed: `presets/adjustments.rs` (the HDR built-ins' `method`), `cmd/adjust_preset_cmds.rs` (an
HDR preset's `method` must be one of the menu's), `dialogs/adjust_editors/preset_row.rs` (the drawing shared by the
value row and the new `params_row`).

### The Preset Manager for every kind

Edit › Presets › Preset Manager… lists and edits the nine libraries Photoshop's dialog shows: brushes, swatches,
gradients, styles, patterns, contours, custom shapes, tool presets and Pigment's adjustment presets (upstream's had
three, as a list with Rename and Delete).

- **Engine**: `edit.presets.presetManager` is in `crates/engine/src/cmd/edit_menu_cmds/preset_manager.rs`, a `Library`
  per kind that delegates to the kind's own commands (`swatches.*`, `gradient.presets.*`, `style.presets.*`,
  `pattern.presets.*`, `layer.layerStyle.contours.*`, `shape.presets.*`, `tool.presets.*`, `adjustment.presets.*`).
  Actions: `list` (names, plus `info.<kind>`: rows with groups and keys, the thumbnail kind, the files Load… reads and
  Save Set… writes, `canReset`, `canMove`), `rename`, `delete` (`indices` for several, all or none), `move` (`to` a
  position, or `toGroup` and `position`), `load` (by extension: `.abr .aco .ase .act .gpl .grd .asl .pat .shc .csh .alv
  .acv .ahu .cha .asv .blw .pcpresets`, and `.tpl` once P2's `tool.presets.importTpl` exists; `replace` empties the
  library first and puts it back if the load fails), `saveSet` (the kind's Photoshop file; brushes, custom shapes and
  tool presets as `.pcpresets`; base64 `data` without a `path`) and `reset` (the kind's reset; brushes, patterns and
  contours have none and refuse it). `customShapes` is the Shapes panel's library (`presets::shapes::all_groups`, the
  Define Custom Shape results as its `Custom Shapes` group), not upstream's storage merge.
- **`gradient.presets.exportGrd`** (`crates/engine/src/presets/gradients/export_grd.rs`) writes gradients as a `.grd`
  through `craft_psd::grd::write`.
- **Interface**: `crates/ui-egui/src/dialogs/preset_manager_ui.rs`, a `StackDialog` over the framework's
  `PresetBrowser`: Preset Type, the five views from the ⚙ menu (kept per kind as `presetManager.<kind>` in `ui.ron`),
  Shift/Cmd multi-select kept by the dialog over the browser's single selection, drag to reorder, Done, Load…, Save
  Set…, Rename…, Delete, Reset {kind}… and Replace {kind}… (both confirmed). Agents drive it with `ui.dialog.set` of
  `kind`, `view`, `selected` and `press`.
- File › Open and drag-and-drop now take `.shc`, `.csh` and Photoshop's adjustment preset files too (through the
  manager's `load`).

| Upstream file | Hook |
|---|---|
| `crates/engine/src/cmd/edit_menu_cmds.rs` | `pub mod preset_manager;`; `preset_manager` imported from it; the command's params string |
| `crates/engine/src/cmd/edit_menu_cmds/presets.rs` | upstream's `PRESET_KINDS`, `preset_names`, `preset_index` and `preset_manager` removed (a comment points to `preset_manager.rs`); `str_or` no longer imported |
| `crates/engine/src/cmd/edit_menu_cmds/tests.rs` | `define_custom_shape_and_preset_manager`: the custom shapes are the last of the Shapes library, the move names its group, the refused kind is an unknown one |
| `crates/engine/src/presets/gradients.rs` | `pub mod export_grd;`; `export_grd::spec()` first in `specs()` |
| `crates/engine/src/cmd/pattern_cmds.rs` | `pattern.export`: without `path` the bytes come back as `data` (and its params string) |
| `crates/automation/src/workspace.rs` | `edit.presets.presetManager` and `gradient.presets.exportGrd` with a `path` in `command_uses_ambient_path` |
| `crates/ui-egui/src/dialogs.rs` | `pub mod preset_manager_ui;`; `preset_manager_ui::take` in `TAKERS`; `preset_manager_ui::answer_prompt` in `PROMPTS` |
| `crates/ui-egui/src/prefs/prefs_ui/dialogs.rs` | the menu item opens `preset_manager_ui::open` |
| `crates/ui-egui/src/prefs/prefs_ui/presets.rs` | `open_manager` kept, `#[cfg_attr(not(test), allow(dead_code))]` |
| `crates/ui-egui/src/preset_files_ui.rs` | `PRESET_EXTS` gains `shc csh alv acv ahu cha asv blw`; `open`'s last arm asks `preset_manager_ui::open_file` |

### Export/Import Presets for every kind

Edit › Presets › Export/Import Presets… writes and reads the nine kinds of the Preset Manager in one `.pcpresets` file
(upstream's had brushes, custom shapes and tool presets).

- **Engine**: `crates/engine/src/cmd/edit_menu_cmds/preset_file.rs`. `PresetFile` gains `swatches` (craft-color's
  `SwatchGroup`s as they are), `gradients`, `styles`, `patterns` (`{id, name, data}`: the pattern with its pixels as a
  base64 `.pat`) with `patternGroups`, `contours` (the library's saved curve objects), `shapes` (the Shapes panel's
  groups; Define Custom Shape results stay in upstream's `customShapes`) and `adjustments` (`{kind, group, name,
  params}`), each left out of the file when empty, so a three-kind export is byte for byte upstream's. `kinds` takes
  the nine ids (unknown ones are refused; the default is still upstream's three). Export leaves out the built-ins as
  shipped unless `includeBuiltins`. Import of the six new kinds appends to the group of the same name and skips a
  preset already there (same data, and the same name or the number an earlier import gave it), so importing twice adds
  nothing; it reads and checks all of them before anything changes. Upstream's three kinds keep upstream's rules
  (replace by name). Swatches in the old `items` shape load through `swatches::upgrade_saved`. A JavaScript Pigment
  `.pigment-bundle` (a ZIP, base64) is imported by Migrate Presets' `import_bundle` (P4, below).
- The **Preset Manager** reads and writes `.pcpresets` for every kind (Save Set… of several adjustment presets writes
  one), through `preset_file::export_kind` with the manager's rows.
- **Interface**: upstream's parameter dialog in `prefs_ui/presets.rs`, with a check box per kind; Import filters
  `.pcpresets` and `.pigment-bundle`.

| Upstream file | Hook |
|---|---|
| `crates/engine/src/cmd/edit_menu_cmds.rs` | `pub mod preset_file;`; `export_import`: `kinds_param`, `..PresetFile::default()` and the `export_kind`/`export_counts` loop on export, `read_data` and `Staged::read`/`apply` on import; the params string |
| `crates/engine/src/cmd/edit_menu_cmds/presets.rs` | `PresetFile`: eight `#[serde(skip_serializing_if = "Vec::is_empty")]` fields |
| `crates/ui-egui/src/prefs/prefs_ui/presets.rs` | `io_kinds`; `io_params` and `open_io` over the nine kinds; `confirm_io`'s kind list and `pick_file_bytes_filtered(["pcpresets", "pigment-bundle"])`, a ZIP sent as base64; the `io_tests` module |

### Tool presets in Photoshop's `.tpl` files

Window › Tool Presets loads, replaces and saves Photoshop tool preset files (`.tpl`), and resets the list, as
Photoshop's panel menu does; File › Open, drag-and-drop and the Preset Manager take `.tpl` too (upstream had no `.tpl`
code).

- **io**: `crates/io/src/tpl_map.rs` (`read_tpl`, `write_tpl`), the layout the JavaScript Pigment 0.5 wrote
  (`8BTP` 1.2, `8BIM` sections `samp`, `patt`, `desc` with a `Prst` list of `toolPreset` objects: `Nm  `, `Tool` with
  Photoshop's tool class and `Opct`, `flow`, `Md  `, `TxtS`, `Brsh` and `pigmentData`). The tips are read through
  craft-psd's `.abr` reader (the section is `.abr` 6.2's) and written by `craft_psd::abr::write_v6` (its `samp` section
  copied out), at 16 bits. `pigmentData` holds the tool preset as the engine keeps it (`format:
  "pigment-tool-preset"`, tips as `{"tplSample": id}`), so Pigment's own files come back exactly; files the JavaScript
  Pigment 0.5 wrote are mapped through `JS_TOOLS` and its option names; Photoshop's keys are mapped when there is no
  `pigmentData`. `TOOL_CLASSES` maps PhotoCraft's tool names to Photoshop's classes (a ui-egui test checks it against
  `Tool::from_name` and `Tool::ALL`). A brush is mapped by `abr_map::brush_from_descriptor`.
- **Engine**: `crates/engine/src/presets/tools/tpl.rs`: `tool.presets.importTpl {"path"|"data", "replace"}` (a preset
  already in the list as it is is skipped, so loading twice adds nothing; a taken name gets " 2"; a brush that
  `tools.setBrush` would refuse is left out with a warning) and `tool.presets.exportTpl {"names"?, "path"?}` (stored tips
  are loaded first). The Preset Manager's `.tpl` load and Save Set… (P1a's dispatch) use them; tool presets now save as
  `.tpl` first there.
- **Interface**: `crates/ui-egui/src/panels/preset_panels/tool_presets_menu.rs`: the Tool Presets panel menu, the
  framework's `PresetFiles` rows Load…, Replace…, Save… for `.tpl` and Pigment's Reset Tool Presets…; Replace… and Reset
  ask first (`StandardPrompt`s answered in `dialogs::PROMPTS`).
- The fixture `crates/io/tests/fixtures/pigment-0.4/wip05-tool-presets.tpl` was written by the JavaScript app's own
  writer (`make-fixture-tpl.mjs` beside it).

| Upstream file | Hook |
|---|---|
| `crates/io/src/abr_map.rs` | `pub fn brush_from_descriptor` (a wrapper of the private `Mapper::preset`) |
| `crates/io/src/lib.rs` | `pub mod tpl_map;` |
| `crates/engine/src/presets/tools.rs` | `pub mod tpl;` |
| `crates/engine/src/presets.rs` | `tools::tpl::specs()` in `specs()` |
| `crates/automation/src/workspace.rs` | `tool.presets.importTpl` (reads a `path` without `data`) and `tool.presets.exportTpl` (writes a `path`) in `command_uses_ambient_path` |
| `crates/ui-egui/src/panels/preset_panels.rs` | `pub(crate) mod tool_presets_menu;` |
| `crates/ui-egui/src/panels/registry.rs` | the `toolPresets` entry is a `PanelEntry` with `rows`, `states` and `run` from `tool_presets_menu` |
| `crates/ui-egui/src/dialogs.rs` | `tool_presets_menu::answer` in `PROMPTS` |
| `crates/ui-egui/src/preset_files_ui.rs` | `PRESET_EXTS` gains `tpl`; `open` sends a `.tpl` to `tool_presets_menu::open_file` |

### Noise gradients

Gradient Type: Noise, as the JavaScript Pigment had it and Photoshop stores it (upstream read only Photoshop's
constant-colour noise fills and kept the raw block for the rest, #6272; `.grd` import skipped noise gradients).

- **Document**: `crates/doc/src/noise_gradient.rs`: `NoiseGradient { roughness, model: Rgb|Hsb|Lab, min, max (four
  channels, alpha last), restrict, transparency, seed }` and the JavaScript app's sampler (`seededRandom` mulberry32,
  `noiseKnots`, Restrict Colors at 85 %), moved here from the `.pigment` importer. `bake()` gives the dense stops: every
  knot, and where straight RGB lines between knots would not draw it (HSB, Lab, Restrict Colors) halves until the middle
  is within a third of a level. One colour (every minimum equal to its maximum) is two stops of exactly that colour.
  `noise: Option<NoiseGradient>` (`#[serde(default, skip_serializing_if = "Option::is_none")]`, so `.pcraft` files and
  the preferences are unchanged without it) on `Fill::Gradient`, `GradientSource` (Gradient Map: its knots are the
  editable stops) and `effects::Gradient` (Gradient Overlay, glows, gradient strokes). The renderers are untouched: the
  stops are the bake; whoever edits the stops drops the noise.
- **io**: `crates/io/src/grd_noise.rs`: the `ClNs` keys of a `Grdn` object (`ShTr`, `VctC`, `ClrS` `RGBC|HSBl|LbCl`,
  `RndS`, `Smth` /4096, `Mnm `/`Mxm ` four longs /100) read and written for `GdFl`, the effects' `Grad` and `.grd`
  files (read again with `craft_psd::descriptor`, as `craft_psd::grd` keeps only the flag; `write_grd` patches
  `craft_psd::grd::write`'s output); the `grdm` noise settings (mode 1, seed, transparency, restrict, roughness /4096,
  model 3/4/6, min/max /32768), written over the knots' stops. A noise gradient whose settings do not parse (HSL, broken
  ranges) keeps upstream's placeholder and raw block. The `.pigment` importer's gradients (`legacy_pigment/gradient.rs`
  `Def::paint`, used by `paint.rs` and `styles.rs`) keep a noise gradient's settings and its Reverse.
- **Engine**: `crates/engine/src/presets/gradients/noise.rs`: `"noise": {"roughness": 0..100, "model", "min", "max",
  "restrict", "transparency", "seed"}` (read over the current settings; `false` makes it solid, the knots becoming stops)
  in `gradient.presets.new`, `select`, `apply`, `stop {"action": "set"}`, `gradient.fill.create`, `set` (and `get`
  reports it), `paint.gradient`, `layer.layerStyle.gradientOverlay`/`stroke` (and `replace`), and a Gradient Map's
  `source`. `GradientPreset.noise` persists in the preferences and in `.pcpresets`; `importGrd` reads noise gradients and
  `exportGrd` writes them.
- **Interface**: `crates/ui-egui/src/tools/gradient_ui/noise.rs`: Gradient Type (Solid, Noise) and, for a noise
  gradient, Roughness, Color Model, a range per channel, Restrict Colors, Add Transparency and Randomize (a step of the
  gradient's generator), drawn with the framework's widgets in the Gradient Editor panel above the stop bar. Each change
  is one command on commit (`gradient.presets.stop` `set` for the tool's gradient, `gradient.fill.set` for a fill layer:
  one history step). The tool gradient's stop bar is hidden for a noise gradient; a fill layer keeps the framework's
  `GradientFillEditor` below (it has no way to hide its stops), showing the bake.

| Upstream file | Hook |
|---|---|
| `crates/doc/src/lib.rs` | `pub mod noise_gradient;` and its `pub use`; `Fill::Gradient.noise`; `Fill::gradient` sets `noise: None` |
| `crates/doc/src/adjust.rs` | `GradientSource.noise` |
| `crates/doc/src/effects.rs` | `Gradient.noise`; `Gradient::default` sets it `None` |
| `crates/vector/src/lib.rs`, `crates/compose/src/gradient_fill.rs` (test), `crates/io/src/affinity.rs`, `crates/io/src/svg.rs`, `crates/engine/src/cmd/vector_cmds/params.rs`, `crates/ui-egui/src/tools/shape_paint_ui.rs` | `noise: _` / `noise: None` in exhaustive patterns and literals (renderers draw the bake) |
| `crates/io/src/lib.rs` | `pub mod grd_noise;` |
| `crates/io/src/blocks.rs` | `fill_from_desc`: `grd_noise::noise_stops` before the placeholder; `fill_to_desc`: `grd_noise::grad_or_noise` for `Grad` |
| `crates/io/src/effects_map.rs` | `gradient_from`: `grd_noise::noise_stops`; `gradient_keys`: `grd_noise::grad_or_noise` |
| `crates/io/src/adjust_map.rs` | `parse_gradient_map`: `grd_noise::grdm_noise` before the stop-count check; the `grdm` writer patches a noise source's settings in (`grd_noise::patch_grdm`) |
| `crates/io/src/gradient_bake.rs` | `bake_source`: a noise source bakes its settings |
| `crates/engine/src/presets/gradients.rs` | `pub mod noise;`; `GradientPreset.noise`; `to_json`, `from_params`, `tool_preset`, `preset_param`, `select`, `apply`, `new_preset` and `apply_preset_stop` take `noise`; `with_transparency` drops it (transparency stops of their own make it solid); the params strings |
| `crates/engine/src/presets/gradients/export_grd.rs` (P1a's) | `to_grd` flags noise; `export` writes through `grd_noise::write_grd` |
| `crates/engine/src/cmd/gradient_fill_cmds.rs` | `preset_param` takes `noise`; `apply_set` ends with `noise::apply_fill_params`; `new_layer` keeps the preset's noise; `apply_stop` drops it; `describe_fill` reports it; the params strings |
| `crates/engine/src/cmd/preset_import_cmds.rs` | `import_grd` reads `grd_noise::grd_noise` and imports noise gradients; the warning names what is still skipped |
| `crates/engine/src/layer_style.rs` | `gradient()` through `noise::effect_params`; `overlay_stroke` takes `noise`; the Gradient Overlay arm calls `noise::after_effect_edit`; the params strings |
| `crates/engine/src/adjust_params.rs` | `source_params` reports noise; `gradient_source` takes `noise` |
| `crates/engine/src/cmd/paint_cmds.rs` | the `paint.gradient` params string |
| `crates/engine/src/cmd/edit_menu_cmds/preset_file.rs` (P1b's) | `tidy_gradient` rebakes a noise gradient |
| `crates/engine/tests/panic_hunt.rs` | two param sets with adversarial noise settings |
| `crates/io/src/blocks/tests.rs` | `variable_or_transparent_noise_stays_a_fill_with_the_placeholder_ramp`: the preview is the bake now; an HSL noise gradient keeps the placeholder |
| `crates/engine/src/cmd/preset_import_cmds.rs` (tests) | `grd_import_adds_a_gradient_group`: the noise gradient imports |
| `crates/io/tests/it/main.rs` | `mod psd_noise_gradients;` |
| `crates/ui-egui/src/tools/gradient_ui.rs` | `mod noise;` |
| `crates/ui-egui/src/tools/gradient_ui/editor.rs` | `show`: `noise::show` for the tool gradient; the stop bar only when solid |
| `crates/ui-egui/src/tools/gradient_ui/properties_panel.rs` | `show`: `noise::show` for the layer above the framework's rows |
| Test literals: `crates/{compose,vector}/src/tests.rs`, `crates/format/tests/it/{common/mod,roundtrip}.rs`, `crates/gpu/tests/it/parity.rs`, `crates/io/src/{adjust_map,blocks}/tests.rs`, `crates/engine/src/cmd/vector_cmds/tests.rs`, `crates/ui-egui/src/canvas/triangle_alt_eyedropper_tests.rs`, `crates/ui-egui/src/tools/vector_ui/paint_tests.rs` | `noise: None` / `noise: _` |

### Migrate Presets from Pigment 0.4

Edit › Presets › Migrate Presets brings the presets of the JavaScript Pigment (0.1 to 0.5): Photoshop's item imports
an earlier version's presets, and for Pigment the earlier versions are the Electron app. Upstream's command merged
another PhotoCraft presets or preferences JSON; that still works.

- **io**: `crates/io/src/legacy_pigment/presets.rs` (`pub mod presets`), the public face of the document importer's
  mappers for one preset at a time: `gradient` (stops with their foreground/background references, opacity, noise;
  a gradient whose midpoints are moved is sampled), `style`, `shape` (into the Shapes library's 0..100 box), `path`,
  `adjustment`, `contour`, `pattern` (a PNG side file) and `brush`, the new `legacy_pigment/brush.rs` after the JS
  `normalizeBrush` schema (tip, sampled tip from its side file, every Brush Settings section, the tool's opacity, flow,
  blend and smoothing; Pigment 0.4's flat presets). `gradient.rs` keeps a stop's `{ref}` (`StopRef`) and has
  `Def::preset`; `styles::contour` is `pub(crate)`. `tpl_map::js_tool_preset` maps a JS tool preset with P2's table.
- **Engine**: `crates/engine/src/cmd/migrate_cmds/legacy.rs`. `edit.presets.migratePresets {path}` with `path` a
  directory reads the JS preset store (`<kind>.json`, `:` as `__`, side files in `<kind>/`; the folder itself, or the
  settings folder holding `presets/`) and `settings.json` (in the folder, or beside a `presets` folder); with a ZIP,
  a `.pigment-bundle` (`import_bundle`, also called by Export/Import Presets' Import). Built-ins as shipped (`{ref}`)
  are left out. Swatches, gradients, styles (and the patterns they paint with), patterns, contours, shapes and
  adjustment presets go through P1b's `Staged` merge one kind at a time; brushes and tool presets are merged the same
  way here (same data under its name or an import's number: skipped). `adjustment:<kind>` → A1's adjustment presets
  (`file_params`, HDR Toning's Strength /100); `settings.json`: `brushPresets` and `swatches` (Pigment 0.4's own),
  `adjust.autoOptions` → A3's options saved as the defaults, `adjust.curvesDisplay` → A4's Curve Display Options,
  `actions` reported, not converted. Reply `{migrated, found, added, unchanged, skipped: [{kind, name, reason}],
  notes}`; migrating twice adds nothing. Without `path` it is an error: the engine never looks for the old folder.
- **App**: `apps/photocraft/src/app_dirs/legacy.rs` `legacy_pigment_dir()` (Electron's `userData` + `presets`, by the
  platform rule, not `PIGMENT_*` or portable mode), passed to the shell as `Services::legacy_presets_dir`.
- **Interface**: `crates/ui-egui/src/dialogs/migrate_presets_ui.rs`: the menu item asks "Migrate presets from
  Pigment 0.4 at {folder}?" (a `StandardPrompt`) when that folder exists, else opens a folder dialog; the status line
  says "{n} presets migrated." (and what was not) or "No Pigment 0.4 presets were found.".

| Upstream file | Hook |
|---|---|
| `crates/engine/src/cmd/migrate_cmds.rs` | `mod legacy; pub use legacy::import_bundle;`, `bad`; `migrate`: a folder → `legacy::migrate_folder`, a ZIP → `import_bundle`, no `path` → "no Pigment 0.4 presets folder given"; the params string |
| `crates/engine/src/cmd/edit_menu_cmds.rs` | `export_import`'s import: `preset_file::bundle_bytes` → `migrate_cmds::import_bundle` with the checked kinds |
| `crates/engine/src/presets/tools/tpl.rs` (P2's) | `preset_of` is `pub(crate)` |
| `crates/engine/src/cmd/edit_menu_cmds/preset_file.rs` (P1b's) | `bundle_bytes`; its test of the bundle refusal now expects a damaged bundle's error |
| `crates/io/src/tpl_map.rs` (P2's) | `js_tool_preset` |
| `crates/engine/tests/it/main.rs` | `mod migrate_pigment_04;` |
| `apps/photocraft/src/app_dirs.rs` | `mod legacy; pub use legacy::legacy_pigment_dir;` |
| `apps/photocraft/src/services.rs` | `legacy_presets_dir: crate::app_dirs::legacy_pigment_dir()` |
| `crates/ui-egui/src/services.rs` | `Services::legacy_presets_dir` |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod migrate_presets_ui;`; `migrate_presets_ui::answer_prompt` in `PROMPTS` |
| `crates/ui-egui/src/prefs/prefs_ui/dialogs.rs` | `invoke`: the menu item without params opens `migrate_presets_ui::open` |
| `crates/ui-egui/src/prefs/prefs_ui/presets_io_tests.rs` (P1b's) | the damaged bundle's status names "not a Pigment bundle" |

### Opening AVIF

File › Open reads AVIF, as the JavaScript Pigment did through Chromium (8-bit sRGB only there). Pigment has no
reader of its own: craft-image-codecs at the pinned craft-libs revision has a full AVIF decoder (`avif-decode`:
the primary `av01` item or a `grid`, 8/10/12-bit, 4:2:0/4:2:2/4:4:4/monochrome, alpha, `clap`/`irot`/`imir`,
ICC and `nclx`, Exif and XMP; PQ and HLG as linear 32-bit float; bounded for hostile files) over craft-video's
pure-Rust AV1 decoder, which upstream leaves off. Pigment switches it on.

- **io**: `crates/io/Cargo.toml` feature `avif = ["photocraft-codecs/avif-decode"]`, in `default`, so the app, the
  CLI, the web build and every test build have it (on wasm32 the decoder compiles to nothing and AVIF stays
  unreadable). No route is added: AVIF is not a document format, so it takes the flat path, where
  `codecs::detect` names it from its `ftyp` brand, `decode_limits` bounds it and `cicp_profile`/`hdr_fallback`
  tag its colour as for HEIF. The batch folder listing (`file_cmds/paths.rs` `openable_name`) and Batch's "same
  format" (`batch_run.rs` `same_format`: read only, so PSD) follow the codec's caps by themselves. Writing AVIF is
  out of scope (the JavaScript app could not either).
- **Interface**: `.avif` in File › Open's All Formats and an "AVIF" file type.
- **Tests**: `crates/io/tests/it/avif.rs` over `crates/io/tests/fixtures/avif/` (its README names the encoder,
  FFmpeg 6.1 with libaom, the commands, and `make-containers.py`, which builds the grid, `irot` + XMP and
  oversized-`ispe` containers FFmpeg cannot write).

| Upstream file | Hook |
|---|---|
| `crates/io/Cargo.toml` | `default = ["avif"]`, `avif = ["photocraft-codecs/avif-decode"]` |
| `Cargo.toml` (workspace) | `[workspace.metadata.cl.expected_features]`: `photocraft-io` gains `avif` and `default` |
| `Cargo.lock` | `craft-video` and `craft-media` (craft-libs, same revision) |
| `crates/ui-egui/src/file_dialog/filters.rs` | `"avif"` in `OPEN_EXTS`; `("AVIF", &["avif"])` in `OPEN_FILTERS` |
| `crates/engine/src/cmd/file_cmds/tests.rs` | `folder_listing_takes_every_format_photocraft_opens`: `a.avif` is openable when `Format::Avif.caps().read` (was: never) |
| `crates/io/tests/it/main.rs` | `mod avif;` |
| `docs/file-format-parity.md`, `README.md` | the AVIF row and sentence say Pigment reads it |

### Targa variants, GIF in Export As, Color Lookup Table formats

**Targa.** Upstream reads Targa through the `image` crate, which opens nearly every file. Pigment opens the rest
as the JavaScript Pigment did (`shared/pixels/tga.js`), through craft-tga (craft-libs, the pinned revision):
`crates/io/src/tga_more.rs` sends a 16-bit true-colour file whose descriptor says one attribute bit (alpha; the
`image` crate drops it) and a colour map with 16-bit indices into 15-bit entries (the `image` crate refuses it) to
craft-tga, and falls back to craft-tga when the `image` crate fails on any other Targa (its error is kept when
craft-tga fails too). The picture comes back as RGBA8 when a pixel is not opaque, else RGB8, so upstream's
`apply_flat_format` turns the alpha into "Alpha 1" as for a 32-bit file. 32-bit files still go the old way, so
upstream's Photoshop-measured rule (#2225: the fourth byte is "Alpha 1" even when the header declares no alpha) holds.
The codecs' detector expects 8-bit indices, so a footerless file with 16-bit ones is recognised by craft-tga's
sniff (which wants a Targa extension). Writing stays 24/32-bit (craft-tga writes 8-bit layouts only; the
JavaScript app did not write 16-bit either). Tests: `crates/io/tests/it/targa_variants.rs` (files built byte by
byte) and `tga_more::tests`.

| Upstream file | Hook |
|---|---|
| `Cargo.toml` (workspace), `crates/io/Cargo.toml`, `Cargo.lock` | `craft-tga` (craft-libs, same revision) |
| `crates/io/src/lib.rs` | `mod tga_more;` |
| `crates/io/src/flat.rs` | `import_flat_impl_with_options`: the format is `codecs::detect(..)` or `tga_more::sniff`, and the decode goes through `tga_more::decode` |
| `crates/io/tests/it/main.rs` | `mod targa_variants;` |
| `docs/file-format-parity.md` | the Targa row |

**GIF in Export As.** File › Export › Export As offers GIF after JPG, with Transparency as its only option, as
Photoshop's Export As and the JavaScript Pigment had it. No encoder of Pigment's own: Export As writes through
`photocraft_io::export(doc, "x.gif", …)`, the GIF encoder Save As uses (adaptive 256 colours), and Transparency off
flattens on white as for the other formats. An Export As preset with GIF saves (the engine's preset formats list it).
Tests: `crates/ui-egui/src/dialogs/export_dialog/gif_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/ui-egui/src/dialogs/export_dialog.rs` | `("gif", "GIF")` in `FORMATS` (8 entries); `dialog_formats` inserts `ExportFormat::new("gif", "GIF").transparency(true)` after JPG; `mod gif_tests;` |
| `crates/engine/src/cmd/export_preset_cmds.rs` | `"gif"` in `FORMATS` and in `file.export.presets.save`'s params string |

**Color Lookup Tables in four formats.** File › Export › Color Lookup Tables writes `.3dl`, `.cube`, `.csp` and an
ICC profile at once, as Photoshop does, one file each with the path's base name; with a Description (upstream's
`title`), a Copyright, Use lowercase file extensions and Quality (Poor 7, Low 17, Medium 33, High 64, Maximum 256, or
Custom grid points). The JavaScript Pigment wrote `.cube` and `.3dl`. The table is baked once
(`file_cmds/export.rs` `bake_table`, split out of upstream's `bake_cube_layers`, in bands of blue slices of at most
4 Mpx, so 256 points do not need a 268 MB lattice), and `crates/engine/src/cmd/file_cmds/lut_writers.rs` writes:
`.cube` through upstream's `write_cube_export` (a `#Copyright:` line under `#Created by:` when there is one, so
without a copyright the file is upstream's byte for byte); `.3dl` as the JavaScript `write3dl` (10-bit ramp, 12-bit
codes, blue fastest) plus the `3DMESH`/`Mesh <k> 12` header for 2^k + 1 grids, which craft-cms's `parse_3dl` reads
back; `.csp` (`CSPLUTV100`, identity pre-LUTs, metadata); and an RGB → RGB DeviceLink ICC (`mAB` A2B0 = identity
curves, the CLUT, identity curves; `desc`, `cprt`). craft-cms's encoder writes the PCS field as XYZ or Lab only, so the
header's connection space is set to `RGB ` after encoding and the profile ID stamped again with `craft_cms::profile_id`.
craft-cms holds at most 16 Mi CLUT values, so the ICC grid is at most 177 points: a larger table is resampled
(trilinear) and the result's `iccSize` says so. ICC is refused for CMYK and Lab documents (Photoshop writes an
abstract Lab profile there; not built). Writing takes 2 to 256 points; craft-cms's 129 cap (`MAX_SIZE`) still holds
for reading, so our own reader reads back tables up to 129. New params: `formats` (default `["cube"]`), `copyright`,
`lowercase` (default true); every upstream key and result key is kept (`path` is the first file, `files` lists them).
The form's Quality and format check boxes are folded into `size` and `formats` by
`crates/ui-egui/src/dialogs/lut_export_ui.rs` `fold`, an arm of the Pigment `match` in
`dialogs/filter_dialog/pigment.rs` `command_params_of` (where F1's File Info fix-up goes too). Upstream's form
offered Grid Size 2..256 while the engine refused more than 129; both say 256 now. Tests:
`file_cmds/lut_writers_tests.rs` (each format read back, copyright, four files, lowercase, 256 points in bands, ICC
cap, CMYK/Lab refusal, bad params) and `dialogs/lut_export_ui_tests.rs` (rows, fold, OK writes the ticked files).

| Upstream file | Hook |
|---|---|
| `crates/engine/src/cmd/file_cmds.rs` | `mod lut_writers;`; the `file.export.colorLookupTables` params string |
| `crates/engine/src/cmd/file_cmds/export.rs` | `bake_cube_layers` calls `bake_table` (the bake moved there, banded); the size check takes `lut_writers::MAX_EXPORT_SIZE` (256); the result comes from `lut_writers::export` |
| `crates/engine/src/cmd/file_cmds/tests.rs` | `selected_cube_validation_is_explicit_and_never_mutates_the_document`: `{"size": 257}` is refused (was 130) |
| `crates/ui-egui/src/menus/view_cmds/dialogs.rs` | the form arm's rows are `lut_export_ui::rows(..)` |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod lut_export_ui;` |
| `docs/parity/README.md`, `docs/user/guides/export-an-image.md` | the Targa, GIF and LUT rows; GIF and Color Lookup Tables in the guide |

### File Info: Rating, Origin, IPTC, IPTC Extension, GPS Data, Raw Data and the fuller Camera Data

Photoshop's File Info tabs beside upstream's Basic, as the JavaScript Pigment had Rating, Credit and Source and its
17 EXIF tags. Upstream's `file_cmds/info.rs` keeps the eight keys it owns (title, author, authorTitle, description,
keywords, copyright, copyrightStatus, copyrightUrl) and its own XMP reader and writer, so its fixes stay in one
place. `crates/engine/src/cmd/file_cmds/info_more.rs` adds the rest of `file.fileInfo`'s keys (`FIELDS`: rating,
descriptionWriter, the Origin tab, IPTC Core with creator contact info and alt text, IPTC Extension with locations,
releases, licensing, registry and artwork structures), read with `craft_metadata::parse_xmp_with` and written by
serializing only the changed keys into a fresh packet (`crates/io/src/file_info_xmp.rs`) merged into the document's
with `craft_metadata::merge_xmp`, which keeps every other property byte for byte (so an unchanged field leaves the
packet alone). It also reports read-only `created`, `modified`, `application`, `format`, `gps`, `raw` (the packet),
`history`, `dynamicMedia` (`xmpDM:`), `dicom`, and eleven more Camera Data keys after upstream's nine
(`CAMERA_MORE`: exposure program, metering, flash, bias, white balance, lens make, serial number, software, IFD0 date,
pixel dimensions, orientation). A lone object for a list of structures edits its first item (the dialog shows one).
IPTC-IIM: `crates/io/src/iptc_iim.rs` maps Photoshop's record-2 datasets to the XMP fields, writes a UTF-8 stream
(keeping the old stream's unmapped datasets), rewrites resource 1028 inside the "File Info" edit only when a mapped
field changed (so an unchanged PSD saves byte-identical), keeps a flat file's 1028 on open and seeds the XMP of a
file that has IIM but no XMP, and puts 1028 into a JPEG export's APP13 when Metadata is All (the encoder writes none).
Tests: `file_cmds/info_more_tests.rs`, `crates/io/tests/it/file_info_iim.rs`, the unit tests of the two io modules.

| Upstream file | Hook |
|---|---|
| `crates/engine/Cargo.toml`, `crates/io/Cargo.toml`, `Cargo.lock` | `craft-metadata` (already a workspace dependency) |
| `crates/engine/src/cmd/file_cmds.rs` | `pub mod info_more;`, `mod info_more_tests;`, the `file.fileInfo` params string (the new keys appended) |
| `crates/engine/src/cmd/file_cmds/info.rs` | `file_info`: the `edits` test also asks `info_more::owns`; after upstream's write `info_more::write(new, p)?`; inside the edit `iptc_iim::sync_resource(..)`; after the read `info_more::read(&mut info, &d.doc)` |
| `crates/io/src/lib.rs` | `pub mod file_info_xmp;`, `pub mod iptc_iim;`; the flat export's result goes through `iptc_iim::with_app13` |
| `crates/io/src/flat.rs` | `iptc_iim::on_import(..)` beside the two guide reads |
| `crates/io/tests/it/main.rs` | `mod file_info_iim;` |

The dialog (`crates/ui-egui/src/dialogs/file_info_ui.rs`) stays upstream's hosted parameter form, so upstream's tests
that drive it by key still hold: a first row draws a tab strip (Basic, Camera Data, Origin, IPTC, IPTC Extension, GPS
Data, Raw Data, and Audio/Video Data, DICOM and Photoshop when the file has them) and keeps the tab in the `tab`
field; every other row is `visible_when` its tab. Basic has upstream's eight rows (same keys), the Rating stars
(`craft::ui::choice::Rating`; a rejected −1 stays unless a star is clicked) and the read-outs; Camera Data keeps
upstream's `camera/<label>` rows and adds Pigment's. Structures are flat rows with slashed keys (a list of structures
shows its first item), lists are one field split on `;`, Raw Data has Copy. `file_info_ui::nest` drops the tab and
read-only rows and folds the slashed keys: an arm of the Pigment `match` in `dialogs/filter_dialog/pigment.rs`
`command_params_of`, so upstream's `filter_dialog.rs` needs no new line. Tests: `dialogs/file_info_ui_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/ui-egui/src/menus/view_cmds/dialogs.rs` | `file_info_form`'s body is `crate::dialogs::file_info_ui::form(app)` |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod file_info_ui;` |
| `docs/parity/README.md`, `docs/user/guides/open-and-save-files.md` | the four File Info rows; a File Info section in the guide |

### Select › Similar Layers

Photoshop's Select › Similar Layers, which the JavaScript Pigment had (`layer:select-similar`): every layer, inside
groups too, of the kinds of the selected layers (pixel, type, shape, adjustment of any kind, fill of any kind, smart
object, group: `LayerContent::kind_name`). The Background joins only when it was selected (as Select › All Layers
leaves it out); the active layer stays active; no history step. `crates/engine/src/cmd/similar_layers_cmds.rs`
(`select.similarLayers`, menu `["Select"]`, so the menus build its row themselves; `menu_catalog.rs` is not touched),
placed after Deselect Layers, where Photoshop has it. Tests: `similar_layers_cmds/tests.rs`,
`crates/ui-egui/src/similar_layers_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/engine/src/cmd.rs` | `pub mod similar_layers_cmds;` and `v.extend(similar_layers_cmds::specs());` beside the generative AI lines |
| `crates/ui-egui/src/menus/items.rs` | `PLACE_AFTER`: `("select.similarLayers", "select.deselectLayers")` |
| `crates/ui-egui/src/lib.rs` | `#[cfg(test)] mod similar_layers_tests;` (the menu placement test) |
| `docs/parity/README.md` | the Select Similar Layers row |

### The operating system's recent documents

Files opened or saved go on the system's recent lists too, as the JavaScript Pigment's Electron
`app.addRecentDocument` did: only while the in-app list is on (Recent File List Contains above 0), never for a file in
the crash-recovery folder. `crates/ui-egui` stays platform-free: `Services::note_recent` (`Some(path)` notes a file,
`None` clears Pigment's own entries) is called from `push_recent` and `clear_recent` through
`crates/ui-egui/src/recent_os.rs`; `remove_recent` (one file off the Home screen) leaves the OS lists alone. The
desktop's closure is `apps/photocraft/src/os_recent.rs`:
- **Windows**: `SHAddToRecentDocs(SHARD_PATHW, path)`. The app crate forbids `unsafe`, so the call is
  `photocraft_tablet::windows::add_recent_document`, in the workspace's one `unsafe` helper crate (marked section at
  the end of `crates/tablet/src/windows.rs`). No per-app clear exists (`SHAddToRecentDocs(0, NULL)` clears every
  app's), so Clear Recent leaves Windows' list alone. The Jump List needs the shell to tie the process to an
  AppUserModelID; Pigment keeps Windows' implicit one (`app_icon.rs`), so Recent gets the entries and the Jump List may
  not: to check on Windows.
- **macOS**: `NSDocumentController::sharedDocumentController(mtm).noteNewRecentDocumentURL(..)`, safe objc2 calls on
  the main thread (skipped off it). No clear (AppKit's `clearRecentDocuments:` clears the app's whole list, which is
  Pigment's own, but it is an `unsafe` binding; left out).
- **Linux and the BSDs**: a bookmark in `$XDG_DATA_HOME/recently-used.xbel` (default `~/.local/share`), GLib's
  layout: `mime:mime-type`, application `Pigment`, exec `'pigment %u'`, `added`/`modified`/`visited`. Edited as text so
  every other application's bookmark stays byte for byte; a file already listed gets fresh times and Pigment's entry
  beside the others'; at most 500 bookmarks name Pigment; written with `photocraft_format::atomic_write` under an
  `flock` on the file, on a thread of its own. A file that doesn't declare GLib's namespaces, is over 32 MiB or can't be
  written is left alone, quietly. Clear Recent takes Pigment's bookmarks out (only Pigment's entry when another app
  also lists the file). In the Flatpak, `$XDG_DATA_HOME` is the sandbox's own unless the manifest grants
  `xdg-data/recently-used.xbel`.
Tests: `crates/ui-egui/src/recent_os.rs` (the hook is called, and not with the list off), `apps/photocraft/src/os_recent/tests.rs`
(the xbel writer on temporary folders, parsed back by craft-xml), `crates/tablet/src/windows.rs` (the wide path, a
missing file; Windows only).

| Upstream file | Hook |
|---|---|
| `crates/ui-egui/src/services.rs` | `Services::note_recent` (one field; `Default` is derived) |
| `crates/ui-egui/src/app/files.rs` | `push_recent`: `crate::recent_os::note(self, path)`; `clear_recent`: `crate::recent_os::clear(self)` |
| `crates/ui-egui/src/lib.rs` | `pub mod recent_os;` (`NoteRecentFn`, the field's type, lives there) |
| `apps/photocraft/src/main.rs` | `mod os_recent;` |
| `apps/photocraft/src/services.rs` | `native`: `let recovery = recovery_dir();` once, `note_recent: Some(crate::os_recent::service(recovery.clone()))`, `..recovery_services(recovery)` |
| `apps/photocraft/Cargo.toml` | macOS features: `NSString`, `NSURL` (objc2-foundation), `NSDocumentController` (objc2-app-kit) |
| `crates/tablet/src/windows.rs` | `SHAddToRecentDocs` (shell32), `add_recent_document`, `recent_document_wide`, one test |
| `docs/parity/README.md`, `docs/user/guides/open-and-save-files.md` | the recent documents row; the recent-lists sentence |

### Default Actions and Insert Conditional

**Default Actions.** Photoshop and the JavaScript Pigment (`renderer/lib/actions/defaults.js`) start with a set
called "Default Actions"; upstream's Reset Actions restores a set of two (Invert Colors, Desaturate) under its own
name. `crates/engine/src/cmd/actions_default.rs` holds Photoshop's set as Pigment commands: the JavaScript app's ten
(Vignette (selection), Frame Channel – 50 pixel, Wood Frame – 50 pixel, Cast Shadow (type), Water Reflection (type),
Custom RGB to Grayscale, Molten Lead, Sepia Toning (layer), Quadrant Colors, Gradient Map) translated step by step,
plus Make Clip Path (selection) and Mixer Brush Cloning Paint Setup, in Photoshop's order. Left out, with why, in the
module's header: Save As Photoshop PDF (a played Save As writes its recorded path; the player does not open the Save
As dialog), the Mixer Brush tool switch (choosing a tool is not a step), Cast Shadow's slant (Free Transform's
relative form has no skew). The names stay English, as in Photoshop's shipped file: the framework's Actions panel draws
action and set names itself, with no host hook to translate them.
- **The set's name** is "Default Actions" (the owner's choice, Nov 28): `BASICS_SET` takes `actions_default::SET`.
  The rebrand script needs no change (the line no longer holds a product name). To undo: `BASICS_SET =
  "Pigment Basics"`, and the two upstream test edits below go back to naming the constant either way.
- **Reset Actions…** restores the set (`library_commands::basics` builds its file from `default_file(set)`); Append
  numbers it ("Default Actions 2") as before.
- **First launch:** the desktop app calls `actions_default::seed_on_first_launch()` before it opens the preset store.
  A store with neither `actions.json` nor the brush index (`index.json`) then opens with the set, and writes
  `actions.json` at once, so a later brush change does not make the set vanish. A store whose `actions.json` exists
  (Clear All Actions leaves it empty) is never seeded, and deleting the set is kept, as Photoshop does (the JavaScript
  app re-created it). Tests, the CLI and the web app never set the flag, so upstream's
  `a_store_directory_that_does_not_exist_yet_opens_without_warnings` still opens an empty list.

**Insert Conditional…** The engine already played and round-tripped `actions.conditional` (33 conditions); the
framework's Actions menu has no row for it. `crates/ui-egui/src/panels/actions/conditional.rs` adds one, an
`ActionsExtraCommand` (`#[derive(CommandSet)]`, prefix `pigmentActionsPanel`: the derive takes a single lower-camel segment) spliced right after Insert Stop…, with
Insert Stop…'s state. Its dialog, Conditional Action, has If Current (the conditions in Photoshop's and the JavaScript
app's words), Then Play Action and Else Play Action (the panel's actions, or None), and inserts the step after the
selected step or last in the selected action. Editing: the framework's list has no double-click on a step, so
**Record Again** on a conditional step opens the dialog on its values (Record Again would otherwise replay the
condition and the branch it picks on the document); OK deletes the step and inserts the new one at the same place,
two list edits, no document history (the step's own include/dialog flags are reset; the others' are kept).
Tests: `crates/engine/src/cmd/actions_default/tests.rs`, `crates/ui-egui/src/panels/actions/conditional_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/engine/src/cmd.rs` | `pub mod actions_default;` |
| `crates/engine/src/cmd/actions_edit_cmds/library_commands.rs` | `BASICS_SET = crate::commands::actions_default::SET`; `basics` returns `actions_default::default_file(set)`; the `use` line loses `Action` and `ActionStep`; a comment's example name |
| `crates/engine/src/cmd/actions_edit_cmds/library_commands/tests.rs` | `reset_appends_a_numbered_set_and_persists_it` and `pre_attachment_replacement_persists_without_reloading_disk_and_keeps_undo` name the set through `BASICS_SET` and the actions through `default_actions(BASICS_SET)` instead of "Pigment Basics", Invert Colors and Desaturate |
| `crates/engine/src/cmd/actions_edit_cmds.rs` | `actions.reset`'s params text: "Restores the Default Actions set" |
| `crates/engine/src/preset_store.rs` | `load_actions`: the missing-file arm returns `actions_default::first_launch(backend)` instead of an empty list |
| `apps/photocraft/src/main.rs` | `actions_default::seed_on_first_launch()` before `open_dir_async` |
| `crates/ui-egui/src/panels/actions.rs` | `pub(crate) mod conditional;`, `#[cfg(test)] mod conditional_tests;`, a `RecordAgain` arm guarded by `conditional::is_conditional` before upstream's |
| `crates/ui-egui/src/panels/actions/menu.rs` | `panel_rows`: `conditional::splice`; `states`: `conditional::add_state`; `run_fired`: `conditional::run_fired` first |
| `crates/ui-egui/src/panels/actions/menu_tests.rs` | `rows()` skips rows that are not the framework's `ActionsPanelCommands` (`filter_map`) instead of expecting every row to be one |
| `crates/ui-egui/src/dialogs.rs` | `PARAM_FAMILIES`: `crate::actions::conditional::FAMILY` after Insert Stop's |

### The Info panel's readout modes and 16-bit and 32-bit values

Photoshop's Info panel has two colour readouts, each in one of ten modes (Actual Color, Proof Color, Grayscale, RGB
Color, Web Color, HSB Color, CMYK Color, Lab Color, Total Ink, Opacity), a mode per Color Sampler, 16-bit values in
0–32768 or 0–65535 and floats in 32-bit documents; the JavaScript Pigment had the second readout's CMYK/Lab/HSB and the
deep values (`renderer/lib/panels/info.js`, `renderer/lib/depth.js`). The framework's `InfoPanel` (pinned craft-libs)
draws fixed 8-bit RGB and CMYK lines, so `crates/ui-egui/src/panels/info_readout.rs` draws Pigment's own grid, in the
same layout (two name/value columns, the Ruler tool's measure, X/Y beside W/H, `Doc: …`, the samplers; the
framework's `InfoWords` for its labels), whenever the readouts are not the framework's: `info_readout::custom` is
`None` (the framework draws) for an 8-bit document whose first readout is RGB Color or Actual Color of an RGB-like
document, second CMYK Color, no sampler with a mode of its own, and without a document.
- **Modes**: the panel menu's First Color Readout ▸ and Second Color Readout ▸ (radio rows, `InfoPanelCommand`,
  prefix `infoPanel`; the framework's grid has no clickable eyedropper label) and Panel Options…, which also has the
  16-bit range and a mode per Color Sampler (by index; "Same as the Panel" shows the two readouts). Units & Rulers…
  in the same menu opens the preference the X/Y and W/H cells use (Photoshop's Mouse Coordinates), instead of a copy.
- **Values**: Actual is the document's own channels (RGB; K for Grayscale, Bitmap and Duotone; CMYK; Lab); RGB in the
  depth's scale (0–255, 0–32768 or 0–65535, 32-bit floats with four decimals, not clamped); Proof Color through View ›
  Proof Setup's profile, whether Proof Colors is on or not (CMYK, RGB or gray numbers; the transform is cached);
  CMYK and Total Ink through the document's CMYK profile, as the framework's CMYK; Lab, HSB, Web and Grayscale of the
  composite clamped, as sRGB (upstream's Lab documents composite through `srgb_to_lab` too). Whole numbers like the
  framework's CMYK; HSB, Total Ink and Opacity carry ° and %.
- **Deep sampler values**: `view.colorSamplers.list` (and `add`/`move`) report `float`, the unrounded RGBA
  (`sampler_cmds::deep_readout`); the grid reads it.
- **Saved** as JSON in `Preferences.dialogs["infoPanel"]` (`{"first","second","sixteenBit","samplers":[mode|""]}`; no
  nulls, the file is TOML), as the Histogram panel keeps its options, and read from there each frame, so nothing is
  restored at launch and `prefs.rs` is not touched.
Tests: `crates/ui-egui/src/panels/info_readout_tests.rs`, `crates/engine/src/cmd/sampler_cmds/deep_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/ui-egui/src/panels/info.rs` | `info_panel`: `if let Some(o) = super::info_readout::custom(app) { return super::info_readout::show_panel(..) }` after `sampler_rows` |
| `crates/ui-egui/src/panels.rs` | `pub(crate) mod info_readout;` |
| `crates/ui-egui/src/panels/registry.rs` | the `info` entry gets `rows`/`states`/`run` from `info_readout` |
| `crates/ui-egui/src/dialogs.rs` | `PARAM_FAMILIES`: `crate::panels::info_readout::FAMILY` after Insert Conditional's |
| `crates/engine/src/cmd/sampler_cmds.rs` | `deep_readout` (new fn), `"float"` in `point_json`, the list's params text, `#[cfg(test)] mod deep_tests;` |
| `docs/parity/README.md`, `docs/user/guides/adjust-colors-with-adjustment-layers.md` | the two Info panel rows; "Read the colours in the Info panel" |

### Pen tablets: Windows Ink tilt and rotation, the tip turning with the pen, the stylus wheel

The JavaScript Pigment got tilt, `twist` and `tangentialPressure` from Chromium's pointer events on every platform.
None of this is confirmed on a real pen yet: the checks to make are listed in `docs/hardware-parity.md`, "Pigment:
to check on hardware".
- **Windows Ink tilt and rotation.** winit delivers a Windows Ink pen as touch input with the pressure only, and the
  framework gives a pass with touch events the touch's force as the pen's reading, whatever the stylus feed holds
  (craft-libs `ui-contract/src/runtime/egui/input.rs` `pointer_read`), so a sample written into the feed (the
  spec's plan) would never reach the canvas. Instead the pointer hooks, which already call `GetPointerPenInfo` for
  the barrel button and the eraser end, read the whole `POINTER_PEN_INFO` (`read_pen_info`) and keep the pen's
  reading while the pen is the last pointer (`handle_pen_message`, `pen_pose`; a finger or the pen leaving clears
  it). The pure mapping (`penMask` bits, pressure / 1024, tilt in degrees, clockwise rotation) is
  `crates/tablet/src/ink.rs` (`sample_from_pen_info`, `next_pose`), tested on every platform. The app's
  `Services::pen_extras` reads it once per frame (`crates/ui-egui/src/pen_extras.rs`), and `Stylus::record_pointer`
  adds its tilt and rotation to a reading that has none; the pressure stays winit's (the same field). Under WinTab
  the Windows Ink reading stays out.
- **#1301: the tip turns the way the pen turns.** Every platform reports the barrel rotation clockwise (W3C `twist`,
  Windows Ink, WinTab, `photocraft_tablet::Sample`); the brush engine's angles are counter-clockwise, and
  `control_angle` added the rotation as it was, so the tip turned against the pen (Brush Projection and the brush
  cursor too). It now subtracts it. Interpolating a stroke's points also takes the rotation the shorter way round
  (350° to 10° passes 0°), as smoothing already did. macOS's `NSEvent.rotation` is taken as clockwise, as Chromium
  (the JavaScript app's) takes it; Qt reads it the other way, so this is check 6 on hardware.
- **The stylus wheel.** Neither `photocraft_tablet::Sample` nor the framework's pointer reading has a wheel, so the
  readers store it beside the samples (`crates/tablet/src/wheel.rs`): macOS's `tangentialPressure` (once a pen has
  shown a wheel since it came into proximity), WinTab's `pkTangentPressure` on a device with `DVC_TPRESSURE` and
  orientation axes (a packet and a backend of its own, `Backend::Wheel`). The stroke records it per point beside tilt
  and rotation; `paint.stroke` gets it as each point's 8th value, which the engine already read (`wheel`, 1 when
  absent), so the command's format did not change. Windows Ink, X11 and the web have no wheel.
Tests: `crates/tablet/src/ink.rs`, `crates/tablet/src/wheel.rs`, `crates/tablet/src/windows.rs` (the hooks with a
synthetic `POINTER_PEN_INFO`; Windows only), `crates/tablet/src/wintab.rs` (the airbrush packet; Windows only),
`crates/paint/src/pen_rotation_tests.rs`, `crates/ui-egui/src/pen_extras/tests.rs`,
`apps/photocraft/src/tablet/rotation_tests.rs` (AppKit values through the whole app to the painted tip).

| Upstream file | Hook |
|---|---|
| `crates/tablet/src/lib.rs` | `pub mod ink;`, `pub mod wheel;` |
| `crates/tablet/src/windows.rs` | `read_pen_info` (new; `read_pen_flags` now wraps it), `POSE`, `handle_pen_message`, `pen_pose`; the two hooks call `handle_pen_message` with `read_pen_info`; `Monitor::drop` clears the reading; one test |
| `crates/tablet/src/wintab.rs` | `WheelPacket`, `Backend::Wheel` (opened when the device has orientation and a wheel axis) and its arms in `poll`, the overlap calls and `on_message`; `wheel_sample`; `poll` clears the wheel when no pen is in use; one test |
| `crates/tablet/src/appkit.rs` | `RawEvent::tangential` |
| `crates/tablet/src/macos.rs` | `read` reads `tangentialPressure` on tablet point events; the monitor stores the wheel through `wheel::AppKitWheel`; the test sets and reads it |
| `crates/paint/src/dynamics.rs` | `control_angle`: `Control::Rotation => -p.rotation`; Brush Projection `angle -= rotation`; `lerp_pt` takes the rotation the shorter way |
| `crates/paint/src/brush_tests.rs` | `tilt_direction_and_rotation_drive_angle` and `brush_projection_foreshortens_along_tilt_and_turns_with_rotation` expect −30° and −90° (clockwise) |
| `crates/paint/src/lib.rs` | `#[cfg(test)] mod pen_rotation_tests;` |
| `crates/ui-egui/src/tools/brush_cursor.rs` | `pose`: Brush Projection `angle -= point.rotation` |
| `crates/ui-egui/src/input/stylus.rs` | `Stylus::pigment` (field and constructor line); `record_pointer` merges `pen_extras`; `begin_stroke` clears and `record_point` pushes the wheel; `stroke_points` adds the wheel column |
| `crates/ui-egui/src/canvas.rs` | `crate::pen_extras::refresh(app)` after the Use Tablet Pressure line |
| `crates/ui-egui/src/canvas/strokes.rs` | the live stroke's points take `sp.wheel` (two places) |
| `crates/ui-egui/src/services.rs` | `Services::pen_extras` |
| `crates/ui-egui/src/lib.rs` | `pub mod pen_extras;` |
| `apps/photocraft/src/tablet.rs` | `pen_extras_service`, `ink_pose`, `extras`; `#[cfg(test)] mod rotation_tests;`; one test |
| `apps/photocraft/src/main.rs` | `app.services.pen_extras = tablet::pen_extras_service(app.services.tablet_poll.is_some());` |
| `docs/hardware-parity.md`, `docs/parity/README.md` | the pen rows, the Windows paragraph, the hardware checks, a revision row; the two pen rows |

### Type settings: the model, the commands and the PSD keys (typography, part 1)

The first typography package (PORTS-B B1) adds the model fields, commands and file mappings of the JavaScript
Pigment's type settings; the panels, menus and layout that use them come with the later packages (the Character and
Paragraph panel menus, the composer, justification, hanging punctuation and list markers). Until then the settings are
kept, saved and edited, but the layout does not change with them.
- **Model** (`crates/doc/src/text.rs`, `lib.rs`): `CharStyle.no_break`; `ParagraphStyle.hyphenation`
  (`Hyphenation`: Words Longer Than, After First, Before Last, Hyphen Limit, Zone, Capitalized, Last Word, Across
  Column), `.justification` (`Justification`: word, letter and glyph min/desired/max %, Single Word Justification),
  `.composer` (`Composer`, Every-line for new paragraphs; a paragraph saved before the field reads as Single-line, so
  old documents keep their breaks), `.hanging_punctuation`, `.list` (`ListStyle`); `TextLayer.fractional_widths`
  (on) and `.system_layout`, per layer as in Photoshop, in the native manifest too (missing = on / off). The new
  structs' JSON field names are `type.setStyle`'s keys, so Paragraph Style Options' attributes read them either way.
- **Commands** (`crates/engine/src/cmd/type_layer_opts_cmds.rs`, `type_reset_cmds.rs`): `type.character.fauxBold`,
  `.fauxItalic`, `.allCaps`, `.smallCaps`, `.superscript`, `.subscript`, `.underline`, `.strikethrough`,
  `type.noBreak`, `type.fractionalWidths`, `type.systemLayout`, `type.hangingPunctuation`,
  `type.composer.singleLine`/`.everyLine`, `type.list` (with the JavaScript app's indent rule), `type.resetCharacter`
  and `type.resetParagraph` (an applied style stays, its overrides go; font, size and colour reset too, as
  Photoshop). Each is one journaled step with Photoshop's words; no menu row or chord yet. `type.setStyle` takes
  `noBreak`, `hyphenation` and `justification` (partial objects merge), `composer`, `hangingPunctuation` and `list`;
  `type.edit` takes `fractionalWidths` and `systemLayout`; out-of-range values are errors.
- **PSD** (`crates/text/src/psd/pigment_keys.rs`): `NoBreak`, `HyphenatedWordSize`, `PreHyphen`, `PostHyphen`,
  `ConsecutiveHyphens`, `Zone`, `WordSpacing`, `LetterSpacing`, `GlyphSpacing`, `Hanging`, `EveryLineComposer`
  read and written, `UseFractionalGlyphWidths` written from the layer (it was `true` when absent). `Language` goes
  through `crates/text/src/psd/language.rs`, a table of codes read from Photoshop samples, empty until a sample is
  saved; a code it can't name imports as no language and an edit keeps it on the runs that still have none. The
  settings with no known EngineData key (Hyphenate Capitalized Words, Last Word, Across Column, Single Word
  Justification, lists, System Layout) go into the layer's XMP as `pigment:typeExtra` (namespace
  `urn:x-pigment:type:1`, JSON; `crates/io/src/type_xmp.rs`), merged into the layer's own packet; a layer with lists
  gets an export warning, as Photoshop will not draw them. None of these keys' values has been checked against a
  Photoshop 2026 sample yet.
- **Pigment 0.1–0.4 documents** (`crates/io/src/legacy_pigment/text.rs`, Pigment's own): No Break, Fractional Widths
  (off when every run had it off), System Layout, hyphenation, justification, the composer (0.3's text and
  `composer: 'single'` open Single-line), lists and hanging punctuation are mapped instead of reported lost.
Tests: `crates/doc/src/text_pigment_tests.rs`, `crates/format/tests/it/type_settings.rs`,
`crates/engine/src/cmd/type_layer_opts_cmds_tests.rs`, `type_reset_cmds_tests.rs`,
`crates/text/src/psd/pigment_keys_tests.rs`, `crates/text/src/psd/language.rs`, `crates/io/src/type_xmp_tests.rs`,
`crates/io/tests/it/psd_type_settings.rs`, `crates/io/src/legacy_pigment/text.rs` and `text_smart_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/doc/src/text.rs` | `CharStyle.no_break`; `ParagraphStyle`'s five fields and their defaults; the new types after `ParagraphStyle` (`ListStyle` reads through `ListStyleFile`, which brings a file's start and level into range: review BT); `#[cfg(test)] mod pigment_tests;` |
| `crates/doc/src/lib.rs` | `TextLayer.fractional_widths`, `.system_layout` and their defaults |
| `crates/format/src/manifest.rs` | `ContentM::Text`: `fractional_widths` (`default = "yes"`), `system_layout` |
| `crates/format/src/convert.rs` | the two fields both ways |
| `crates/format/tests/it/common/mod.rs` | the sample type layer sets the two flags off their defaults |
| `crates/format/tests/it/main.rs` | `mod type_settings;` |
| `crates/engine/src/cmd.rs` | `pub mod type_layer_opts_cmds; pub mod type_reset_cmds;` and their two `specs()` lines after `type_extra_cmds` |
| `crates/engine/src/lib.rs` | `pub use cmd::type_layer_opts_cmds; pub use cmd::type_reset_cmds;` |
| `crates/engine/src/cmd/type_cmds.rs` | `"noBreak"` in `apply_char_values`' flags; `apply_para_props` calls `apply_para_extra`; `check_size_tracking` ends with `check_extra`; `type.edit` calls `apply_layer_keys`; the `CHAR_PARAMS`, `type.edit` and `type.setStyle` docs; `type.info`'s `fractionalWidths` and `systemLayout` |
| `crates/engine/src/cmd/type_styles_cmds.rs` | `perturbed_char` / `perturbed_para` perturb the new fields |
| `crates/text/src/psd.rs` | `pub mod language; mod pigment_keys;` |
| `crates/text/src/psd/build.rs` | `style_sheet_data` and `paragraph_properties` call `put_char` / `put_para`; `build_engine_data` keeps a file's `Language` (`template_languages`, `keep_language`) and writes `UseFractionalGlyphWidths` from the layer |
| `crates/text/src/psd/import.rs` | `char_style` and `para_style` call `read_char` / `read_para`; `apply_engine_data` reads `UseFractionalGlyphWidths` |
| `crates/io/src/lib.rs` | `pub mod type_xmp;` |
| `crates/io/src/psd_export.rs` | `type_blocks`: the list warning; `layer_xmp_block` takes the packet (`type_xmp::export_packet`) instead of reading `l.xmp` |
| `crates/io/src/psd_import.rs` | `apply_common`: `type_xmp::import_packet(l)` after the layer's packet is taken |
| `crates/io/tests/it/main.rs` | `mod psd_type_settings;` |

### The Character panel's Superscript, Subscript, Language and panel menu; No Break, Fractional Widths and System Layout in the layout (typography, part 2)

The second typography package (PORTS-B B2) puts B1's character settings on the Character panel and into the layout.
- **Panel** (`crates/ui-egui/src/tools/type_tool/panel.rs`): the framework's `CharacterControls` show their
  Superscript and Subscript toggles (after Small Caps, as Photoshop) and the Language select over
  `type_tool/languages.rs` (Photoshop's languages as best known, BCP 47 tags; a language with neither a hyphenation
  nor a spelling dictionary reads "… (no dictionary)"). `type_tool/values.rs` maps the toggles to `"baseline"`. The
  Properties panel's Character section shares the controls. New text takes the interface language's row
  (`type_tool/defaults.rs`, en-US when none matches) unless a saved default names one.
- **Character panel menu** (`type_tool/panel_menu.rs`, rows on the registry's `character` entry): Faux Bold … Strikethrough
  (checked while on), Fractional Widths, System Layout, No Break, Reset Character, each an engine command run on the
  panel's target; Fractional Widths is greyed while System Layout is on, as in Photoshop. Without a type layer the
  character toggles set the next layer's defaults, as the panel's buttons do.
- **No default chords.** Photoshop's ⇧⌘= Superscript, ⌥⇧⌘= Subscript and ⇧⌘H Small Caps work only while type is
  edited, where the framework text editor holds the keys. Its `textEditor` scope cannot carry app rows (the
  framework's `AppCatalog` refuses them), and a command of that scope never reaches the app: the editor takes only
  its own `TextEditorCommand`s (`pigment_character_tests::a_text_editor_scope_chord_never_reaches_the_app`). So the
  three commands have no default key; the panel menu and Edit › Keyboard Shortcuts reach them. The chords wait for
  craft-libs' `CharToggle` to gain Superscript, Subscript and Small Caps (the owner's call: craft-libs is pinned).
- **Layout** (`crates/text/src/layout/whole_px.rs`): Fractional Widths off rounds each caret cluster's advance on a
  placed horizontal line to whole pixels and starts the line on one (glyphs, carets, decorations and the line extent
  follow); System Layout does that, snaps the baselines and draws with the Sharp anti-aliasing curve (None stays
  None) without changing the stored setting. Breaking still measures shaped widths (under a pixel per glyph). Vertical
  type keeps fractional positions. No Break: the runs do not wrap (parley `TextWrapMode::NoWrap`) and do not break at
  the box edge (`OverflowWrap::Normal`), so a no-break word wider than the box runs out of it, as Photoshop.
Tests: `crates/text/src/pigment_type_tests.rs`, `crates/text/src/layout/whole_px.rs`,
`crates/ui-egui/src/tools/type_tool/pigment_character_tests.rs`, `type_tool/languages.rs`.

| Upstream file | Hook |
|---|---|
| `crates/text/src/layout.rs` | `mod whole_px; pub use whole_px::drawn_antialias;`; `Env.whole_px` and its line in `layout` |
| `crates/text/src/layout/lines.rs` | `frame_line`: the baseline through `whole_px.baseline`; `place_line`: `d0`, the `snap_line` call and its shift of `x0` |
| `crates/text/src/layout/style.rs` | `style_props`: `TextWrapMode` (NoWrap for No Break) |
| `crates/text/src/layout/shaping.rs` | `push_run_piece`: `OverflowWrap::Normal` on a No Break run |
| `crates/text/src/lib.rs` | `render`: `layout::drawn_antialias(layer)`; `#[cfg(test)] mod pigment_type_tests;` |
| `crates/io/src/text_import.rs` | the imported layer's render: `drawn_antialias` |
| `crates/ui-egui/src/tools/type_box_preview.rs` | `render`: `drawn_antialias` |
| `crates/ui-egui/src/tools/type_tool.rs` | `mod languages; pub(crate) mod panel_menu;` and the test module |
| `crates/ui-egui/src/tools/type_tool/panel.rs` | `character_controls`: `.superscript(true).languages(&languages)` |
| `crates/ui-egui/src/tools/type_tool/values.rs` | `CharacterChange::Position` → `"baseline"`; `target_styles` is `pub(super)` |
| `crates/ui-egui/src/tools/type_tool/defaults.rs` | `default_style_params`: the interface language |
| `crates/ui-egui/src/panels/registry.rs` | the `character` entry's `rows`, `states`, `run` |
| `crates/ui-egui/src/menus/invoke.rs` | `invoke_type_command`: the menu's ids take the panel's target |

### The Single-line and Every-line composers and hyphenation (typography, part 3)

The third typography package (PORTS-B B3) breaks box text with Adobe's composers and hyphenates it, in
`crates/text/src/layout/compose.rs` (new).
- **Which paragraphs compose:** horizontal box text whose paragraph uses the Every-line composer (Photoshop's
  default and `ParagraphStyle::default()`) or Hyphenate. Point, path, area and vertical type, and a Single-line
  paragraph that doesn't hyphenate, keep parley's greedy breaks unchanged (the fast path; native documents saved
  before B1 and PSDs without `EveryLineComposer` read as Single-line, so they keep their breaks).
- **How:** the shaped paragraph's clusters become `craft::text::linebreak` boxes, glue and penalties (UAX #14
  opportunities from `craft::text::segment`, hyphenation points from `craft::text::hyphen` in each run's language,
  explicit and soft hyphens, emergency breaks inside words wider than the box). Every-line runs Knuth and Plass
  (passes without hyphenation, with it, then accepting anything; the JavaScript Pigment's TeX costs); Single-line is
  that app's `composeSingle` (spacing within Minimum..Maximum beats a hyphen; ragged text hyphenates only past the
  Hyphenation Zone). Hyphen Limit, Words Longer Than, After First, Before Last, Hyphenate Capitalized Words and
  Hyphenate Last Word apply; No Break ranges take no break inside or at their end and no hyphen.
- **parley still lays the lines out:** it breaks the paragraph again, a line at a time, with each line's
  maximum width set to the width the composer chose, so its own breaker ends the line there and it still aligns the
  line (B4's `justify.rs` justifies it). A hyphenated word is shaped `WordBreak::BreakAll` so parley may end a line inside it; the hyphen
  (U+2010, else `-`, in the face of the line's last glyph) is drawn after the last glyph and has no text offset, so
  carets, selections and `LineInfo.range` stay in layer offsets. Should parley's lines start elsewhere than the
  composer's (an opportunity only one breaker sees), the paragraph takes parley's greedy lines: it is shaped
  again without the `BreakAll` words and broken greedily, so lines end at whole words, and only a soft hyphen draws
  a hyphen there (0.6.0 fix BT-1). The Single-line composer keeps the empty line between two forced line breaks and
  the one after a forced break at the paragraph's end, as Every-line and parley do (0.6.0 fix BT-2).
- **Not yet:** area type doesn't hyphenate, a right-to-left paragraph composes without hyphenation (word-space
  shrinking and the letter and glyph tiers came with B4).
- **Dependencies:** `photocraft-text` enables the `craft` facade's `text` and `text-german`, `-french`, `-spanish`,
  `-italian`, `-dutch`, `-portuguese` (hypher's patterns; no GPL Slovak: `cargo tree -e features -i hypher`). The
  pattern notices are in `NOTICE` and `ATTRIBUTION.md`.
Tests: `crates/text/src/layout/compose_tests.rs` (the JavaScript composer tests on fixed advances),
`crates/text/src/pigment_compose_tests.rs` (Inter layouts; an `#[ignore]` bench for a 2,000-word box).

| Upstream file | Hook |
|---|---|
| `crates/text/Cargo.toml` | the `craft` features `text`, `text-german`, `text-french`, `text-spanish`, `text-italian`, `text-dutch`, `text-portuguese` |
| `crates/text/src/layout.rs` | `mod compose;` |
| `crates/text/src/layout/shaping.rs` | `Para.hyphens` and `Para.composer_fell_back` (fields and their init); `shape`: `self.push_hyphen_words(&mut b)`; `break_lines`: `if !self.compose_lines(layout)` around parley's `break_all_lines`; `shape_and_break` (shape, break, and shape and break again once the composer fell back, BT-1), called by `break_paragraph` and `settle_tabs` in place of their `shape` and `break_lines` pair |
| `crates/text/src/layout/lines.rs` | `place_line`: `state.extra += self.place_hyphen(out, line, c0, g0)` |
| `crates/text/src/lib.rs` | `#[cfg(test)] mod pigment_compose_tests;` |
| `NOTICE`, `ATTRIBUTION.md` | the hyphenation dictionary and pattern notices |

### Justification and Roman Hanging Punctuation (typography, part 4)

The fourth typography package (PORTS-B B4) sets the composed lines of box text with the Justification dialog's
settings and hangs punctuation into the margins, in `crates/text/src/layout/justify.rs` (new) and
`crates/text/src/layout/compose.rs` (B3's).
- **Which paragraphs:** B3's, plus any box paragraph with Justification settings other than Photoshop's defaults or
  with Roman Hanging Punctuation on (Single-line included). The fast path is unchanged.
- **The breaker:** items are measured at the Desired spacing (word, letter, glyph); justified paragraphs get
  `craft::text::linebreak` tiers: word spaces stretch to Maximum and shrink to Minimum (tier 0), letter spacing
  (tier 1), glyph scaling (tier 2). Hanging marks give their width back (`Item.hang`): `. , ' "`, quotes, guillemets,
  hyphens wholly, `: ; – — … * ~` by half, a drawn hyphen wholly.
- **Setting a line** (`justify.rs`, the JavaScript Pigment's `setLine`): the placed line is measured again; a
  justified line (not a paragraph's last, unless Justify All; a line before a forced break is justified, as the
  JavaScript Pigment did) fills its measure plus its hanging marks by word spacing to Maximum, then letter spacing,
  then glyph scaling, then word spacing past Maximum, or closes up to the Minimums; a ragged line takes the Desired
  values; a one-word justified line follows Single Word Justification. Clusters, glyphs, underlines and
  `LineInfo.x0/x1` follow. Glyph scaling is a per-face `GlyphFace.x_scale` that the renderer multiplies into the
  horizontal scale; the drawn hyphen keeps its width. These paragraphs are aligned Left by parley (no parley
  justification); right-to-left paragraphs keep parley's justification.
Tests: `crates/text/src/layout/justify_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/text/src/layout.rs` | `mod justify;`; field `GlyphFace.x_scale` |
| `crates/text/src/layout/shaping.rs` | `Para.line_set` (field and its init); `alignment`: `_ if self.sets_lines() => Alignment::Left` |
| `crates/text/src/layout/lines.rs` | `place_line`: `let hyphen = self.place_hyphen(..)`, the `justify_composed` call (its `set.is_none()` guard on the Justify All `justify_line`, `x0 += set.0`); `emit_run`: `x_scale: 1.0` |
| `crates/text/src/render.rs` | `glyph_xform`: `hs *= face.x_scale` |

### Bulleted and numbered lists, the Paragraph panel menu and its dialogs (typography, part 5)

The fifth typography package (PORTS-B B5) draws list markers and gives the paragraph settings of B1 to B4 their
interface.
- **List markers** (`crates/text/src/layout/lists.rs`, new): a list paragraph's marker ("•", "3.", "iv." …) is shaped
  in the paragraph's first character's style and drawn on its first line's baseline, its end 0.25 em before the
  line's start (after the line's end for right-to-left paragraphs; on whole pixels with Fractional Widths off; none
  in vertical type). The glyphs have an empty text range at the paragraph's start and no cluster, so carets,
  selection and hit testing never land on them. Numbering and the default bullets by level are the JavaScript
  Pigment's (`listNumber`, `listFormatter`, `toRoman`, `toAlpha`), not craft-text's `lists::markers`.
- **Paragraph panel** (`crates/ui-egui/src/tools/type_tool/list_row.rs`, new): the framework's Hyphenate check box is
  shown (the layout hyphenates since part 3); after the framework's controls, a row of Bulleted List and Numbered List
  toggles and, while every targeted paragraph is a list of one kind, its marker, start number and level (shown 1 to 9),
  each running `type.list` on the panel's target. The Properties type section shares it.
- **Paragraph panel menu** (`type_tool/panel_menu.rs`): Roman Hanging Punctuation (checked), Justification…,
  Hyphenation…, Single-line Composer / Every-line Composer (radio; no "Adobe", which the neutral-names test bans),
  Reset Paragraph. Without a type target the hanging punctuation and the composers set the next layer's defaults.
- **Hyphenation… and Justification…** (`crates/ui-egui/src/dialogs/type_paragraph_dialogs.rs`, new): framework
  parameter dialogs over the first targeted paragraph's settings; OK runs the new engine commands `type.hyphenation` /
  `type.justification` (`crates/engine/src/cmd/type_layer_opts_cmds.rs`, Pigment's own; one history step named
  "Hyphenation" / "Justification") with only the changed settings. Justification refuses Minimum > Desired > Maximum and
  stays open. Preview applies the changes as one coalesced step that Cancel, Preview off and OK take back (journal
  entries included), so OK leaves one step and one journal entry. Either command without settings (a key the user gave
  it) opens its dialog.
- **Paragraph Style Options** offer Hyphenate again.
Tests: `crates/text/src/layout/lists.rs` (unit), `crates/text/src/layout/lists_tests.rs` (layout),
`crates/engine/src/cmd/type_layer_opts_cmds_tests.rs` (the two commands),
`crates/ui-egui/src/tools/type_tool/pigment_paragraph_tests.rs`, `crates/ui-egui/src/dialogs/type_paragraph_dialogs_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/text/src/layout.rs` | `mod lists;`; field `Env.list_markers` and its init; `layout_paragraph`: `if li == 0 { para.place_marker(..) }` |
| `crates/ui-egui/src/tools/type_tool.rs` | `mod list_row;`, `mod pigment_paragraph_tests;` |
| `crates/ui-egui/src/tools/type_tool/panel.rs` | `paragraph_controls`: `.hyphenate(false)` and its #6710 comment removed; `list_row::list_row(app, ui)` after the controls |
| `crates/ui-egui/src/panels/registry.rs` | `rows`/`states`/`run` on the `paragraph` entry |
| `crates/ui-egui/src/menus/invoke.rs` | `invoke_type_command`: the `opens_dialog` arm |
| `crates/ui-egui/src/dialogs.rs` | `pub mod type_paragraph_dialogs;`, its `FAMILY` in `PARAM_FAMILIES`, its `take` in `TAKERS` |
| `crates/ui-egui/src/panels/type_panels_ui/style_options.rs` | `ROWS_PARA` gains `StyleAttribute::Hyphenate` (the #6710 comment removed); `change_attrs`: the `Hyphenate` arm |

### Formatted copy and paste, Paste Without Formatting, the Paragraph Text Size dialog (typography, part 6)

The sixth typography package (PORTS-B B6, rows 11, 12 and 13).
- **Formatted copy and paste between type layers** (`crates/ui-egui/src/tools/type_tool/clipboard.rs`, new): the
  framework's text editor still puts plain text on the system clipboard (other applications get plain text). Before
  its pass Pigment slices the selection (characters with their styles, line endings as `\n`, the style of each
  paragraph it touches); when the pass copied or cut that same text, the slice becomes the in-app clip
  (`UiState::type_clip`, never saved). A paste whose text is still the clip's (nothing else was copied since, in
  Pigment or another application) runs one `type.edit` with the clip's runs and paragraph styles; any other paste is
  plain, in the style at the insertion point, as before. Paragraphs follow the JavaScript Pigment (`insertContent`):
  a paste inside one paragraph keeps the destination's paragraph style; a paste with line breaks brings the style of
  each paragraph it ends (the first only when the paste starts a paragraph), and the text after its last break joins
  the destination paragraph. Inside the typing session the paste is part of its one history step.
- **Engine keys** (`crates/engine/src/cmd/type_paste_cmds.rs`, new): `char_props_json` / `para_props_json`, the
  inverses of `apply_char_props` / `apply_para_props`; `type.edit` gains `"paragraphs":[{start,end,…paragraph keys}]`
  (applied after `replace` and `runs`), and a run or paragraph with `"exact": true` starts from the default style, so
  its keys make a complete style. `rotateRoman` became a character key. Not carried by the keys: the applied character
  or paragraph style (an id of the source document's list), a manual kern on top of Metrics/Optical kerning, a colour
  outside RGB (sent as its RGB equivalent).
- **Edit › Paste Special › Paste Without Formatting** (first in Paste Special, as in Photoshop; no default shortcut):
  enabled only while type is edited; marks the session's next paste plain and asks the editor for a paste. A shell
  command (`SHELL_COMMANDS`), so it is in Keyboard Shortcuts; not recorded into Actions (Photoshop does not either).
- **Paragraph Text Size** (`crates/ui-egui/src/dialogs/paragraph_size_ui.rs`, new): ⌥-click or ⌥-drag with a Type or
  Type Mask tool asks for the box's Width and Height in the type unit (Preferences › Units & Rulers › Type); OK makes
  the box at the click (a drag: its top-left corner) as a drag would, Cancel makes nothing, OK after another document
  was activated is refused. A drag opens with its size, a click with the JavaScript Pigment's 200 × 100 px
  (`boxSizeDialog`'s default; the spec's "last size" is not what that code did).
Tests: `crates/engine/src/cmd/type_paste_cmds_tests.rs`, `crates/ui-egui/src/tools/type_tool/pigment_clipboard_tests.rs`,
`crates/ui-egui/src/dialogs/paragraph_size_ui_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/engine/src/cmd.rs`, `crates/engine/src/lib.rs` | `pub mod type_paste_cmds;`, `pub use cmd::type_paste_cmds;` |
| `crates/engine/src/cmd/type_cmds.rs` | `type.edit`: the params text (`exact`, `paragraphs`), `check_paragraphs` after the runs' checks, the runs' `apply_char_props` → `type_paste_cmds::apply_run`, `apply_paragraphs` after the runs; `apply_char_values`: the `rotateRoman` row; `CHAR_PARAMS` names it |
| `crates/engine/src/shell_commands.rs` | the `edit.pasteSpecial.pasteWithoutFormatting` row |
| `crates/ui-egui/src/menu_catalog.rs` | the Paste Without Formatting row, first in Paste Special |
| `crates/ui-egui/src/menus/state.rs` | its enable rule (`app.ui.text_edit.is_some()`) |
| `crates/ui-egui/src/menus/invoke.rs` | `invoke_type_command`: its arm (`clipboard::paste_without_formatting`) |
| `crates/ui-egui/src/state.rs` | `UiState::type_clip` (`#[serde(skip)]`) and its default |
| `crates/ui-egui/src/tools/type_tool.rs` | `pub mod clipboard;`; `pub(crate) use pointer::{create_box, makes_box};` |
| `crates/ui-egui/src/tools/type_tool/controls.rs` | `editor()`: `clipboard::note` before `show_at`, `clipboard::remember` after |
| `crates/ui-egui/src/tools/type_tool/insertion_style.rs` | `replace`: `clipboard::paste_formatted` first |
| `crates/ui-egui/src/tools/type_tool/pointer.rs` | `create_text` split into `create_params` and `start_text` (unchanged behaviour); `makes_box` `pub(crate)`; new `create_box`; `release`: with ⌥ held, `paragraph_size_ui::open` instead of `create_text` |
| `crates/ui-egui/src/dialogs.rs` | `pub mod paragraph_size_ui;`, its `FAMILY` in `PARAM_FAMILIES` |
| `docs/parity-checklist.md`, `docs/scorecard.md` | regenerated by `cargo xtask parity` and `cargo xtask scorecard` (665 menu items) |

### Manage Missing Fonts and Font Preview Size › None; the font sample choice waits (typography, part 7)

The seventh typography package (PORTS-B B7, rows 8, 9 and 10).
- **Type › Manage Missing Fonts…** (`crates/ui-egui/src/dialogs/missing_fonts_ui.rs`, new): the framework's
  `MissingFontsDialog` on the dialog host, a row per missing font (by PostScript name, else family) with a family
  picker for its replacement (Inter unless the user picks another), Replace Fonts / Don't Replace. Replace Fonts runs
  one `type.resolveMissingFonts` with the map (keys: the PostScript name when the font has one, else the family): one
  "Resolve Missing Fonts" history step, recorded into Actions. The dialog picks a family only (the spec's per-row
  Style column is not drawn: the framework dialog has none); the engine keeps each missing face's weight and slant,
  read from its PostScript name, so the new family's nearest face draws it. Answered after another document became
  active, it replaces nothing and says so. Resolve Missing Fonts… without a map opens the same dialog from the menu
  (scripts calling the engine command still get the list). Replace All Missing Fonts is unchanged.
- **On open**: a file the user opens whose type uses missing fonts opens the dialog after it is admitted
  (`jobs_ui::after_open`, the end of every user open, foreground or background; the spec named
  `open_prompt::open`, which only held files pass). The warning notice stays. Batch (an engine job) and the
  automation open never reach `after_open`, so they keep the warning line only.
- **Engine** (`crates/engine/src/cmd/type_missing_fonts.rs`, new): `type.resolveMissingFonts` without a map lists
  `"missing"` (the families, as before) and `"fonts"` (`family`, `postscriptName`, `style`, `weight`, `italic`,
  `layers`, `suggested` = the default family's face nearest the missing face's weight and slant); with a map, keys
  may be a PostScript name or a family (a run matches by PostScript name first), values a family or
  `{"family","style"?,"postscriptName"?}`, all checked before anything changes; a map naming nothing missing makes no
  step. The history label is now "Resolve Missing Fonts" (PhotoCraft used Replace All's "Replace Missing Fonts").
- **Type › Font Preview Size › None** (`type.fontPreviewSize.off`, the preference's own value): the font picker then
  draws no samples. PhotoCraft 057297b already wires the other sizes to Preferences › Type.
- **Not built: the font menu's sample text choice** (row 8). The JavaScript Pigment 0.5 let the user choose the
  sample each font menu row draws (Sample, Aa, Abc, "The quick brown fox", the selected text). The font menu is now
  craft-libs' `FontPicker`, which draws the fixed word "Sample" and offers no way to set another
  (`FontPickerSource` and `FontPickerSettings` have no sample), and craft-libs is pinned: this waits on a craft-libs
  API (the request is in planpc/build/PKG-port-B7.md, "For the project's owner"). No `type.fontSample` preference was
  added (a preference nothing reads fails `prefs_usage`). The "selected text" choice is covered already: the picker's
  preview banner shows the selected characters, or the layer's text, in the lead family.
Tests: `crates/engine/src/cmd/type_missing_fonts_tests.rs`, `crates/ui-egui/src/dialogs/missing_fonts_ui_tests.rs`.

| Upstream file | Hook |
|---|---|
| `crates/engine/src/cmd.rs`, `crates/engine/src/lib.rs` | `pub mod type_missing_fonts;`, `pub use cmd::type_missing_fonts;` |
| `crates/engine/src/cmd/type_extra_cmds.rs` | `resolve_missing` calls `type_missing_fonts::resolve_missing`; `style_font_missing` `pub(crate)`; the command's params text |
| `crates/engine/src/shell_commands.rs` | the `type.manageMissingFonts` row |
| `crates/ui-egui/src/menu_catalog.rs` | Font Preview Size › None (first); Manage Missing Fonts… before Replace All Missing Fonts |
| `crates/ui-egui/src/menus/state.rs` | Manage Missing Fonts' enable rule (as `type.resolveMissingFonts`: the document has type) |
| `crates/ui-egui/src/menus/invoke.rs` | `invoke_type_command`: the `missing_fonts_ui::opens` arm |
| `crates/ui-egui/src/state.rs` | `UiState::missing_fonts` (`#[serde(skip)]`) and its default |
| `crates/ui-egui/src/jobs_ui.rs` | `after_open`: `missing_fonts_ui::after_open` last |
| `crates/ui-egui/src/dialogs.rs` | `pub mod missing_fonts_ui;`, its `take` in `TAKERS` |
| `docs/parity-checklist.md`, `docs/scorecard.md` | regenerated by `cargo xtask parity` and `cargo xtask scorecard` |

### Check Spelling in each run's language, Preferences › Type › Dictionaries Folder (typography, part 8)

The eighth typography package (PORTS-B B8, row 7's spelling).
- **Check Spelling by language** (`crates/engine/src/cmd/type_spell_cmds/lang.rs`, new): `edit.checkSpelling`
  spells each word in the language of its run (`CharStyle.language`; a run without one is en-US, as before) through
  craft-libs' craft-proof (`craft::proof`, the engine's `proof` facade feature): American, British, Canadian and
  Australian English from the SCOWL 2026 dictionaries embedded from craft-i18n's language data (`CRAFT_I18N_DIR` at
  build time; without it craft-proof's Moby word list for every English), any other language from a Hunspell
  `.aff`/`.dic` pair in the dictionaries folder or on the system. A run in a language with no dictionary (Japanese,
  or one whose dictionary is not installed) is not checked. Spelling only: craft-proof's grammar rules stay off
  (Photoshop's Check Spelling has none). Each listed misspelling now carries `"language"` (its run's tag, `null` =
  en-US) and its suggestions come from that language; `"action":"suggest"` takes `"language"`. Change All splits words
  as the checker does. The user dictionary and Ignore All are the engine's, as before. PhotoCraft's English-only
  `photocraft_text::spell` stays (the command-name hints use its `edit_distance`); Check Spelling no longer calls
  its dictionary.
- **Preferences › Type › Dictionaries Folder** (`type.dictionariesFolder`, "" = none): searched for Hunspell
  dictionaries before the system's folders. Handed to craft-proof (process-wide) before each check and before the
  Character panel's language list is drawn, only when it changed. Agents may not set it (`prefs.set` refuses it, as
  the other folder preferences).
- **The Character panel's language list** (B2's `languages.rs`) marks "(no dictionary)" from
  `type_spell_cmds::has_dictionary(tag)`: English always, another language when a dictionary file for it is found (a
  file lookup, no dictionary is read); the marks are worked out again when craft-proof's dictionaries change.
- Licences: NOTICE and ATTRIBUTION.md list the embedded language data; the SCOWL notices are in
  `licenses/craft-i18n-language-data/`.
Tests: `crates/engine/src/cmd/type_spell_cmds/lang/tests.rs`, `crates/ui-egui/src/tools/type_tool/pigment_character_tests.rs`
(spelling by language), `prefs_ui/fields.rs` `pigment_tests`.

| Upstream file | Hook |
|---|---|
| `crates/engine/Cargo.toml` | `"proof"` in the `craft` features |
| `crates/engine/src/cmd/type_spell_cmds.rs` | `mod lang;` and its `pub use`; `list` checks through `lang::misspellings` (layer by layer, with `"language"`) after `sync_dictionaries_folder`; `suggest` through `lang`; Change All's words from `lang::words`; the module comment and the command's params text |
| `crates/engine/src/prefs.rs` | `TypePrefs.dictionaries_folder` and its default |
| `crates/automation/src/workspace.rs`, `workspace/tests.rs` | `preference_uses_ambient_filesystem`: `type.dictionariesFolder` (and the whole `type` section); the test lists it |
| `crates/ui-egui/src/prefs/prefs_ui/fields.rs` | the "Dictionaries Folder" label; a test in `pigment_tests` |
| `crates/ui-egui/src/tools/type_tool/panel.rs` | `languages::rows(app.session.prefs())` |
| `NOTICE`, `ATTRIBUTION.md`, `licenses/craft-i18n-language-data/` | the spelling data's notices |
| `docs/scorecard.md` | regenerated by `cargo xtask scorecard` |

### Smart Guides: equal spacing and distance labels while moving

PORTS-B B9 (rows 22 and 35), in `crates/ui-egui/src/canvas/snap_spacing.rs` (new; tests in
`canvas/snap_spacing/tests.rs`). The framework's snapping has no gaps, so Pigment adds them beside it.
- **Equal spacing**: with View › Snap, Snap To › Layers and View › Show › Smart Guides on (and Extras), a box the
  Move tool drags also snaps where its gap to a layer equals the gap between two other layers in its row or column
  (before or after them), or where it sits centred between two layers, as the JavaScript Pigment's
  `lib/smart-guides.js` `spacingTargets` did. Only layers that overlap the box across the gap count; the Background,
  hidden layers and the layers being moved do not. On each axis the spacing position wins when it is closer than the
  alignment snap or nothing aligned there; otherwise the alignment snap is upstream's, unchanged. Ctrl suspends both.
  Each layer pairs with the first one that starts past its end (the JavaScript paired neighbours in sorted order,
  which a full-width layer between them hid).
- **Labels during a Move drag**: the equal gaps the dragged layers sit at are drawn as Smart Guides distances, each
  labelled with its value in the ruler unit (Photoshop's pink equal-spacing marks); on an axis without them, the
  distance to the nearest layer beside the box (the canvas edges when there is none). Whole-layer drags only (the
  Move tool's `dragged_box`); a drag of selected pixels snaps to equal spacing but shows no labels. During an
  ⌥-drag duplicate upstream's original-to-copy distance shows instead. ⌘-hover distances are upstream's
  (`tools/move_distance.rs`, unchanged). The W/H readout while drawing a marquee or a shape was already upstream's
  (Preferences › Interface › Show Transformation Values).
- Overlay and snap only: no command, no preference, nothing stored. A drag is still one Move step.

| Upstream file | Hook |
|---|---|
| `crates/ui-egui/src/canvas.rs` | `pub(crate) mod snap_spacing;` |
| `crates/ui-egui/src/canvas/tools/move_tool.rs` | `follow`: `snap_spacing::snap_rect(app, cx, …)` in place of `cx.snap_rect(…)` (it calls `cx.snap_rect` itself unless a spacing position is in reach) |
| `crates/ui-egui/src/canvas/snap_ui.rs` | `moving_set` and `options` `pub(crate)` |
| `crates/ui-egui/src/canvas/document_display.rs` | `snap_spacing::show` after `move_distance::show` |
| `crates/ui-egui/src/lib.rs`, `crates/ui-egui/src/app.rs` | `PhotocraftApp::snap_spacing` (the neighbour boxes' cache) and its default |

### Blur Gallery: Effects (Light Bokeh), Motion Effects (strobe) and Noise

PORTS-B B10 (row 23). The JavaScript Pigment's `shared/pixels/blur-gallery.js` effects (`bokehLuts`, `addGrain`,
the spin strobe), ported into `crates/algo/src/gallery/effects.rs` (new; tests in `gallery/effects/tests.rs`).
- **Effects** (Field, Iris, Tilt-Shift): Light Bokeh boosts the highlights in the Light Range (gain up to 6×, soft
  edges) before the blur reads them, so they spread into bright discs; Bokeh Color raises their saturation. RGB and
  Grayscale (Indexed, Bitmap, Duotone) only: CMYK, Lab and Multichannel are left as the plain blur.
- **Motion Effects** (Spin, Path): Strobe Strength mixes Strobe Flashes sharp copies, spread evenly over the blur,
  into the continuous blur (100 % shows the flashes only). Strobe Flash Duration is each flash's length: degrees of
  the spin, and for Path that fraction of 360° of the blur length (Photoshop's unit for Path is not documented).
  The JavaScript Pigment had no duration; its flashes were points.
- **Noise** (all five): Uniform or Gaussian per-pixel noise, or Grain (value noise in cells of Size ÷ 10 px, made
  patchy by Roughness; Size and Roughness take input with Grain only, as Photoshop greys them), with Amount (64 of
  255 levels at 100 %), Color (per-channel noise), Highlights (how much noise the highlights keep) and
  Monochromatic. It is added where the image was blurred, in proportion to the local blur (full at 1.5 px), from the
  same geometry the blur uses. Every sample is a hash of the seed and the document position, so tiles, previews and
  smart-filter renders agree. Lab gets lightness noise only.
- The algorithm side is a wrapper variant, `FilterParams::GalleryFx(Box<GalleryFx { blur, effects }>)`, so the five
  blur variants and their struct literals stay upstream's. The engine (`crates/engine/src/gallery_fx_params.rs`,
  new) builds it only when an effect changes that blur; a call without effect keys is the plain variant, byte for
  byte. Its halo is the inner blur's (the strobe's samples stay within the blur's reach).
- The commands take flat keys (`bokehLight`, `bokehColor`, `lightRangeLow`, `lightRangeHigh`; `strobeStrength`,
  `strobeFlashes`, `strobeDuration`; `noiseType`, `noiseAmount`, `noiseSize`, `noiseRoughness`, `noiseColor`,
  `noiseHighlights`, `monochromatic`, `seed`), one remembered dialog row each, and also the PORTS-B spec's nested
  `bokeh`, `strobe` and `noise` objects for scripts. Every value is clamped (flashes 1–100).
- The dialog (`crates/ui-egui/src/dialogs/gallery_fx_ui.rs`, new): the rows move after the pins row under the
  section headings Effects, Motion Effects and Noise with Photoshop's labels. The preview proxy scales the grain
  size with the blur amounts.
- PSD: Pigment-native only. Upstream's PSD smart-filter map has no Blur Gallery entry, so a Blur Gallery smart filter
  is omitted from PSD export with a warning, as before. In `.pigment` the params are stored with the smart filter.

| Upstream file | Hook |
|---|---|
| `crates/algo/src/lib.rs` | the `GalleryFx` variant, its `label`, `halo_ext` and `kernel` arms, and the `pub use` of the effect types |
| `crates/algo/src/gallery.rs` | `pub(crate) mod effects;` |
| `crates/engine/src/lib.rs` | `pub mod gallery_fx_params;` |
| `crates/engine/src/filters_ext.rs` | `params_for`: `gallery_fx_params::wrap(id, build(p), p)` in place of `build(p)`; the effect keys appended to the five Blur Gallery notation strings |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod gallery_fx_ui;` |
| `crates/ui-egui/src/dialogs/filter_dialog/rows.rs` | `custom_rows`: `gallery_fx_ui::arrange(command, params)` after the match |
| `crates/ui-egui/src/dialogs/filter_dialog.rs` | `scale_preview_params`: `gallery_fx_ui::scale_for_proxy` beside `blur_pins::scale_for_proxy` |
| `crates/ui-egui/src/dialogs/blur_pins.rs` | `overlay`: `BlurPinsOverlay` shown with `show_at(ui, at)` in place of `.show(ui)` inside a `scope_builder` (group BR1's review: the overlay measures zero, so it got a zero rect and no press on the image reached it: Field, Iris, Spin and Tilt-Shift pins could not be added or dragged on the canvas); `mod canvas_tests` (`blur_pins/canvas_tests.rs`, new, through the real canvas and dialog) |

Group BR1's review also added `crates/engine/src/gallery_fx_params/modes_tests.rs`: every filter of the group in
RGB 8/16/32, Grayscale 8/16, CMYK and Lab, one history step with undo and redo, and their smart filters through a
`.pigment` save and open.

### Blur Gallery: Path Blur on the image

PORTS-B B11 (row 24). Upstream's Path Blur was a parameter dialog (`gaps.md` G7: "Path Blur (#1759) is still a
parameter dialog"), and the framework's Blur Gallery pins have no Path kind.
- **On the image** (`crates/ui-egui/src/dialogs/path_blur_ui.rs`, new; tests in `path_blur_ui/tests.rs`):
  `PathBlurOverlay`, a Pigment canvas control modelled on the framework's `BlurPinsOverlay`, shown over the canvas
  while the Path Blur dialog is the top dialog. A click on the image adds a point to the path being drawn or starts
  a new path (up to 16 paths of 64 points), a drag from the click pulls out the point's curve handles, a
  double-click on a point ends the path, ⌥-click toggles a corner; points, handles (mirrored unless ⌥ is held at the
  press) and whole paths drag. The selected path shows an arrow at each end: dragging it sets that end's speed (End
  Point Speed). With Edit Blur Shapes checked, red arrows set the blur's direction at each end.
- **The dialog**: the path row (the selected path's Speed and Taper, Edit Blur Shapes, Delete Path, End Path, the
  hints) takes the place of the flat Speed, Taper and start/end rows and passes the canvas presses through the modal
  dialog, as the pins' panel does. Then Centered Blur and Flash (Basic Blur, Rear Sync Flash), then B10's Motion
  Effects and Noise. The paths live in the dialog field `paths` in the command's shape; the row's own `selected`,
  `pathDrawing` and `editShapes` ride along in the params (the engine ignores them). The preview proxy scales the
  per-path speeds and end speeds (upstream scaled only the flat `speed`).
- **The algorithm** (`crates/algo/src/gallery/effects/path_fx.rs`, new, a child of B10's `effects`): the extras
  ride on B10's wrapper, `GalleryFx.path: Option<PathExtras { centered, mode, paths: [PathShape { knots,
  end_speeds, end_shapes }] }>`, so `BlurPath` and `FilterParams::PathBlur` stay upstream's. Knots are cubic
  curves (flattened, 2048 pieces at most); End Point Speed replaces the path's speed, linear along the path, Taper
  still applying; the blur shapes bend the direction over each half of the path; Centered Blur off samples the
  whole length behind the pixel (as the JavaScript Pigment did); Rear Sync Flash gives the sample at the leading end
  of the blur half of the result. The strobe and the noise follow the same flow. With default extras the output is
  `gallery::path`'s bit for bit, and the halo covers the end speeds (the full length when not centred).
- **The engine** (`crates/engine/src/gallery_fx_params/path.rs`, new): `pathBlur` takes `centered` (or the
  JavaScript Pigment's `centeredBlur`) and `mode` (`basic`, `rearSyncFlash`), and in each `paths` object `knots`
  (`[{"anchor","in","out"}]`, fractions of the bounds), `endSpeeds` and `endShapes`; everything clamped (64 knots,
  16 paths with extras, speeds 0–500, points within ±10 bounds). The knots' anchors become the path's points, so a
  path of corner knots is the plain Path Blur, and the wrapper is built only when an extra changes the blur.
- PSD: Pigment-native only, as B10 (no Blur Gallery entry in the smart-filter map).

| Upstream file | Hook |
|---|---|
| `crates/algo/src/lib.rs` | the `GalleryFx` arm of `halo_ext` calls `gallery::effects::halo(fx)`; the `pub use` of the path types |
| `crates/engine/src/filters_ext.rs` | `centered` and `mode` appended to the `pathBlur` notation |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod path_blur_ui;` |
| `crates/ui-egui/src/dialogs/filter_dialog/rows.rs` | `custom_rows`: the `path_blur_ui::PATH` arm |
| `crates/ui-egui/src/canvas/document_display.rs` | `canvas_controls`: `path_blur_ui::overlay(app, ui, rect)` after `blur_pins::overlay` |
| `crates/ui-egui/src/dialogs/filter_preview_ui.rs` | `locator`: not for Path Blur (the image is the overlay's) |
| `crates/ui-egui/src/dialogs/filter_dialog.rs` | `scale_preview_params`: `path_blur_ui::scale_for_proxy` beside B10's |

### Lens Correction: the workspace, its tools, Fix Green/Magenta Fringe and the grid

PORTS-B B12 (rows 25, 26, 27). Upstream's Filter › Lens Correction… was the generic parameter dialog, without
Fix Green/Magenta Fringe or a grid, and the framework has no Lens Correction workspace, so Pigment builds its own
`FullWindowWorkspace` from the framework's parts (the shell, `ToolRail`, `FullWindowCanvas` with `HandTool`/`ZoomTool`,
`CanvasGrid`, `TabStrip`, `SliderField`, `Swatch`).
- **The workspace** (`crates/ui-egui/src/dialogs/lens_correction_ui.rs` and `lens_correction_ui/{workspace,tools}.rs`,
  new; tests in `lens_correction_ui/tests.rs`): the tool strip (Remove Distortion D, Straighten A, Move Grid M, Hand H,
  Zoom Z: `LensCommands`, scope `pigmentLensCorrection`), the zoom bar and the corrected preview of the layer's proxy
  (≤ 800 px, corrected by a preview job with the fields through `lens_cmds::lens_params`), the bar under it (Preview,
  Show Grid, Size 8–512 px, Color, which opens the app's colour picker), and the Auto Correction / Custom tabs with
  OK and Cancel. Remove Distortion: a drag toward the centre pinches (positive), away bulges (negative), ±100 over
  half the preview's diagonal. Straighten: the drawn line turns `angle` by `lens::straighten_angle` in document
  pixels. Move Grid: offsets the grid from the image centre. OK runs `filter.lensCorrection` with the fields, one
  history step; the menu (⇧⌘R) opens the workspace only for a call without params, so scripts, MCP and Actions run
  the command as before. Automation reads and sets every field, `grid`, `gridSize`, `gridColor`, `gridOffset`,
  `preview`, `tab` and a `straighten` line through `ui.dialog` / `workspace_ui`.
- **The grid** is a view setting, kept in `Preferences.dialogs["lensCorrection"]` (`{grid, gridSize, gridColor}`,
  the JavaScript Pigment's `settings.lensCorrection` defaults: off, 64, `#808080`), saved on every close; never in
  the document.
- **Fix Green/Magenta Fringe** (`crates/algo/src/lens.rs`, `crates/engine/src/cmd/lens_cmds.rs`):
  `LensCorrection.green_magenta` (−100..100, default 0), green staying the reference channel, so it scales red and
  blue together against green (`ca_r` and `ca_b` each `- gm × 4e-5`: G/M +50 is R/C +50 with B/Y +50). The command
  takes `"greenMagenta"`, kept in smart filters and the journal. PSD: no Lens Correction smart-filter mapping exists
  in the tree, so the key is Pigment-native (in `.pigment` smart filters); Photoshop's descriptor key is still to be
  checked against a sample (PORTS-B section 5, item 5).
- **Waiting on craft-libs** (nothing blocks the rows): the framework's icon set has no Remove Distortion or
  Straighten glyph, so the strip shows `target` and `ruler` in their place; and the workspace could move into
  craft-imaging beside Adaptive Wide Angle's, so upstream shares it. Both are requests in
  `planpc/build/PKG-port-B12.md` ("For the project's owner").

| Upstream file | Hook |
|---|---|
| `crates/algo/src/lens.rs` | the `green_magenta` field and default; `- lc.green_magenta * 4e-5` on `ca_r` and `ca_b`; the `lens_green_magenta_tests` module line |
| `crates/engine/src/cmd/lens_cmds.rs` | `green_magenta` in `lens_params`; `"greenMagenta":-100..100=0` in `LENS_DOC`; the `lens_green_magenta_tests` module line |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod lens_correction_ui;` and `lens_correction_ui::take` in `TAKERS` after `wide_angle_ui::take` |
| `crates/ui-egui/src/menus/invoke.rs` | `lens_correction_ui::menu(app, ctx, id, params)` after `wide_angle_ui::menu` |
| `crates/ui-egui/src/control/dialogs.rs` | `(lens_cmds::LENS, lens_correction_ui::describe)` in `DESCRIBE` |
| `crates/ui-egui/src/lib.rs`, `app.rs` | `PhotocraftApp::lens_correction: Option<dialogs::lens_correction_ui::LensApp>` and `lens_correction: None` |

### Filter › Sharpen › Shake Reduction

PORTS-B B13 (row 28). Upstream has no Shake Reduction (Adobe dropped it from current Photoshop, so the Photoshop 2026
catalogue in `menu_catalog.rs` does not list it); the JavaScript Pigment had it, so Pigment ports it.
- **The algorithm** (`crates/algo/src/sharpen/shake.rs`, new; tests in `sharpen/shake/tests.rs`), ported from the JS
  `estimateShakeKernel`, `noiseConstant` and `wienerDeconvolve`: the trace is estimated once per apply from the
  cepstrum of the three sharpest tiles (≤ 512 px) of the luma, in the area grown by the Blur Trace Bounds; a spike
  must be 6 MADs clear of the median, lead the runner-up by 1.35 and the gradients must be 1.6× anisotropic, else
  nothing is changed. Each colour channel is deconvolved with a constrained-least-squares Wiener filter in tiles whose
  pad follows the filter's reach (`1.4 × kernel / √K` px, at most a 2048 px FFT), so a tile matches a whole-image run
  within 1/255; Smoothing is a bilateral pass, Artifact Suppression fades the result where the original is flat.
  Trace regions (Photoshop's Advanced mode, at most 8) each get their own trace and blend by inverse squared
  distance. Alpha and transparent pixels are untouched; the selection mixes as for every filter.
  `FilterParams::ShakeReduction(ShakeOptions)` is a checked whole-domain filter (`checked_native_filter`).
- **The command** (`crates/engine/src/cmd/shake_cmds.rs`, new; tests in `shake_cmds/tests.rs`):
  `filter.sharpen.shakeReduction` `{"traceBounds":10..199=41,"sourceNoise":"auto|low|medium|high"="auto",
  "smoothing":0..100=30,"artifactSuppression":0..100=30,"regions":json}`, in Filter › Sharpen after Sharpen More
  (Photoshop listed it first; the menu builder places only after an item). New calls are validated (`BadParams`);
  stored smart filters decode tolerantly and clamp. One journaled history step through `filters::run_filter`; on a
  smart object a smart filter with Pigment's own JSON params (no PSD smart-filter mapping exists for it).
- **The dialog** (`crates/ui-egui/src/dialogs/shake_ui.rs`, new; tests in `shake_ui/tests.rs`): the generic filter
  dialog from the notation, with Photoshop's labels, Blur Trace Bounds in px, and a Blur Trace row showing the trace
  the filter would find (an image of the kernel, its length and angle, or "No blur trace found"), cached in the
  context's memory by document, revision, layer and bounds. Previewed at full resolution.
- **Not built**: the Detail loupe (dropped by PORTS-B) and the trace region rectangles on the canvas (regions are
  set by scripts, MCP and Actions through `regions`).
- **Pigment 0.4 documents** (group BR1's review): the legacy importer (`crates/io/src/legacy_pigment/filters.rs`, a
  Pigment file) maps the JavaScript Pigment's `shake-reduction` smart filter to this command with its own keys
  (`traceBounds`, `sourceNoise`, `smoothing`, `artifactSuppression`, clamped), where it used to be left out.

| Upstream file | Hook |
|---|---|
| `crates/algo/src/sharpen.rs` | `pub mod shake;` |
| `crates/algo/src/lib.rs` | `pub use sharpen::shake;`; the `ShakeReduction` variant; its arms in `halo` (`Halo::Bounds`), `label`, `kernel` (`src.crop(out)`, unreachable) and `checked_native_filter`; `shake::extra_bytes` added in `working_bytes` |
| `crates/engine/src/cmd.rs` | `pub mod shake_cmds;` and `v.extend(shake_cmds::specs());` |
| `crates/engine/src/filters_ext.rs` | `params_for`: `.or_else(\|\| crate::cmd::shake_cmds::params_for(id, p))` on the `None` arm |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod shake_ui;` |
| `crates/ui-egui/src/dialogs/filter_dialog/rows.rs` | `custom_rows`: the `shake_ui::COMMAND => shake_ui::rows(app, params)` arm |
| `crates/ui-egui/src/dialogs/filter_dialog.rs` | `"filter.sharpen.shakeReduction"` in `FULL_RESOLUTION_PREVIEW` |
| `crates/ui-egui/src/menus/items.rs` | `("filter.sharpen.shakeReduction", "filter.sharpen.sharpenMore")` in `PLACE_AFTER` |

### Select › Focus Area and Select and Mask's Object Aware

PORTS-B B14 (rows 29–31, REBASE-BR2 "B14"). Upstream had `select.focusArea` with In-Focus Range and Image Noise Level
in the generic form, and Select and Mask with Color Aware only (#2788).
- **Auto range and noise** (`crates/algo/src/segment/focus/auto.rs`, new; tests in `focus/auto/tests.rs`):
  `focus::focus_area_with(sampler, canvas, Threshold::Range(r) | Auto, Noise::Level(n) | Auto)` returns the region
  and the range and noise it used. Auto range is Otsu's threshold of the sharpness map turned back into the range
  that gives it (0.5 when the map has no split); Auto noise is 1.5 × the 20th percentile of the noise-free map.
  `focus_area` is now its wrapper and gives the same bytes as before.
- **The command** (`crates/engine/src/cmd/smartselect_cmds/focus_more.rs`, new; tests in `focus_more_tests.rs`):
  `select.focusArea` takes `autoRange`, `autoNoise`, `softenEdge` and `output` (Select and Mask's six outputs). A
  call without them runs upstream's body unchanged (`.atn` playback, old journals); the old keys keep their clamp,
  the new ones are strict (`BadParams`). Soften Edge is a 1 px Gaussian feather of the focus area. **Choice
  recorded:** REBASE-BR2 said to reuse upstream's `soften_edge` (Object Selection's Hard Edge off); its ramp is made
  for a hard mask, and on Focus Area's edge, already soft, it steepens the edge (measured: fewer soft pixels), so the
  feather the spec first named is used. Output other than the selection applies the mode to the current selection
  first; finding nothing changes nothing. The reply gives the `range` and `noise` used.
- **Select and Mask's output, shared** (`smartselect_cmds/output.rs`, new): `refine_edge`'s output block, moved
  unchanged into `output::output(s, label, output, region, pixels)`; `refine_edge` calls it with decontamination as
  `pixels`, Focus Area with the source.
- **Refine Mode** (`crates/algo/src/matting/object_aware.rs`, new; tests in `object_aware/tests.rs`):
  `RefineParams.mode: RefineMode` (`color`, the default, upstream's refinement byte for byte; `object`, the JavaScript
  Pigment's `detectEdge` blend: a guided filter fitted on trusted pixels, weight 1 outside the band and 0.02 inside,
  moved 25% towards a projection on the local foreground and background colours). `select.refineEdge` takes
  `"refineMode":"color|object"="color"` (strict). Object Aware's window is 1.5 × the radius (at most 96 px), and the
  tile halo grows to match, so tiles equal a whole-image run.
- **The dialog** (`crates/ui-egui/src/dialogs/focus_area_ui.rs`, new; tests in `focus_area_ui/tests.rs`): a framework
  parameter dialog (View; Parameters: In-Focus Range, Auto; Advanced: Image Noise Level, Auto; Output: Soften Edge,
  Output To; a Select and Mask… footer button). The canvas shows the chosen view behind it: the framework's
  `MaskViewMode` recipes through `select_mask_view::show_coverage`, Reveal Layer the recipe with `hidden` (Pigment
  cannot add a `MaskViewMode` variant), Marching Ants the focus area's ants in place of the selection's. The preview
  runs the command on the document (a reduced copy above 5 MP, scaled back); Auto writes what it picked into its
  greyed slider. OK is one journaled `select.focusArea` step with the dialog's values, the values remembered.
  **Choice recorded:** the View and the Auto boxes are remembered with the rest (the JavaScript Pigment remembered
  them); Auto is on, Soften Edge off and the view Overlay at first open.
- **Blocked by the framework:** the Select and Mask workspace (craft-imaging `SelectMaskWorkspace`) draws Refine Mode
  with Object Aware disabled, and its `RefineSettings` and `SelectMaskCommand` carry no mode, so the workspace always
  refines Color Aware; `refineMode: "object"` is reachable from scripts, MCP and Actions. When craft-libs adds the
  opt-in, `select_mask_ui::command_params` adds the key (one line). The request is in planpc/build/PKG-port-B14.md.
- **Not built:** Focus Area's add and subtract brushes (a separate row, out of PORTS-B's scope).

| Upstream file | Hook |
|---|---|
| `crates/algo/src/segment/focus.rs` | `mod auto;` and its `pub use`; `focus_area` is a one-line wrapper of the new `focus_area_with`, whose body is upstream's with two lines (`auto::sharpness_for`, `auto::threshold_for`) in place of the `sharpness` and threshold lines, and `Picked` in the returns |
| `crates/algo/src/matting.rs` | `RefineParams.mode` (field and `Default`); `.max(object_aware::halo(self))` in `halo`; `pub mod object_aware;` and `pub use object_aware::RefineMode;`; in `refine_buffer_with` the `if p.mode == RefineMode::Object` choice of the estimate; `..Default::default()` in one test literal |
| `crates/engine/src/cmd/smartselect_cmds.rs` | moved, not changed: `refine_edge`'s output block is `output::output(...)`; `focus_area`'s first line hands calls with new keys to `focus_more::run`; `refine_edge` sets `mode` from `focus_more::refine_mode`; `mode: RefineMode::Color` in `refine_params` and `ENHANCE`; the `RefineMode` import, the `LayerMask` import dropped; `mod focus_more; mod output;` and the tests module; the two spec strings |
| `crates/engine/src/cmd/cutout_cmds.rs` | `mode: matting::RefineMode::Color` in `REFINE` |
| `crates/ui-egui/src/lib.rs` | the `focus_area` field |
| `crates/ui-egui/src/app.rs` | `focus_area: None` |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod focus_area_ui;`; `super::focus_area_ui::FAMILY` in `PARAM_FAMILIES` |
| `crates/ui-egui/src/menus/invoke.rs` | the `select.focusArea` arm (no params: the dialog) |
| `crates/ui-egui/src/canvas/display.rs` | the `focus_area_ui::display_doc` line in `display_doc_live` |
| `crates/ui-egui/src/canvas/document_display.rs` | `selection_controls`: `focus_area_ui::selection_overlay` first |
| `crates/ui-egui/src/canvas/select_mask_view.rs` | `show_coverage`, a wrapper of the private `show` |
| `crates/engine/src/cmd/atn_cmds/steps_image.rs` | review BR2: `has_refine_strokes` is also true for a Refine Mode other than Color Aware, so an Object Aware step is left out of `.atn` export (neither `refineSelectionEdge` nor `smartBrushWorkspace` carries the mode); test in `atn_cmds/tests.rs` |

### Object Selection › Mode (Rectangle or Lasso) and Object Subtract

PORTS-B B16 (row 34, REBASE-BR2 "B16"). Upstream's Object Selection draws a rectangle, and its Subtract always removes
the found object. Hard Edge (#12855) is upstream's, measured against the reference application, and is not changed.
- **The algorithm** (`crates/algo/src/segment/grabcut.rs`): `object_select_in(sampler, canvas, bounds, inside,
  work_px)` runs Object Selection over any drawn region (GrabCut's probable foreground where `inside` says, background
  elsewhere in the padded window); `object_select` is its rectangle wrapper and gives upstream's bytes.
- **The command** (`crates/engine/src/cmd/smartselect_cmds/object_lasso.rs`, new; tests in `object_lasso_tests.rs`):
  `select.object` takes `"lasso":[[x,y],…≥3]` in place of `rect` (the object inside the outline, even-odd at pixel
  centres; at most `select_mask_edits::MAX_EDIT_POINTS` points of finite numbers within ±10⁷) and
  `"objectSubtract":bool=true`: false with mode `subtract` removes the drawn rectangle or outline itself (the outline
  as the Lasso tool rasterises it), with no object search; other modes and the Object Finder's point ignore it. Both
  keys are strict (`BadParams`); `lasso` with `rect` or `point` is an error. A lasso shaped like a rectangle gives the
  rectangle mode's bytes. Hard Edge shapes the lasso's object as it does the rectangle's.
- **The tool** (`crates/ui-egui/src/tools/retouch_ui/object_lasso.rs` and `retouch_ui/bar/object_mode.rs`, new; tests
  in `tools/object_selection_lasso_tests.rs`): the options bar has Mode (Rectangle, Lasso) after the operation
  buttons and Object Subtract after Hard Edge, and the hint follows the Mode. In Lasso mode the drag draws with the
  framework `LassoTool` the retouch family already owns (Patch's and Content-Aware Move's), with the bar's operation,
  ⇧ adding and ⌥ subtracting; the closed outline is one `select.object` step with `lasso`. A click keeps the Rectangle
  mode's click (the Object Finder's object, or a Quick Selection dab with Object Finder off). **Choice recorded:** a
  press inside the selection never becomes the lasso's own selection drag: Object Selection decides that itself, as in
  Rectangle mode (with Object Finder on a plain New press drags the outline, #12853; otherwise the press draws).
  `ToolOptions.object_mode` (default Rectangle) and `object_subtract` (default on) are appended to the struct.

| Upstream file | Hook |
|---|---|
| `crates/algo/src/segment/grabcut.rs` | `object_select` is a wrapper of the new `object_select_in`, whose body is upstream's with `&& inside(cx, cy)` in the trimap's inside test |
| `crates/engine/src/cmd/smartselect_cmds.rs` | the first line of `object_selection` after the mode refusal hands `lasso` and `objectSubtract: false` calls to `object_lasso::try_run`; `mod object_lasso;` and its tests module; the `select.object` spec string |
| `crates/ui-egui/src/state/tool_options.rs` | `object_mode` and `object_subtract` at the end of `ToolOptions` and its `Default`; the `ObjectMode` enum after the struct |
| `crates/ui-egui/src/state.rs` | `ObjectMode` in the `tool_options` re-export |
| `crates/ui-egui/src/canvas/tools/retouch.rs` | `RetouchTools.object_lasso` (the click's press); `RetouchTool.lasso_probe`, built in `tool`, with the lasso's operation set from the bar for Object Selection; `lassos()` also for Object Selection's Lasso mode; the press skips the rectangle in Lasso mode and records the press; the lasso passes take `lasso_probe`; `release` and `cancel` tell the click; `drain` hands Object Selection's lasso to `object_lasso::drain` first; the cursor shows an open outline's operation |
| `crates/ui-egui/src/tools/retouch_ui.rs` | `pub(crate) mod object_lasso;`; `objectSubtract` in `finish_object_selection`'s rectangle call |
| `crates/ui-egui/src/tools/retouch_ui/bar.rs` | `mod object_mode;` |
| `crates/ui-egui/src/tools/retouch_ui/bar/select.rs` | the Mode menu, the Object Subtract check box and the hint by Mode |
| `crates/ui-egui/src/tools.rs` | the `object_selection_lasso_tests` module |
| `crates/ui-egui/src/tools/tool_reset.rs` | `object_mode` and `object_subtract` in Object Selection's `reset!` list (Reset Tool and tool presets) |

### Shapes: pattern fills and strokes; the polygon's Smooth Corners and Smooth Star Indents

PORTS-B B15 (rows 32 and 33, REBASE-BR2 "B15"). Upstream's shape model and PSD already carry a pattern paint
(`Fill::Pattern`, `vscg`/`PtFl`/`vstk`), but its shape renderer drew a pattern as transparent (the pattern pixels
live in the document, above `photocraft-vector`) and `shape.create`/`shape.edit` took only `{"pattern":name}` without
copying a library pattern into the document. Its polygon rounds only the outer points of a star.
- **Rendering** (`crates/vector/src/sampled_paint.rs` and `crates/compose/src/shape_pattern.rs`, new; tests beside
  them): `Paint::Sampled` is a colour the caller samples per pixel; `compose::shape_pattern::render_shape(doc, sh)`
  samples each pattern paint from `doc.patterns` (`pattern::Tile::sample_area`), laid out as a Pattern Fill layer seen
  through the same path (linked patterns start at the path's whole-pixel bounds; the document's colour mode). It gives
  upstream's render for every shape without a pattern. A pattern the document lacks stays transparent, as before.
- **The commands** (`crates/engine/src/cmd/vector_cmds/shape_pattern.rs`, new; tests in `shape_pattern_tests.rs`): a
  pattern paint (fill, or the stroke's `color`/`fill`) is `{"pattern":name,"scale":%}` (upstream's, with its defaults)
  or `{"pattern":{"id","name","scale":1..1000,"angle":-180..180,"link":bool,"phase":[x,y]}}` (strict: `BadParams`).
  Each is resolved (the document's, then the library's, an id before a name, as Pattern Fill does) and the pattern is
  copied into the document in the same history step. `shape.info` (`fill_json`) writes the object form, so a
  read-modify-write keeps angle, link and phase. An upstream string naming no pattern is kept as given, as before.
- **The polygon** (`crates/doc/src/vector.rs`, `crates/vector/src/shapes.rs`; tests in
  `crates/vector/src/polygon_smooth_tests.rs`): `LiveShape::Polygon` gains `smooth_corners` and `smooth_indents`
  (`serde(default)`, not written when off, so files without them load unsmoothed and files from builds without the
  fields still open there as their saved path). The JavaScript Pigment's rule: an outer point rounds as far as its
  edges allow with Smooth Corners (else by `corner_radius`), a star's inner point as far as its edges allow with
  Smooth Star Indents (else sharp, as upstream); arcs that meet join into one smooth knot, as the JavaScript app drew
  them. Without the flags the geometry is upstream's. `shape.create`/`shape.edit` take `"smoothCorners"` and
  `"smoothIndents"` (strict booleans), kept from the shape when absent, like `cornerRadius`; scaling keeps them. With
  Smooth Corners there is no corner-radius widget on the canvas (`shape_controls.rs`).
- **PSD**: polygons still export as paths (upstream maps no live polygon), so a smoothed star reopens from PSD as its
  outline; `.pigment` keeps it live. Pattern fills and strokes round-trip through both with scale, angle, link and
  phase (`crates/io/tests/it/shape_pattern_polygon.rs`); a pattern-filled shape without a stroke reopens from PSD as
  a shape, and one without stored pixels (32-bit) is drawn from the document's patterns on open (review BR2).
- **Pigment 0.4 documents** (`crates/io/src/legacy_pigment/paint.rs`): a smoothed JavaScript polygon opens live with
  its flags (it opened as a path with a note before); the regenerated outline matches the stored one.

| Upstream file | Hook |
|---|---|
| `crates/doc/src/vector.rs` | `smooth_corners` and `smooth_indents` on `LiveShape::Polygon`; a serde back-compat test |
| `crates/vector/src/lib.rs` | `pub mod sampled_paint;`, the `Paint::Sampled` variant and its arm in `Paint::at` |
| `crates/vector/src/shapes.rs` | `round_corners_where` is a wrapper of the new per-vertex `round_corners_by`; `polygon_vertex_radius` and `join_meeting_arcs`; `live_path`'s polygon arm uses them when a smooth flag is on; the `polygon_smooth_tests` module; test literals list the new fields |
| `crates/compose/src/lib.rs` | `pub mod shape_pattern;` |
| `crates/engine/src/cmd/vector_cmds.rs` | `mod shape_pattern;`; the `shape.create`/`shape.edit` spec strings |
| `crates/engine/src/cmd/vector_cmds/params.rs` | `fill_json`'s pattern arm writes the object form; `parse_fill` takes it; the polygon arm of `live_from_params` reads the smooth flags |
| `crates/engine/src/cmd/vector_cmds/shape.rs` | `refresh_shape` renders through `compose::shape_pattern::render_shape`; `shape_create` and `shape_edit` resolve the params' patterns first; `with_shape` is a wrapper of `with_shape_patterns`, which copies them into the document in the edit; `smoothCorners`/`smoothIndents` in `shape_edit`'s geometry keys; the transform keeps the flags |
| `crates/ui-egui/src/tools/shape_controls.rs` | no corner widget with Smooth Corners; the radius preview keeps the flags |
| `crates/io/src/legacy_pigment/paint.rs`, `layer_kinds_tests.rs` (Pigment's) | the smooth flags mapped; the "smoothed" note and its test case gone |
| `crates/io/src/vector_map.rs`, `crates/format/tests/it/triangle_live.rs`, `crates/vector/src/{star_outer_corner_radius,triangle_box_geometry}_tests.rs`, `crates/ui-egui/src/dialogs/shape_dialog/tests.rs` | test literals list the new fields |
| `crates/io/tests/it/main.rs` | the `shape_pattern_polygon` module |
| `crates/io/src/vector_map.rs` (`shape_blocks`) | review BR2: a pattern-filled shape always gets a `vstk` (stroke off), as Photoshop's shapes have, so it reopens from PSD as a shape and not as a pattern fill layer with a vector mask (`psd_import::soft_shape_fill`) |
| `crates/io/src/psd_import.rs` | review BR2: a shape with no stored pixels and a pattern paint is left unrendered in the layer pass and drawn by `render_pattern_shapes` in `finish_import`, once the document's patterns are read |
| `crates/engine/src/cmd/vector_cmds/shape.rs` (`paste_shape_fill`, `paste_shape_stroke`) | review BR2: Paste Fill and Paste Complete Stroke copy the pasted pattern into the document (`shape_pattern::pasted`: the document it came from, else the library) in the same step |
| `crates/compose/src/shape_split.rs` | 0.6.0 fix BR2-H1: `split` is a wrapper of `split_in`, which draws both parts through `shape_pattern::render_shape_in` with the render's patterns and hashes them into the key (`shape_pattern::hash_patterns`), so a stroked pattern shape with effects or clipped layers keeps its pattern in the fill and the stroke |
| `crates/compose/src/composite.rs`, `crates/compose/src/pattern.rs` | 0.6.0 fix BR2-H1: `split_parts_with` calls `split_in` with `cx.patterns`; `PreparedPatterns::mode` |
| `crates/gpu/src/plan/planner.rs` | 0.6.0 fix BR2-H1: the two shape splits call `split_in` with the plan's patterns and mode (test in `plan/pigment_lower.rs`) |
| `crates/engine/src/cmd/layer_copy_cmds.rs` | 0.6.0 fix BR2-H2: `copy_to_document` gives the copies the source's patterns; `adapt_copies` and `translate_copies` render the copies' shapes against `landing_view` (the destination's canvas and colour with its patterns plus the copies' it lacks), so a pattern shape copied or pasted into a document without its pattern is drawn |
| `crates/engine/src/cmd/vector_cmds/shape.rs` (`shift_shape`) | 0.6.0 fix BR2-H3: a shape with an unlinked pattern paint renders again when moved instead of translating its cache, so the pattern stays put in the document |

The interface (`crates/ui-egui/src/tools/shape_pattern_ui.rs`, new; tests in `shape_pattern_ui_tests.rs` and
`tools/vector_ui/pattern_paint_tests.rs`):
- **The Pattern tab.** The Fill and Stroke chips of the shape options bar and of Shape Properties get the framework's
  Pattern tab (`PaintChip::pattern_editor`), whose body is craft-draw's `PatternFillEditor` over the library's patterns
  and the active document's own (tiles from a framework `TextureStore`). Picking or editing is `PaintChange::Pattern`:
  `shape.edit` with the object form on the selected shape (one coalesced step), and the next shape's paint as the tool
  default (in the slot the gradient uses, `ToolOptions.shape_fill_gradient`/`shape_stroke_gradient`). A chip shows a
  shape's pattern with its tile.
- **The gear.** The Polygon and Star tools have a gear after the bar: Smooth Corners and Smooth Star Indents (the
  latter greyed for the Polygon tool, whose polygons have no indents). With a polygon shape layer selected from Path
  or Direct Selection it edits that layer (one `shape.edit` step); with the tools it sets
  `ToolOptions.polygon_smooth_corners`/`polygon_smooth_indents`, which the drag and Create Polygon both take through
  `geometry_params` (sent only when on). Reset Tool resets them.
- **Blocked by the framework** (craft-libs, pinned): the Create Polygon dialog is craft-draw's `CreateShapeDialog` and
  the Shape Properties panel is `ShapePanel`, whose `ShapeChange` is `#[non_exhaustive]` with no smooth variants.
  Neither can show Smooth Corners or Smooth Star Indents; Create Polygon takes the gear's values, and Properties shows
  no boxes. The request is in `planpc/build/PKG-port-B15.md` ("For the project's owner").

| Upstream file | Hook |
|---|---|
| `crates/ui-egui/src/tools/shape_paint_ui.rs` | `PaintChange::Pattern`; `paint_param`, `paint_of` and `fill_param` take a pattern; `ChipLibrary.patterns`, `with_patterns`, `pattern` and `decorate`; `decorate_chip` adds the Pattern tab |
| `crates/ui-egui/src/tools/shape_options.rs` | `paint_change` takes the chip's pattern; `paint_edit` and `set_tool_paint` take `PaintChange::Pattern`; the library gets the patterns and decorates the appearance; the gear after Align Edges |
| `crates/ui-egui/src/tools/vector_ui/options.rs` | `edit_of` lays a Pattern paint over the chip's pattern (`picks_pattern`); the Properties library gets the patterns and decorates the appearance |
| `crates/ui-egui/src/tools/vector_ui/shapes.rs` | `geometry_params` adds the gear's smoothing to polygon and star geometry |
| `crates/ui-egui/src/tools/vector_ui/shapes.rs` (`tool_paint_source`), `crates/ui-egui/src/tools/shape_options.rs` (Fill on, a new stroke's paint) | 0.6.0 fix BR2-H4: the tool default paint goes through `shape_pattern_ui::usable_tool_paint`, so a remembered pattern that neither the library nor the active document holds gives way to the foreground or background colour instead of failing every new shape |
| `crates/ui-egui/src/state/tool_options.rs` | `polygon_smooth_corners` and `polygon_smooth_indents` at the end of `ToolOptions` and its `Default` |
| `crates/ui-egui/src/tools/tool_reset.rs` | both in the polygon tools' `reset!` list |
| `crates/ui-egui/src/panels/preset_browser.rs` | `pattern_image` is `pub(crate)` |
| `crates/ui-egui/src/tools.rs`, `crates/ui-egui/src/lib.rs` | `mod shape_pattern_ui;` and its `use` |
| `crates/ui-egui/src/tools/vector_ui.rs` | the `pattern_paint_tests` module |

### The Adjustment Brush tool; Preferences › Cursors › Brush Leash

PORTS-B B17 (rows 36 and 38, REBASE-BR2 "B17"). Upstream has no Adjustment Brush, and its smoothing string (the brush
leash) is always the framework's `StraightLinePreview` in the theme's overlay colour.
- **The tool** (`crates/ui-egui/src/tools/adjustment_brush.rs`, new; tests in `adjustment_brush_tests.rs`):
  `Tool::AdjustmentBrush` ("Adjustment Brush Tool", key B, last in the Brush group, a brush-like tool), its
  `ToolCommand` (`toolSelect.adjustmentBrush`, alias `tools.select.adjustmentBrush`) and an original icon
  (`assets/icons/adjustment-brush.svg`, in `icon_data.rs` and `ATTRIBUTION.md`).
  - The first stroke, when the active layer is not an adjustment layer of the bar's kind with a mask, runs
    `layer.newAdjustmentLayer.<kind>` and `layer.layerMask.hideAll`, and the stroke is the Brush's own `paint.stroke`
    (live preview and commit) with `"target":"mask"` and `"color"` white; all of them carry one `"coalesce"` key, so
    the layer and its first stroke are one History state (labelled "New <kind> Layer"). Properties then opens.
  - With a selection, the new layer takes it as its mask and drops it (upstream's rule for new adjustment layers), so
    the brush loads it back (`select.loadSelection` from the mask, same key) before hiding the mask: the selection
    still limits the paint and stays.
  - Later strokes on such a layer paint its mask, each a state of its own. Subtract, or ⌥ at the press, paints black;
    with no such layer it is refused in the status bar (the JavaScript app's rule). The swatches never change.
  - A press that makes a layer is not refused for the active layer's lock, visibility or kind (it paints none of
    them); a press on the adjustment layer has the painting tools' refusals.
  - The options bar: Adjustment (every `layer.newAdjustmentLayer.*` command of the registry, by its label), Mode (Add,
    Subtract), Opacity and Flow, after the brush picker. `ToolOptions.adjustment_brush_kind` (default
    `brightnessContrast`) and `adjustment_brush_mode` are appended to the struct; Reset Tool and tool presets cover them.
  - `.tpl` files: the class `adjustmentBrushTool` (best knowledge; the JavaScript app wrote the same, no file from
    Photoshop was read), and the JavaScript tool `adjustment-brush` with its `kind` and `mode`, so Pigment 0.4/0.5
    presets of the tool load, and Migrate Presets takes them.
- **The leash** (`crates/ui-egui/src/tools/brush_leash.rs`, new; tests in `brush_leash_tests.rs`):
  `prefs::Cursors.show_brush_leash` (default on) and `brush_leash_color` (`cursors.brushLeashColor`, a `#rrggbb`
  colour, default the JavaScript Pigment's `#4080ff`: no Photoshop sample was available to read Photoshop's default).
  Preferences › Cursors shows them as "Show Leash While Smoothing" and "Leash Color" (built from the struct). Off, no
  string is drawn. In the theme's own overlay colour the framework line draws it; in any other colour Pigment draws
  the same shape (thick halo, thin line, dot at the brush end) with egui's painter in canvas space, because
  `StraightLinePreview` takes no colour.

| Upstream file | Hook |
|---|---|
| `crates/ui-egui/src/state/tool.rs` | `Tool::AdjustmentBrush` in the enum, `ALL` (70), `label`, `is_brushlike` and `key` |
| `crates/ui-egui/src/panels/tool_commands.rs` | the `ToolCommand::AdjustmentBrush` variant and its two mapping arms |
| `crates/ui-egui/src/panels/toolbar.rs` | the tool in the Brush slot of `TOOL_SECTIONS` |
| `crates/ui-egui/src/icon_data.rs` | the `adjustment-brush` row |
| `crates/ui-egui/src/state/tool_options.rs` | `adjustment_brush_kind` and `adjustment_brush_mode` at the end of `ToolOptions` and its `Default` |
| `crates/ui-egui/src/tools/tool_reset.rs` | the Adjustment Brush's `reset!` list |
| `crates/ui-egui/src/tools.rs`, `lib.rs` | `pub mod adjustment_brush;`, `pub(crate) mod brush_leash;` and their re-exports; the `PhotocraftApp::adjustment_brush` field (`app.rs`: its default) |
| `crates/ui-egui/src/canvas/strokes.rs` | one line in `stroke_params` (`adjustment_brush::stroke_params`); the tool in `strokes_live`; the tool in `finish`'s `commit_brush_stroke` arm and the `after_stroke` line after it |
| `crates/ui-egui/src/canvas/paint_tool.rs` | the `before_stroke` call in `begin` after `sync_tool_brush`; `adjustment_brush::cancel` in `drop_stroke` |
| `crates/ui-egui/src/canvas/tools/mod.rs` | the `adjustment_brush::preflight` line first in `Preflight::refused` |
| `crates/ui-egui/src/tools/retouch_ui/bar.rs` | the `Tool::AdjustmentBrush` arm (`adjustment_brush::bar`) |
| `crates/ui-egui/src/tools/brush_feedback.rs` | `show_smoothing_string` hands the line to `brush_leash::show` (the framework's import moved there) |
| `crates/ui-egui/src/prefs/prefs_ui/fields.rs` | the two `label_override` rows |
| `crates/engine/src/prefs.rs` | `show_brush_leash` and `brush_leash_color` at the end of `Cursors` and its `Default`; `AdjustmentBrush` in `DEFAULT_TOOLBAR`'s Brush group |
| `crates/engine/src/shell_commands.rs` | the `tools.select.adjustmentBrush` row of `TOOLS` (shortcuts, toolbar names) |
| `crates/engine/src/prefs/validate.rs` | `brushLeashColor` among `is_color`'s leaves |
| `crates/engine/src/prefs/tests.rs` | `brush_leash_preferences_validate_and_round_trip` |
| `crates/io/src/tpl_map.rs` | the `adjustmentBrush` class, the `adjustment-brush` JavaScript tool, `adjustmentBrush` among `PAINTING`, its `kind`/`mode` arm in `common_from_js` and `js_kind` |
| `crates/io/src/tpl_map/tests.rs`, `crates/engine/src/presets/tools/tpl/tests.rs`, `crates/engine/tests/it/migrate_pigment_04.rs`, `crates/ui-egui/src/panels/preset_panels/tool_presets_menu/tests.rs`, `crates/ui-egui/src/dialogs/migrate_presets_ui/tests.rs` | the JavaScript fixtures' Adjust Brush preset now loads (8 presets, tools 4, 23 migrated) |
| `crates/ui-egui/src/state.rs` (test), `crates/ui-egui/src/prefs/prefs_ui/shortcut_capture_tests.rs`, `README.md` | `Tool::ALL` is 70; the B key's holders; the README's tool count and list |

**For the project's owner (craft-libs request, optional):** a per-instance colour on `StraightLinePreview`
(`CL/ui-canvas/src/canvas_controls/line_preview.rs`), e.g. `.color(Color32)` taking the place of the overlay
`stroke` token for the line and the dot while keeping the halo. With it, `brush_leash::show` would always hand the line
to the framework and drop its own painter.

### Edit › Fill › Pattern › Script (Scripted Patterns)

PORTS-B B18 (row 37, REBASE-BR2 "B18"). Upstream's Fill tiles a pattern only; "Bricks" and "Weave" are plain
procedural patterns, not scripts.
- **The scripts** (`crates/algo/src/scripted_patterns.rs`, new; tests in `scripted_patterns/tests.rs`): the
  JavaScript Pigment's `scriptPlacements`, `symmetryOps` and `recolorTile` ported line for line (Brick Fill, Cross
  Weave, Place Along Path, Random Fill, Spiral, Symmetry Fill with nine symmetry types). One random number generator,
  the crate's SplitMix64 seeded with the fill's seed (the JavaScript app used mulberry32, so a JavaScript seed places
  other copies). More than 50 000 copies is an error, where the JavaScript app stopped placing silently. `render`
  draws the copies in order over transparent, bilinear from the tile (transparent beyond its edges), recoloured per
  sample (no 5° / 2 % cache, so the colours are exact), in parallel bands of 64 rows that check the job's cancel flag
  per band and per copy row; `extra_bytes` counts what it holds beyond its output.
- **The command** (`crates/engine/src/cmd/fill_cmds/script.rs`, new; tests in `script/tests.rs`):
  `edit.fill {"contents":"pattern","script":{"id":…}}` with every option key strict (unknown keys, wrong types and
  values outside Photoshop's ranges are errors). The copies are placed on the calling thread; rendering is a job
  (`jobs::run`: cancellable in the background), refused first when the area's RGBA, the tile and the copies would
  pass the dense-buffer budget. The result is blended like any Fill (mode, opacity, Preserve Transparency, selection,
  one "Fill" state). Place Along Path follows `script.path` (`work`, `layer` or a saved path; by default the work
  path, else the layer's path), flattened at half a pixel; without one it is an error. **The seed:** a script
  without one gets a fresh seed before the command runs (`script::with_seed`, called by the dispatcher), so the run
  and the journal see the same params and a recorded Fill replays exactly. A `.atn` export leaves a scripted Fill
  out of Photoshop's `Fl  ` event (Photoshop's descriptor for scripts was not available to read).
- **The dialog** (`crates/ui-egui/src/dialogs/fill_script_rows.rs`, new; tests in `fill_script_rows/tests.rs`): under
  Contents › Pattern, Script (None and the six scripts; Place Along Path greyed without a path) and the field table
  of the JavaScript `SCRIPTS`. Shared rows (Pattern Scale, Spacing, Color and Brightness Randomness) show under
  Pattern and take input for the scripts that have them; each script's own rows show while it is chosen; leaving
  Pattern drops the Script. OK sends the Paths panel's path for Place Along Path, and no seed (the engine draws it).
  Photoshop asks for a script's options in a second dialog; the form dialog shows them in Fill itself.

| Upstream file | Hook |
|---|---|
| `crates/algo/src/lib.rs` | `pub mod scripted_patterns;` |
| `crates/engine/src/cmd/fill_cmds.rs` | `pub(crate) mod script;`; `script::only_with_pattern` after `contents`; in the pattern arm, `script::fill` when `script` is given |
| `crates/engine/src/cmd.rs` | the `script` object in `edit.fill`'s params doc |
| `crates/engine/src/jobs.rs` | `fill_cmds::script::with_seed` in `dispatch`, after the params checks (the journaled seed) |
| `crates/engine/src/cmd/vector_cmds.rs`, `vector_cmds/paths.rs` | `resolve_path` crate-visible (re-exported with `is_work` and `path_mut`) |
| `crates/engine/src/cmd/atn_cmds/steps_layer.rs` | `fill_to` returns `None` for a scripted Fill |
| `crates/engine/tests/panic_hunt.rs` | five scripted-pattern rows |
| `crates/automation/src/workspace/tests.rs` | review BR2: `edit.fill` in `documents_filesystem_path_params`' document-path list (`script.path` names a document path, not a host file; CI's `registry_filesystem_path_params_are_classified` failed on 5fa3c09a without it) |
| `crates/ui-egui/src/dialogs.rs` | `pub(crate) mod fill_script_rows;` |
| `crates/ui-egui/src/dialogs/fill_ui.rs` | `rows` takes `has_path` and appends the script rows; the Contents row `.resets(["script"])`; `defaults` sets Script None; `open` holds the Paths panel's path (`scriptPath`); `params` adds `script` under Pattern |

## Keeping the rebrand: `scripts/pigment-rebrand.py`

Most of the rebrand is mechanical and done by [`scripts/pigment-rebrand.py`](../scripts/pigment-rebrand.py):
the product name in Rust strings (not comments, not the kept markers; `///` doc comments in the
files clap and the MCP server turn into help), the binary names in the app's, CLI's, MCP's,
engine's and interface's text, and the application id in every text file (except PhotoCraft's own
document type, `ai.storyteller.photocraft.document`). It is idempotent; `--check` lists what it would
change and fails if anything is left. It also checks the user guide (`docs/user/`, which it does not
rewrite): a page that sends people to PhotoCraft's downloads, launcher, website or Discord, or links
the repository's `HEAD`, fails the run. Links to Pigment's tree and guide (`links.rs`, the AppStream
homepage and help, nfpm's homepage, WiX's `ARPURLINFOABOUT`) name the tag `pigment-v<version>`,
not `HEAD` or the bare repository: the default branch holds the JavaScript app (Pigment 0.1 to 0.4).

The interface catalogues are not in this tree: they come from craft-i18n at the commit in
`craft-i18n.rev`, and `crates/ui-egui/build.rs` (`rebrand_catalog`) rebrands them as it embeds them,
in the English and the translated column alike (so the rebranded English strings still find their
rows), with the case endings Finnish, Hungarian, Turkish and Korean put on the name adjusted for
"Pigment" and Tamil's transliteration replaced. Strings Pigment added (the four links, the credit
line, the agents switch) have no translations yet and show in English.

The rest was done by hand and is listed above: `crates/format/src/brand.rs` (names, versions,
application id, extension, the legacy check), `crates/io/src/legacy_pigment/`, the `.pigment`
extension (`crates/io/src/lib.rs`, `export_estimate.rs`, `crates/automation/src/{files,workspace}.rs`,
`crates/engine/src/cmd/file_cmds/{open,paths,batch_run}.rs`, `print_cmds.rs`, `video_cmds.rs`,
`crates/ui-egui/src/{app/files.rs, control/dispatch.rs, home_recent_ui.rs, file_dialog/filters.rs}`,
`crates/ui-egui/src/prefs/prefs_ui/fields.rs` (the File Handling label),
`apps/photocraft/src/services.rs`, `apps/photocraft-cli/src/batch.rs`, `apps/photocraft-web/src/web.rs`),
the version line (`crates/format/src/brand.rs`, `apps/photocraft/src/launch_args.rs`,
`apps/photocraft-cli/src/lib.rs`, About in `crates/ui-egui/src/dialogs/credits.rs`), the folders
(`crates/automation/src/app_dirs.rs`, `apps/photocraft/src/{app_dirs.rs, logging.rs, services.rs}`,
the theme folder in `crates/ui-egui/src/app/{framework,prefs}.rs`), the links
(`crates/ui-egui/src/links.rs`, `dialogs/credits.rs`, `canvas/start_screen.rs`,
`crates/engine/src/shell_commands.rs`, `crates/engine/src/build_info.rs`), updates
(`crates/ui-egui/src/updates_ui.rs`, `menus/state.rs`, `lib.rs`, `apps/photocraft/src/main.rs`),
the agents gate (`crates/automation/src/{agent_link,live}.rs`,
`crates/ui-egui/src/prefs/prefs_ui/{agents,custom_rows,fields}.rs`,
`apps/photocraft-cli/{src/automation.rs,Cargo.toml}`, `apps/photocraft/src/main.rs`), the `[[bin]]` names in
`apps/*/Cargo.toml`, the Windows resources (`apps/*/build.rs`), the catalog rebrand
(`crates/ui-egui/build.rs`), packaging (desktop entry, AppStream, MIME package, AppRun, nfpm,
package scripts, Flatpak manifests, Info.plist document types, WiX, the install policy), the icon
(`assets/app-icon/`, `packaging/icons.sh`), the web pages' text, README, NOTICE, ATTRIBUTION.md and
the release notes.

## Merging a later upstream revision

1. Fetch PhotoCraft and note the new revision `NEW` (`git ls-remote https://github.com/storytold/photocraft main`).
   `OLD` is the revision in `UPSTREAM-REVISION`.
2. Diff upstream between the two revisions, leaving out what Pigment doesn't ship:
   ```sh
   git clone https://github.com/storytold/photocraft /tmp/pc && cd /tmp/pc
   git diff --binary OLD NEW -- . ':!docs/brand' ':!.github' ':!.coderabbit.yaml' ':!sonar-project.properties' > /tmp/upstream.patch
   ```
3. Apply it to `pigment/` with a three-way merge, so hunks that touch rebranded lines become conflicts
   instead of failures:
   ```sh
   cd /path/to/claude && git apply --3way --directory=pigment /tmp/upstream.patch
   ```
   `git apply` is all or nothing: an upstream deletion of a file Pigment changed fails as "patch does
   not apply" and stops the whole patch. Pass `--exclude=pigment/<path>` for each such file and `git rm`
   it after (the `057297b` merge had 13). For renamed files (the packaging files, `packaging/windows/photocraft.wxs` and `.wxl`, the icon
   files) apply their hunks to the Pigment names (`git apply --3way` follows a rename only when it
   can; otherwise apply the hunk by hand). Never take back PhotoCraft's icon files or `docs/brand/`.
4. Resolve the conflicts by keeping Pigment's names, ids, links, folders, update behaviour and
   agents gate from the tables above and taking upstream's other changes.
5. Run the rebrand pass, then check that it left nothing:
   ```sh
   cd pigment   # the globs below are relative to the folder searched
   python3 scripts/pigment-rebrand.py && python3 scripts/pigment-rebrand.py --check
   rg -n 'PhotoCraft' . --glob '*.rs' --glob '!target' | grep -v -E ':[0-9]+:\s*(//|\*)'   # only the kept markers
   rg -n -i 'getartcraft|discord\.gg|storytold/photocraft' . --glob '!target' --glob '!docs/**' --glob '!book/**'
   rg -n '\.pcraft' . --glob '*.rs' --glob '!target'   # new messages and labels should name .pigment too
   ```
   Compare each list with the previous revision's (`git grep` at the last release) rather than
   reading it whole: the new lines are the ones to decide.
   New upstream strings that name the product become "Pigment"; their catalogue rows are rebranded
   at build time. A new file-format marker that PhotoCraft reads back must keep its name: add it to
   `KEEP_LINE` in the script (or put `upstream-ok` on the line). Check new `///` doc comments in the
   clap and MCP files (`HELP_DOC_FILES`) and new packaging files by hand. Words the craft framework
   draws come from craft-libs: those in the craft-i18n catalogs are rebranded by `build.rs`, but an
   English default that names the suite (as the agents page's `agents.intro` and `agents.off` named
   the ArtCraft Launcher) needs an override on Pigment's side; look at every framework page or
   window upstream newly draws.
6. Update `UPSTREAM-REVISION`, `UPSTREAM_VERSION` and `UPSTREAM_REVISION` in
   `crates/format/src/brand.rs` and the tests that print the version line (`brand.rs`,
   `apps/photocraft-cli/tests/it/cli.rs`, `apps/photocraft/tests/it/command_line_usage.rs`), this page's upstream
   revision, and `craft-i18n.rev` if upstream moved it (the Flatpak manifests pin the same commit).
7. If upstream added an update path (a new craft-update call, an updater in a package format, a
   version check) or another outgoing request, point it at Pigment's releases or turn it into a link,
   and add it to the endpoint table above; Pigment makes no network request on its own. A craft-libs
   crate newly linked can bring a network path even when upstream's own code does not change
   (`cargo tree -p photocraft -i ureq` lists who links the HTTP client). If upstream or the framework
   added a file or folder to the settings folder, or a variable that chooses a folder, check it
   against the [clash table](#the-settings-folder-and-pigment-0104) and the variables above; the
   framework's defaults are the Craft apps' shared folders, so pass Pigment's own explicitly.
8. Build and test the packages the merge touched (`cargo build -p photocraft -p photocraft-cli`,
   `cargo test -p …`), and run `pigment --version` and `pigment-cli --version`.
9. Check `scripts/upstream-test-failures.txt`. It lists the integration tests that already fail on
   PhotoCraft's own tree at the imported revision through no change of Pigment's (0.5.0 listed 60
   in photocraft-format, photocraft-io and photocraft-raw, written for an earlier craft-libs than
   the one abb30df's Cargo.lock pinned; at `057297b` upstream deleted 7 and the other 53 pass, so
   the list is empty). `pigment-ci.yml` skips exactly those names in its Tests step and runs them on
   their own in a step that doesn't fail the job. Run that step's command after a merge, remove the
   lines of the tests that pass and of those upstream deleted, and add a test only when it fails on
   upstream's own tree too; never add one that the rebrand or a Pigment hook broke: fix that one.
   `scripts/upstream-test-filter.py` turns the list into the test filter, by package and exact
   name, so keep each test under its `# <package> --test <target>` section line. Also check the CI
   settings upstream's gate changed (`.github/` is left out of the patch): the craft-fonts commit
   in `pigment-ci.yml` and `pigment-release.yml` (`CRAFT_FONTS_REF`), the test build's
   environment (`CARGO_PROFILE_DEV_DEBUG`, `CARGO_PROFILE_TEST_STRIP`), and the checks of
   `cargo xtask ci lint` (Pigment's gate runs `egui-fork`, `layers`, `panel-commands`,
   `test-binaries` and `scorecard --check`).

`pigment-ci.yml` runs the tests with cargo-nextest (its `ci` profile in `.config/nextest.toml`), as
PhotoCraft's own gate does: one process per test, which its tests are written for. Under plain
`cargo test` a timing-sensitive test (automation's bridge authentication) failed now and then. The
gate also runs the engine's panic hunt (upstream's AGENTS.md rule 9): run it after adding or
changing a command, `cargo test -p photocraft-engine --test panic_hunt -- --ignored`.

Pigment 0.5.0 repaired one upstream test for nextest rather than skipping it:
`crates/ui-egui/src/tools/type_tool/panels_toggle_tests.rs`, whose `bare_app()` waited for the
installed fonts' scan (`photocraft_text::shared()`), since the Type options bar draws "Loading
fonts…" until that scan ends and then moves its buttons. Upstream rewrote those tests at `057297b`
and `bare_app()` is gone, so the line went with it. If a test that clicks in the Type options bar
without a type layer starts to miss now and then, that wait is the repair.
