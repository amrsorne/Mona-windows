use super::geom::{unit, Point};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TouchZone {
    Forehead,
    Cheek,
    Chin,
    Ears,
    Back,
    Belly,
    Tail,
    Feet,
}

fn dot(a: Point, b: Point) -> f64 {
    a.x * b.x + a.y * b.y
}

fn len(p: Point) -> f64 {
    p.x.hypot(p.y)
}

fn near(p: Point, a: Point, b: Point, radius: f64) -> bool {
    let v = Point::new(b.x - a.x, b.y - a.y);
    let t = unit(dot(Point::new(p.x - a.x, p.y - a.y), v) / dot(v, v).max(1e-6));
    len(Point::new(p.x - (a.x + v.x * t), p.y - (a.y + v.y * t))) < radius
}

fn face(p: Point, head: Point, nose: Point, left: Point, right: Point) -> Option<TouchZone> {
    let d = Point::new(p.x - head.x, p.y - head.y);
    let ear = len(Point::new(p.x - left.x, p.y - left.y))
        .min(len(Point::new(p.x - right.x, p.y - right.y)));
    if ear < 0.075 {
        return Some(TouchZone::Ears);
    }
    if len(Point::new(d.x / 0.19, (d.y - 0.032) / 0.207)) > 1.0 {
        return None;
    }
    if d.y > 0.052 {
        return Some(TouchZone::Forehead);
    }
    if p.y < nose.y - 0.028 && d.y < -0.065 {
        return Some(TouchZone::Chin);
    }
    Some(TouchZone::Cheek)
}

/// Yaw-based zone estimate used when no GPU landmarks exist (atlas rendering).
pub fn estimate_zone(p: Point, yaw: f64) -> Option<TouchZone> {
    let s = yaw.sin();
    let head = Point::new(0.14 * s, 0.045);
    let ear = Point::new(0.10 * s, 0.255);
    let spread = 0.04 + 0.06 * yaw.cos().abs();
    let nose = Point::new(head.x + 0.09 * s, head.y - 0.04);
    if let Some(zone) = face(
        p,
        head,
        nose,
        Point::new(ear.x - spread, ear.y),
        Point::new(ear.x + spread, ear.y),
    ) {
        return Some(zone);
    }
    if p.x.abs() < 0.10 + 0.10 * s.abs() && (p.y + 0.26).abs() < 0.066 {
        return Some(TouchZone::Feet);
    }
    let hip = Point::new(-0.11 * s, -0.085);
    if near(p, Point::new(s * 0.08, -0.10), hip, 0.16) {
        return Some(if p.y < -0.09 {
            TouchZone::Belly
        } else {
            TouchZone::Back
        });
    }
    let bend = Point::new(if s > 0.0 { -0.26 } else { 0.26 }, 0.09);
    if near(p, hip, bend, 0.066) || near(p, bend, Point::new(bend.x, bend.y + 0.15), 0.066) {
        return Some(TouchZone::Tail);
    }
    None
}

pub struct TouchState {
    pub stroking: bool,
    pub zone: Option<TouchZone>,
    pub irritation: f64,
}

struct Trace {
    t: f64,
    p: Point,
}

#[derive(Default)]
pub struct TouchSense {
    history: Vec<Trace>,
    last_dir: f64,
    stroke_len: f64,
    irritation: f64,
}

impl TouchSense {
    #[allow(clippy::too_many_arguments)]
    pub fn sample(
        &mut self,
        now: f64,
        pointer: Point,
        center: Point,
        size: f64,
        yaw: f64,
        moving: bool,
    ) -> TouchState {
        let local = Point::new((pointer.x - center.x) / size, (center.y - pointer.y) / size);
        let zone = estimate_zone(local, yaw);
        self.history.push(Trace { t: now, p: pointer });
        while self.history.len() > 1 && now - self.history[0].t > 0.35 {
            self.history.remove(0);
        }

        let mut stroking = false;
        if zone.is_some() && self.history.len() >= 3 && !moving {
            let n = self.history.len();
            let a = self.history[n - 3].p;
            let b = self.history[n - 1].p;
            let travel = (b.x - a.x).hypot(b.y - a.y);
            let min_stroke = 7.0f64.max(size * 0.105);
            let dir = if (b.x - a.x).abs() > (b.y - a.y).abs() {
                (b.x - a.x).signum()
            } else {
                (b.y - a.y).signum()
            };
            if dir != 0.0 && dir != self.last_dir {
                self.stroke_len = 0.0;
            }
            if travel > 0.4 {
                self.stroke_len += travel;
            }
            self.last_dir = dir;
            stroking = self.stroke_len >= min_stroke;
        } else {
            self.stroke_len = 0.0;
        }

        if stroking {
            self.irritation = (self.irritation + 0.018).min(1.0);
        } else {
            self.irritation = (self.irritation - 0.012).max(0.0);
        }

        TouchState {
            stroking,
            zone,
            irritation: self.irritation,
        }
    }
}