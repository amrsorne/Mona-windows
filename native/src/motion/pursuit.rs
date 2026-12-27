use super::geom::{bound, distance, max_acceleration, max_speed, smooth, Point, Rect};

struct Sample {
    time: f64,
    point: Point,
}

/// Observe, then steer. Port of the Pursuit struct in Mona/Sources/Motion.swift.
pub struct Pursuit {
    samples: Vec<Sample>,
    perceived: Point,
    evidence: Point,
    mean: Point,
    course_origin: Point,
    course: Option<f64>,
    last_evidence: f64,
    bearing: Point,
    locked: Option<Point>,
    peak: f64,
    last_brake: f64,

    pub speed: f64,
    pub limit: f64,
    pub active: bool,
    pub gap: f64,
    pub velocity: Point,
    pub goal: Point,
    pub reversing: bool,
    pub braking: bool,
    pub heading: Option<f64>,
}

impl Default for Pursuit {
    fn default() -> Self {
        Self::new()
    }
}

impl Pursuit {
    pub fn new() -> Self {
        Self {
            samples: Vec::with_capacity(96),
            perceived: Point::default(),
            evidence: Point::default(),
            mean: Point::default(),
            course_origin: Point::default(),
            course: None,
            last_evidence: -100.0,
            bearing: Point::default(),
            locked: None,
            peak: 0.0,
            last_brake: -100.0,
            speed: 0.0,
            limit: 0.0,
            active: false,
            gap: 0.0,
            velocity: Point::default(),
            goal: Point::default(),
            reversing: false,
            braking: false,
            heading: None,
        }
    }

    fn clear(&mut self, keep_limit: f64) {
        *self = Pursuit::new();
        self.limit = keep_limit;
    }

    fn delayed(&mut self, time: f64) -> Point {
        while self.samples.len() >= 2 && self.samples[1].time <= time {
            self.samples.remove(0);
        }
        let Some(a) = self.samples.first() else {
            return self.perceived;
        };
        if self.samples.len() <= 1 || time <= a.time {
            return a.point;
        }
        let b = &self.samples[1];
        let w = bound((time - a.time) / (b.time - a.time).max(1e-8), 0.0, 1.0);
        Point::new(
            a.point.x + (b.point.x - a.point.x) * w,
            a.point.y + (b.point.y - a.point.y) * w,
        )
    }

    /// The bed is a known destination: face it, accelerate, then shorten the stride.
    pub fn walk_home(
        &mut self,
        center: Point,
        goal: Point,
        size: f64,
        weary: bool,
        age: f64,
        dt: f64,
    ) -> Point {
        self.goal = goal;
        let dx = goal.x - center.x;
        let dy = goal.y - center.y;
        self.gap = dx.hypot(dy);
        self.limit = size * if weary { 0.59 } else { 0.76 };
        let departure = smooth((age - 0.12) / 0.32);
        let arrival = (self.gap / (0.36 * size)).min(1.0).sqrt();
        let step = self.gap.min(self.limit * departure * arrival * dt);
        let fraction = step / self.gap.max(1e-8);
        let next = Point::new(center.x + dx * fraction, center.y + dy * fraction);
        self.gap -= step;
        self.active = self.gap > 0.0001;
        self.heading = if self.active { Some(dx.atan2(dy)) } else { None };
        self.speed = if self.active && dt > 0.0 { step / dt } else { 0.0 };
        self.velocity = Point::default();
        if !self.active {
            return goal;
        }
        self.mean = next;
        self.evidence = next;
        self.course_origin = next;
        self.perceived = next;
        next
    }

