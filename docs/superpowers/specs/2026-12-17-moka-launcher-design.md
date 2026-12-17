# Moka launcher: design

Date: 2026-12-17. Status: draft, waiting for Arda's approval.

## Intent

Moka is built on larp-more-better (LMB). Arda likes LMB's picture and smoothness (with NVIDIA Reflex 2
frame warp), but not LMB's launcher. He likes VODKA's launcher. Moka gets its own launcher, based on
VODKA's launcher, that drives the LMB engine.

What Arda said he wants:

- Every setting can be set **before the game starts**, on clear pages.
- Settings are **detailed**, like VODKA (VODKA even lets you set how much VRAM may fill).
- Some settings can change **in game without an FPS drop**.
- **Presets are good, but trying a preset must not destroy his own custom settings.**
- "Custom" must be **clearly visible**, as a thing of its own.

What he dislikes in LMB's launcher:

- It looks sloppy.
- Settings are mixed together.
- It walks you through "next, next" steps, and he did not know he had to.
- Choosing a preset overwrites custom settings.

## Goals

1. A Tauri launcher (Windows) that starts the Moka/LMB engine.
2. One settings area with clear pages. Every engine option and game setting is reachable without
   starting the game.
3. Non-destructive presets with a permanent "Custom" profile (see Preset model).
4. VRAM controls with a clear explanation: the card budget, the streamed pool, and the low-memory mode.
5. Each setting that the engine's in-game F10 menu can change live is marked "can change in game".
6. Moka defaults out of the box: Reflex 2 frame warp through NGX (`reflex2 = ngx`, with
   `nvngx_latewarp.dll` shipped in `bin\reflex2\`), the "quick" pink FPS overlay, and the MFG unlocker off.

## Non-goals (for now)

- Linux and Proton support.
- An in-game overlay or menu. Live changes are the engine's F10 menu; the launcher only shows which
  settings it can change.
- Problem-report ZIPs, Steam shortcuts, HDR calibration. These are LMB launcher extras, added later
  if wanted.
- Shader pre-preparation like VODKA's "Prepare Shaders". LMB compiles into `cache-v06` itself.

## Anti-goals (a failure even if it works)

- A wizard or "next, next" flow for normal use. First run may ask for the game folder, once, on one
  screen.
- Any preset action that silently overwrites the Custom profile.
- Hidden settings, or settings whose effect is unclear. Every setting has a one-line description.

## Constraints

- GPL-3.0-or-later. Credit VODKA (skuza-oss) for the launcher base, LMB and larp-frontier for the
  engine, and Larp. Keep upstream licence headers.
- The engine reads `options.ini` (engine and launcher options, about 154 keys, defined in the `$spec`
  table of `bin\launch.ps1`) and `data\<TitleId>\settings.ini` (game and picture settings, template
  `bin\settings-template.ini`: `[picture]`, `[untested]`, `[layer]`).
- `launch.ps1` holds a great deal of start logic, about 1,700 lines: GPU guards, frame-generation
  backend choice, CPU binary choice, NVIDIA profile, and turning options into `LARP_*` variables.
- Build tools: Node 24 and pnpm 11 are needed for the Tauri front end. They are not installed yet.
  Ask Arda before installing.
- Windows x64 only. The reference rig is an RTX 5060 Laptop with 8 GB and a Ryzen AI 7 350.

## Approaches considered

- **A. VODKA's launcher, adapted to LMB (picked by Arda).**
  - For: it has the screens, the detail and the VRAM controls he likes. Tauri makes new pages easy.
  - Against: the VODKA-specific parts must be replaced (list below).
- **B. Fix LMB's launcher.**
  - Against: a custom Rust and D3D12 UI library, about 29k lines, built on the design he dislikes.
  - Rejected.
- **C. A new Tauri launcher from scratch.**
  - Against: the longest path, and it would end close to A anyway.
  - Rejected.

## Design

### Where it lives

`lmb-moka/moka-launcher/`, a copy of `vodka/launcher/` taken at VODKA v0.7.7 and recorded in CREDITS.
LMB's Rust launcher (`launcher/`) is left in the tree for now and is not shipped.

### How a launch works

1. The launcher stores its state, including profiles, in `moka-launcher.json` beside the install.
2. On Play it writes the active profile into `options.ini` and `settings.ini`.
3. It then runs `powershell -NoProfile -ExecutionPolicy Bypass -File bin\launch.ps1` and follows the
   process.

Keeping `launch.ps1` means its GPU and frame-generation guards keep working, and LMB updates keep
working. (My call: replacing it with Rust is possible later, but it is a big risk for no visible gain.)

### Settings schema

A generated `settings-schema.json` comes from `launch.ps1`'s `$spec` and from `settings-template.ini`.
Each entry has:

- key
- file
- allowed values
- default
- page
- one-line help in TR and EN
- `live` (can change in game through F10)

The launcher builds its pages from the schema. A script regenerates it on each LMB update, so new
options appear without hand work. (My call.)

### Pages (first cut, my proposal)

- **Play:** a big Play button, the active profile name, the console (Series S or X), the resolution,
  and a short summary.
- **Graphics:** upscaler, mode, sharpening, frame generation, frame warp, textures, draw distance, ray
  tracing.
- **Performance:** frame cap, Reflex, frame pacing, CPU cores, memory mode.
- **VRAM:** card budget, streamed pool, texture keeping, a "fits in 8 GB?" hint, and low-memory mode.
- **Controls:** mouse camera, pad, keybinds.
- **System:** game folder, logs, version, updates.
- **Advanced:** every remaining key from the schema, grouped by file, searchable.

### Preset model

- **"Custom" is the user's own profile.** It always exists, is shown first, and is never written by a
  preset.
- Presets are templates: Series S, Series X, 8 GB, quality and others.
- **Trying a preset** makes it the active profile for the next launches. Custom stays as it was.
  Switching back is one click.
- **Copying a preset** into Custom is a separate, explicit button, and it asks first.
- Changing any setting while a preset is active first asks "save as a new profile, or change Custom?".
  It never edits the template.
- The user can save more named profiles.

### Moka defaults

- `reflex2 = ngx`, with no `frame_warp` line written.
- `nvngx_latewarp.dll` bundled in `bin\reflex2\`.
- `overlay_style = quick`.
- `mfg_unlocker = off`.

### VODKA-specific parts to replace

1. Settings as `LARP_*` variables and VODKA flags. Replace with an ini writer driven by the schema.
2. Paths: `vodka.exe` and `%APPDATA%\app.skuza.vodka`. Replace with the Moka install layout (`bin\`,
   `data\`, `logs\`).
3. The update check against VODKA's GitHub releases. Point it at Moka's releases later; keep it off
   until Moka has a GitHub repo.
4. "Prepare Shaders". Remove it.
5. Log-reading views (VRAM fit, frame metrics, shader statistics). Adapt them to LMB's
   `logs\play.log.err` lines (`card's own in use X MB of a budget of Y MB`, the `host: N fps` lines),
   or hide them until adapted.
6. PC checks that are VODKA-only, such as the shader-replace pack check. Remove them or replace them
   with Moka checks (NGX DLL present, driver version).
7. Name, icon, texts and locales. Change them to Moka, in Turkish and English.

## Left to the builder

- Exact page layout, visuals and wording within the page list above.
- How to read the `$spec` table (a PowerShell parse at build time, or a small Rust parser).
- Whether `moka-launcher.json` lives beside the install or in `%APPDATA%\moka`.
- The order of work, starting from: copy, rebrand, launch through `launch.ps1` with the Custom
  profile, then the schema-driven pages, then the preset model, then the VRAM page.
