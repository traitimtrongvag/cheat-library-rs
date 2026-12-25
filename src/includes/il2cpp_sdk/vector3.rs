#![allow(dead_code)]
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    pub fn zero() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        }
    }

    pub fn one() -> Self {
        Self {
            x: 1.0,
            y: 1.0,
            z: 1.0,
        }
    }

    pub fn right() -> Self {
        Self {
            x: 1.0,
            y: 0.0,
            z: 0.0,
        }
    }

    pub fn left() -> Self {
        Self {
            x: -1.0,
            y: 0.0,
            z: 0.0,
        }
    }

    pub fn up() -> Self {
        Self {
            x: 0.0,
            y: 1.0,
            z: 0.0,
        }
    }

    pub fn down() -> Self {
        Self {
            x: 0.0,
            y: -1.0,
            z: 0.0,
        }
    }

    pub fn forward() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        }
    }

    pub fn backward() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: -1.0,
        }
    }

    pub fn angle(a: Self, b: Self) -> f32 {
        let denominator = Self::magnitude(a) * Self::magnitude(b);
        if !denominator.is_finite() || denominator <= f32::MIN_POSITIVE {
            return 0.0;
        }
        let cosine = Self::dot(a, b) / denominator;
        if !cosine.is_finite() {
            return 0.0;
        }
        cosine.clamp(-1.0, 1.0).acos()
    }

    pub fn clamp_magnitude(vector: Self, max_length: f32) -> Self {
        if !max_length.is_finite() || max_length <= 0.0 || !vector.is_finite() {
            return Self::zero();
        }
        let length = Self::magnitude(vector);
        if !length.is_finite() {
            Self::zero()
        } else if length > max_length {
            vector * (max_length / length)
        } else {
            vector
        }
    }

    pub fn component(a: Self, b: Self) -> f32 {
        let magnitude = Self::magnitude(b);
        if !magnitude.is_finite() || magnitude <= f32::MIN_POSITIVE {
            0.0
        } else {
            let component = Self::dot(a, b) / magnitude;
            if component.is_finite() {
                component
            } else {
                0.0
            }
        }
    }

    pub fn cross(lhs: Self, rhs: Self) -> Self {
        Self {
            x: lhs.y * rhs.z - lhs.z * rhs.y,
            y: lhs.z * rhs.x - lhs.x * rhs.z,
            z: lhs.x * rhs.y - lhs.y * rhs.x,
        }
    }

    pub fn distance(a: Self, b: Self) -> f32 {
        Self::magnitude(a - b)
    }

    pub fn distance2(a: Self, b: Self) -> f32 {
        ((a.x - b.x).powi(2) + (a.y - b.y).powi(2) + (a.z - b.z).powi(2)).sqrt()
    }

    pub fn dot(lhs: Self, rhs: Self) -> f32 {
        lhs.x * rhs.x + lhs.y * rhs.y + lhs.z * rhs.z
    }

    pub fn from_spherical(rad: f32, theta: f32, phi: f32) -> Self {
        if !rad.is_finite() || !theta.is_finite() || !phi.is_finite() {
            return Self::zero();
        }
        Self {
            x: rad * theta.sin() * phi.cos(),
            y: rad * theta.sin() * phi.sin(),
            z: rad * theta.cos(),
        }
    }

    pub fn lerp(a: Self, b: Self, t: f32) -> Self {
        if t < 0.0 {
            a
        } else if t > 1.0 {
            b
        } else {
            Self::lerp_unclamped(a, b, t)
        }
    }

    pub fn lerp_unclamped(a: Self, b: Self, t: f32) -> Self {
        if !a.is_finite() || !b.is_finite() || !t.is_finite() {
            return Self::zero();
        }
        let result = (b - a) * t + a;
        if result.is_finite() {
            result
        } else {
            Self::zero()
        }
    }

    pub fn magnitude(v: Self) -> f32 {
        Self::sqr_magnitude(v).sqrt()
    }

    pub fn max(a: Self, b: Self) -> Self {
        Self {
            x: if a.x > b.x { a.x } else { b.x },
            y: if a.y > b.y { a.y } else { b.y },
            z: if a.z > b.z { a.z } else { b.z },
        }
    }

    pub fn min(a: Self, b: Self) -> Self {
        Self {
            x: if a.x < b.x { a.x } else { b.x },
            y: if a.y < b.y { a.y } else { b.y },
            z: if a.z < b.z { a.z } else { b.z },
        }
    }

    pub fn move_towards(current: Self, target: Self, max_distance_delta: f32) -> Self {
        if !current.is_finite() || !target.is_finite() || !max_distance_delta.is_finite() {
            return Self::zero();
        }
        let max_distance_delta = max_distance_delta.max(0.0);
        let d = target - current;
        let m = Self::magnitude(d);
        if m < max_distance_delta || m == 0.0 {
            target
        } else {
            current + (d * (max_distance_delta / m))
        }
    }

    pub fn normalized(v: Self) -> Self {
        let mag = Self::magnitude(v);
        if !mag.is_finite() || mag <= f32::MIN_POSITIVE {
            Self::zero()
        } else {
            v / mag
        }
    }

    pub fn normalize(&mut self) {
        *self = Self::normalized(*self);
    }

    fn normalize_angle(a: f32) -> f32 {
        if !a.is_finite() {
            return 0.0;
        }
        a.rem_euclid(360.0)
    }

    pub fn normalize_euler(&mut self) {
        self.x = Self::normalize_angle(self.x);
        self.y = Self::normalize_angle(self.y);
        self.z = Self::normalize_angle(self.z);
    }

    pub fn orthogonal(v: Self) -> Self {
        if v.z < v.x {
            Self::new(v.y, -v.x, 0.0)
        } else {
            Self::new(0.0, -v.z, v.y)
        }
    }

    pub fn ortho_normalize(normal: &mut Self, tangent: &mut Self, binormal: &mut Self) {
        *normal = Self::normalized(*normal);
        *tangent = Self::project_on_plane(*tangent, *normal);
        *tangent = Self::normalized(*tangent);
        *binormal = Self::project_on_plane(*binormal, *tangent);
        *binormal = Self::project_on_plane(*binormal, *normal);
        *binormal = Self::normalized(*binormal);
    }

    pub fn project(a: Self, b: Self) -> Self {
        let m = Self::magnitude(b);
        if !m.is_finite() || m <= f32::MIN_POSITIVE || !a.is_finite() {
            return Self::zero();
        }
        let factor = Self::dot(a, b) / (m * m);
        if factor.is_finite() {
            b * factor
        } else {
            Self::zero()
        }
    }

    pub fn project_on_plane(vector: Self, plane_normal: Self) -> Self {
        Self::reject(vector, plane_normal)
    }

    pub fn reflect(vector: Self, plane_normal: Self) -> Self {
        vector - Self::project(vector, plane_normal) * 2.0
    }

    pub fn reject(a: Self, b: Self) -> Self {
        a - Self::project(a, b)
    }

    pub fn rotate_towards(
        current: Self,
        target: Self,
        max_radians_delta: f32,
        max_magnitude_delta: f32,
    ) -> Self {
        if !current.is_finite()
            || !target.is_finite()
            || !max_radians_delta.is_finite()
            || !max_magnitude_delta.is_finite()
        {
            return Self::zero();
        }
        let mag_cur = Self::magnitude(current);
        let mag_tar = Self::magnitude(target);
        if !mag_cur.is_finite() || !mag_tar.is_finite() {
            return Self::zero();
        }
        let max_magnitude_delta = max_magnitude_delta.max(0.0);
        let new_mag = mag_cur + max_magnitude_delta * if mag_tar > mag_cur { 1.0 } else { -1.0 };
        let new_mag = new_mag.min(mag_cur.max(mag_tar)).max(mag_cur.min(mag_tar));

        if mag_cur <= f32::MIN_POSITIVE {
            return Self::normalized(target) * new_mag;
        }
        if mag_tar <= f32::MIN_POSITIVE {
            return Self::normalized(current) * new_mag;
        }

        let delta = max_radians_delta.max(0.0).min(std::f32::consts::PI);
        let angle = Self::angle(current, target);
        if angle <= delta {
            return Self::normalized(target) * new_mag;
        }

        let current_normalized = Self::normalized(current);
        let target_normalized = Self::normalized(target);
        let mut axis = Self::cross(current_normalized, target_normalized);
        let mag_axis = Self::magnitude(axis);
        if !mag_axis.is_finite() || mag_axis <= f32::MIN_POSITIVE {
            axis = Self::normalized(Self::orthogonal(current_normalized));
        } else {
            axis = axis / mag_axis;
        }

        let new_vector =
            current_normalized * delta.cos() + Self::cross(axis, current_normalized) * delta.sin();
        new_vector * new_mag
    }

    pub fn scale(a: Self, b: Self) -> Self {
        Self {
            x: a.x * b.x,
            y: a.y * b.y,
            z: a.z * b.z,
        }
    }

    pub fn slerp(a: Self, b: Self, t: f32) -> Self {
        if t < 0.0 {
            a
        } else if t > 1.0 {
            b
        } else {
            Self::slerp_unclamped(a, b, t)
        }
    }

    pub fn slerp_unclamped(a: Self, b: Self, t: f32) -> Self {
        if !a.is_finite() || !b.is_finite() || !t.is_finite() {
            return Self::zero();
        }
        let mag_a = Self::magnitude(a);
        let mag_b = Self::magnitude(b);
        if !mag_a.is_finite() || !mag_b.is_finite() {
            return Self::zero();
        }
        if mag_a <= f32::MIN_POSITIVE || mag_b <= f32::MIN_POSITIVE {
            return Self::lerp_unclamped(a, b, t);
        }
        let a_norm = a / mag_a;
        let b_norm = b / mag_b;
        let dot = Self::dot(a_norm, b_norm).clamp(-1.0, 1.0);
        let theta = dot.acos() * t;
        let mut relative_vec = b_norm - a_norm * dot;
        if Self::sqr_magnitude(relative_vec) <= f32::EPSILON {
            relative_vec = Self::orthogonal(a_norm);
        }
        relative_vec = Self::normalized(relative_vec);
        let new_vec = a_norm * theta.cos() + relative_vec * theta.sin();
        let result = new_vec * (mag_a + (mag_b - mag_a) * t);
        if result.is_finite() {
            result
        } else {
            Self::zero()
        }
    }

    pub fn sqr_magnitude(v: Self) -> f32 {
        v.x * v.x + v.y * v.y + v.z * v.z
    }

    pub fn to_spherical(vector: Self) -> (f32, f32, f32) {
        if !vector.is_finite() {
            return (0.0, 0.0, 0.0);
        }
        let rad = Self::magnitude(vector);
        if !rad.is_finite() || rad <= f32::MIN_POSITIVE {
            return (0.0, 0.0, 0.0);
        }
        let v = (vector.z / rad).clamp(-1.0, 1.0);
        let theta = v.acos();
        let phi = vector.y.atan2(vector.x);
        (rad, theta, phi)
    }

    pub(crate) fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }
}

