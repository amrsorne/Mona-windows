pub mod geom;
pub mod pose;
pub mod pursuit;
pub mod touch;

use geom::{bound, distance, unit, wrap_angle, Point, Rect};
use pose::Pose;
use pursuit::Pursuit;
use touch::TouchSense;

pub const AUTOMATIC_NAP: f64 = -1.0;
const USUAL_NAP: f64 = 4.3;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Den {
    Away,
    Approaching,
    Resting,
    Asleep,
    Emerging,
}

/// Everything the renderer needs for one frame.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Moment {
    pub pose: Pose,
    pub time: f64,
    pub yaw: f64,
    pub facing_left: bool,
}

struct Cue {
    pose: Pose,
    start: f64,
    end: f64,
}

pub struct DesktopMotion {
    pub center: Point,
    pub yaw: f64,
    pub stamina: f64,
    pub attention: f64,
    pub exhausted: bool,
    pub den: Den,

    spin: f64,
    activity: f64,
    began: f64,
    last_time: Option<f64>,
    last_screen: Rect,
    pursuit: Pursuit,
    touch: TouchSense,
    current: Moment,
    anchor: Point,
    pivot: f64,
    brake: f64,
    cue: Option<Cue>,
    den_since: f64,
    bed_goal: Option<Point>,
    nap_after: f64,
    rest_requested: bool,
}

impl DesktopMotion {
    pub fn new() -> Self {
        Self {
            center: Point::new(400.0, 400.0),
            yaw: 0.0,
            stamina: 1.0,
            attention: 0.72,
            exhausted: false,
            den: Den::Away,
            spin: 0.0,
            activity: 0.0,
            began: 0.0,
            last_time: None,
            last_screen: Rect::default(),
            pursuit: Pursuit::new(),
            touch: TouchSense::default(),
            current: Moment {
                pose: Pose::Idle,
                time: 0.0,
                yaw: 0.0,
                facing_left: false,
            },
            anchor: Point::default(),
            pivot: -100.0,
            brake: -100.0,
            cue: None,
            den_since: 0.0,
            bed_goal: None,
            nap_after: AUTOMATIC_NAP,
            rest_requested: false,
        }
    }

    pub fn moment(&self) -> Moment {
        self.current
    }

    pub fn set_nap(&mut self, seconds: f64) {
        self.nap_after = seconds;
    }

    pub fn rest(&mut self, now: f64) {
        self.rest_requested = true;
        self.den = Den::Approaching;
        self.den_since = now;
    }

    pub fn recall(&mut self, now: f64) {
        self.rest_requested = false;
        if self.den != Den::Away {
            self.den = Den::Emerging;
            self.den_since = now;
        }
        self.bed_goal = None;
        self.activity = now;
    }

    pub fn click(&mut self, at: Point, now: f64) {
        let pose = if distance(at, self.center) < 120.0 {
            Pose::Both
        } else {
            Pose::Left
        };
        self.trigger(pose, now, pose.clip().seconds);
        self.activity = now;
    }

    pub fn trigger(&mut self, pose: Pose, now: f64, duration: f64) {
        self.cue = Some(Cue {
            pose,
            start: now,
            end: now + duration,
        });
        self.began = now;
    }

    /// Frames per second the shell should run at for the current state.
    pub fn desired_fps(&self) -> u32 {
        if self.den == Den::Asleep {
            return 8;
        }
        if self.pursuit.active || self.cue.is_some() || self.den == Den::Approaching
            || self.den == Den::Emerging
        {
            return 60;
        }
        match self.current.pose {
            Pose::Sleep => 8,
            Pose::Sit | Pose::Idle | Pose::Lie => 15,
            _ => 60,
        }
    }

    fn pace(&self, width: f64) -> Pose {
        if !self.pursuit.active {
            return Pose::Idle;
        }
        let scale = (width / 78.0).sqrt();
        let speed = self.pursuit.speed / scale;
        let p = self.current.pose;
        let falling = p == Pose::Sprint || p == Pose::Run;
        if !self.exhausted {
            if speed >= if p == Pose::Sprint { 324.0 } else { 403.0 } {
                return Pose::Sprint;
            }
            if speed >= if falling { 86.0 } else { 107.0 } {
                return Pose::Run;
            }
        }
        if speed >= if falling || p == Pose::Trot { 56.0 } else { 68.0 } {
            return Pose::Trot;
        }
        if speed >= if p == Pose::Walk || p == Pose::Trot || falling {
            21.0
        } else {
            28.0
        } {
            return Pose::Walk;
        }
        Pose::Creep
    }

    fn present(&mut self, next: Pose, time: Option<f64>, now: f64) -> Moment {
        if next != self.current.pose {
            self.began = now;
        }
        let age = (now - self.began).max(0.0);
        Moment {
            pose: next,
            time: time.unwrap_or(age).max(0.0),
            yaw: self.yaw,
            facing_left: self.yaw.sin() < 0.0,
        }
    }