    #[allow(clippy::too_many_arguments)]
    pub fn move_toward(
        &mut self,
        center: Point,
        target: Point,
        lock: Option<Point>,
        screen: Rect,
        now: f64,
        dt: f64,
        size: f64,
        snap: bool,
        reset_history: bool,
        stamina: f64,
        tired: bool,
        attention: f64,
        hold: bool,
        exact: bool,
    ) -> Point {
        let top = max_speed(size);
        let accel = max_acceleration(size);
        self.limit = top
            * if tired {
                0.25
            } else {
                0.82 + 0.18 * smooth((stamina - 0.18) / 0.34)
            };
        self.braking = false;
        self.reversing = false;
        self.heading = None;

        let mut c = center;
        if snap || reset_history {
            let keep = self.limit;
            self.clear(keep);
            if snap {
                c = lock.unwrap_or(target);
            }
            self.perceived = c;
            self.evidence = c;
            self.mean = c;
            self.course_origin = c;
            self.samples.push(Sample {
                time: now - dt - 0.2,
                point: c,
            });
        }

        if let Some(lock) = lock {
            if self.locked.is_none() {
                let v = self.velocity.x.hypot(self.velocity.y);
                let stop = Point::new(
                    c.x + self.velocity.x * v / (2.0 * accel),
                    c.y + self.velocity.y * v / (2.0 * accel),
                );
                let k = (0.15 * top / distance(lock, stop).max(0.01)).min(1.0);
                self.locked = Some(Point::new(
                    stop.x + (lock.x - stop.x) * k,
                    stop.y + (lock.y - stop.y) * k,
                ));
            }
        } else if self.locked.is_some() {
            self.locked = None;
            self.perceived = c;
            self.samples.clear();
            self.samples.push(Sample {
                time: now - 0.3,
                point: c,
            });
            self.samples.push(Sample {
                time: now - 1e-6,
                point: c,
            });
            self.peak = 0.0;
        }

        if self.samples.last().map(|s| s.time) == Some(now) {
            self.samples.pop();
        }
        self.samples.push(Sample {
            time: now,
            point: target,
        });
        if self.samples.len() > 96 {
            let excess = self.samples.len() - 96;
            self.samples.drain(0..excess);
        }

        let delay = 0.060 + 0.034 * (1.0 - attention);
        let steps = ((dt * 180.0).ceil() as i32).max(1);
        let h = dt / steps as f64;
        let start_gate = bound(0.07 * size, 5.0, 7.0);

        for j in 1..=steps {
            let clock = now - dt + h * j as f64;
            let point = self.delayed(clock - delay);
            let filter = 1.0 - (-h / 0.046f64).exp();
            self.perceived.x += (point.x - self.perceived.x) * filter;
            self.perceived.y += (point.y - self.perceived.y) * filter;

            let mut goal = match (self.locked, hold, exact) {
                (Some(l), _, _) => l,
                (None, true, _) => c,
                (None, false, true) => target,
                (None, false, false) => self.perceived,
            };
            goal.x = bound(goal.x, screen.x, screen.max_x());
            goal.y = bound(goal.y, screen.y, screen.max_y());
            self.goal = goal;

            let dx = goal.x - c.x;
            let dy = goal.y - c.y;
            self.gap = dx.hypot(dy);

            let smoothing = 1.0 - (-h / 0.155f64).exp();
            self.mean.x += (goal.x - self.mean.x) * smoothing;
            self.mean.y += (goal.y - self.mean.y) * smoothing;
            if distance(self.mean, self.evidence) > 2.05 {
                self.evidence = self.mean;
                self.last_evidence = clock;
            }
            if distance(self.mean, self.course_origin) > 3.5 {
                self.course = Some(
                    (self.mean.x - self.course_origin.x).atan2(self.mean.y - self.course_origin.y),
                );
                self.course_origin = self.mean;
            }

            let direct = exact || self.locked.is_some();
            let settled = !direct && self.gap < start_gate && clock - self.last_evidence > 0.54;
            let acquired = self.gap > start_gate
                && (distance(self.mean, c) > 2.7 || self.gap > start_gate * 2.0);
            if !self.active && (if direct { self.gap > 0.25 } else { acquired }) {
                self.active = true;
                self.last_evidence = clock;
                self.peak = 0.0;
                self.bearing = Point::default();
            }
            if !self.active {
                continue;
            }

            let v = self.velocity.x.hypot(self.velocity.y);
            let far = self.gap > 26.0f64.max(0.3 * size);
            if v > 95.0
                && far
                && dx * self.velocity.x + dy * self.velocity.y < -0.74 * v * self.gap
            {
                self.reversing = true;
            }

            let response = if direct {
                15.0
            } else {
                3.35 + (4.65 + 2.5 * attention) * smooth((self.gap - 5.0) / 12.0)
            };
            let arrival = if settled {
                0.0
            } else {
                self.limit
                    .min(self.gap * response)
                    .min((1.31 * accel * self.gap).sqrt())
            };
            let gain = arrival / self.gap.max(1e-8);
            let dvx = dx * gain - self.velocity.x;
            let dvy = dy * gain - self.velocity.y;
            let amount = (1.0 - (-h * if direct { 58.0 } else { 39.0 }).exp())
                .min(accel * h / dvx.hypot(dvy).max(1e-8));
            let old = self.velocity;
            self.velocity.x += dvx * amount;
            self.velocity.y += dvy * amount;
            c.x += (old.x + self.velocity.x) * h / 2.0;
            c.y += (old.y + self.velocity.y) * h / 2.0;

            let magnitude = self.velocity.x.hypot(self.velocity.y);
            let tau = 0.15 - 0.11 * smooth((magnitude - 18.0) / 108.0);
            let alpha = 1.0 - (-h / tau).exp();
            self.bearing.x += (self.velocity.x - self.bearing.x) * alpha;
            self.bearing.y += (self.velocity.y - self.bearing.y) * alpha;
            self.speed += (magnitude - self.speed) * (1.0 - (-h / 0.055f64).exp());
            self.peak = self.peak.max(magnitude);
            if self.peak > 228.0f64.min(0.45 * top)
                && magnitude < self.peak * 0.54
                && self.gap < 0.40 * size
                && !self.reversing
            {
                self.braking = true;
                self.last_brake = clock;
                self.peak = 0.0;
            }
            let planted =
                !direct && clock - self.last_brake < 0.45 && self.gap < 2.6 && magnitude < 11.0;
            let quiet = settled
                || (direct && self.gap < 0.09)
                || (!direct && self.gap < 0.91 && clock - self.last_evidence > 0.27);
            if planted || (magnitude < 3.5 && quiet) {
                self.active = false;
                self.velocity = Point::default();
                self.speed = 0.0;
                self.peak = 0.0;
                self.bearing = Point::default();
            }
        }

        if self.active {
            let b = self.bearing.x.hypot(self.bearing.y);
            if self.reversing {
                self.heading = Some((self.goal.x - c.x).atan2(self.goal.y - c.y));
            } else if self.speed < 60.0 && self.gap < 18.0 {
                if let (Some(course), true) = (self.course, now - self.last_evidence < 0.5) {
                    self.heading = Some(course);
                } else if self.gap > start_gate && b > 0.1 {
                    self.heading = Some(self.bearing.x.atan2(self.bearing.y));
                }
            } else if b > 2.2 || (b > 0.1 && self.gap > start_gate) {
                self.heading = Some(self.bearing.x.atan2(self.bearing.y));
            }
        }

        if c.x < screen.x || c.x > screen.max_x() {
            self.velocity.x = 0.0;
        }
        if c.y < screen.y || c.y > screen.max_y() {
            self.velocity.y = 0.0;
        }
        c.x = bound(c.x, screen.x, screen.max_x());
        c.y = bound(c.y, screen.y, screen.max_y());
        c
    }
}