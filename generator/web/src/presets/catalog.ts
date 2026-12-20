import type { CardPreset, MaterialProfile } from "../types";

export const ORIG_DIMS_MM = {
  innerLengthMm: 89.448,
  innerWidthMm: 65.0,
  innerDepthMm: 18.0,
  floorMm: 5.0,
  sideWallMm: 5.0,
  spineWallMm: 5.0,
  endWallMm: 7.0,
  hingeZMm: 50.0,
  latchPocketYMm: 20.0,
  clipWidthYMm: 19.6,
} as const;

export const PRINTER_KOBRA_S1_MAX_MM = {
  maxXMm: 340.0,
  maxYMm: 340.0,
  maxZMm: 345.0,
  nozzleMm: 0.4,
  layerHeightMm: 0.2,
} as const;

export const CARD_PRESETS: readonly CardPreset[] = [
  { id: "custom-130x90x20", label: "Sonderdeck 130×90×20", innerLengthMm: 130.0, innerWidthMm: 90.0, innerDepthMm: 20.0, description: "Aktuelle Zielmaße inkl. Spiel" },
  { id: "poker", label: "Poker (Standard)", innerLengthMm: 90.0, innerWidthMm: 65.0, innerDepthMm: 18.5, description: "88,9×63,5 mm + Spiel" },
  { id: "skat", label: "Skat / Doppelkopf", innerLengthMm: 92.5, innerWidthMm: 60.5, innerDepthMm: 18.5, description: "91×59 mm + Spiel" },
  { id: "uno", label: "UNO-Deck (108 Karten)", innerLengthMm: 90.0, innerWidthMm: 58.5, innerDepthMm: 38.0, description: "Hoher Stapel" },
  { id: "tarot", label: "Tarot-Karten", innerLengthMm: 121.5, innerWidthMm: 71.5, innerDepthMm: 28.0, description: "120×70 mm + Spiel" },
  { id: "bridge", label: "Bridge-Deck", innerLengthMm: 90.0, innerWidthMm: 58.5, innerDepthMm: 18.5, description: "88,9×57,2 mm + Spiel" },
] as const;

export const MATERIAL_PROFILES: readonly MaterialProfile[] = [
  { id: "none", label: "Keine Kompensation (0,0 %)", shrinkagePct: 0.0, densityGPerCm3: 1.27, nozzleTempC: 240, bedTempC: 75, perimeters: 4, infillPct: 18 },
  { id: "petg", label: "PETG (+0,5 %)", shrinkagePct: 0.5, densityGPerCm3: 1.27, nozzleTempC: 245, bedTempC: 80, perimeters: 4, infillPct: 18 },
  { id: "pla", label: "PLA (+0,3 %)", shrinkagePct: 0.3, densityGPerCm3: 1.24, nozzleTempC: 215, bedTempC: 60, perimeters: 4, infillPct: 15 },
  { id: "asa", label: "ASA / ABS (+0,9 %)", shrinkagePct: 0.9, densityGPerCm3: 1.07, nozzleTempC: 260, bedTempC: 100, perimeters: 4, infillPct: 20 },
] as const;