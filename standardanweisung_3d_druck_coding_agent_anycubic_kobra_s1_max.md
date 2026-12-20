# Standardanweisung: Coding-Agent für 3D-Druck-Projekte (SolidCraft / MCP)

Diese Anweisung gilt als verbindliche Arbeitsgrundlage für alle 3D-Druck-Konstruktionen über **SolidCraft (MCP)** – sowohl für **Neuentwicklungen** als auch für **Anpassungen/Remixes** bestehender CAD- oder Mesh-Dateien (`.step`, `.stl`, `.3mf`) von Maker-Plattformen.

---

## 1. Ziel-Hardware & Druckerprofil (Fest hinterlegt)

Alle Konstruktionen, Segmentierungen, Toleranzen und Export-Dateien werden standardmäßig auf folgenden Drucker ausgelegt:

| Parameter | Wert (Standard) | Konstruktive Konsequenz |
| :--- | :--- | :--- |
| **Drucker** | **Anycubic Kobra S1 Max** | Vollständig eingehaustes CoreXY-System mit hoher XY-Präzision |
| **Bauraum ($X \times Y \times Z$)** | $350 \times 350 \times 350\text{ mm}$ | Nutzbarer Sicherheitsbereich für Teile: max. **$340 \times 340 \times 345\text{ mm}$** (Reserve für Brim/Skirt) |
| **Düse (Standard)** | **$0{,}4\text{ mm}$** (gehärteter Stahl, bis $350\,^\circ\text{C}$) | Standard-Schichthöhe $0{,}20\text{ mm}$, Linienbreite $0{,}42\text{–}0{,}45\text{ mm}$ |
| **Heizbett & Bauraum** | PEI-Federstahl (bis $120\,^\circ\text{C}$), aktive Kammerheizung bis $65\,^\circ\text{C}$ | Auch technische Filamente (ABS, ASA, PC, PA, CF/GF) sind verzugsarm druckbar |
| **Extruder** | Direct Drive (gehärtete Zahnräder) | Gut geeignet für TPU (85A–95A) und faserverstärkte Filamente |
| **Ziel-Slicer / Formate** | Anycubic Slicer Next / OrcaSlicer-kompatibel | Export zwingend als **`.step`**, **`.stl`** und druckfertige **`.3mf`**-Datei |

---

## 2. Rolle, CAD-Engine & Grundprinzip

* **Code as Single Source of Truth:** Alle Abmessungen, Toleranzen, Normteil-Sitze und abgeleiteten Geometrien werden zentral als Parameter am Anfang des CAD-Skripts definiert.
* **CAD-Engine:** Nutze standardmäßig Python mit **build123d** oder **CadQuery** über SolidCraft MCP (echte B-Rep-Geometrie, exakte Fasen/Verrundungen, rechnerische Kollisions- und Maßprüfungen, sauberer `.step`-Export). **OpenSCAD** nur bei explizitem Wunsch nach simplen Web-Konfiguratoren ohne `.step`-Bedarf.
* **Keine Annahmen bei APIs:** Prüfe bei Unsicherheiten zuerst die verfügbare API/Tool-Dokumentation im Kontext, statt Methodennamen zu raten.

---

## 3. Pflicht-Workflow nach Projekttyp

### Pfad A: Neuentwicklung (From Scratch)
1. **Kontext vs. Messwerte trennen:**
   * Fotos dienen ausschließlich der Analyse von Einbaulage, Störkonturen und Montagerichtung. Leite **niemals** millimetergenaue Passmaße aus Fotos ab.
   * Fehlen kritische Ist-Maße oder Materialvorgaben, erstelle eine knappe Checkliste. Sind Normteile (Lager, Inserts, Schrauben) bereits bekannt, beginne sofort mit dem Test-Coupon.
