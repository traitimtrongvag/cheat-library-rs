#![allow(dead_code)]
use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VInt3 {
    pub x: i32,
    pub y: i32,
    pub z: i32,
}

impl VInt3 {
    pub fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }

    pub fn zero() -> Self {
        Self { x: 0, y: 0, z: 0 }
    }

    pub fn one() -> Self {
        Self { x: 1, y: 1, z: 1 }
    }

    pub fn right() -> Self {
        Self { x: 1, y: 0, z: 0 }
    }

    pub fn left() -> Self {
        Self { x: -1, y: 0, z: 0 }
    }

    pub fn up() -> Self {
        Self { x: 0, y: 1, z: 0 }
    }

    pub fn down() -> Self {
        Self { x: 0, y: -1, z: 0 }
    }

    pub fn forward() -> Self {
        Self { x: 0, y: 0, z: 1 }
    }

    pub fn backward() -> Self {
        Self { x: 0, y: 0, z: -1 }
    }

    pub fn angle(a: Self, b: Self) -> f32 {
        let a = Self::as_f64(a);
        let b = Self::as_f64(b);
        let mag_a = Self::length_f64(a);
        let mag_b = Self::length_f64(b);
        let denominator = mag_a * mag_b;
        if denominator == 0.0 || !denominator.is_finite() {
            return 0.0;
        }
        let cosine = ((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / denominator).clamp(-1.0, 1.0);
        cosine.acos() as f32
    }

    pub fn clamp_magnitude(vector: Self, max_length: i32) -> Self {
        let maximum = max_length.max(0) as f64;
        let values = Self::as_f64(vector);
        let length = Self::length_f64(values);
        if length == 0.0 || !length.is_finite() {
            return Self::zero();
        }
        if length > maximum {
            Self::from_f64(values.map(|component| component * (maximum / length)))
        } else {
            vector
        }
    }

    pub fn component(a: Self, b: Self) -> i32 {
        let a = Self::as_f64(a);
        let b = Self::as_f64(b);
        let magnitude = Self::length_f64(b);
        if magnitude == 0.0 {
            0
        } else {
            Self::to_i32((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / magnitude)
        }
    }

    pub fn cross(lhs: Self, rhs: Self) -> Self {
        Self {
            x: Self::saturate_i128(lhs.y as i128 * rhs.z as i128 - lhs.z as i128 * rhs.y as i128),
            y: Self::saturate_i128(lhs.z as i128 * rhs.x as i128 - lhs.x as i128 * rhs.z as i128),
            z: Self::saturate_i128(lhs.x as i128 * rhs.y as i128 - lhs.y as i128 * rhs.x as i128),
        }
    }

    pub fn distance(a: Self, b: Self) -> i32 {
        Self::magnitude(a - b)
    }

    pub fn dot(lhs: Self, rhs: Self) -> i32 {
        Self::saturate_i128(
            lhs.x as i128 * rhs.x as i128
                + lhs.y as i128 * rhs.y as i128
                + lhs.z as i128 * rhs.z as i128,
        )
    }

    pub fn from_spherical(rad: i32, theta: f32, phi: f32) -> Self {
        if !theta.is_finite() || !phi.is_finite() {
            return Self::zero();
        }
        Self {
            x: (rad as f32 * theta.sin() * phi.cos()) as i32,
            y: (rad as f32 * theta.sin() * phi.sin()) as i32,
            z: (rad as f32 * theta.cos()) as i32,
        }
    }

    pub fn lerp(a: Self, b: Self, t: i32) -> Self {
        if t < 0 {
            a
        } else if t > 1 {
            b
        } else {
            Self::lerp_unclamped(a, b, t)
        }
    }

    pub fn lerp_unclamped(a: Self, b: Self, t: i32) -> Self {
        let a = Self::as_f64(a);
        let b = Self::as_f64(b);
        let t = t as f64;
        Self::from_f64([
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
        ])
    }

    pub fn magnitude(v: Self) -> i32 {
        Self::to_i32(Self::length_f64(Self::as_f64(v)))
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

    pub fn move_towards(current: Self, target: Self, max_distance_delta: i32) -> Self {
        let current_f = Self::as_f64(current);
        let target_f = Self::as_f64(target);
        let delta = [
            target_f[0] - current_f[0],
            target_f[1] - current_f[1],
            target_f[2] - current_f[2],
        ];
        let distance = Self::length_f64(delta);
        let max_delta = max_distance_delta.max(0) as f64;
        if distance == 0.0 || distance <= max_delta {
            target
        } else {
            let scale = max_delta / distance;
            Self::from_f64([
                current_f[0] + delta[0] * scale,
                current_f[1] + delta[1] * scale,
                current_f[2] + delta[2] * scale,
            ])
        }
    }

    pub fn normalized(v: Self) -> Self {
        let values = Self::as_f64(v);
        let mag = Self::length_f64(values);
        if mag == 0.0 || !mag.is_finite() {
            Self::zero()
        } else {
            Self::from_f64_round(values.map(|component| component / mag))
        }
    }

    pub fn orthogonal(v: Self) -> Self {
        if (v.z as i64).abs() < (v.x as i64).abs() {
            Self::new(v.y, v.x.saturating_neg(), 0)
        } else {
            Self::new(0, v.z.saturating_neg(), v.y)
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
        let a = Self::as_f64(a);
        let b = Self::as_f64(b);
        let magnitude_squared = b[0] * b[0] + b[1] * b[1] + b[2] * b[2];
        if magnitude_squared == 0.0 {
            return Self::zero();
        }
        let scale = (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / magnitude_squared;
        Self::from_f64(b.map(|component| component * scale))
    }

    pub fn project_on_plane(vector: Self, plane_normal: Self) -> Self {
        Self::reject(vector, plane_normal)
    }

    pub fn reflect(vector: Self, plane_normal: Self) -> Self {
        vector - Self::project(vector, plane_normal) * 2
    }

    pub fn reject(a: Self, b: Self) -> Self {
        a - Self::project(a, b)
    }

    pub fn rotate_towards(
        current: Self,
        target: Self,
        max_radians_delta: f32,
        max_magnitude_delta: i32,
    ) -> Self {
        let current_f = Self::as_f64(current);
        let target_f = Self::as_f64(target);
        let current_mag = Self::length_f64(current_f);
        let target_mag = Self::length_f64(target_f);
        let magnitude_step = max_magnitude_delta.max(0) as f64;
        let new_magnitude = if target_mag > current_mag {
            (current_mag + magnitude_step).min(target_mag)
        } else {
            (current_mag - magnitude_step).max(target_mag)
        };

        if target_mag == 0.0 {
            if current_mag == 0.0 {
                return Self::zero();
            }
            let scale = new_magnitude / current_mag;
            return Self::from_f64_round(current_f.map(|component| component * scale));
        }
        if current_mag == 0.0 {
            let scale = new_magnitude / target_mag;
            return Self::from_f64_round(target_f.map(|component| component * scale));
        }

        let from = current_f.map(|component| component / current_mag);
        let to = target_f.map(|component| component / target_mag);
        let cross = Self::cross_f64(from, to);
        let cross_mag = Self::length_f64(cross);
        let dot = (from[0] * to[0] + from[1] * to[1] + from[2] * to[2]).clamp(-1.0, 1.0);
        let angle = cross_mag.atan2(dot);
        let delta = if max_radians_delta.is_finite() {
            (max_radians_delta as f64)
                .max(0.0)
                .min(std::f64::consts::PI)
        } else {
            0.0
        };
        let rotated = if angle <= delta {
            to
        } else {
            let axis = if cross_mag <= f64::EPSILON {
                let orthogonal = Self::as_f64(Self::orthogonal(current));
                let length = Self::length_f64(orthogonal);
                orthogonal.map(|component| component / length)
            } else {
                cross.map(|component| component / cross_mag)
            };
            let axis_cross_from = Self::cross_f64(axis, from);
            let rotation = delta.min(angle);
            [
                from[0] * rotation.cos() + axis_cross_from[0] * rotation.sin(),
                from[1] * rotation.cos() + axis_cross_from[1] * rotation.sin(),
                from[2] * rotation.cos() + axis_cross_from[2] * rotation.sin(),
            ]
        };
        Self::from_f64_round(rotated.map(|component| component * new_magnitude))
    }

    pub fn scale(a: Self, b: Self) -> Self {
        Self {
            x: a.x * b.x,
            y: a.y * b.y,
            z: a.z * b.z,
        }
    }

    pub fn slerp(a: Self, b: Self, t: i32) -> Self {
        if t < 0 {
            a
        } else if t > 1 {
            b
        } else {
            Self::slerp_unclamped(a, b, t)
        }
    }

    pub fn slerp_unclamped(a: Self, b: Self, t: i32) -> Self {
        let a_f = Self::as_f64(a);
        let b_f = Self::as_f64(b);
        let mag_a = Self::length_f64(a_f);
        let mag_b = Self::length_f64(b_f);
        if mag_a == 0.0 || mag_b == 0.0 {
            return Self::lerp_unclamped(a, b, t);
        }
        let from = a_f.map(|component| component / mag_a);
        let to = b_f.map(|component| component / mag_b);
        let dot = (from[0] * to[0] + from[1] * to[1] + from[2] * to[2]).clamp(-1.0, 1.0);
        let theta = dot.acos() * t as f64;
        let mut relative = [
            to[0] - from[0] * dot,
            to[1] - from[1] * dot,
            to[2] - from[2] * dot,
        ];
        let mut relative_mag = Self::length_f64(relative);
        if relative_mag <= f64::EPSILON {
            relative = Self::as_f64(Self::orthogonal(a));
            relative_mag = Self::length_f64(relative);
        }
        relative = relative.map(|component| component / relative_mag);
        let magnitude = mag_a + (mag_b - mag_a) * t as f64;
        Self::from_f64_round([
            (from[0] * theta.cos() + relative[0] * theta.sin()) * magnitude,
            (from[1] * theta.cos() + relative[1] * theta.sin()) * magnitude,
            (from[2] * theta.cos() + relative[2] * theta.sin()) * magnitude,
        ])
    }

    pub fn sqr_magnitude(v: Self) -> i32 {
        Self::saturate_i128(
            v.x as i128 * v.x as i128 + v.y as i128 * v.y as i128 + v.z as i128 * v.z as i128,
        )
    }

    pub fn to_spherical(vector: Self) -> (i32, f32, f32) {
        let rad = Self::magnitude(vector);
        if rad == 0 {
            return (0, 0.0, 0.0);
        }
        let v = ((vector.z as f64) / Self::length_f64(Self::as_f64(vector))).clamp(-1.0, 1.0);
        let theta = v.acos();
        let phi = (vector.y as f32).atan2(vector.x as f32);
        (rad, theta as f32, phi)
    }

    pub fn checked_div(self, rhs: i32) -> Option<Self> {
        if rhs == 0 {
            return None;
        }
        Some(Self {
            x: self.x.checked_div(rhs)?,
            y: self.y.checked_div(rhs)?,
            z: self.z.checked_div(rhs)?,
        })
    }

    fn as_f64(value: Self) -> [f64; 3] {
        [value.x as f64, value.y as f64, value.z as f64]
    }

    fn length_f64(value: [f64; 3]) -> f64 {
        (value[0] * value[0] + value[1] * value[1] + value[2] * value[2]).sqrt()
    }

    fn cross_f64(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    fn to_i32(value: f64) -> i32 {
        if value.is_nan() {
            0
        } else if value >= i32::MAX as f64 {
            i32::MAX
        } else if value <= i32::MIN as f64 {
            i32::MIN
        } else {
            value as i32
        }
    }

    fn from_f64(value: [f64; 3]) -> Self {
        Self::new(
            Self::to_i32(value[0]),
            Self::to_i32(value[1]),
            Self::to_i32(value[2]),
        )
    }

    fn from_f64_round(value: [f64; 3]) -> Self {
        Self::new(
            Self::to_i32(value[0].round()),
            Self::to_i32(value[1].round()),
            Self::to_i32(value[2].round()),
        )
    }

    fn saturate_i128(value: i128) -> i32 {
        value.clamp(i32::MIN as i128, i32::MAX as i128) as i32
    }
}

impl Add<i32> for VInt3 {
    type Output = Self;
    fn add(self, rhs: i32) -> Self {
        Self {
            x: self.x.saturating_add(rhs),
            y: self.y.saturating_add(rhs),
            z: self.z.saturating_add(rhs),
        }
    }
}

impl Sub<i32> for VInt3 {
    type Output = Self;
    fn sub(self, rhs: i32) -> Self {
        Self {
            x: self.x.saturating_sub(rhs),
            y: self.y.saturating_sub(rhs),
            z: self.z.saturating_sub(rhs),
        }
    }
}

impl Mul<i32> for VInt3 {
    type Output = Self;
    fn mul(self, rhs: i32) -> Self {
        Self {
            x: self.x.saturating_mul(rhs),
            y: self.y.saturating_mul(rhs),
            z: self.z.saturating_mul(rhs),
        }
    }
}

impl Add for VInt3 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x.saturating_add(rhs.x),
            y: self.y.saturating_add(rhs.y),
            z: self.z.saturating_add(rhs.z),
        }
    }
}

impl Sub for VInt3 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x.saturating_sub(rhs.x),
            y: self.y.saturating_sub(rhs.y),
            z: self.z.saturating_sub(rhs.z),
        }
    }
}

