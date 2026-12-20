use cardbox_core::{compute_scale_factors, export_stl, BoxConfig, IndexedMesh};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn scale_mesh_positions(
    positions_mm: &[f32],
    indices: &[u32],
    inner_length_mm: f64,
    inner_width_mm: f64,
    inner_depth_mm: f64,
    extra_clearance_mm: f64,
    shrinkage_pct: f64,
    swap_xz_for_clip: bool,
    offset_y_mm: f64,
) -> Vec<f32> {
    let cfg = BoxConfig {
        inner_length_mm,
        inner_width_mm,
        inner_depth_mm,
        extra_clearance_mm,
        shrinkage_pct,
        ..BoxConfig::default()
    };
    let [sx, sy, sz] = compute_scale_factors(&cfg);
    let factors = if swap_xz_for_clip { [sz, sy, sx] } else { [sx, sy, sz] };
    IndexedMesh {
        positions_mm: positions_mm.to_vec(),
        indices: indices.to_vec(),
    }
    .scaled(factors, 0.0, offset_y_mm)
    .mesh
    .positions_mm
}

#[wasm_bindgen]
pub fn export_binary_stl(positions_mm: &[f32], indices: &[u32]) -> Vec<u8> {
    let mesh = IndexedMesh {
        positions_mm: positions_mm.to_vec(),
        indices: indices.to_vec(),
    };
    export_stl::to_binary_stl(&[&mesh], "Playing Card Box Original Scaled")
}