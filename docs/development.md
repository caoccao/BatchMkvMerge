# Development

## Build rules

- **Always build and run the release profile. Never build a debug build.**
  Every cargo invocation in this repo, in docs and in CI carries `--release`
  (or `-r`): `cargo build --release`, `cargo run --release`,
  `cargo test --release`, `cargo check --release`, `cargo llvm-cov --release`.
  GPUI debug builds are slow to compile, slow to start and render at a
  fraction of release frame rates. Do not add `[profile.dev]` tuning as a
  workaround; use release.
- **Installers are built with the `dist` profile**, which inherits `release`
  and adds LTO, `codegen-units = 1` and symbol stripping:
  `cargo packager --profile dist`, `cargo generate-rpm --profile dist`.
  `dist` is a release build with slower, tighter optimisation; it is used for
  packaging only, never for the edit-test loop.

## Tech Stack

- Rust (edition 2024), a Cargo workspace: the UI-free `crates/bmm-core` library, `crates/bmm-platform` and the application `crates/bmm-app` (package `BatchMkvMerge`)
- [gpui-kit](https://crates.io/crates/gpui-kit) 1.2.0 (exact pin; the default `gpui-pre` feature now selects official GPUI 0.3.0) for the user interface
- [rust-i18n](https://crates.io/crates/rust-i18n) 4.2 for localization (9 locales under `crates/bmm-app/locales/`)
- `crates/bmm-platform`: per-OS integrations GPUI lacks (taskbar / Dock / launcher progress through `ITaskbarList3`, `NSDockTile`, the `com.canonical.Unity.LauncherEntry` D-Bus signal)
- Native Rust media metadata parser under `crates/bmm-core/src/media_metadata/`
- Dedicated worker threads for merge processes, which push `MergeEvent`s to the app
- Installers: cargo-packager (`.app`, `.dmg`, NSIS `.exe`, WiX `.msi`, `.deb`, `.AppImage`) and cargo-generate-rpm (`.rpm`)

### External tools

- MKVToolNix (`mkvmerge`) is required for merge execution
- BetterMediaInfo is optional and enabled when configured in Settings

## Tooling

- [Rust](https://www.rust-lang.org/) 1.101.0 — pinned in `rust-toolchain.toml` at the repository root
- [cargo-packager](https://crates.io/crates/cargo-packager) 0.11.8 on Windows and macOS. On Linux, use the revision below for the [AppRun permissions fix](https://github.com/crabnebula-dev/cargo-packager/pull/509).
- [cargo-generate-rpm](https://crates.io/crates/cargo-generate-rpm) 0.21.1 for RPMs.
- [cargo-llvm-cov](https://crates.io/crates/cargo-llvm-cov) — coverage gate
- [Node.js](https://nodejs.org/) 26 (26.8 or newer) and [pnpm](https://pnpm.io/) 11 — maintenance scripts under `scripts/ts/`

Install the Linux packaging tools with the same pins as CI.

```bash
cargo install --locked --git https://github.com/crabnebula-dev/cargo-packager --rev d3a520ef0e3ddc4325cefa982ed5fd7322484354 cargo-packager
cargo install --locked --version 0.21.1 cargo-generate-rpm
```

## Repository layout

- `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`: Cargo workspace root (members `crates/bmm-core`, `crates/bmm-platform`, `crates/bmm-app`; one `target/`)
- `crates/bmm-app/`: the application (`src/`; `src/domain/` holds the UI logic without GPUI: merge trees, group cards, size and time labels, queue states, parse-error messages, path word navigation; `src/state/` the config, file, queue and navigation stores, with background parsing, the profile automation, the profile edits (add, delete, reset, switch) and the track tables' edits (which fan out over a group card's units); `src/merge_events.rs` the bridge from the core's merge queue; `src/notifications.rs` the toast of every finished merge and the notice sent once the queue drains; `src/actions.rs` enqueue, copy commands, cancel, delete, clear and the queue's per-drive Resume All / Cancel All / Clear Completed across stores, and BetterMediaInfo detection; `src/tools.rs` the MKVToolNix and BetterMediaInfo detection behind the Integration settings; `src/updates.rs` the startup update check and Skip this version; `src/ui/` the screens and shortcuts, with the file and group cards in `src/ui/cards/`, the output path dialog in `src/ui/output_dialog.rs`, the track table and its language and track-name cells in `src/ui/track_table/`, the Queue tab in `src/ui/queue/`, the read-only path text of the cards and queue rows, which can be selected and copied, in `src/ui/selectable_path.rs`, the topmost completion window in `src/ui/topmost.rs`, the Settings dialog (gpui-kit's `Settings` component: pages, the language picker, the track-name editor, the tool path rows) in `src/ui/settings/`, the update banner in `src/ui/update_banner.rs`, the toolbar's group-mode and profile menus in `src/ui/toolbar.rs` and word keys for path inputs in `src/ui/word_navigation.rs`; `src/platform/` window geometry and title, close guard, macOS menus, file dialogs and the taskbar progress; `src/i18n.rs` and `src/theme.rs`), its locale files (`locales/`), theme sets (`themes/`), embedded images (`assets/`) and installer inputs (`packaging/`: icons, desktop entry, the macOS `Info.plist` overlay, WiX template)
- `crates/bmm-platform/src/`: taskbar / Dock / launcher progress per OS
- `crates/bmm-core/src/`: UI-free core (config, merge queue and `MergeEvent`s, services, MKVToolNix, update check, the result types of `protocol.rs`; the track rows of the selection table in `media_track.rs`, the `mkvmerge` command line in `merge_args.rs`, and the MKV language list and its lookups in `languages.rs`)
- `crates/bmm-core/src/media_metadata/`: native parser implementation
- `crates/bmm-core/tests/`: parser fixture integration tests, and `merge_args_golden.rs` with its cases in `tests/golden/` (`*.json` plus the synthetic inputs in `fixtures.rs`)
- `docs/parsers/`: parser coverage and behavior notes per format
- `scripts/ts/`: version bumps and GitHub Actions artifact downloads

## Commands

```bash
cargo run --release -p BatchMkvMerge                         # run the app
cargo check --release --workspace                            # fast Rust type-check
cargo test --release --workspace                             # run all Rust tests
cargo llvm-cov --release -p bmm-core                         # line coverage of the core crate (CI gate: 90 %)
cargo build --profile dist -p BatchMkvMerge                  # installer build (release + thin LTO, stripped)
cargo packager --profile dist -p BatchMkvMerge -f app,dmg    # macOS; nsis,wix on Windows; deb,appimage on Linux
cargo generate-rpm --profile dist -p crates/bmm-app          # .rpm on Linux
```

Installers land in `target/packager/` (`target/generate-rpm/` for the `.rpm`).

The Linux dependencies in `crates/bmm-app/Cargo.toml` come from two sources. `dpkg-shlibdeps` on the `ubuntu-22.04` `dist` binary gives the libraries it links (`libc6 (>= 2.35)`, `libgcc-s1`, `libxcb1`, `libxkbcommon0`, `libxkbcommon-x11-0`; rpm adds the same ones by soname). The rest are what GPUI loads at run time, so no tool sees them: the Vulkan loader, the Wayland client, EGL and wayland-egl (wgpu's GL fallback), fontconfig's `/etc/fonts/fonts.conf` (read by a pure-Rust parser) and Noto Color Emoji. The `.rpm` names them as capabilities (`libvulkan.so.1()(64bit)`, …), so they resolve whichever package provides them. Re-derive the list after a gpui-kit bump: list the binary's `NEEDED` entries and the `lib*.so*` names in it, and run `dpkg-shlibdeps -O` in an `ubuntu:22.04` container.

The twenty colour themes in `crates/bmm-app/themes/` are derived from their main colours in `crates/bmm-app/src/theme.rs` (`THEMES`); the test `every_theme_file_is_derived_from_its_main_colour` fails when a file differs. After changing a colour, rewrite the files with:

```bash
BMM_WRITE_THEMES=1 cargo test --release -p BatchMkvMerge --lib theme::
```

gpui-kit's own strings that the app shows (the settings search and Reset All, the select placeholder and search box, the input menu, the dialog buttons) are translated in the `gpui_component` part of every locale file.

In the output path dialog and the Integration tool paths, Ctrl+Left/Right (Option+Left/Right on macOS) stops on both sides of each group of separators. For example, `aaa...bbb.ccc` has stops at 0, 3, 6, 9, 10 and 13 in either direction. Letters and digits form a single run, and adjacent punctuation and spaces form a single group. Shift+word selection and word deletion use the same boundaries. Other fields use gpui-kit's default word navigation. The path rule lives in `crates/bmm-app/src/domain/word_navigation.rs`.

To try the app by hand on macOS or Linux without touching your settings, start it with a scratch home, because the config directory follows `$HOME` (on Linux only while `XDG_CONFIG_HOME` is unset): `HOME=/tmp/bmm-home cargo run --release -p BatchMkvMerge`.

### Version bumps

To bump the version across the three `crates/*/Cargo.toml`, the three workflow files and the macOS `CFBundleVersion` (`crates/bmm-app/packaging/macos/Info.plist`), edit both arguments at the bottom of `scripts/ts/change-version.ts` and run:

```bash
cd scripts/ts
pnpm run change-version
```

The script then runs `cargo update -w`, so `Cargo.lock` records the new workspace versions, and warns when `docs/release_notes.md` has no section for the new version yet.

### Downloading CI artifacts

From `scripts/ts/`, run `pnpm run download-artifacts --dry-run` to list the artifacts for the current commit, or `pnpm run download-artifacts -o <folder>` to extract them into one folder (default: the current directory). This requires Git and an authenticated GitHub CLI (`gh auth login`). The script checks the latest run of each workflow before downloading anything, stops if any run is unfinished or unsuccessful, and skips expired artifacts.

Both scripts run directly with Node.js without installing dependencies (`node change-version.ts` or `node download-artifacts.ts --help`). The downloader uses the built-in ZIP API introduced in Node.js 26.8. To work on the scripts, run `pnpm install --frozen-lockfile` in the standalone `scripts/ts/` project, then `pnpm run check` for Biome and TypeScript checks or `pnpm run format` to format them.

## Configuration storage

The persisted config file is named `BatchMkvMerge.json` and lives at:

- **Windows** — `%APPDATA%\BatchMkvMerge\` when installed under `%LOCALAPPDATA%` / `%ProgramFiles%` / `%ProgramFiles(x86)%` / `%ProgramW6432%`; next to the `.exe` in portable mode.
- **Linux** — `$XDG_CONFIG_HOME/BatchMkvMerge/`, else `$HOME/.config/BatchMkvMerge/`.
- **macOS** — `~/Library/Application Support/BatchMkvMerge/`.

Each save writes a new file of its own, `BatchMkvMerge.json.<process id>-<counter>.tmp`, and renames it over the old one, so a crash never leaves a truncated config and two running instances never write into the same file. A config file that cannot be read, or that holds a value this version does not accept, never stops the app: every value that can still be read is kept, the rest goes back to its default, the original file is kept as `BatchMkvMerge.json.bad` (or `BatchMkvMerge.json.2.bad` and so on when that name is taken, so no backup is ever replaced, also not by a second instance repairing the same file), and a toast says so at startup. Before it saves a repaired or completed config at startup, and before it moves a file it could not read, the app reads the file again: when another instance has replaced it meanwhile, it loads that newer file instead of saving over it or moving it.

The same directory holds the log, `BatchMkvMerge.log` (the previous run's is `BatchMkvMerge.previous.log`). The app's own crates log from `info` up, other crates from `warn` up, and panics are logged as well; the log is also written to stderr when the app has a console.

## Concurrency

- Merge scheduling is per drive:
	- each drive has at most one active `mkvmerge` worker,
	- additional items for that drive are queued FIFO.
- Different drives can merge in parallel.
- The workers push `MergeEvent`s (`Started`, `Progress`, exactly one `Finished` per file) through a channel to the app's queue store; nothing polls.

## Track-name automation

- Profiles include language and naming automation (`reset_und_language`, `set_track_name`, `reset_default_track`, `reset_forced_display`).
- The automation settings are persisted in config and applied once a unit's files are parsed (`crates/bmm-app/src/state/files/load.rs`).

## CI

Three GitHub Actions workflows build the app on push/PR and upload its installers as seven artifacts named `BatchMkvMerge-<os>-<arch>-<version>`, with `-<format>` on Linux and Windows:

- `linux_build.yml` (`ubuntu-22.04`, for a low glibc floor) — `.deb`, `.AppImage` (cargo-packager), `.rpm` (cargo-generate-rpm)
- `macos_build.yml` — `.dmg` (x86_64 on `macos-15-intel` and arm64 on `macos-15`)
- `windows_build.yml` — `.msi` (one per language) and NSIS `.exe`

Each installs the Rust toolchain pinned in `rust-toolchain.toml` (1.101.0; the setup action gets no `toolchain:` input, so nothing overrides the pin), runs `cargo test --release --workspace --locked`, builds `BatchMkvMerge` with `--profile dist` and packages it. Linux also installs GPUI's build dependencies and Mesa's Vulkan drivers.

Linux additionally enforces ≥ 90 % line coverage for the `bmm-core` crate (`cargo llvm-cov --release -p bmm-core --locked --summary-only --fail-under-lines 90`); that step runs the core's tests, so the Linux test step leaves `bmm-core` out (`--exclude bmm-core`). A separate Linux job, `lint`, runs `cargo fmt --all --check` and `cargo clippy --release -p bmm-core --all-targets`; it reports and never fails the workflow (`continue-on-error`).

Every workflow runs with `permissions: contents: read`, and every action is pinned to a commit SHA with its release tag in a comment; `.github/dependabot.yml` proposes updates monthly.

## Release checklist

Run it before tagging a release, on each OS, with the `dist` installers that CI built from the release commit (the workflow artifacts), not with a local `cargo run`. The app checks can use a scratch home (`HOME=/tmp/bmm-home`, see above) or a test account, so they do not touch your own settings; the install and upgrade checks use the real install locations.

Before:

- [ ] The three workflows are green on the release commit and upload seven artifacts whose names carry the new version.
- [ ] The version is bumped with `pnpm run change-version` in `scripts/ts/`, and `docs/release_notes.md` has its `## <version>` section.
- [ ] After a gpui-kit bump since the last release: the Linux dependencies are re-derived (see "Commands").

Install, upgrade and uninstall:

- [ ] Windows: the NSIS `-setup.exe` installs for the current user and starts from the Start Menu; run over the previous release, it replaces it (one entry in Apps); uninstalling removes it. The same for an `.msi` (all users; a major upgrade removes the previous MSI install). The app also starts on a machine without WebView2.
- [ ] macOS, on Intel and on Apple silicon: the `.dmg` opens without a prompt; the app dragged over the previous release in Applications replaces it and starts.
- [ ] Linux: `sudo apt install ./<file>.deb` on Ubuntu 22.04 and `sudo dnf install ./<file>.rpm` on Fedora install, and upgrade the previous release (one package, the new binary); the `.AppImage` starts; the app runs in an X11 and in a Wayland session.
- [ ] A config written by the previous release loads unchanged: theme, language, profiles, tool paths and window geometry.

In the app, on each OS:

- [ ] Files and folders dropped onto the window, chosen with Add Files or Add Folder, or given on the command line become cards; files dragged in from the system outline the list.
- [ ] Group by file name and the group modes give the expected cards and group cards; a card dragged onto another merges into it; the child badge lists the members and removes one.
- [ ] Track table: the checkboxes and select-all, row drag-reorder, the language and track-name cells (↓ / ↑ / Enter / Escape, `ger` becomes `de`), the default and forced flags and their header buttons, ↑ / ↓ / Space / Ctrl+A on the active card.
- [ ] Set Output Path, Copy Command (the command Merge runs), Open in BetterMediaInfo when it is installed.
- [ ] Merge, Merge All (F3), Cancel on the card and in the queue, Cancel All (F4), Resume All, Clear Completed; on Windows, files on two drives merge in parallel, one at a time per drive.
- [ ] Cancel a merge part-way: its partial output stays and plays. Resume then writes the same file again, with no ` (1)`, and the result is complete. A merge whose set output path is already there fails without starting `mkvmerge`, and its Resume fails the same way and leaves that file, also when the file is the partial output of an earlier job (Clear Completed, then Merge again).
- [ ] While merging: the card's progress row with elapsed time and ETA, the title's `- done/total`, and the taskbar, Dock or launcher progress, which clears afterwards.
- [ ] With both queue toggles on, a finished queue sends one system notification (the first one may ask for permission) and opens the topmost window once, above other applications; Enter or Escape closes it.
- [ ] Closing the window (or Cmd+Q on macOS) while a merge runs asks first; Enter and Escape answer No; Yes stops the merges and quits.
- [ ] Settings (Ctrl+Comma, Cmd+Comma on macOS, or F10): every page; Browse and Detect for MKVToolNix and BetterMediaInfo; adding, switching, deleting and resetting a profile; the language picker's drags.
- [ ] The toolbar menus (F8 group mode, F9 profile), Ctrl+Q (clear the list), Ctrl+Tab / Ctrl+Shift+Tab, Ctrl+1…9 and Ctrl+W on the tabs.
- [ ] Every theme in light, dark and auto (auto follows the OS appearance), every language; the emoji track icons and Japanese and Chinese text render.
- [ ] In the output dialog and Integration tool paths, check that Ctrl+Arrow (Option+Arrow on macOS) stops on both sides of separator groups in both directions. Check the same boundaries with Shift and word deletion.
- [ ] The window reopens at its saved size and position; a maximized window keeps its restore size. With a second display at another scale, it reopens on the display it was closed on.
- [ ] The update banner appears for a newer GitHub release, and Skip this version hides it for that version.