impl Neg for VInt3 {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            x: self.x.saturating_neg(),
            y: self.y.saturating_neg(),
            z: self.z.saturating_neg(),
        }
    }
}

impl AddAssign<i32> for VInt3 {
    fn add_assign(&mut self, rhs: i32) {
        self.x = self.x.saturating_add(rhs);
        self.y = self.y.saturating_add(rhs);
        self.z = self.z.saturating_add(rhs);
    }
}

impl SubAssign<i32> for VInt3 {
    fn sub_assign(&mut self, rhs: i32) {
        self.x = self.x.saturating_sub(rhs);
        self.y = self.y.saturating_sub(rhs);
        self.z = self.z.saturating_sub(rhs);
    }
}

impl MulAssign<i32> for VInt3 {
    fn mul_assign(&mut self, rhs: i32) {
        self.x = self.x.saturating_mul(rhs);
        self.y = self.y.saturating_mul(rhs);
        self.z = self.z.saturating_mul(rhs);
    }
}

impl AddAssign for VInt3 {
    fn add_assign(&mut self, rhs: Self) {
        self.x = self.x.saturating_add(rhs.x);
        self.y = self.y.saturating_add(rhs.y);
        self.z = self.z.saturating_add(rhs.z);
    }
}

impl SubAssign for VInt3 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x = self.x.saturating_sub(rhs.x);
        self.y = self.y.saturating_sub(rhs.y);
        self.z = self.z.saturating_sub(rhs.z);
    }
}