impl Add<f32> for Vector3 {
    type Output = Self;
    fn add(self, rhs: f32) -> Self {
        Self {
            x: self.x + rhs,
            y: self.y + rhs,
            z: self.z + rhs,
        }
    }
}

impl Sub<f32> for Vector3 {
    type Output = Self;
    fn sub(self, rhs: f32) -> Self {
        Self {
            x: self.x - rhs,
            y: self.y - rhs,
            z: self.z - rhs,
        }
    }
}

impl Mul<f32> for Vector3 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
        }
    }
}

impl Div<f32> for Vector3 {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
        }
    }
}

impl Add for Vector3 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }
}

impl Sub for Vector3 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl Neg for Vector3 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}

impl AddAssign<f32> for Vector3 {
    fn add_assign(&mut self, rhs: f32) {
        self.x += rhs;
        self.y += rhs;
        self.z += rhs;
    }
}

impl SubAssign<f32> for Vector3 {
    fn sub_assign(&mut self, rhs: f32) {
        self.x -= rhs;
        self.y -= rhs;
        self.z -= rhs;
    }
}

impl MulAssign<f32> for Vector3 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl DivAssign<f32> for Vector3 {
    fn div_assign(&mut self, rhs: f32) {
        self.x /= rhs;
        self.y /= rhs;
        self.z /= rhs;
    }
}

