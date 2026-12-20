export interface CardPreset {
  readonly id: string;
  readonly label: string;
  readonly innerLengthMm: number;
  readonly innerWidthMm: number;
  readonly innerDepthMm: number;
  readonly description: string;
}

export interface MaterialProfile {
  readonly id: string;
  readonly label: string;
  readonly shrinkagePct: number;
  readonly densityGPerCm3: number;
  readonly nozzleTempC: number;
  readonly bedTempC: number;
  readonly perimeters: number;
  readonly infillPct: number;
}

export interface BoxConfig {
  readonly innerLengthMm: number;
  readonly innerWidthMm: number;
  readonly innerDepthMm: number;
  readonly extraClearanceMm: number;
  readonly shrinkagePct: number;
  readonly materialId: string;
  readonly includeBox: boolean;
  readonly includeClip: boolean;
}

export interface WorkerRequest {
  readonly type: "compute" | "export";
  readonly config: BoxConfig;
  readonly format?: "3mf" | "stl-both" | "stl-box" | "stl-clip" | "svg";
}

export interface GeometryStats {
  readonly scaleX: number;
  readonly scaleY: number;
  readonly scaleZ: number;
  readonly boxOuterXmm: number;
  readonly boxOuterYmm: number;
  readonly boxOuterZmm: number;
  readonly closedHeightZmm: number;
  readonly closedInnerLengthMm: number;
  readonly clipOuterXmm: number;
  readonly clipOuterYmm: number;
  readonly clipOuterZmm: number;
  readonly wallFloorMm: number;
  readonly wallSideMm: number;
  readonly wallSpineMm: number;
  readonly wallEndMm: number;
  readonly hingeZmm: number;
  readonly clipClearancePerSideMm: number;
  readonly ovalityPct: number;
  readonly fitsBuildVolume: boolean;
  readonly estimatedMassG: number;
  readonly boxTriangles: number;
  readonly clipTriangles: number;
}