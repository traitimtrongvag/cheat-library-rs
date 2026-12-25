#![allow(dead_code)]
use crate::includes::il2cpp_sdk::vector3::Vector3;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct Matrix4x4 {
    pub m: [f32; 16],
}

impl Matrix4x4 {
    pub fn new() -> Self {
        Self { m: [0.0; 16] }
    }

    pub fn identity() -> Self {
        let mut mat = Self::new();
        mat.m[0] = 1.0;
        mat.m[5] = 1.0;
        mat.m[10] = 1.0;
        mat.m[15] = 1.0;
        mat
    }

    pub fn multiply_point3x4(&self, point: Vector3) -> Option<Vector3> {
        if !point.is_finite() || !self.m.iter().all(|value| value.is_finite()) {
            return None;
        }
        let result = Vector3 {
            x: self.m[0] * point.x + self.m[4] * point.y + self.m[8] * point.z + self.m[12],
            y: self.m[1] * point.x + self.m[5] * point.y + self.m[9] * point.z + self.m[13],
            z: self.m[2] * point.x + self.m[6] * point.y + self.m[10] * point.z + self.m[14],
        };
        result.is_finite().then_some(result)
    }

    pub fn multiply_point(&self, point: Vector3) -> Option<Vector3> {
        let mut result = self.multiply_point3x4(point)?;
        let w = self.m[3] * point.x + self.m[7] * point.y + self.m[11] * point.z + self.m[15];
        if !w.is_finite() || w == 0.0 {
            return None;
        }
        if w != 1.0 {
            result = result * (1.0 / w);
        }

        result.is_finite().then_some(result)
    }

    pub fn get(&self, row: usize, col: usize) -> Option<f32> {
        if row >= 4 || col >= 4 {
            return None;
        }
        Some(self.m[col * 4 + row])
    }

    pub fn set(&mut self, row: usize, col: usize, value: f32) -> bool {
        if row >= 4 || col >= 4 {
            return false;
        }
        self.m[col * 4 + row] = value;
        true
    }

    pub fn as_4x4(&self) -> [[f32; 4]; 4] {
        [
            [self.m[0], self.m[1], self.m[2], self.m[3]],
            [self.m[4], self.m[5], self.m[6], self.m[7]],
            [self.m[8], self.m[9], self.m[10], self.m[11]],
            [self.m[12], self.m[13], self.m[14], self.m[15]],
        ]
    }
}

impl Default for Matrix4x4 {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Display for Matrix4x4 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Matrix4x4[\n  [{}, {}, {}, {}]\n  [{}, {}, {}, {}]\n  [{}, {}, {}, {}]\n  [{}, {}, {}, {}]\n]",
            self.m[0], self.m[4], self.m[8], self.m[12],
            self.m[1], self.m[5], self.m[9], self.m[13],
            self.m[2], self.m[6], self.m[10], self.m[14],
            self.m[3], self.m[7], self.m[11], self.m[15]
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_indices_and_projective_points_fail_without_panicking() {
        let mut matrix = Matrix4x4::identity();
        assert_eq!(matrix.get(4, 0), None);
        assert!(!matrix.set(0, 4, 1.0));
        assert!(matrix.set(3, 3, 0.0));
        assert_eq!(matrix.multiply_point(Vector3::one()), None);
        assert_eq!(
            Matrix4x4::identity().multiply_point(Vector3::new(f32::INFINITY, 0.0, 0.0)),
            None
        );
    }

    #[test]
    fn finite_identity_transform_preserves_the_point() {
        let point = Vector3::new(2.0, -3.0, 4.0);
        assert_eq!(Matrix4x4::identity().multiply_point(point), Some(point));
        assert_eq!(Matrix4x4::identity().multiply_point3x4(point), Some(point));
    }
}
