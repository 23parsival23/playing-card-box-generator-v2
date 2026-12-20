use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct IndexedMesh {
    pub positions_mm: Vec<f32>,
    pub indices: Vec<u32>,
}

#[derive(Debug, Clone, Copy)]
pub struct ManifoldReport {
    pub is_closed: bool,
    pub boundary_edges: usize,
    pub non_manifold_edges: usize,
    pub volume_mm3: f64,
}

#[derive(Debug, Clone)]
pub struct ScaleResult {
    pub mesh: IndexedMesh,
    pub bbox_min_mm: [f32; 3],
    pub bbox_max_mm: [f32; 3],
    pub volume_mm3: f64,
}

impl IndexedMesh {
    pub fn scaled(&self, factors: [f64; 3], offset_x_mm: f64, offset_y_mm: f64) -> ScaleResult {
        let [sx, sy, sz] = factors;
        let vcount = self.positions_mm.len() / 3;
        let mut out = vec![0.0_f32; self.positions_mm.len()];
        let mut min_v = [f64::INFINITY; 3];
        let mut max_v = [f64::NEG_INFINITY; 3];

        for i in 0..vcount {
            let x = (self.positions_mm[3 * i] as f64) * sx;
            let y = (self.positions_mm[3 * i + 1] as f64) * sy;
            let z = (self.positions_mm[3 * i + 2] as f64) * sz;
            for k in 0..3 {
                let val = [x, y, z][k];
                min_v[k] = min_v[k].min(val);
                max_v[k] = max_v[k].max(val);
            }
            out[3 * i] = x as f32;
            out[3 * i + 1] = y as f32;
            out[3 * i + 2] = z as f32;
        }

        let cx = 0.5 * (min_v[0] + max_v[0]);
        let cy = 0.5 * (min_v[1] + max_v[1]);
        let z0 = min_v[2];

        for i in 0..vcount {
            out[3 * i] = ((out[3 * i] as f64) - cx + offset_x_mm) as f32;
            out[3 * i + 1] = ((out[3 * i + 1] as f64) - cy + offset_y_mm) as f32;
            out[3 * i + 2] = ((out[3 * i + 2] as f64) - z0) as f32;
        }

        let mesh = IndexedMesh { positions_mm: out, indices: self.indices.clone() };
        let volume_mm3 = mesh.signed_volume_mm3().abs();
        ScaleResult {
            mesh,
            bbox_min_mm: [(min_v[0] - cx + offset_x_mm) as f32, (min_v[1] - cy + offset_y_mm) as f32, 0.0],
            bbox_max_mm: [(max_v[0] - cx + offset_x_mm) as f32, (max_v[1] - cy + offset_y_mm) as f32, (max_v[2] - z0) as f32],
            volume_mm3,
        }
    }

    pub fn signed_volume_mm3(&self) -> f64 {
        let mut vol6 = 0.0_f64;
        for tri in self.indices.chunks_exact(3) {
            let (i0, i1, i2) = (tri[0] as usize * 3, tri[1] as usize * 3, tri[2] as usize * 3);
            let (x1, y1, z1) = (self.positions_mm[i0] as f64, self.positions_mm[i0 + 1] as f64, self.positions_mm[i0 + 2] as f64);
            let (x2, y2, z2) = (self.positions_mm[i1] as f64, self.positions_mm[i1 + 1] as f64, self.positions_mm[i1 + 2] as f64);
            let (x3, y3, z3) = (self.positions_mm[i2] as f64, self.positions_mm[i2 + 1] as f64, self.positions_mm[i2 + 2] as f64);
            vol6 += x1 * (y2 * z3 - z2 * y3) + y1 * (z2 * x3 - x2 * z3) + z1 * (x2 * y3 - y2 * x3);
        }
        vol6 / 6.0
    }

    pub fn check_manifold(&self) -> ManifoldReport {
        let mut edges: HashMap<(u32, u32), usize> = HashMap::new();
        for tri in self.indices.chunks_exact(3) {
            for (a, b) in [(tri[0], tri[1]), (tri[1], tri[2]), (tri[2], tri[0])] {
                let edge = if a < b { (a, b) } else { (b, a) };
                *edges.entry(edge).or_insert(0) += 1;
            }
        }
        let mut boundary_edges = 0usize;
        let mut non_manifold_edges = 0usize;
        for count in edges.into_values() {
            if count == 1 { boundary_edges += 1; }
            else if count > 2 { non_manifold_edges += 1; }
        }
        ManifoldReport {
            is_closed: boundary_edges == 0 && non_manifold_edges == 0,
            boundary_edges,
            non_manifold_edges,
            volume_mm3: self.signed_volume_mm3().abs(),
        }
    }
}