#![allow(dead_code)]
use crate::includes::il2cpp_sdk::vector3::Vector3;
use std::ops::{Add, AddAssign, Div, Mul, MulAssign, Neg, Sub, SubAssign};

pub const DEG2RAD: f32 = std::f32::consts::PI / 180.0;
pub const RAD2DEG: f32 = 180.0 / std::f32::consts::PI;
const SMALL_FLOAT: f32 = 0.0000000001;

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quaternion {
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }

    pub fn from_vector(vector: Vector3, scalar: f32) -> Self {
        Self {
            x: vector.x,
            y: vector.y,
            z: vector.z,
            w: scalar,
        }
    }

    pub fn identity() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        }
    }

    pub fn up(q: Self) -> Vector3 {
        q * Vector3::up()
    }

    pub fn down(q: Self) -> Vector3 {
        q * Vector3::down()
    }

    pub fn left(q: Self) -> Vector3 {
        q * Vector3::left()
    }

    pub fn right(q: Self) -> Vector3 {
        q * Vector3::right()
    }

    pub fn forward(q: Self) -> Vector3 {
        q * Vector3::forward()
    }

    pub fn back(q: Self) -> Vector3 {
        q * Vector3::backward()
    }

    pub fn angle(a: Self, b: Self) -> f32 {
        let a = Self::normalized(a);
        let b = Self::normalized(b);
        Self::dot(a, b).abs().clamp(0.0, 1.0).acos() * 2.0
    }

    pub fn conjugate(rotation: Self) -> Self {
        Self {
            x: -rotation.x,
            y: -rotation.y,
            z: -rotation.z,
            w: rotation.w,
        }
    }

    pub fn dot(lhs: Self, rhs: Self) -> f32 {
        lhs.x * rhs.x + lhs.y * rhs.y + lhs.z * rhs.z + lhs.w * rhs.w
    }

    pub fn from_angle_axis(angle: f32, axis: Vector3) -> Self {
        if !angle.is_finite() || !axis.x.is_finite() || !axis.y.is_finite() || !axis.z.is_finite() {
            return Self::identity();
        }
        let m = Vector3::magnitude(axis);
        if !m.is_finite() || m <= f32::MIN_POSITIVE {
            return Self::identity();
        }
        let s = (angle / 2.0).sin() / m;
        Self::normalized(Self {
            x: axis.x * s,
            y: axis.y * s,
            z: axis.z * s,
            w: (angle / 2.0).cos(),
        })
    }

    pub fn from_euler(rotation: Vector3) -> Self {
        Self::from_euler_angles(rotation.x, rotation.y, rotation.z)
    }

    pub fn from_euler_angles(x: f32, y: f32, z: f32) -> Self {
        if !x.is_finite() || !y.is_finite() || !z.is_finite() {
            return Self::identity();
        }
        let x_rad = (x - 180.0) * DEG2RAD;
        let y_rad = (y - 180.0) * DEG2RAD;
        let z_rad = (z - 180.0) * DEG2RAD;

        let cx = (x_rad * 0.5).cos();
        let cy = (y_rad * 0.5).cos();
        let cz = (z_rad * 0.5).cos();
        let sx = (x_rad * 0.5).sin();
        let sy = (y_rad * 0.5).sin();
        let sz = (z_rad * 0.5).sin();

        Self {
            x: cx * sy * sz + cy * cz * sx,
            y: cx * cz * sy - cy * sx * sz,
            z: cx * cy * sz - cz * sx * sy,
            w: sx * sy * sz + cx * cy * cz,
        }
    }

    pub fn from_to_rotation(from_vector: Vector3, to_vector: Vector3) -> Self {
        let from = Vector3::normalized(from_vector);
        let to = Vector3::normalized(to_vector);
        if Vector3::sqr_magnitude(from) <= SMALL_FLOAT || Vector3::sqr_magnitude(to) <= SMALL_FLOAT
        {
            return Self::identity();
        }

        let dot = Vector3::dot(from, to).clamp(-1.0, 1.0);
        if dot <= -1.0 + 0.00001 {
            return Self::from_vector(Vector3::normalized(Vector3::orthogonal(from)), 0.0);
        }
        Self::normalized(Self::from_vector(Vector3::cross(from, to), 1.0 + dot))
    }

    pub fn inverse(rotation: Self) -> Self {
        let norm_squared = Self::dot(rotation, rotation);
        if !norm_squared.is_finite() || norm_squared <= f32::MIN_POSITIVE {
            Self::identity()
        } else {
            Self::conjugate(rotation) / norm_squared
        }
    }

    pub fn lerp(a: Self, b: Self, t: f32) -> Self {
        if t < 0.0 {
            Self::normalized(a)
        } else if t > 1.0 {
            Self::normalized(b)
        } else {
            Self::lerp_unclamped(a, b, t)
        }
    }

    pub fn lerp_unclamped(a: Self, b: Self, t: f32) -> Self {
        if !t.is_finite() {
            return Self::normalized(a);
        }
        let a = Self::normalized(a);
        let mut b = Self::normalized(b);
        let dot = Self::dot(a, b);
        if dot < 0.0 {
            b = -b;
        }
        let quaternion = if dot.abs() >= 0.9995 {
            a * (1.0 - t) + b * t
        } else {
            let angle = dot.abs().clamp(-1.0, 1.0).acos();
            let sin_angle = angle.sin();
            if sin_angle.abs() <= f32::EPSILON {
                a
            } else {
                a * (((1.0 - t) * angle).sin() / sin_angle) + b * ((t * angle).sin() / sin_angle)
            }
        };
        Self::normalized(quaternion)
    }

    pub fn look_rotation_single(forward: Vector3) -> Self {
        Self::look_rotation(forward, Vector3::new(0.0, 1.0, 0.0))
    }

    pub fn look_rotation(forward: Vector3, upwards: Vector3) -> Self {
        if !forward.x.is_finite()
            || !forward.y.is_finite()
            || !forward.z.is_finite()
            || !upwards.x.is_finite()
            || !upwards.y.is_finite()
            || !upwards.z.is_finite()
        {
            return Self::identity();
        }
        let forward_norm = Vector3::normalized(forward);
        let upwards_norm = Vector3::normalized(upwards);

        if Vector3::sqr_magnitude(forward_norm) < SMALL_FLOAT
            || Vector3::sqr_magnitude(upwards_norm) < SMALL_FLOAT
        {
            return Self::identity();
        }

        if (1.0 - Vector3::dot(forward_norm, upwards_norm).abs()) < SMALL_FLOAT {
            return Self::from_to_rotation(Vector3::forward(), forward_norm);
        }

        let right = Vector3::normalized(Vector3::cross(upwards_norm, forward_norm));
        if Vector3::sqr_magnitude(right) < SMALL_FLOAT {
            return Self::identity();
        }
        let upwards_final = Vector3::cross(forward_norm, right);

        let mut quaternion = Self::identity();
        let radicand = right.x + upwards_final.y + forward_norm.z;

        if radicand > 0.0 {
            quaternion.w = (1.0 + radicand).sqrt() * 0.5;
            let denominator = 4.0 * quaternion.w;
            if denominator <= f32::MIN_POSITIVE {
                return Self::identity();
            }
            let recip = 1.0 / denominator;
            quaternion.x = (upwards_final.z - forward_norm.y) * recip;
            quaternion.y = (forward_norm.x - right.z) * recip;
            quaternion.z = (right.y - upwards_final.x) * recip;
        } else if right.x >= upwards_final.y && right.x >= forward_norm.z {
            let component_squared = 1.0 + right.x - upwards_final.y - forward_norm.z;
            if !component_squared.is_finite() || component_squared <= f32::MIN_POSITIVE {
                return Self::identity();
            }
            quaternion.x = component_squared.sqrt() * 0.5;
            let denominator = 4.0 * quaternion.x;
            if denominator <= f32::MIN_POSITIVE {
                return Self::identity();
            }
            let recip = 1.0 / denominator;
            quaternion.w = (upwards_final.z - forward_norm.y) * recip;
            quaternion.z = (forward_norm.x + right.z) * recip;
            quaternion.y = (right.y + upwards_final.x) * recip;
        } else if upwards_final.y > forward_norm.z {
            let component_squared = 1.0 - right.x + upwards_final.y - forward_norm.z;
            if !component_squared.is_finite() || component_squared <= f32::MIN_POSITIVE {
                return Self::identity();
            }
            quaternion.y = component_squared.sqrt() * 0.5;
            let denominator = 4.0 * quaternion.y;
            if denominator <= f32::MIN_POSITIVE {
                return Self::identity();
            }
            let recip = 1.0 / denominator;
            quaternion.z = (upwards_final.z + forward_norm.y) * recip;
            quaternion.w = (forward_norm.x - right.z) * recip;
            quaternion.x = (right.y + upwards_final.x) * recip;
        } else {
            let component_squared = 1.0 - right.x - upwards_final.y + forward_norm.z;
            if !component_squared.is_finite() || component_squared <= f32::MIN_POSITIVE {
                return Self::identity();
            }
            quaternion.z = component_squared.sqrt() * 0.5;
            let denominator = 4.0 * quaternion.z;
            if denominator <= f32::MIN_POSITIVE {
                return Self::identity();
            }
            let recip = 1.0 / denominator;
            quaternion.y = (upwards_final.z + forward_norm.y) * recip;
            quaternion.x = (forward_norm.x + right.z) * recip;
            quaternion.w = (right.y - upwards_final.x) * recip;
        }

        Self::normalized(quaternion)
    }

    pub fn norm(rotation: Self) -> f32 {
        (rotation.x * rotation.x
            + rotation.y * rotation.y
            + rotation.z * rotation.z
            + rotation.w * rotation.w)
            .sqrt()
    }

    pub fn normalized(rotation: Self) -> Self {
        let norm = Self::norm(rotation);
        if !norm.is_finite() || norm <= f32::MIN_POSITIVE {
            Self::identity()
        } else {
            rotation / norm
        }
    }

    pub fn rotate_towards(from: Self, to: Self, max_radians_delta: f32) -> Self {
        if !max_radians_delta.is_finite() {
            return Self::normalized(from);
        }
        let from = Self::normalized(from);
        let to = Self::normalized(to);
        let angle = Self::angle(from, to);
        if angle == 0.0 {
            return to;
        }
        let t = (max_radians_delta.max(0.0) / angle).min(1.0);
        Self::slerp_unclamped(from, to, t)
    }

    pub fn slerp(a: Self, b: Self, t: f32) -> Self {
        if t < 0.0 {
            Self::normalized(a)
        } else if t > 1.0 {
            Self::normalized(b)
        } else {
            Self::slerp_unclamped(a, b, t)
        }
    }

    pub fn slerp_unclamped(a: Self, b: Self, t: f32) -> Self {
        if !t.is_finite() {
            return Self::normalized(a);
        }
        let a = Self::normalized(a);
        let mut b = Self::normalized(b);
        let mut dot = Self::dot(a, b);
        if dot < 0.0 {
            b = -b;
            dot = -dot;
        }
        let quaternion = if dot > 0.9995 {
            a * (1.0 - t) + b * t
        } else {
            let angle = dot.clamp(-1.0, 1.0).acos();
            let sin_angle = angle.sin();
            if sin_angle.abs() <= f32::EPSILON {
                a
            } else {
                a * (((1.0 - t) * angle).sin() / sin_angle) + b * ((t * angle).sin() / sin_angle)
            }
        };
        Self::normalized(quaternion)
    }

    pub fn to_angle_axis(rotation: Self) -> (f32, Vector3) {
        let rotation_norm = Self::normalized(rotation);
        let angle = 2.0 * rotation_norm.w.clamp(-1.0, 1.0).acos();
        let s = (1.0 - rotation_norm.w * rotation_norm.w).max(0.0).sqrt();

        let axis = if s < 0.00001 {
            Vector3::new(1.0, 0.0, 0.0)
        } else {
            Vector3::new(
                rotation_norm.x / s,
                rotation_norm.y / s,
                rotation_norm.z / s,
            )
        };

        (angle, axis)
    }

    pub fn to_euler(rotation: Self) -> Vector3 {
        let rotation = Self::normalized(rotation);
        let sqw = rotation.w * rotation.w;
        let sqx = rotation.x * rotation.x;
        let sqy = rotation.y * rotation.y;
        let sqz = rotation.z * rotation.z;
        let unit = sqx + sqy + sqz + sqw;
        let test = rotation.x * rotation.w - rotation.y * rotation.z;

        if test > 0.4995 * unit {
            return Vector3::new(
                std::f32::consts::FRAC_PI_2,
                2.0 * rotation.y.atan2(rotation.x),
                0.0,
            );
        }

        if test < -0.4995 * unit {
            return Vector3::new(
                -std::f32::consts::FRAC_PI_2,
                -2.0 * rotation.y.atan2(rotation.x),
                0.0,
            );
        }

        let v = Vector3::new(
            (2.0 * (rotation.w * rotation.x - rotation.y * rotation.z))
                .clamp(-1.0, 1.0)
                .asin(),
            (2.0 * rotation.w * rotation.y + 2.0 * rotation.z * rotation.x)
                .atan2(1.0 - 2.0 * (rotation.x * rotation.x + rotation.y * rotation.y)),
            (2.0 * rotation.w * rotation.z + 2.0 * rotation.x * rotation.y)
                .atan2(1.0 - 2.0 * (rotation.z * rotation.z + rotation.x * rotation.x)),
        );

        (v * RAD2DEG) + Vector3::new(180.0, 180.0, 180.0)
    }
}

