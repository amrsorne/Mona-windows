#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

impl Point {
    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn inset(self, dx: f64, dy: f64) -> Rect {
        Rect {
            x: self.x + dx,
            y: self.y + dy,
            width: (self.width - 2.0 * dx).max(0.0),
            height: (self.height - 2.0 * dy).max(0.0),
        }
    }
    pub fn max_x(self) -> f64 {
        self.x + self.width
    }
    pub fn max_y(self) -> f64 {
        self.y + self.height
    }
}

pub fn bound(v: f64, a: f64, b: f64) -> f64 {
    v.max(a).min(b)
}

pub fn unit(v: f64) -> f64 {
    bound(v, 0.0, 1.0)
}

pub fn smooth(t: f64) -> f64 {
    let u = unit(t);
    u * u * (3.0 - 2.0 * u)
}

pub fn wrap_angle(a: f64) -> f64 {
    a.sin().atan2(a.cos())
}

pub fn distance(p: Point, q: Point) -> f64 {
    (q.x - p.x).hypot(q.y - p.y)
}

/// Points per second, matching Motion.maxSpeed in the macOS source.
pub fn max_speed(size: f64) -> f64 {
    bound(600.0 * (size.max(1.0) / 78.0).sqrt(), 360.0, 1050.0)
}

pub fn max_acceleration(size: f64) -> f64 {
    max_speed(size) * 5.0
}