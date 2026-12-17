# Moka

Moka is an open-source (GPL-3.0-or-later) Windows compatibility layer for Xbox Series (GDK) titles on PC.
It combines the picture quality of **larp-more-better (LMB)**, the frame-time smoothness work of
**VODKA**, and its own detailed launcher. It targets **NVIDIA RTX GPUs with 8 GB of VRAM**.

> **Status: pre-release.** The v0.1 package builds and is being tested on one machine. There is no
> published release yet. Expect rough edges, and check the notes below before relying on any claim.

> **No proprietary title files or copyrighted game assets are included.** You must supply your own
> legally owned Xbox Series (GDK) title directory.

## What Moka is

| Part | Where it comes from |
|---|---|
| Engine (`larp.exe`, `larp-znver5.exe`), shader translation, DLSS / frame generation | **LMB v0.6.3** (engine commit `e605cbd`), with Moka's changes on top |
| Launcher (`moka-launcher.exe`, Tauri 2 + TypeScript + Rust) | **VODKA v0.7.7** launcher, adapted to drive the LMB engine |
| Defaults, packaging, profile-guided build | Moka |

## What Moka changes

- **Own launcher** (`moka-launcher/`): Play, Settings (one page with sections and a VRAM fit bar), Saves
  (backup, restore, import from VODKA or other installs), Mods, Keybinds, System checks, a Stop button and
  a crash card read from the engine log. 14 interface languages, colour themes, interface size.
  The interface redraws only what changed.
- **Custom profile.** Presets (Series S, Series X, ...) never overwrite your own settings: try a preset,
  then go back to Custom.
- **Theme in the game.** The in-game menu and FPS counter follow the launcher theme (`LARP_OVERLAY_THEME`).
- **Car camera.** `controls.ini` ships with `vehicle_auto_center = auto`. With Reflex 2 frame warp the title's
  own camera snap made the picture jump and fill its edges; the camera now re-centres smoothly. F8 in the game
  cycles `auto` / `off` / `on`.
- **Shader preparation before play** through `larp precompile`, so the first minutes hitch less.
- **Profile-guided `larp-znver5.exe`** (AMD Zen 5 builds): see below.

## Performance, honestly

The goal is steady frame times on 8 GB cards. What has been measured so far, on one machine
(HP Omen 16, Ryzen AI 7 350, RTX 5060 Laptop 8 GB, 1080p, DLSS Quality, frame generation 2x, Reflex on):

- A plain fat-LTO build of the engine ran about 1.5 fps behind LMB's official build in the same scene. LMB's
  official build is profile-guided; ours was not.
- With a profile-guided `larp-znver5.exe`, a second same-save, same-route 5 minute run per engine gave
  **31.8 fps (LMB) and 32.0 fps (Moka)** in heavy city scenes. That is **on par, not faster**. An earlier
  single run that looked 2.5 fps better turned out to be noise.
- Run-to-run noise in open-world driving is large (±2 fps with identical settings). Treat any single run,
  including these, as weak evidence.
- Hard chases with 8 000 to 11 000 draw calls per frame drop to the high teens and low twenties of fps. The log
  shows GPU time rising there and card memory at about 95% of its budget, so that is GPU and VRAM pressure, not
  CPU time. It is not yet known whether LMB behaves differently in the same spot.

Not yet done: 8 GB VRAM streaming work, thread-placement experiments for Zen 5 + Zen 5c, and a proper
multi-run measurement baseline.

## Requirements

- Windows 10/11 x64, an NVIDIA RTX GPU with a current driver (8 GB VRAM is the design target).
- Your own legally owned Xbox Series (GDK) title directory (the one that contains `MicrosoftGame.config` or the
  title executable).
- Windows Developer Mode on when frame generation is enabled.

## Install

There is no release to download yet. When one exists it will be a zip:

1. Extract it into a new folder, for example `C:\Games\Moka-0.1`. Not into `C:\Program Files`.
2. Run `moka-launcher.exe`.
3. On the **Play** page choose the Moka folder, then the game folder.
4. Press **Prepare shaders** (the first run takes a while), then **Play**.

