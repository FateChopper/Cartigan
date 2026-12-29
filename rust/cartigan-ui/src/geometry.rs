use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.w && y >= self.y && y < self.y + self.h
    }
    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn inset(&self, by: f32) -> Self {
        Self::new(self.x + by, self.y + by, self.w - 2.0 * by, self.h - 2.0 * by)
    }
    pub fn offset(&self, x: f32, y: f32) -> Self {
        Self::new(self.x + x, self.y + y, self.w, self.h)
    }
    /// The same rectangle scaled around its center.
    pub fn scaled(&self, by: f32) -> Self {
        let (cx, cy) = self.center();
        Self::new(cx - self.w * by / 2.0, cy - self.h * by / 2.0, self.w * by, self.h * by)
    }
    /// Part of the way to another one.
    pub fn mix(&self, to: &Self, t: f32) -> Self {
        let part = |from: f32, to: f32| from + (to - from) * t;
        Self::new(part(self.x, to.x), part(self.y, to.y), part(self.w, to.w), part(self.h, to.h))
    }
    pub fn intersect(&self, other: &Self) -> Self {
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        let right = (self.x + self.w).min(other.x + other.w);
        let bottom = (self.y + self.h).min(other.y + other.h);
        Self::new(x, y, (right - x).max(0.0), (bottom - y).max(0.0))
    }
}

/// Column-major 4×4 matrix.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    pub const IDENTITY: Self =
        Self([1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0]);

    pub fn translate(x: f32, y: f32, z: f32) -> Self {
        let mut m = Self::IDENTITY;
        m.0[12..15].copy_from_slice(&[x, y, z]);
        m
    }
    /// Where it takes a point.
    pub fn point(&self, [x, y, z]: [f32; 3]) -> [f32; 3] {
        let m = &self.0;
        [0, 1, 2].map(|row| m[row] * x + m[row + 4] * y + m[row + 8] * z + m[row + 12])
    }
    /// Where a point was before this took it there. Only for one that neither grows nor bends.
    pub fn before(&self, point: [f32; 3]) -> [f32; 3] {
        let m = &self.0;
        let by = [0, 1, 2].map(|row| point[row] - m[row + 12]);
        [0, 4, 8].map(|column| (0..3).map(|row| m[column + row] * by[row]).sum())
    }
    pub fn scale(by: f32) -> Self {
        let mut m = Self::IDENTITY;
        (m.0[0], m.0[5], m.0[10]) = (by, by, by);
        m
    }
    /// Wider or higher, around the middle.
    pub fn stretch(x: f32, y: f32) -> Self {
        let mut m = Self::IDENTITY;
        (m.0[0], m.0[5]) = (x, y);
        m
    }
    pub fn rotate_x(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        let mut m = Self::IDENTITY;
        (m.0[5], m.0[6], m.0[9], m.0[10]) = (c, s, -s, c);
        m
    }
    pub fn rotate_y(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        let mut m = Self::IDENTITY;
        (m.0[0], m.0[2], m.0[8], m.0[10]) = (c, -s, s, c);
        m
    }
    pub fn rotate_z(angle: f32) -> Self {
        let (s, c) = angle.sin_cos();
        let mut m = Self::IDENTITY;
        (m.0[0], m.0[1], m.0[4], m.0[5]) = (c, s, -s, c);
        m
    }
    /// Projection for a camera looking down the negative Z axis.
    pub fn perspective(fov_y: f32, aspect: f32, near: f32, far: f32) -> Self {
        let f = 1.0 / (fov_y / 2.0).tan();
        let mut m = Self([0.0; 16]);
        m.0[0] = f / aspect;
        m.0[5] = f;
        m.0[10] = (far + near) / (near - far);
        m.0[11] = -1.0;
        m.0[14] = 2.0 * far * near / (near - far);
        m
    }
}

impl Mul for Mat4 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self(std::array::from_fn(|i| {
            (0..4).map(|k| self.0[k * 4 + i % 4] * rhs.0[i / 4 * 4 + k]).sum()
        }))
    }
}