impl Add<f32> for Quaternion {
    type Output = Self;
    fn add(self, rhs: f32) -> Self {
        Self {
            x: self.x + rhs,
            y: self.y + rhs,
            z: self.z + rhs,
            w: self.w + rhs,
        }
    }
}

impl Sub<f32> for Quaternion {
    type Output = Self;
    fn sub(self, rhs: f32) -> Self {
        Self {
            x: self.x - rhs,
            y: self.y - rhs,
            z: self.z - rhs,
            w: self.w - rhs,
        }
    }
}

impl Mul<f32> for Quaternion {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
            z: self.z * rhs,
            w: self.w * rhs,
        }
    }
}

impl Div<f32> for Quaternion {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
            z: self.z / rhs,
            w: self.w / rhs,
        }
    }
}

impl Add for Quaternion {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
            w: self.w + rhs.w,
        }
    }
}

impl Sub for Quaternion {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
            w: self.w - rhs.w,
        }
    }
}

impl Mul for Quaternion {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.x * rhs.w + self.w * rhs.x + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }
}

impl Mul<Vector3> for Quaternion {
    type Output = Vector3;
    fn mul(self, rhs: Vector3) -> Vector3 {
        let rotation = Self::normalized(self);
        let u = Vector3::new(rotation.x, rotation.y, rotation.z);
        let s = rotation.w;
        u * (Vector3::dot(u, rhs) * 2.0)
            + rhs * (s * s - Vector3::dot(u, u))
            + Vector3::cross(u, rhs) * (2.0 * s)
    }
}