To move saves from LMB, copy them into `data\7952987A\saves`, or use the **Saves** page. It backs up before
anything is replaced.

To update, extract the new version into a separate folder and copy `moka-launcher.json`, `game-dir.txt` and
`data` from the old one. Do not extract over the old folder: `options.ini` would return to its defaults.

## Build from source

Needs Rust (the toolchain is pinned in `rust-toolchain.toml`), Visual Studio Build Tools with the C++ x64 tools
and a Windows SDK, Node 24 and pnpm 11, and a copy of the official LMB v0.6.3 package for the third-party
runtime DLLs (D3D12 Agility SDK, DLSS, Streamline, FSR, SDL3). Those DLLs are not in the repository. The
packager checks each against that package's `SHA256SUMS.txt`.

```powershell
.\scripts\package-moka.ps1 -LmbPackage <path to the LMB v0.6.3 folder> -LatewarpDll <path to nvngx_latewarp.dll>
```

The Zen 5 engine is built with `pgo\znver5.profdata` when it exists. To collect a new profile (after many hot
functions change, or when the Rust toolchain changes):

```powershell
.\scripts\pgo-moka.ps1 instrument   # build the instrumented engine, play a fixed route, close the game normally
.\scripts\pgo-moka.ps1 merge        # target\pgo\profraw\*.profraw -> pgo\znver5.profdata
```

Launcher only (from `moka-launcher/`): `pnpm install`, then `pnpm tauri build --no-bundle`. Tests:
`node --test tests/*.test.mjs`, `npx tsc --noEmit`, and `cargo test --release` in `src-tauri/`.

## Credits and attribution

Moka stands on other people's work. Details are in [`CREDITS-MOKA.md`](CREDITS-MOKA.md).

- **[larp-more-better (LMB)](https://github.com/larp-more-better/larp-more-better)**: the engine, taken at tag
  `v0.6.3`. Its README is kept in [`docs/LMB-README.md`](docs/LMB-README.md). Thanks to everyone credited there,
  including **zecadinha** and **skodar** for the RTX 40-series shader work.
- **larp-frontier** by **CuddlyBlanket**: the base of LMB.
- **Larp**: the Xbox Series to PC compatibility layer that larp-frontier and VODKA grew from.
- **[VODKA](https://github.com/skuza-oss/vodka)** by **skuza-oss**: the launcher is VODKA's, taken at tag `v0.7.7`
  and adapted to drive the LMB engine, and its smoothness work is the reference Moka aims for.
- NVIDIA DLSS, Reflex and Streamline, AMD FSR, Intel XeSS, SDL3 and the D3D12 Agility SDK are used under their own
  licences; Moka does not redistribute them from this repository.

Moka is not affiliated with, or endorsed by, any of the projects above or by the owners of any title it can run.

## License

GPL-3.0-or-later, see [`LICENSE`](LICENSE). The corresponding source of every build is this repository.

---

# Türkçe özet

Moka, Xbox Series (GDK) oyunlarını PC'de çalıştıran açık kaynak (GPL-3.0-or-later) bir uyumluluk katmanıdır.
Motoru **LMB v0.6.3**, launcher'ı **VODKA v0.7.7** launcher'ının uyarlamasıdır. Hedef: 8 GB VRAM'li NVIDIA RTX
kartlarda kararlı kare süreleri. **Henüz yayınlanmış sürüm yok**; v0.1 paketi tek makinede test ediliyor.
Oyun dosyaları pakete dahil değildir, kendi yasal kopyanız gerekir.

Ölçülen performans LMB ile **eşit** (aynı kayıt ve rotada 31,8 fps'e karşı 32,0 fps, tek makine), daha hızlı
değil. Ağır kovalamalarda FPS yüksek 10'lu ve düşük 20'lilere iniyor; bu GPU ve VRAM baskısı. Kurulum ve ayarlar
için `packaging/moka/README.md` dosyasına bakın.

Atıflar: LMB (motor), larp-frontier (CuddlyBlanket), Larp, VODKA (skuza-oss, launcher). Ayrıntı:
[`CREDITS-MOKA.md`](CREDITS-MOKA.md).
