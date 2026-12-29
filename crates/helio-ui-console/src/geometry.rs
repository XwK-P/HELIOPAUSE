//! Places on a panel, in pixels from its upper left corner. Down is where y grows.

/// A point, or how far it is from one to another.
pub type Point = [f64; 2];

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn right(self) -> f64 {
        self.left + self.width
    }

    pub fn bottom(self) -> f64 {
        self.top + self.height
    }

    pub fn holds(self, [x, y]: Point) -> bool {
        x >= self.left && x < self.right() && y >= self.top && y < self.bottom()
    }

    pub fn overlaps(self, other: Rect) -> bool {
        self.left < other.right() && other.left < self.right() && self.top < other.bottom() && other.top < self.bottom()
    }

    /// How far a point is from it. Nothing for a point on it.
    pub fn away(self, [x, y]: Point) -> f64 {
        let past = |low: f64, high: f64, at: f64| (low - at).max(at - high).max(0.0);
        past(self.left, self.right(), x).hypot(past(self.top, self.bottom(), y))
    }

    /// Larger by this much on every side.
    pub fn grown(self, by: f64) -> Rect {
        Rect { left: self.left - by, top: self.top - by, width: self.width + 2.0 * by, height: self.height + 2.0 * by }
    }

    pub fn moved(self, [x, y]: Point) -> Rect {
        Rect { left: self.left + x, top: self.top + y, ..self }
    }

    /// Its corners, once around and back to the first.
    pub fn outline(self) -> Vec<Point> {
        let (right, bottom) = (self.right(), self.bottom());
        vec![[self.left, self.top], [right, self.top], [right, bottom], [self.left, bottom], [self.left, self.top]]
    }
}

/// The point at this distance from another one, in a direction counted clockwise from the right.
pub fn toward([x, y]: Point, angle: f64, distance: f64) -> Point {
    [x + distance * angle.cos(), y + distance * angle.sin()]
}