impl AddAssign for Vector3 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl SubAssign for Vector3 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Default for Vector3 {
    fn default() -> Self {
        Self::zero()
    }
}

impl std::fmt::Display for Vector3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_and_non_finite_inputs_do_not_produce_non_finite_vector_results() {
        assert_eq!(Vector3::angle(Vector3::zero(), Vector3::right()), 0.0);
        assert_eq!(
            Vector3::project(Vector3::one(), Vector3::zero()),
            Vector3::zero()
        );
        assert_eq!(Vector3::to_spherical(Vector3::zero()), (0.0, 0.0, 0.0));
        assert_eq!(
            Vector3::normalized(Vector3::new(f32::NAN, 0.0, 0.0)),
            Vector3::zero()
        );
    }

    #[test]
    fn rotate_towards_uses_a_deterministic_axis_for_antiparallel_vectors() {
        let rotated = Vector3::rotate_towards(
            Vector3::right(),
            Vector3::left(),
            std::f32::consts::FRAC_PI_2,
            0.0,
        );
        assert!(rotated.x.abs() < 0.0001);
        assert!(rotated.y.abs() < 0.0001);
        assert!((rotated.z - 1.0).abs() < 0.0001);
    }

    #[test]
    fn spherical_interpolation_of_antiparallel_vectors_stays_finite() {
        let midpoint = Vector3::slerp_unclamped(Vector3::right(), Vector3::left(), 0.5);
        assert!(midpoint.is_finite());
        assert!((Vector3::magnitude(midpoint) - 1.0).abs() < 0.0001);
    }
}
