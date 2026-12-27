import { bound, distance, smooth, type Point, type Rect } from "../shared/math";
import { maxAcceleration, maxSpeed } from "./motionCore";

type Sample = { time: number; point: Point };

/** Port of Mona's pursuit steering (see Mona/Sources/Motion.swift). */
export class Pursuit {
  private samples: Sample[] = [];
  private perceived: Point = { x: 0, y: 0 };
  private evidence: Point = { x: 0, y: 0 };
  private mean: Point = { x: 0, y: 0 };
  private courseOrigin: Point = { x: 0, y: 0 };
  private course: number | null = null;
  private lastEvidence = -100;
  private bearing: Point = { x: 0, y: 0 };
  private lockedPoint: Point | null = null;

  speed = 0;
  limit = 0;
  active = false;
  gap = 0;
  velocity: Point = { x: 0, y: 0 };
  goal: Point = { x: 0, y: 0 };
  reversing = false;
  braking = false;
  heading: number | null = null;

  private peak = 0;
  private lastBrake = -100;

  private delayed(time: number): Point {
    while (this.samples.length >= 2 && this.samples[1].time <= time) {
      this.samples.shift();
    }
    const a = this.samples[0];
    if (!a) return this.perceived;
    if (this.samples.length <= 1 || time <= a.time) return a.point;
    const b = this.samples[1];
    const w = bound((time - a.time) / Math.max(1e-8, b.time - a.time));
    return {
      x: a.point.x + (b.point.x - a.point.x) * w,
      y: a.point.y + (b.point.y - a.point.y) * w,
    };
  }

  reset(limit?: number): void {
    const keep = limit;
    this.samples = [];
    this.perceived = { x: 0, y: 0 };
    this.evidence = { x: 0, y: 0 };
    this.mean = { x: 0, y: 0 };
    this.courseOrigin = { x: 0, y: 0 };
    this.course = null;
    this.lastEvidence = -100;
    this.bearing = { x: 0, y: 0 };
    this.lockedPoint = null;
    this.speed = 0;
    this.limit = keep ?? 0;
    this.active = false;
    this.gap = 0;
    this.velocity = { x: 0, y: 0 };
    this.goal = { x: 0, y: 0 };
    this.reversing = false;
    this.braking = false;
    this.heading = null;
    this.peak = 0;
    this.lastBrake = -100;
  }

  walkHome(
    center: Point,
    goal: Point,
    size: number,
    weary: boolean,
    age: number,
    dt: number,
  ): { center: Point; heading: number | null } {
    this.goal = goal;
    const dx = goal.x - center.x;
    const dy = goal.y - center.y;
    this.gap = Math.hypot(dx, dy);
    this.limit = size * (weary ? 0.59 : 0.76);
    const departure = smooth((age - 0.12) / 0.32);
    const arrival = Math.sqrt(Math.min(1, this.gap / (0.36 * size)));
    const step = Math.min(this.gap, this.limit * departure * arrival * dt);
    const fraction = step / Math.max(1e-8, this.gap);
    const next = {
      x: center.x + dx * fraction,
      y: center.y + dy * fraction,
    };
    this.gap -= step;
    this.active = this.gap > 0.0001;
    const heading = this.active ? Math.atan2(dx, dy) : null;
    this.speed = this.active && dt > 0 ? step / dt : 0;
    this.velocity = { x: 0, y: 0 };
    if (!this.active) return { center: { ...goal }, heading };
    this.mean = next;
    this.evidence = next;
    this.courseOrigin = next;
    this.perceived = next;
    return { center: next, heading };
  }

