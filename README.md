# Playing Card Box Generator (100% Offline · Parametric · MIT)

Parametric **offline 3D configurator and exporter** for a **100% original, MIT-licensed hinged playing card box** — tuned for the **Anycubic Kobra S1 Max** (`0.4 mm` nozzle, `340 × 340 × 345 mm` safe build volume, **Supports: OFF**).

> **Desktop Installers (Windows / Linux / macOS):** Native Tauri v2 installers (`.msi`/`.exe`, `.AppImage`/`.deb`/`.rpm`, `.dmg`/`.app.tar.gz`) are built automatically via GitHub Actions under [**Releases**](https://github.com/23parsival23/playing-card-box-generator-v2/releases).

![Playing Card Box Generator v2.1.0 Configurator UI](docs/screenshots/configurator_ui.png)

---

## Features

### 1. 100% Original Parametric Geometry (MIT License)
- Built purely procedurally in JavaScript/WebGL2 — **no third-party meshes, no embedded external assets**.
- **True circular 3-knuckle print-in-place hinge** (`Ø5.0 mm` pin / `Ø5.6 mm` bore, `0.30 mm` radial clearance, **`0.0%` ovality** at every size).
- **Uniform wall thickness** (`1.6–6.0 mm`, default `3.2 mm`) across both halves, independent of card length/width/depth.
- **Exact `180°` closure kinematics** around `(0, H_hinge)`: left `(x, y, z)` maps cleanly to `(-x, y, 2 · H_hinge - z)` on closure.

### 2. 4 Engineered Captive Latch Mechanisms (Non-Removable)
- **4 · Over-Center Toggle Latch *(Default)*:** Flat-printed toggle lever + U-draw bail (`Z = 0` for maximum PETG layer-line tensile strength) snapped permanently onto anchor pins, with an eccentric dead-center cam for **`~0.5 mm` elastic PETG clamping tension** and a `45°`-chamfered catch lip.
- **1 · Print-in-Place Flip Latch:** Permanently hinged barrel (`0.35 mm` radial clearance) with `45°`-chamfered hook arm and twin catch nibs (`12.0 mm` exact closed center-to-center reach).
- **2 · Integrated Flex Tab (1-Piece):** Monolithic PETG cantilever tongue with `45°`-chamfered locking nose and exact `180°`-aligned catch pocket (`zRight - 8.0 mm`).
- **3 · Captive Dovetail Slider (`45°`):** True trapezoidal `45°` dovetail guide rail (wider inside, narrower at mouth — cannot pull forward) with lower/upper end-stops and `0.30 mm` sliding clearance.

| Print-in-Place Flip Latch | Integrated Flex Tab | Captive Dovetail Slider |
| :---: | :---: | :---: |
| ![Flip Latch](docs/screenshots/latch_1_flip.png) | ![Flex Tab](docs/screenshots/latch_2_flex.png) | ![Dovetail Slider](docs/screenshots/latch_3_slider.png) |

### 3. 3 Procedural Exterior Textures (Sides & End Walls)
Selectable via **Exterior Texture** + **Texture Depth (`0.4–1.2 mm`)** — applied to both large sloped sides and vertical outer end walls, while **bottom (`Z = 0`) and lid stay smooth** and a clean smooth island surrounds the diagonal text:
- **Smooth (None)**
- **1 · Diagonal Ribs (Fluted Grip)** *(Default)*
- **2 · Honeycomb Relief**
- **3 · Diamond Knurling**

| Honeycomb Relief | Diamond Knurling |
| :---: | :---: |
| ![Honeycomb](docs/screenshots/tex_honeycomb.png) | ![Diamond Knurling](docs/screenshots/tex_diamond_knurl.png) |

### 4. Multi-Language Support (9 Major World Languages)
- **English** · **Deutsch** · **Español** · **Français** · **中文 (简体)** · **हिन्दी** · **العربية (RTL)** · **Português** · **日本語**

### 5. Opt-in Updater (Offline-First)
- **Zero automatic network calls at startup.**
- Clicking **Check for Updates** queries GitHub Releases (`releases/latest`), compares semantic versions, and links directly to the latest installers.

### 6. Card Presets, Custom Dimensions & Embossing
- **6 built-in presets:** *Custom 130×90×20*, *Poker (Standard)*, *Skat / Doppelkopf*, *UNO (108 cards)*, *Tarot*, *Bridge*.
- **Free target inner dimensions:** Length `L` (`40–260 mm`), Width `B` (`35–155 mm`), Depth `T` (`8–90 mm`), Wall (`1.6–6.0 mm`), Extra clearance (`0–5 mm`), Material shrinkage (`0–2.5%`).
- **Custom Game Name Embossing** (`4–22 mm`, `0.4–2.0 mm`): **2 positions** (`Side diagonal` default / `Lid & Bottom Z = 0`), **3 modes** (`Debossed`, `Embossed`, `2-Color Inlay`).
- **3 switchable themes:** **Light**, **Dark (Okabe-Ito)**, and **Monochrome**.
- **Direct offline exports (`z = 0`, mm):** `.3mf`, `.stl` (Complete, Box only, Clip/Latch only), `.svg` (ISO A3 datasheet).

---

## Quick Start
- **Desktop App (Windows / Linux / macOS):** Download the latest installer from [GitHub Releases](https://github.com/23parsival23/playing-card-box-generator-v2/releases).
- **Browser (Zero-Install, 100% Offline):** Open `generator/Playing_Card_Box_Generator.html` directly in Chrome, Edge, or Firefox.

## Recommended Print Settings (Anycubic Kobra S1 Max, PETG)
- Layer height: `0.20 mm` · Nozzle: `0.4 mm`
- Walls (perimeters): `4` (Latch lever/bail: `100%` infill)
- Infill: `15–20%` Gyroid · **Supports: OFF**

## License
Released under the **MIT License** (see [LICENSE](LICENSE)). All geometry, source code, and documentation are original work.
