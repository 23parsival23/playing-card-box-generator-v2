# Playing Card Box Generator (Offline-First)

Dieser Generator skaliert die **100 % originale Playing Card Box + Original-Clip** achsenparallel (`+52°` / `-154,762°`) auf beliebige Karten-Innenmaße und exportiert druckfertige **`.3mf`**, **`.stl`** und bemaßte **`.svg`**-Zeichnungen mit Schriftkopf.

## Sofort nutzbar (Zero-Install)
Einfach `generator/Playing_Card_Box_Generator.html` per Doppelklick im Browser öffnen.
- 100 % offline (keine CDNs, keine Fonts, keine Telemetrie)
- WebGL2-3D-Vorschau mit **mauszentriertem Zoom** und Anycubic Kobra S1 Max Bauplatte (`340 × 340 mm`)
- Rechnen & Exportieren in einem dedizierten **Web Worker** über `Transferable Objects` (`Float32Array` / `Uint32Array`)
- WCAG-AA-Kontrast und farbenblindensichere Status-Symbole (`✓`, `⚠`, `✕`)

## Architektur-Verzeichnisse (nach Konfigurator-Anweisung)
- `core/` — Reiner Rust-Rechenkern (Einheiten-Suffixe, Determinismus, Manifold-Check, Binary-STL-Exporter)
- `core-wasm/` — Schlanker `wasm-bindgen`-Wrapper mit flachen TypedArray-Schnittstellen
- `web/` — Strict TypeScript, deklarative Presets (`src/presets/catalog.ts`), Vite & PWA Service Worker (`Cache-First`, `v1.0.0`)
- `src-tauri/` — Tauri-v2-Desktop-Konfiguration (Updater deaktiviert, Ed25519-Platzhalter)
- `tests/` — Platzhalter für Unit-/Geometrie-/E2E-Tests