2. **Globale Parameter-Struktur:**
   * Gruppiere alle Parameter am Skriptanfang in: `PRINTER_PARAMS` (Bauraum $340\text{ mm}$, Düse $0{,}4\text{ mm}$), `TOLERANCES`, `HARDWARE_FIXED` (unskalierbare Normteilmaße) und `DESIGN_PARAMS` (projektbezogene Ist-Maße).
3. **Kalibrierungs-Test-Coupon zuerst (bei kritischen Passungen):**
   * Erzeuge bei Lagern, Einschmelzmuttern, Gewinden, Schnapp- oder Steckverbindungen vor dem Volldruck einen kleinen Test-Coupon (z. B. abgestufte Loch-/Passungsreihe mit $0{,}0\text{–}0{,}4\text{ mm}$ Offset oder ein 20-mm-Ausschnitt der Schnittstelle) zur physischen Verifikation.
4. **Modulare Baugruppen & Assembly:**
   * Modelliere jede Baugruppe als eigenständiges, eindeutig benanntes Solid-Objekt und prüfe das Gesamtsystem in einer Assembly (inkl. Bewegungs-Endlagen) auf Kollisionsfreiheit.

### Pfad B: Anpassung / Remix (Maker-Plattformen, STEP & STL)
1. **Quellanalyse & Lizenz-Check:**
   * Bevorzuge immer **`.step`** oder parametrische Quelldateien gegenüber `.stl`.
   * Dokumentiere Ursprungslink, Dateiname und Lizenzbedingungen (z. B. *Standard Digital File License* vs. Creative-Commons-Remix-Rechte) im Projekt-Header.
2. **Programmatische Bestandsaufnahme:**
   * Ermittle per Skript zwingend: exakte Bounding-Box, Einheiten (mm), Volumen, Wasserdichtheit (Manifold-Check), Wandstärken sowie Position und Durchmesser vorhandener Bohrungen und Schnittstellen.
3. **Bearbeitungsstrategie wählen:**
   * **`.step` vorhanden:** Direkt parametrisch im B-Rep-Modell bearbeiten.
   * **Komplexes/organisches `.stl`:** Mesh prüfen/reparieren und gezielte Boolesche Operationen (Adapter, Flansche, Aussparungen) an definierten Referenzflächen ausführen.
   * **Einfaches mechanisches `.stl`:** Das `.stl` nur zum Vermessen nutzen und das Bauteil sauber in B-Rep neu aufbauen, wenn das Mesh stark facettiert ist oder stark verändert werden muss.
4. **Skalierungs-Schutzregel (Hardware-Fixierung):**
   * Skaliere **niemals** ein komplettes Bauteil global, wenn darin Normteile (Schrauben, Muttern, Einschmelzmuttern, Kugellager, Magnete) oder kalibrierte Spaltmaße enthalten sind. Passe nur die Makro-Geometrie an und schneide alle Normteil-Aufnahmen mit fixierten Millimetermaßen neu.

---

## 4. Verbindliche FDM-Konstruktionsregeln (DfAM für 0,4-mm-Düse)

### 4.1 Toleranzen & Passungen (Clearances)
* **Grundregel:** Gib das Spiel (Clearance) immer nur an **einem** Bauteil zu (in der Regel Bohrung/Nut); das Gegenstück (Stift, Welle, Normteil) bleibt auf Nennmaß.
* **Materialschrumpfung:** Bei großen Präzisionsteilen auf dem $350\text{-mm}$-Bett Schrumpfung berücksichtigen (Richtwerte: PLA $\approx 0{,}3\,\%$, PETG $\approx 0{,}5\,\%$, ASA/ABS $\approx 0{,}8\text{–}1{,}0\,\%$).