  move(
    center: Point,
    target: Point,
    lock: Point | null,
    screen: Rect,
    now: number,
    dt: number,
    size: number,
    snap: boolean,
    resetHistory: boolean,
    stamina: number,
    tired: boolean,
    attention: number,
    hold: boolean,
    exact: boolean,
  ): Point {
    const top = maxSpeed(size);
    const accel = maxAcceleration(size);
    this.limit = top * (tired ? 0.25 : 0.82 + 0.18 * smooth((stamina - 0.18) / 0.34));
    this.braking = false;
    this.reversing = false;
    this.heading = null;

    let c = { ...center };
    if (snap || resetHistory) {
      const currentLimit = this.limit;
      this.reset(currentLimit);
      if (snap) c = lock ? { ...lock } : { ...target };
      this.perceived = { ...c };
      this.evidence = { ...c };
      this.mean = { ...c };
      this.courseOrigin = { ...c };
      this.samples = [{ time: now - dt - 0.2, point: { ...c } }];
    }

    if (lock) {
      if (!this.lockedPoint) {
        const v = Math.hypot(this.velocity.x, this.velocity.y);
        const stop = {
          x: c.x + (this.velocity.x * v) / (2 * accel),
          y: c.y + (this.velocity.y * v) / (2 * accel),
        };
        const k = Math.min(1, (0.15 * top) / Math.max(0.01, distance(lock, stop)));
        this.lockedPoint = {
          x: stop.x + (lock.x - stop.x) * k,
          y: stop.y + (lock.y - stop.y) * k,
        };
      }
    } else if (this.lockedPoint) {
      this.lockedPoint = null;
      this.perceived = { ...c };
      this.samples = [
        { time: now - 0.3, point: { ...c } },
        { time: now - 1e-6, point: { ...c } },
      ];
      this.peak = 0;
    }

    const last = this.samples[this.samples.length - 1];
    if (last && last.time === now) this.samples.pop();
    this.samples.push({ time: now, point: { ...target } });
    if (this.samples.length > 96) this.samples.splice(0, this.samples.length - 96);

    const delay = 0.06 + 0.034 * (1 - attention);
    const steps = Math.max(1, Math.ceil(dt * 180));
    const h = dt / steps;
    const startGate = bound(0.07 * size, 5, 7);

    for (let j = 1; j <= steps; j++) {
      const clock = now - dt + h * j;
      const point = this.delayed(clock - delay);
      const filter = 1 - Math.exp(-h / 0.046);
      this.perceived.x += (point.x - this.perceived.x) * filter;
      this.perceived.y += (point.y - this.perceived.y) * filter;

      let goal: Point;
      if (this.lockedPoint) goal = { ...this.lockedPoint };
      else if (hold) goal = { ...c };
      else if (exact) goal = { ...target };
      else goal = { ...this.perceived };

      goal = {
        x: bound(goal.x, screen.x, screen.x + screen.width),
        y: bound(goal.y, screen.y, screen.y + screen.height),
      };
      this.goal = goal;

      const dx = goal.x - c.x;
      const dy = goal.y - c.y;
      this.gap = Math.hypot(dx, dy);

      const smoothing = 1 - Math.exp(-h / 0.155);
      this.mean.x += (goal.x - this.mean.x) * smoothing;
      this.mean.y += (goal.y - this.mean.y) * smoothing;
      if (distance(this.mean, this.evidence) > 2.05) {
        this.evidence = { ...this.mean };
        this.lastEvidence = clock;
      }
      const chord = distance(this.mean, this.courseOrigin);
      if (chord > 3.5) {
        this.course = Math.atan2(this.mean.x - this.courseOrigin.x, this.mean.y - this.courseOrigin.y);
        this.courseOrigin = { ...this.mean };
      }

      const direct = exact || this.lockedPoint !== null;
      const settled = !direct && this.gap < startGate && clock - this.lastEvidence > 0.54;
      const acquired =
        this.gap > startGate && (distance(this.mean, c) > 2.7 || this.gap > startGate * 2);
      if (!this.active && (direct ? this.gap > 0.25 : acquired)) {
        this.active = true;
        this.lastEvidence = clock;
        this.peak = 0;
        this.bearing = { x: 0, y: 0 };
      }
      if (!this.active) continue;

      const v = Math.hypot(this.velocity.x, this.velocity.y);
      const far = this.gap > Math.max(26, 0.3 * size);
      if (v > 95 && far && dx * this.velocity.x + dy * this.velocity.y < -0.74 * v * this.gap) {
        this.reversing = true;
      }

      const response = direct ? 15 : 3.35 + (4.65 + 2.5 * attention) * smooth((this.gap - 5) / 12);
      const arrival = settled ? 0 : Math.min(this.limit, this.gap * response, Math.sqrt(1.31 * accel * this.gap));
      const gain = arrival / Math.max(1e-8, this.gap);
      const dvx = dx * gain - this.velocity.x;
      const dvy = dy * gain - this.velocity.y;
      const amount = Math.min(
        1 - Math.exp(-h * (direct ? 58 : 39)),
        (accel * h) / Math.max(1e-8, Math.hypot(dvx, dvy)),
      );
      const old = { ...this.velocity };
      this.velocity.x += dvx * amount;
      this.velocity.y += dvy * amount;
      c.x += ((old.x + this.velocity.x) * h) / 2;
      c.y += ((old.y + this.velocity.y) * h) / 2;

      const magnitude = Math.hypot(this.velocity.x, this.velocity.y);
      const tau = 0.15 - 0.11 * smooth((magnitude - 18) / 108);
      const alpha = 1 - Math.exp(-h / tau);
      this.bearing.x += (this.velocity.x - this.bearing.x) * alpha;
      this.bearing.y += (this.velocity.y - this.bearing.y) * alpha;
      this.speed += (magnitude - this.speed) * (1 - Math.exp(-h / 0.055));
      this.peak = Math.max(this.peak, magnitude);
      if (this.peak > Math.min(228, 0.45 * top) && magnitude < this.peak * 0.54 && this.gap < 0.4 * size && !this.reversing) {
        this.braking = true;
        this.lastBrake = clock;
        this.peak = 0;
      }
      const planted = !direct && clock - this.lastBrake < 0.45 && this.gap < 2.6 && magnitude < 11;
      const quiet =
        settled ||
        (direct && this.gap < 0.09) ||
        (!direct && this.gap < 0.91 && clock - this.lastEvidence > 0.27);
      if (planted || (magnitude < 3.5 && quiet)) {
        this.active = false;
        this.velocity = { x: 0, y: 0 };
        this.speed = 0;
        this.peak = 0;
        this.bearing = { x: 0, y: 0 };
      }
    }

    if (this.active) {
      const b = Math.hypot(this.bearing.x, this.bearing.y);
      if (this.reversing) {
        this.heading = Math.atan2(this.goal.x - c.x, c.y - this.goal.y);
      } else if (this.speed < 60 && this.gap < 18) {
        if (this.course !== null && now - this.lastEvidence < 0.5) this.heading = this.course;
        else if (this.gap > startGate && b > 0.1) this.heading = Math.atan2(this.bearing.x, this.bearing.y);
      } else if (b > 2.2 || (b > 0.1 && this.gap > startGate)) {
        this.heading = Math.atan2(this.bearing.x, this.bearing.y);
      }
    }

    if (c.x < screen.x || c.x > screen.x + screen.width) this.velocity.x = 0;
    if (c.y < screen.y || c.y > screen.y + screen.height) this.velocity.y = 0;
    c.x = bound(c.x, screen.x, screen.x + screen.width);
    c.y = bound(c.y, screen.y, screen.y + screen.height);
    return c;
  }
}