impl Neg for Quaternion {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}

impl AddAssign<f32> for Quaternion {
    fn add_assign(&mut self, rhs: f32) {
        self.x += rhs;
        self.y += rhs;
        self.z += rhs;
        self.w += rhs;
    }
}

impl SubAssign<f32> for Quaternion {
    fn sub_assign(&mut self, rhs: f32) {
        self.x -= rhs;
        self.y -= rhs;
        self.z -= rhs;
        self.w -= rhs;
    }
}

impl MulAssign<f32> for Quaternion {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
        self.w *= rhs;
    }
}

impl AddAssign for Quaternion {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
        self.w += rhs.w;
    }
}

impl SubAssign for Quaternion {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
        self.w -= rhs.w;
    }
}

impl MulAssign for Quaternion {
    fn mul_assign(&mut self, rhs: Self) {
        let w = self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z;
        let x = self.x * rhs.w + self.w * rhs.x + self.y * rhs.z - self.z * rhs.y;
        let y = self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x;
        let z = self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w;
        self.w = w;
        self.x = x;
        self.y = y;
        self.z = z;
    }
}

impl Default for Quaternion {
    fn default() -> Self {
        Self::identity()
    }
}

impl std::fmt::Display for Quaternion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {}, {}, {})", self.x, self.y, self.z, self.w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_and_invalid_inputs_fall_back_to_identity() {
        let zero = Quaternion::new(0.0, 0.0, 0.0, 0.0);
        assert_eq!(Quaternion::normalized(zero), Quaternion::identity());
        assert_eq!(Quaternion::inverse(zero), Quaternion::identity());
        assert_eq!(
            Quaternion::from_angle_axis(1.0, Vector3::zero()),
            Quaternion::identity()
        );
        assert_eq!(
            Quaternion::from_to_rotation(Vector3::zero(), Vector3::forward()),
            Quaternion::identity()
        );
        assert_eq!(
            Quaternion::look_rotation(Vector3::new(f32::NAN, 0.0, 1.0), Vector3::up()),
            Quaternion::identity()
        );
    }

    #[test]
    fn antiparallel_rotation_and_slerp_remain_normalized() {
        let rotation = Quaternion::from_to_rotation(Vector3::forward(), Vector3::backward());
        assert!((Quaternion::norm(rotation) - 1.0).abs() < 0.0001);

        let midpoint = Quaternion::slerp_unclamped(
            Quaternion::identity(),
            Quaternion::from_angle_axis(std::f32::consts::PI, Vector3::up()),
            0.5,
        );
        assert!((Quaternion::norm(midpoint) - 1.0).abs() < 0.0001);
        assert!(Quaternion::angle(Quaternion::identity(), midpoint).is_finite());
    }

    #[test]
    fn rotation_towards_clamps_negative_steps_to_no_motion() {
        let target = Quaternion::from_angle_axis(1.0, Vector3::up());
        let result = Quaternion::rotate_towards(Quaternion::identity(), target, -1.0);
        assert!(Quaternion::angle(result, Quaternion::identity()) < 0.0001);
    }
}