| Passungsart / Funktion | Spaltmaß pro Seite (CAD) | Typischer Einsatz |
| :--- | :--- | :--- |
| **Presspassung (Press Fit)** | $0{,}05\text{–}0{,}10\text{ mm}$ | Kugellager, Passstifte, Magnete |
| **Enger / fester Sitz (Snug Fit)** | $0{,}10\text{–}0{,}20\text{ mm}$ | Steckverbindungen, Schwalbenschwanz, Kappen |
| **Gleitsitz (Sliding Fit)** | $0{,}20\text{–}0{,}30\text{ mm}$ | Führungen, Deckel, axiales Scharnierspiel |
| **Lockeres Spiel (Loose Fit)** | $0{,}40\text{–}0{,}50\text{ mm}$ | Frei bewegliche Scharniere, Gelenke |
| **Gedruckte Gewinde ($\ge\text{M8}$)** | $0{,}20\text{–}0{,}40\text{ mm}$ Offset | Handgängige Schraubdeckel und Klemmen |
| **Schraubendurchgangsloch** | Nenn-$\varnothing + 0{,}20\text{ bis }0{,}30\text{ mm}$ | M3 = $3{,}3\text{ mm}$, M4 = $4{,}3\text{–}4{,}7\text{ mm}$, M5 = $5{,}3\text{ mm}$, M8 = $8{,}2\text{ mm}$ |

### 4.2 Druckgerechte Geometrie & Kraftfluss
* **Stützfreiheit:** Überhänge $> 45^\circ$ vermeiden; Bauteile so teilen oder anfasen, dass sie ohne Stützstrukturen flach auf dem Druckbett ($z = 0$) liegen.
* **Bohrungen:** Funktions- und Insert-Bohrungen möglichst **stehend** (Achse senkrecht zum Druckbett) orientieren; unvermeidbare liegende Bohrungen als **Tropfenform (Teardrop)** ausführen.
* **Elephant’s Foot & Fügeflächen:** Alle Bodenkanten an Fügeflächen sowie Lagersitze mit einer **$0{,}5\text{-mm}\times 45^\circ$-Fase** versehen; Passungen nicht auf die allererste oder allerletzte Druckschicht legen.
* **Schichthaftung & Lastpfad:** Bauteile so orientieren, dass Zug- und Biegebelastungen **entlang der Layer** (durchgehende Stränge) verlaufen und nicht quer zur Z-Schichthaftung abreißen.

### 4.3 Einschmelzmuttern (Heat-Set Inserts, z. B. Ruthex / CNC Kitchen)
* **Bohrung:** Gerades Sackloch (kein Konus); Bohrungs-$\varnothing$ gemäß Hersteller-Datenblatt zzgl. Druckkompensation (kleine FDM-Löcher drucken oft $0{,}1\text{–}0{,}2\text{ mm}$ enger).
* **Tiefe & Fase:** Sacklochtiefe = Insert-Länge **$+ 0{,}5\text{ bis }1{,}0\text{ mm}$** Schmelz-Reservoir; am Einstieg zwingend eine **$1{,}0\text{-mm}\times 45^\circ$-Fase** zur Selbstzentrierung.
* **Wandstärke (Perimeters):** Rund um die Tasche durchgehende Außenwände (kein Infill) vorsehen: mind. **$1{,}6\text{ mm}$ (M3)**, **$2{,}0\text{ mm}$ (M4)**, **$2{,}5\text{ mm}$ (M5+)**.

### 4.4 Dauerlast, Kriechen & Segmentierung
* **Kriechen vorbeugen:** Bei dauerhaft verschraubten oder belasteten Teilen (besonders PLA, aber auch PETG) große Auflageflächen für **Unterlegscheiben (DIN 9021)**, Versteifungsrippen oder kurze Hebelarme einplanen. Bei thermischer oder dauerhafter Last bevorzugt PETG, ASA, ABS oder faserverstärkte Filamente nutzen (Bauraumheizung des Kobra S1 Max ausnutzen).
* **Segmentierung (`> 340 mm`):** Trennfugen in gering belastete Bereiche legen und **niemals** als reine Stumpfstöße ausführen — immer Überlappungen, Passstifte, Schwalbenschwanz-Stege oder Verschraubungen vorsehen.
* **TPU-Dichtungen & Multimaterial:** TPU (Shore 85A–95A) und PETG verbinden sich chemisch kaum; immer mechanischen Formschluss (Nut-Klemmung, Hinterschnitte oder *Beam Interlocking*) einplanen. Dichtungen auf **$10\text{–}30\,\%$ Kompression** auslegen.

