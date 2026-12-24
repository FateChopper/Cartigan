//! Procedural models. Everything in the scenes is made of rounded slabs and discs.

/// Identifies a model so that a renderer uploads it once. Sizes are in thousandths.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Mesh {
    Slab { w: u16, h: u16, d: u16, radius: u16 },
    Disc { diameter: u16 },
}

/// Which part of a model a vertex belongs to. Front and back can carry a picture.
pub const SIDE: f32 = 0.0;
pub const FRONT: f32 = 1.0;
pub const BACK: f32 = 2.0;

#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct Vertex {
    pub position: [f32; 3],
    pub normal: [f32; 3],
    pub uv: [f32; 2],
    pub part: f32,
}

#[derive(Debug, Default)]
pub struct MeshData {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

pub fn slab(w: f32, h: f32, d: f32, radius: f32) -> Mesh {
    let unit = |v: f32| (v * 1000.0).round().clamp(1.0, 65535.0) as u16;
    Mesh::Slab { w: unit(w), h: unit(h), d: unit(d), radius: unit(radius) }
}

pub fn disc(diameter: f32) -> Mesh {
    Mesh::Disc { diameter: (diameter * 1000.0).round() as u16 }
}

const CORNER_STEPS: usize = 6;
const DISC_STEPS: usize = 64;

/// Points of a rounded rectangle with their outward normals, counterclockwise.
fn outline(w: f32, h: f32, radius: f32) -> Vec<([f32; 2], [f32; 2])> {
    let mut points = Vec::with_capacity(4 * (CORNER_STEPS + 1));
    for (corner, (sx, sy)) in
        [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)].into_iter().enumerate()
    {
        for step in 0..=CORNER_STEPS {
            let quarter = corner as f32 + step as f32 / CORNER_STEPS as f32;
            let (s, c) = (quarter * std::f32::consts::FRAC_PI_2).sin_cos();
            let center = [sx * (w / 2.0 - radius), sy * (h / 2.0 - radius)];
            points.push(([center[0] + c * radius, center[1] + s * radius], [c, s]));
        }
    }
    points
}

impl MeshData {
    fn push(&mut self, position: [f32; 3], normal: [f32; 3], uv: [f32; 2], part: f32) -> u16 {
        self.vertices.push(Vertex { position, normal, uv, part });
        (self.vertices.len() - 1) as u16
    }

    /// Joins two rings of `n` vertices. The first ring is nearer the viewer.
    fn join(&mut self, near: u16, far: u16, n: u16) {
        for i in 0..n {
            let next = (i + 1) % n;
            self.indices.extend([near + i, far + i, far + next, near + i, far + next, near + next]);
        }
    }
}

fn slab_mesh(w: f32, h: f32, d: f32, radius: f32) -> MeshData {
    let mut mesh = MeshData::default();
    let bevel = (d * 0.25).min(0.03).min(w.min(h) * 0.3);
    let radius = radius.clamp(bevel, w.min(h) / 2.0);
    let outer = outline(w, h, radius);
    let inner = outline(w - 2.0 * bevel, h - 2.0 * bevel, radius - bevel);
    let n = outer.len() as u16;
    for (z, part) in [(1.0, FRONT), (-1.0, BACK)] {
        let uv = |p: [f32; 2]| [0.5 + z * p[0] / w, 0.5 - p[1] / h];
        let normal = [0.0, 0.0, z];
        let center = mesh.push([0.0, 0.0, z * d / 2.0], normal, [0.5, 0.5], part);
        let face = mesh.vertices.len() as u16;
        for (p, _) in &inner {
            mesh.push([p[0], p[1], z * d / 2.0], normal, uv(*p), part);
        }
        for i in 0..n {
            let (a, b) = (face + i, face + (i + 1) % n);
            mesh.indices.extend(if z > 0.0 { [center, a, b] } else { [center, b, a] });
        }
        // The bevel shades smoothly from the face to the side.
        let near = mesh.vertices.len() as u16;
        for (p, _) in &inner {
            mesh.push([p[0], p[1], z * d / 2.0], normal, uv(*p), SIDE);
        }
        let far = mesh.vertices.len() as u16;
        for (p, out) in &outer {
            let position = [p[0], p[1], z * (d / 2.0 - bevel)];
            mesh.push(position, [out[0], out[1], 0.0], uv(*p), SIDE);
        }
        if z > 0.0 { mesh.join(near, far, n) } else { mesh.join(far, near, n) }
    }
    let ring = |mesh: &mut MeshData, z: f32| {
        let start = mesh.vertices.len() as u16;
        for (p, out) in &outer {
            mesh.push([p[0], p[1], z], [out[0], out[1], 0.0], [0.0, 0.0], SIDE);
        }
        start
    };
    let near = ring(&mut mesh, d / 2.0 - bevel);
    let far = ring(&mut mesh, bevel - d / 2.0);
    mesh.join(near, far, n);
    mesh
}

