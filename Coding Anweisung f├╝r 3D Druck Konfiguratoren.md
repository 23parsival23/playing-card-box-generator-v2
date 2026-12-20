# Projekt-Architektur & Coding-Anweisungen

## 1. Tech-Stack (Verbindlich)
- **Rechenkern (Geometrie, Meshing, Simulation, Export):** Rust, kompiliert zu WebAssembly (`wasm-bindgen`, `wasm-pack`, `release` mit `lto = true`, `opt-level = 3`).
- **Frontend & UI-Logik:** TypeScript (`strict: true`, `noUncheckedIndexedAccess: true`), kein `any`.
- **3D-Darstellung:** WebGL2 (oder WebGPU mit WebGL2-Fallback), leichtgewichtig ohne überladene Frameworks; Kamera immer mit mauszentriertem Zoom.
- **Build & Bundling:** Vite (Standard-Build für Tauri & PWA; optional `vite-plugin-singlefile` für Standalone-HTML).
- **Desktop-Shell:** Tauri v2 (Windows, Linux, macOS) mit offiziellem Updater-Plugin (Ed25519-signiert, feste Endpoint-URL, Anti-Downgrade).
- **Offline-Web:** PWA mit Service Worker (Cache-First, explizite Cache-Versionierung bei jedem Release).

## 2. Verzeichnisstruktur
- `core/` – Reiner Rust-Rechenkern (keine UI- oder DOM-Abhängigkeiten), enthält Geometrie, Solver/FEM und Exporter (STL/3MF).
- `core-wasm/` – Schlanker WASM-Wrapper um `core/` mit flachen TypedArray-Schnittstellen.
- `web/src/` – TypeScript-Frontend, UI-Komponenten, WebGL-Renderer und Web-Worker-Anbindung.
- `web/src/presets/` – Deklarative Design-Definitionen und Materialdaten (strikt getrennt von der Rechenlogik).
- `src-tauri/` – Native Desktop-Anbindung, Updater-Konfiguration, OS-Integration.
- `docs/` – Benutzer- und Entwicklerdokumentation inkl. automatisiert erzeugter Screenshots.
- `tests/` – E2E-, Visual-Regression- und Geometrie-Tests.

## 3. Performance- & Speicherregeln
- **UI niemals blockieren:** Alle WASM-Aufrufe (Meshing, Simulation, Export) laufen zwingend in einem dedizierten Web Worker.
- **Datenübergabe:** Geometrie- und Voxel-Daten ausschließlich als flache `Float32Array` / `Uint32Array`-Buffer (`Transferable Objects`) zwischen Worker, WASM und WebGL austauschen – keine großen JSON-Serialisierungen.
- **Determinismus:** Identische Eingabeparameter müssen bit-identische bzw. reproduzierbare Meshes und Exporte liefern.
- **Slicer-Kompatibilität:** 3MF-Exporte enthalten neben dem Mesh auch Drucklage, Einheiten (mm) und – sofern konfiguriert – kompatible Slicer-Parameter (Wandlinien, Infill, Material).

## 4. Code-Qualität & Datenmodell
- **Einheiten-Sicherheit:** Alle physikalischen Größen (Länge, Kraft, Masse, Spannung, Temperatur) im Code über explizite Typen oder benannte Einheiten-Suffixe führen (z. B. `lengthMm`, `loadN`, `stressMpa`). Umrechnungen erfolgen ausschließlich an der UI-Grenze.
- **Deklarative Erweiterbarkeit:** Neue Design-Varianten oder Materialien werden als typisierte Konfigurationsobjekte angelegt, ohne bestehende Kern-Funktionen mit `if/else`-Kaskaden aufzublähen.
- **Keine magischen Zahlen:** Geometrische Grenzwerte, Sicherheitsfaktoren und Offsets als dokumentierte Konstanten definieren.

## 5. Offline-First, Sicherheit & Barrierefreiheit
- **100 % Offline:** Keine externen CDNs, Fonts, Telemetrie oder automatischen Netzwerkaufrufe beim Start. Netzwerkzugriff erfolgt ausschließlich nach expliziter Nutzeraktion (z. B. „Updates prüfen“) oder aktiviertem Opt-in.
- **Barrierefreiheit (Pflicht):** Kontrastverhältnis mindestens WCAG AA (≥ 4,5:1). Keine problematischen Farbkombinationen für Farbenblinde (z. B. kein Weiß auf Blau, keine reine Rot/Grün-Codierung ohne Symbole/Muster). Gleichwertige Aktionen (z. B. Export-Buttons) erhalten konsistentes Styling.
- **Security Hygiene:** Keine Secrets, lokalen Pfade oder privaten E-Mail-Adressen im Repository. Abhängigkeiten regelmäßig mit `cargo audit` und `npm audit` prüfen.

## 6. Tests & CI/CD (Definition of Done)
Jede Änderung ist erst fertig, wenn folgende Checks lokal oder in der CI grün sind:
1. **Rust-Core:** `cargo test` (inkl. Geometrie-Invarianten wie feste Lochdurchmesser, Wandstärken, Manifold-Check) und `cargo clippy -- -D warnings`.
2. **Frontend:** `tsc --noEmit` und Unit-Tests (`vitest`) für Einheiten- und Konfigurationslogik.
3. **E2E & Barrierefreiheit:** Headless-Browser-Test prüft UI-Kontraste, 3D-Rendering ohne Konsolenfehler und gültigen Datei-Export.
4. **Docs-Sync:** Bei UI- oder Feature-Änderungen werden Screenshots und Dokumentation automatisch oder im selben Commit aktualisiert.
5. **Release-Pipeline:** Automatische Erstellung von Installern (Win/Linux/macOS), `SHA256SUMS.txt`, SBOM und signierter `latest.json`.