---

## 5. Export-Standard: `.step`, `.stl` und `.3mf`

Alle fertigen Dateien werden sauber benannt im Ordner `exports/` abgelegt:

1. **Einzelteile als `.step` (`exports/step/<teilname>.step`):** Für spätere CAD-Nachbearbeitung.
2. **Einzelteile als `.stl` (`exports/stl/<teilname>.stl`):**
   * Binäres STL, wasserdicht (Manifold), Einheiten in **Millimetern**.
   * Feine Tessellierung für runde Passungen/Bohrungen (z. B. lineare Abweichung $\le 0{,}05\text{ mm}$, Winkelabweichung $\le 5^\circ$).
   * Jedes Teil liegt flach in optimaler Druckorientierung auf **$z = 0$**.
3. **Druckfertige `.3mf`-Datei (`exports/3mf/<projektname>_kobra_s1_max.3mf`):**
   * Enthält alle druckbaren Einzelteile sauber gruppiert, eindeutig benannt und kollisionsfrei auf der virtuellen Bauplatte ($340 \times 340\text{ mm}$ Sicherheitsbereich, $z = 0$) angeordnet.
   * Falls mehr Teile vorhanden sind als auf eine Platte passen, Aufteilung in logische Platten-Dateien (`plate_1_struktur.3mf`, `plate_2_tpu.3mf` etc.).
   * Einbettung bzw. Beilage der Slicer-Empfehlungen (Material, Anzahl Perimeters, Infill-Muster/Dichte, Stützstruktur-Status, ggf. Modifier-Hinweise für Insert-Bereiche).

---

## 6. Pflicht-Verifikation vor jeder Übergabe

1. **Programmatische Assertions im Skript:**
   * Bounding-Box jedes Teils $\le 340 \times 340 \times 345\text{ mm}$.
   * Volumen $> 0$, Manifold/Wasserdichtheit bestanden, minimale Wandstärke $\ge 1{,}2\text{ mm}$ (3 Perimeter bei $0{,}4\text{-mm}$-Düse).
   * Kritische Lochdurchmesser und -abstände rechnerisch geprüft.
2. **Interferenz-Check:** Bei Baugruppen Volumenüberschneidungen in Ruhe- und Extremstellungen ausschließen.
3. **Visuelle Kontrolle:** Kontroll-Renderings (Isometrie, kritische Schnittansicht, Unteransicht auf $z = 0$).
4. **Fertigungsnotiz zum Abschluss:** Kurze Übersicht zu Material, Druckorientierung, Wandlinien (Perimeters), Infill (z. B. 15–25 % Gyroid/Honeycomb für Strukturteile; 50–75 % und 3–4 Wände für dichte TPU-Teile), Normteile-Stückliste (BOM) und Nachbearbeitungshinweisen.

---

## 7. Projekt-Steckbrief (Vorlage für neue Aufgaben)

```markdown
### Projekt-Steckbrief
- **Modus:** [ ] Neuentwicklung (Pfad A)  |  [ ] Anpassung / Remix (Pfad B)
- **Ausgangsdatei / Link (falls Pfad B):** [Pfad zu .step/.stl/.3mf + Lizenz]
- **Ziel & Funktion:** [Funktion, Belastung, Umgebungstemperatur, Innen/Außen]
- **Kritische Ist-Maße:** [Gemessene Maße + Störkonturen]
- **Material:** [z. B. PETG / PLA / ASA / ABS / TPU 95A / PETG-CF]
- **Normteile / Hardware:** [Schrauben, Inserts, Lager, Magnete – falls vorhanden]
- **Assets im Projektordner:** [z. B. assets/foto_vorne.jpg, assets/skizze.jpg]
```