impl Default for VInt3 {
    fn default() -> Self {
        Self::zero()
    }
}

impl std::fmt::Display for VInt3 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_towards_applies_angle_and_magnitude_limits() {
        let halfway = VInt3::rotate_towards(
            VInt3::new(10, 0, 0),
            VInt3::new(0, 10, 0),
            std::f32::consts::FRAC_PI_4,
            0,
        );
        assert_eq!(halfway, VInt3::new(7, 7, 0));

        let reached_target = VInt3::rotate_towards(
            VInt3::new(10, 0, 0),
            VInt3::new(0, 5, 0),
            std::f32::consts::FRAC_PI_2,
            5,
        );
        assert_eq!(reached_target, VInt3::new(0, 5, 0));

        let finite_antiparallel = VInt3::rotate_towards(
            VInt3::right() * 10,
            VInt3::left() * 10,
            std::f32::consts::FRAC_PI_2,
            0,
        );
        assert_eq!(finite_antiparallel, VInt3::new(0, 0, 10));
    }

    #[test]
    fn integer_overflow_saturates_and_division_reports_failure() {
        assert_eq!(
            VInt3::new(i32::MAX, i32::MIN, 2) + VInt3::one(),
            VInt3::new(i32::MAX, i32::MIN + 1, 3)
        );
        assert_eq!(VInt3::new(i32::MAX, 0, 0) * 2, VInt3::new(i32::MAX, 0, 0));
        assert_eq!(VInt3::new(i32::MIN, 1, 1).checked_div(-1), None);
        assert_eq!(VInt3::one().checked_div(0), None);
        assert_eq!(VInt3::magnitude(VInt3::new(i32::MAX, 0, 0)), i32::MAX);
    }

    #[test]
    fn zero_direction_operations_are_finite() {
        assert_eq!(VInt3::angle(VInt3::zero(), VInt3::right()), 0.0);
        assert_eq!(VInt3::project(VInt3::one(), VInt3::zero()), VInt3::zero());
        assert_eq!(VInt3::to_spherical(VInt3::zero()), (0, 0.0, 0.0));
        assert_eq!(VInt3::normalized(VInt3::new(3, 4, 0)), VInt3::new(1, 1, 0));
    }
}
