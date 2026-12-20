# Playing Card Box Generator (100% Offline · Parametric · MIT)

Parametric **offline 3D configurator and exporter** for a **100% original, MIT-licensed hinged playing card box** (including a flat-printed snap clip) — tuned for the **Anycubic Kobra S1 Max** (`0.4 mm` nozzle, `340 × 340 × 345 mm` safe build volume).

> **Desktop Installers (Windows / Linux / macOS):** Native Tauri v2 installers (`.msi`/`.exe`, `.AppImage`/`.deb`, `.dmg`/`.app`) are built automatically via GitHub Actions under [**Releases**](https://github.com/23parsival23/playing-card-box-generator-v2/releases).

![Playing Card Box Generator Configurator UI](docs/screenshots/configurator_ui.png)

---

## Features

### 1. 100% Original Parametric Geometry (MIT License)
- Built purely procedurally in JavaScript/WebGL2 — **no third-party meshes, no embedded external assets**.
- **True circular 3-knuckle print-in-place hinge** (`Ø5.0 mm` pin / `Ø5.6 mm` bore, `0.30 mm` radial clearance, **`0.0%` ovality** at every size).
- **Uniform wall thickness** (`1.6–6.0 mm`, default `3.2 mm`) across both halves, independent of card length/width/depth.
- **Flat-printed snap clip** (`Ø4.0 mm` latch bars, printed flat for maximum layer-line strength in PETG/PLA).
- Watertight, print-ready geometry grounded cleanly on `Z = 0` with **Supports: OFF**.

### 2. Multi-Language Support (9 Major World Languages)
Select your language anytime via the dropdown menu at the top of the sidebar (stored locally offline):
- **English** · **Deutsch** · **Español** · **Français** · **中文 (简体)** · **हिन्दी** · **العربية (RTL)** · **Português** · **日本語**

### 3. Opt-in Updater (Offline-First)
- **Zero automatic network calls at startup.**
- Clicking **Check for Updates** queries GitHub Releases (`releases/latest`), compares semantic versions, and links directly to the latest installers when an update is available.

### 4. Card Presets & Custom Inner Dimensions
- **6 built-in presets:** *Custom 130×90×20*, *Poker (Standard)*, *Skat / Doppelkopf*, *UNO (108 cards)*, *Tarot*, *Bridge*.
- **Free target inner dimensions** via sliders or exact numeric input:
  - Length `L` (`40–260 mm`), Width `B` (`35–155 mm`), Depth `T` (`8–90 mm`)
  - Wall thickness (`1.6–6.0 mm`, default `3.2 mm`)
  - Extra clearance (`0–5 mm`)
- **Material & shrinkage compensation:** `0.0%`, `PETG (+0.5%)`, `PLA (+0.3%)`, `ASA/ABS (+0.9%)`, or custom (`0–2.5%`).

### 5. Custom Game Name Embossing (2 Positions, `4–22 mm`, `0.4–2.0 mm`)
Your custom title (default: **`"Playing Card Box"`**) is generated as **real, watertight 3D vector block-font geometry** (100% offline, zero external font files).

**3 embossing modes:**
- **Debossed:** Exported as `Text_Negative_Volume` inside `.3mf` → mark as *Negative Volume* in your slicer.
- **Embossed:** Added directly to `.stl` and `.3mf`.
- **2-Color Inlay:** Exported as `Text_Inlay_Color2` inside `.3mf` → assign filament color #2 in your slicer.

| Position | Description | Preview |
| :--- | :--- | :---: |
| **1 · Side diagonal (Default)** | Centered cleanly along the diagonal side panel, automatically matching the box slope. | ![Side diagonal](docs/screenshots/01_overview_v1_light.png) |
| **2 · Lid / Bottom (`Z = 0`)** | First-layer text directly on the PEI build plate (automatically mirrored for readable underside printing). | ![Lid / Bottom](docs/screenshots/05_variant3_lid.png) |

### 6. Themes
- **3 switchable themes** (saved locally): **Light**, **Dark (Okabe-Ito)**, and **Monochrome**.

| Okabe-Ito (Dark) | Monochrome |
| :---: | :---: |
| ![Okabe-Ito Theme](docs/screenshots/02_theme_okabe_ito.png) | ![Monochrome Theme](docs/screenshots/03_theme_monochrom.png) |

### 7. Interactive 3D Viewport & Print-Ready Exports
- **WebGL2 renderer** with **mouse-centered zoom**, orbit (left-drag), pan (right/Shift-drag), and 6 camera presets (`ISO`, `FRONT`, `SIDE`, `TOP`, `BOTTOM`, `RESET`).
- **Anycubic Kobra S1 Max build plate (`340 × 340 mm`)** rendered live.
- **Dedicated Web Worker** transferring flat `Float32Array` / `Uint32Array` buffers (`Transferable Objects`).
- **Direct offline exports (`z = 0`, mm):**
  - `.3mf` (`Playing_Card_Box`, `Playing_Card_Box_Clip`, `Text_Negative_Volume` / `Text_Inlay_Color2`, with slicer metadata)
  - `.stl` (Complete, Box only, Clip only — binary, deterministic)
  - `.svg` (ISO A3 datasheet with title block and all parameters)

---

## Quick Start
- **Desktop App (Windows / Linux / macOS):** Download the latest installer from [GitHub Releases](https://github.com/23parsival23/playing-card-box-generator-v2/releases).
- **Browser (Zero-Install, 100% Offline):** Open `generator/Playing_Card_Box_Generator.html` directly in Chrome, Edge, or Firefox.

## Recommended Print Settings (Anycubic Kobra S1 Max, PETG)
- Layer height: `0.20 mm` · Nozzle: `0.4 mm`
- Walls (perimeters): `4` (Clip: `100%` infill)
- Infill: `15–20%` Gyroid · **Supports: OFF**
- Gently flex the print-in-place hinge once after cooling.

## Repository Structure
- `generator/Playing_Card_Box_Generator.html` — Standalone 100% offline app (procedural MIT geometry + WebGL2 + Web Worker + i18n + opt-in updater)
- `generator/core/` — Pure Rust core (unit-safe types, deterministic checks, binary STL exporter)
- `generator/core-wasm/` — Thin `wasm-bindgen` wrapper
- `generator/web/` — Strict TypeScript, declarative presets, Vite & PWA Service Worker
- `generator/src-tauri/` — Tauri v2 desktop crate (`Cargo.toml`, `build.rs`, `src/main.rs`, `icons/`, `tauri.conf.json`)
- `.github/workflows/release.yml` — Automated Tauri v2 build pipeline for Windows, Linux, and macOS
- `docs/screenshots/` — Automated headless Chrome screenshots

## License
Released under the **MIT License** (see [LICENSE](LICENSE)). All geometry, source code, and documentation in `v2.0.0+` are original work.
