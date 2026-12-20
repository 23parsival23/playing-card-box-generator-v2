//! Reiner, deterministischer Rust-Rechenkern fuer die Playing Card Box.
//! Alle physikalischen Groessen tragen explizite Einheiten-Suffixe.

pub mod export_stl;
pub mod mesh;

pub use mesh::{IndexedMesh, ManifoldReport, ScaleResult};

pub const ORIG_INNER_LENGTH_MM: f64 = 89.448;
pub const ORIG_INNER_WIDTH_MM: f64 = 65.0;
pub const ORIG_INNER_DEPTH_MM: f64 = 18.0;

pub const ORIG_FLOOR_MM: f64 = 5.0;
pub const ORIG_SIDE_WALL_MM: f64 = 5.0;
pub const ORIG_SPINE_WALL_MM: f64 = 5.0;
pub const ORIG_END_WALL_MM: f64 = 7.0;
pub const ORIG_HINGE_Z_MM: f64 = 50.0;
pub const ORIG_LATCH_POCKET_Y_MM: f64 = 20.0;
pub const ORIG_CLIP_WIDTH_Y_MM: f64 = 19.6;

pub const PRINTER_MAX_X_MM: f64 = 340.0;
pub const PRINTER_MAX_Y_MM: f64 = 340.0;
pub const PRINTER_MAX_Z_MM: f64 = 345.0;

#[derive(Debug, Clone, Copy)]
pub struct BoxConfig {
    pub inner_length_mm: f64,
    pub inner_width_mm: f64,
    pub inner_depth_mm: f64,
    pub extra_clearance_mm: f64,
    pub shrinkage_pct: f64,
    pub density_g_per_cm3: f64,
    pub infill_ratio: f64,
}

impl Default for BoxConfig {
    fn default() -> Self {
        Self {
            inner_length_mm: 130.0,
            inner_width_mm: 90.0,
            inner_depth_mm: 20.0,
            extra_clearance_mm: 0.0,
            shrinkage_pct: 0.0,
            density_g_per_cm3: 1.27,
            infill_ratio: 0.35,
        }
    }
}

pub fn compute_scale_factors(cfg: &BoxConfig) -> [f64; 3] {
    let shrink_mult = 1.0 + cfg.shrinkage_pct / 100.0;
    [
        ((cfg.inner_width_mm + cfg.extra_clearance_mm) * shrink_mult) / ORIG_INNER_WIDTH_MM,
        ((cfg.inner_depth_mm + cfg.extra_clearance_mm) * shrink_mult) / ORIG_INNER_DEPTH_MM,
        ((cfg.inner_length_mm + cfg.extra_clearance_mm) * shrink_mult) / ORIG_INNER_LENGTH_MM,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_factors_match_exact_ratio() {
        let [sx, sy, sz] = compute_scale_factors(&BoxConfig::default());
        assert!((sx - 90.0 / 65.0).abs() < 1e-12);
        assert!((sy - 20.0 / 18.0).abs() < 1e-12);
        assert!((sz - 130.0 / 89.448).abs() < 1e-12);
    }

    #[test]
    fn shrinkage_applies_to_all_axes() {
        let mut cfg = BoxConfig::default();
        cfg.shrinkage_pct = 0.5;
        let [sx, sy, sz] = compute_scale_factors(&cfg);
        assert!((sx - (90.0 * 1.005) / 65.0).abs() < 1e-12);
        assert!((sy - (20.0 * 1.005) / 18.0).abs() < 1e-12);
        assert!((sz - (130.0 * 1.005) / 89.448).abs() < 1e-12);
    }
}