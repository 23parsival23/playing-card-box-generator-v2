use crate::mesh::IndexedMesh;

pub fn to_binary_stl(meshes: &[&IndexedMesh], header_text: &str) -> Vec<u8> {
    let total_tris: usize = meshes.iter().map(|m| m.indices.len() / 3).sum();
    let mut buf = Vec::with_capacity(84 + total_tris * 50);
    let mut header = [0u8; 80];
    let bytes = header_text.as_bytes();
    header[..bytes.len().min(80)].copy_from_slice(&bytes[..bytes.len().min(80)]);
    buf.extend_from_slice(&header);
    buf.extend_from_slice(&(total_tris as u32).to_le_bytes());

    for mesh in meshes {
        for tri in mesh.indices.chunks_exact(3) {
            let p = |idx: u32| -> [f32; 3] {
                let o = idx as usize * 3;
                [mesh.positions_mm[o], mesh.positions_mm[o + 1], mesh.positions_mm[o + 2]]
            };
            let (a, b, c) = (p(tri[0]), p(tri[1]), p(tri[2]));
            let (ux, uy, uz) = (b[0] - a[0], b[1] - a[1], b[2] - a[2]);
            let (vx, vy, vz) = (c[0] - a[0], c[1] - a[1], c[2] - a[2]);
            let (mut nx, mut ny, mut nz) = (uy * vz - uz * vy, uz * vx - ux * vz, ux * vy - uy * vx);
            let nl = (nx * nx + ny * ny + nz * nz).sqrt();
            if nl > 1e-12 { nx /= nl; ny /= nl; nz /= nl; }
            for v in [nx, ny, nz, a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2]] {
                buf.extend_from_slice(&v.to_le_bytes());
            }
            buf.extend_from_slice(&0u16.to_le_bytes());
        }
    }
    buf
}