    fn visit_bed(
        &mut self,
        bed: Point,
        now: f64,
        mouse: Point,
        size: f64,
        dt: f64,
    ) -> bool {
        if self.den == Den::Away {
            return false;
        }
        if self.bed_goal.is_none() {
            self.bed_goal = Some(bed);
        }

        match self.den {
            Den::Approaching | Den::Emerging => {
                let goal = if self.den == Den::Approaching {
                    bed
                } else {
                    Point::new(mouse.x, mouse.y)
                };
                let age = now - self.den_since;
                self.center =
                    self.pursuit
                        .walk_home(self.center, goal, size, self.exhausted, age, dt);
                if let Some(h) = self.pursuit.heading {
                    self.yaw = wrap_angle(h);
                }
                let pose = if self.pursuit.active {
                    Pose::Walk
                } else {
                    Pose::Idle
                };
                self.current = self.present(pose, None, now);
                if !self.pursuit.active {
                    if self.den == Den::Approaching {
                        self.den = Den::Resting;
                        self.den_since = now;
                    } else {
                        self.den = Den::Away;
                        self.bed_goal = None;
                        self.activity = now;
                        return false;
                    }
                }
                true
            }
            Den::Resting | Den::Asleep => {
                if now - self.den_since > 6.0 {
                    self.den = Den::Asleep;
                }
                // She sleeps through ordinary work. Reaching into the bed,
                // or the tray menu, calls her back.
                if distance(mouse, self.center) < size * 0.8 {
                    self.recall(now);
                    return false;
                }
                let pose = if self.den == Den::Asleep {
                    Pose::Sleep
                } else {
                    Pose::Lie
                };
                self.current = self.present(pose, Some(now - self.den_since), now);
                self.stamina = (self.stamina + dt * 0.03).min(1.0);
                true
            }
            Den::Away => false,
        }
    }

    /// Keep a little distance instead of standing on the pointer.
    fn personal_target(&self, mouse: Point, size: f64) -> Option<Point> {
        let d = distance(mouse, self.center);
        if d > size * 1.8 || d < size * 0.35 {
            return None;
        }
        let a = (mouse.x - self.center.x).atan2(mouse.y - self.center.y);
        Some(Point::new(
            self.center.x + a.sin() * size * 0.55,
            self.center.y + a.cos() * size * 0.55,
        ))
    }

    pub fn update(
        &mut self,
        now: f64,
        mouse: Point,
        screen: Rect,
        size: f64,
        auto_rest: bool,
        bed_on_left: bool,
    ) -> Moment {
        let first = self.last_time.is_none();
        let dt = match self.last_time {
            Some(t) => (now - t).clamp(0.0, 0.10),
            None => 1.0 / 60.0,
        };
        if first {
            self.center = Point::new(mouse.x - size * 0.1, mouse.y + size * 0.15);
            self.anchor = mouse;
            self.activity = now;
            self.began = now;
            self.last_screen = screen;
        }
        self.last_time = Some(now);

        self.stamina = unit(self.stamina - dt * 0.012 + if self.pursuit.active { 0.0 } else { dt * 0.02 });
        self.exhausted = self.stamina <= 0.18;

        let sign = if bed_on_left { 1.0 } else { -1.0 };
        let edge = if bed_on_left { screen.x } else { screen.max_x() };
        let pillow = Point::new(
            (edge + sign * (size / 2.0 + 12.0)).round(),
            (screen.max_y() - size / 2.0 - 10.0).round(),
        );

        if self.visit_bed(pillow, now, mouse, size, dt) {
            return self.current;
        }

        let limits = screen.inset(
            size.min(screen.width) / 2.0,
            size.min(screen.height) / 2.0,
        );
        let companion = self.personal_target(mouse, size);
        let hold = companion.is_some();
        let target = companion.unwrap_or(mouse);

        self.center = self.pursuit.move_toward(
            self.center,
            target,
            None,
            limits,
            now,
            dt,
            size,
            false,
            false,
            self.stamina,
            self.exhausted,
            self.attention,
            hold,
            false,
        );

        let touch = self
            .touch
            .sample(now, mouse, self.center, size, self.yaw, self.pursuit.active);
        if touch.stroking && touch.irritation > 0.78 {
            let flee = Point::new(
                self.center.x + (self.center.x - mouse.x) * 0.6,
                self.center.y + (self.center.y - mouse.y) * 0.4,
            );
            self.center = self.pursuit.move_toward(
                self.center,
                flee,
                None,
                limits,
                now,
                dt,
                size,
                false,
                true,
                self.stamina,
                self.exhausted,
                self.attention,
                false,
                true,
            );
        }

        if distance(mouse, self.anchor) > bound(size * 0.07, 5.0, 7.0) {
            self.activity = now;
            self.anchor = mouse;
        }

        if let Some(cue) = &self.cue {
            if now >= cue.end {
                self.cue = None;
            }
        }

        let mut cue_time = None;
        let pose = if let Some(cue) = &self.cue {
            cue_time = Some(now - cue.start);
            cue.pose
        } else if self.pursuit.active {
            if self.pursuit.braking && now - self.brake > 0.35 {
                self.brake = now;
                Pose::Brake
            } else if self.pursuit.reversing && now - self.pivot > 0.33 {
                self.pivot = now;
                Pose::Pivot
            } else {
                self.pace(size)
            }
        } else {
            let quiet = now - self.activity;
            let deadline = if self.nap_after == AUTOMATIC_NAP {
                USUAL_NAP
            } else {
                self.nap_after
            };
            // Heading to bed is about energy, not a short pause, so an idle
            // cat naps where she sits instead of walking off every few seconds.
            if auto_rest && self.exhausted && quiet >= 1.5 {
                self.rest(now);
                return self.current;
            }
            if deadline > 0.0 && quiet >= deadline {
                Pose::Sleep
            } else if quiet < 1.2 {
                Pose::Idle
            } else if quiet > 8.0 && (quiet % 15.0) < 1.05 {
                Pose::Sniff
            } else {
                Pose::Sit
            }
        };

        if let Some(h) = self.pursuit.heading {
            let diff = wrap_angle(h - self.yaw);
            self.spin = bound(self.spin + diff * 12.0 * dt, -8.0, 8.0);
            self.yaw = wrap_angle(self.yaw + self.spin * dt);
        } else {
            self.spin *= 0.85;
        }

        self.current = self.present(pose, cue_time, now);
        self.current
    }
}