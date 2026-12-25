#![allow(dead_code)]
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    pub fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0, 0.0)
    }

    pub fn contains(&self, point_x: f32, point_y: f32) -> bool {
        if !self.is_valid() || !point_x.is_finite() || !point_y.is_finite() {
            return false;
        }
        point_x >= self.x
            && point_x <= self.x + self.width
            && point_y >= self.y
            && point_y <= self.y + self.height
    }

    pub fn overlaps(&self, other: &Rect) -> bool {
        if !self.is_valid() || !other.is_valid() {
            return false;
        }
        self.x < other.x + other.width
            && self.x + self.width > other.x
            && self.y < other.y + other.height
            && self.y + self.height > other.y
    }

    fn is_valid(&self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width >= 0.0
            && self.height >= 0.0
            && (self.x + self.width).is_finite()
            && (self.y + self.height).is_finite()
    }
}

impl Default for Rect {
    fn default() -> Self {
        Self::zero()
    }
}

impl std::fmt::Display for Rect {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Rect(x: {}, y: {}, width: {}, height: {})",
            self.x, self.y, self.width, self.height
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_rectangles_and_points_do_not_report_hits() {
        let rect = Rect::new(0.0, 0.0, 2.0, 2.0);
        assert!(!rect.contains(f32::NAN, 1.0));
        assert!(!Rect::new(0.0, 0.0, -1.0, 2.0).contains(0.0, 1.0));
        assert!(!rect.overlaps(&Rect::new(f32::INFINITY, 0.0, 1.0, 1.0)));
    }
}
