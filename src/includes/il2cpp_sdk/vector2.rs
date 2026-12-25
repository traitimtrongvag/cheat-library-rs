#![allow(dead_code)]
use std::ops::{Add, AddAssign, Div, DivAssign, Mul, MulAssign, Neg, Sub, SubAssign};

#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2 {
    pub x: f32,
    pub y: f32,
}

impl Vector2 {
    pub fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn zero() -> Self {
        Self { x: 0.0, y: 0.0 }
    }

    pub fn one() -> Self {
        Self { x: 1.0, y: 1.0 }
    }

    pub fn right() -> Self {
        Self { x: 1.0, y: 0.0 }
    }

    pub fn left() -> Self {
        Self { x: -1.0, y: 0.0 }
    }

    pub fn up() -> Self {
        Self { x: 0.0, y: 1.0 }
    }

    pub fn down() -> Self {
        Self { x: 0.0, y: -1.0 }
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

    pub fn distance(a: Self, b: Self) -> f32 {
        Self::magnitude(a - b)
    }

    pub fn dot(lhs: Self, rhs: Self) -> f32 {
        lhs.x * rhs.x + lhs.y * rhs.y
    }

    pub fn from_polar(rad: f32, theta: f32) -> Self {
        if !rad.is_finite() || !theta.is_finite() {
            return Self::zero();
        }
        Self {
            x: rad * theta.cos(),
            y: rad * theta.sin(),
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
        }
    }

    pub fn min(a: Self, b: Self) -> Self {
        Self {
            x: if a.x < b.x { a.x } else { b.x },
            y: if a.y < b.y { a.y } else { b.y },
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

    pub fn ortho_normalize(normal: &mut Self, tangent: &mut Self) {
        *normal = Self::normalized(*normal);
        *tangent = Self::reject(*tangent, *normal);
        *tangent = Self::normalized(*tangent);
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

        let mut axis = current.x * target.y - current.y * target.x;
        if !axis.is_finite() || axis == 0.0 {
            axis = 1.0;
        } else {
            axis = axis.signum();
        }

        let current_normalized = Self::normalized(current);
        let new_vector = current_normalized * delta.cos()
            + Self::new(-current_normalized.y, current_normalized.x) * delta.sin() * axis;
        new_vector * new_mag
    }

    pub fn scale(a: Self, b: Self) -> Self {
        Self {
            x: a.x * b.x,
            y: a.y * b.y,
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
        let mut relative = b_norm - a_norm * dot;
        if Self::sqr_magnitude(relative) <= f32::EPSILON {
            relative = Self::new(-a_norm.y, a_norm.x);
        } else {
            relative = Self::normalized(relative);
        }
        let relative_vec = relative;
        let new_vec = a_norm * theta.cos() + relative_vec * theta.sin();
        let result = new_vec * (mag_a + (mag_b - mag_a) * t);
        if result.is_finite() {
            result
        } else {
            Self::zero()
        }
    }

    pub fn sqr_magnitude(v: Self) -> f32 {
        v.x * v.x + v.y * v.y
    }

    pub fn to_polar(vector: Self) -> (f32, f32) {
        if !vector.is_finite() {
            return (0.0, 0.0);
        }
        let rad = Self::magnitude(vector);
        let theta = vector.y.atan2(vector.x);
        (rad, theta)
    }

    fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

impl Add<f32> for Vector2 {
    type Output = Self;
    fn add(self, rhs: f32) -> Self {
        Self {
            x: self.x + rhs,
            y: self.y + rhs,
        }
    }
}

impl Sub<f32> for Vector2 {
    type Output = Self;
    fn sub(self, rhs: f32) -> Self {
        Self {
            x: self.x - rhs,
            y: self.y - rhs,
        }
    }
}

impl Mul<f32> for Vector2 {
    type Output = Self;
    fn mul(self, rhs: f32) -> Self {
        Self {
            x: self.x * rhs,
            y: self.y * rhs,
        }
    }
}

impl Div<f32> for Vector2 {
    type Output = Self;
    fn div(self, rhs: f32) -> Self {
        Self {
            x: self.x / rhs,
            y: self.y / rhs,
        }
    }
}

impl Add for Vector2 {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}

impl Sub for Vector2 {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}

impl Mul for Vector2 {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        Self {
            x: self.x * rhs.x,
            y: self.y * rhs.y,
        }
    }
}

impl Neg for Vector2 {
    type Output = Self;
    fn neg(self) -> Self {
        self * -1.0
    }
}

impl AddAssign<f32> for Vector2 {
    fn add_assign(&mut self, rhs: f32) {
        self.x += rhs;
        self.y += rhs;
    }
}

impl SubAssign<f32> for Vector2 {
    fn sub_assign(&mut self, rhs: f32) {
        self.x -= rhs;
        self.y -= rhs;
    }
}

impl MulAssign<f32> for Vector2 {
    fn mul_assign(&mut self, rhs: f32) {
        self.x *= rhs;
        self.y *= rhs;
    }
}

impl DivAssign<f32> for Vector2 {
    fn div_assign(&mut self, rhs: f32) {
        self.x /= rhs;
        self.y /= rhs;
    }
}

impl AddAssign for Vector2 {
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
    }
}

impl SubAssign for Vector2 {
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
    }
}

impl Default for Vector2 {
    fn default() -> Self {
        Self::zero()
    }
}

impl std::fmt::Display for Vector2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.x, self.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn degenerate_vectors_return_finite_results() {
        assert_eq!(Vector2::angle(Vector2::zero(), Vector2::right()), 0.0);
        assert_eq!(
            Vector2::project(Vector2::one(), Vector2::zero()),
            Vector2::zero()
        );
        assert_eq!(
            Vector2::normalized(Vector2::new(f32::INFINITY, 0.0)),
            Vector2::zero()
        );

        let midpoint = Vector2::slerp_unclamped(Vector2::zero(), Vector2::right(), 0.5);
        assert!(midpoint.x.is_finite() && midpoint.y.is_finite());
        assert_eq!(midpoint, Vector2::new(0.5, 0.0));
    }

    #[test]
    fn rotate_towards_handles_antiparallel_and_zero_cross_products() {
        let rotated = Vector2::rotate_towards(
            Vector2::right(),
            Vector2::left(),
            std::f32::consts::FRAC_PI_2,
            0.0,
        );
        assert!(rotated.x.abs() < 0.0001);
        assert!((rotated.y - 1.0).abs() < 0.0001);
    }
}