fn disc_mesh(diameter: f32) -> MeshData {
    let mut mesh = MeshData::default();
    let (outer, inner, half) = (diameter / 2.0, diameter * 0.065, 0.012);
    let n = DISC_STEPS as u16;
    let ring =
        |mesh: &mut MeshData, radius: f32, z: f32, normal: fn(f32, f32) -> [f32; 3], part: f32| {
            let start = mesh.vertices.len() as u16;
            for i in 0..DISC_STEPS {
                let (s, c) = (i as f32 / DISC_STEPS as f32 * std::f32::consts::TAU).sin_cos();
                let (x, y) = (c * radius, s * radius);
                let flip = if part == BACK { -1.0 } else { 1.0 };
                let uv = [0.5 + flip * x / diameter, 0.5 - y / diameter];
                mesh.push([x, y, z], normal(c, s), uv, part);
            }
            start
        };
    let (front_in, front_out) = (
        ring(&mut mesh, inner, half, |_, _| [0.0, 0.0, 1.0], FRONT),
        ring(&mut mesh, outer, half, |_, _| [0.0, 0.0, 1.0], FRONT),
    );
    mesh.join(front_in, front_out, n);
    let (back_in, back_out) = (
        ring(&mut mesh, inner, -half, |_, _| [0.0, 0.0, -1.0], BACK),
        ring(&mut mesh, outer, -half, |_, _| [0.0, 0.0, -1.0], BACK),
    );
    mesh.join(back_out, back_in, n);
    let (rim_near, rim_far) = (
        ring(&mut mesh, outer, half, |c, s| [c, s, 0.0], SIDE),
        ring(&mut mesh, outer, -half, |c, s| [c, s, 0.0], SIDE),
    );
    mesh.join(rim_near, rim_far, n);
    mesh
}

pub fn build(mesh: Mesh) -> MeshData {
    let unit = |v: u16| f32::from(v) / 1000.0;
    match mesh {
        Mesh::Slab { w, h, d, radius } => slab_mesh(unit(w), unit(h), unit(d), unit(radius)),
        Mesh::Disc { diameter } => disc_mesh(unit(diameter)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faces_point_outward_at_every_proportion() {
        for mesh in [
            slab(1.4, 1.9, 0.07, 0.05),
            slab(2.9, 0.02, 0.27, 0.008),
            slab(0.02, 1.0, 0.5, 0.3),
            slab(1.4, 1.4, 0.02, 0.7),
            disc(1.2),
        ] {
            let data = build(mesh);
            for triangle in data.indices.chunks_exact(3) {
                let corner = |i: usize| data.vertices[usize::from(triangle[i])];
                let (a, b, c) = (corner(0), corner(1), corner(2));
                let edge = |p: Vertex| -> [f32; 3] {
                    std::array::from_fn(|i| p.position[i] - a.position[i])
                };
                let (u, v) = (edge(b), edge(c));
                let cross = [
                    u[1] * v[2] - u[2] * v[1],
                    u[2] * v[0] - u[0] * v[2],
                    u[0] * v[1] - u[1] * v[0],
                ];
                let toward: f32 =
                    (0..3).map(|i| cross[i] * (a.normal[i] + b.normal[i] + c.normal[i])).sum();
                assert!(toward >= -1e-6, "{mesh:?} {triangle:?}");
            }
        }
    }
}
