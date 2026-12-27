import { angle, bound, distance, insetRect, smooth, type Point, type Rect } from "../shared/math";
import { createMoment, type Moment, type TrickId } from "./moment";
import { AUTOMATIC_NAP, USUAL_NAP } from "./motionCore";
import type { PoseId } from "./pose";
import { Pursuit } from "./pursuit";
import { TouchSense } from "./touch";

export type DenState = "away" | "approaching" | "resting" | "asleep" | "emerging";

export type MotionSnapshot = {
  position: Point;
  stamina: number;
  den: DenState;
  pose: PoseId;
};

type Cue = { pose: PoseId; start: number; end: number };

export class DesktopMotion {
  center: Point = { x: 400, y: 400 };
  yaw = 0;
  spin = 0;
  stamina = 1;
  attention = 0.72;
  exhausted = false;
  den: DenState = "away";
  private activity = 0;
  private began = 0;
  private frame: { time: number; mouse: Point; screen: Rect } | null = null;
  private pursuit = new Pursuit();
  private touch = new TouchSense();
  private current: Moment = createMoment("idle", 0, 0);
  private anchor: Point = { x: 0, y: 0 };
  private pivot = -100;
  private brake = -100;
  private cue: Cue | null = null;
  private trick: { id: TrickId; start: number; end: number } | null = null;
  private denSince = 0;
  private bedGoal: Point | null = null;
  private napAfter = AUTOMATIC_NAP;
  private restingRequested = false;

  get moment(): Moment {
    return this.current;
  }

  get snapshot(): MotionSnapshot {
    return {
      position: { ...this.center },
      stamina: this.stamina,
      den: this.den,
      pose: this.current.pose,
    };
  }

  setNapDelay(seconds: number): void {
    this.napAfter = seconds;
  }

  rest(): void {
    this.restingRequested = true;
    this.den = "approaching";
    this.denSince = this.now();
  }

  recall(): void {
    this.restingRequested = false;
    this.den = "emerging";
    this.bedGoal = null;
  }

  click(at: Point, now: number): void {
    const d = distance(at, this.center);
    if (d < 120) this.trigger("both", now, 0.52);
    else this.trigger("left", now, 0.42);
    this.activity = now;
  }

  trigger(pose: PoseId, now: number, duration: number): void {
    if (pose === "left" || pose === "right" || pose === "both") {
      this.cue = { pose, start: now, end: now + duration };
    }
  }

  scroll(deltaY: number, now: number): void {
    if (Math.abs(deltaY) < 0.01) return;
    this.current.scroll = { x: 0, y: deltaY, z: 0, w: 0 };
    this.activity = now;
    if (this.current.pose === "sleep") return;
    this.cue = { pose: "stretch", start: now, end: now + 0.9 };
  }

  private now(): number {
    return performance.now() / 1000;
  }

  private pace(width: number): PoseId {
    if (!this.pursuit.active) return "idle";
    const scale = Math.sqrt(width / 78);
    const speed = this.pursuit.speed / scale;
    const p = this.current.pose;
    const falling = p === "sprint" || p === "run";
    if (!this.exhausted) {
      if (speed >= (p === "sprint" ? 324 : 403)) return "sprint";
      if (speed >= (falling ? 86 : 107)) return "run";
    }
    if (speed >= (falling || p === "trot" ? 56 : 68)) return "trot";
    if (speed >= (p === "walk" || p === "trot" || falling ? 21 : 28)) return "walk";
    return "creep";
  }

  private present(next: PoseId, time: number | null, now: number): Moment {
    const age = Math.max(0, now - this.began);
    const t = time ?? age;
    const m = createMoment(next, t, this.yaw);
    if (this.trick && now < this.trick.end) {
      m.trick = this.trick.id;
      m.trickPhase = bound((now - this.trick.start) / (this.trick.end - this.trick.start));
    }
    return m;
  }

  private visitBed(bed: Point, now: number, mouse: Point, screen: Rect, size: number, dt: number): boolean {
    if (this.den === "away") return false;
    if (!this.bedGoal) this.bedGoal = { ...bed };

    if (this.den === "approaching" || this.den === "emerging") {
      const weary = this.exhausted;
      const age = now - this.denSince;
      const res = this.pursuit.walkHome(this.center, this.bedGoal, size, weary, age, dt);
      this.center = res.center;
      if (res.heading !== null) this.yaw = angle(res.heading);
      const pose: PoseId = this.pursuit.active ? "walk" : "idle";
      this.current = this.present(pose, null, now);
      if (!this.pursuit.active) {
        this.den = this.restingRequested ? "resting" : "away";
        if (this.den === "resting") this.denSince = now;
        else this.bedGoal = null;
      }
      return true;
    }

    if (this.den === "resting" || this.den === "asleep") {
      const quiet = now - this.activity;
      const deadline = this.napAfter === AUTOMATIC_NAP ? USUAL_NAP : this.napAfter;
      if (quiet > deadline && deadline > 0) this.den = "asleep";
      if (distance(mouse, this.center) > size * 0.12) {
        this.recall();
        return false;
      }
      const pose: PoseId = this.den === "asleep" ? "sleep" : "lie";
      this.current = this.present(pose, (now - this.denSince) % 8, now);
      return true;
    }

    return false;
  }

  update(
    now: number,
    mouse: Point,
    screen: Rect,
    size: number,
    buttons: number,
    autoRest: boolean,
  ): { center: Point; moment: Moment } {
    const dt = Math.min(0.1, this.frame ? now - this.frame.time : 1 / 60);
    this.stamina = bound(this.stamina - dt * 0.012 + (this.pursuit.active ? 0 : dt * 0.02));
    this.exhausted = this.stamina <= 0.18;

    if (!this.frame) {
      this.center = { x: mouse.x - size * 0.1, y: mouse.y + size * 0.15 };
      this.anchor = { ...mouse };
      this.activity = now;
      this.began = now;
    }

    const bedOnLeft = false;
    const edge = bedOnLeft ? screen.x : screen.x + screen.width;
    const sign = bedOnLeft ? 1 : -1;
    const pillow = {
      x: Math.round(edge + sign * (size / 2 + 12)),
      y: Math.round(screen.y + screen.height - size / 2 - 24),
    };

    if (autoRest && this.visitBed(pillow, now, mouse, screen, size, dt)) {
      this.frame = { time: now, mouse: { ...mouse }, screen: { ...screen } };
      return { center: { ...this.center }, moment: this.current };
    }

    if (this.den !== "away" && !autoRest) {
      this.den = "away";
    }

    const limits = insetRect(screen, Math.min(size, screen.width) / 2, Math.min(size, screen.height) / 2);
    const companion = this.personalOffset(mouse, limits, size);
    const holdPersonal = companion !== null;
    const target = holdPersonal ? companion! : mouse;

    this.center = this.pursuit.move(
      this.center,
      target,
      null,
      limits,
      now,
      dt,
      size,
      false,
      false,
      this.stamina,
      this.exhausted,
      this.attention,
      holdPersonal,
      false,
    );

    const touch = this.touch.sample(now, mouse, this.center, size, this.yaw, this.pursuit.active);
    if (touch.stroking) {
      this.current.expression.detail.x = touch.zone === "forehead" ? 0.5 : 0.35;
      this.current.touchPresence = 0.6;
      if (touch.irritation > 0.78) {
        const flee = {
          x: this.center.x + (this.center.x - mouse.x) * 0.6,
          y: this.center.y + (this.center.y - mouse.y) * 0.4,
        };
        this.center = this.pursuit.move(
          this.center,
          flee,
          null,
          limits,
          now,
          dt,
          size,
          false,
          true,
          this.stamina,
          this.exhausted,
          this.attention,
          false,
          true,
        );
      }
    } else {
      this.current.touchPresence = Math.max(0, this.current.touchPresence - dt * 2);
    }

    if (distance(mouse, this.anchor) > bound(size * 0.07, 5, 7)) {
      this.activity = now;
      this.anchor = { ...mouse };
    }

    if (this.cue && now >= this.cue.end) this.cue = null;

    let pose: PoseId;
    if (this.cue) {
      pose = this.cue.pose;
    } else if (this.pursuit.active) {
      pose = this.pace(size);
      if (this.pursuit.braking && now - this.brake > 0.35) {
        this.brake = now;
        pose = "brake";
      } else if (this.pursuit.reversing && now - this.pivot > 0.33) {
        this.pivot = now;
        pose = "pivot";
      }
    } else {
      const quiet = now - this.activity;
      const deadline = this.napAfter === AUTOMATIC_NAP ? USUAL_NAP : this.napAfter;
      if (deadline > 0 && quiet >= deadline) pose = "sleep";
      else if (quiet < 1.2) pose = "idle";
      else if (quiet > 8 && quiet % 15 < 1.05) pose = "sniff";
      else pose = "sit";
    }

    if (this.pursuit.heading !== null) {
      const diff = angle(this.pursuit.heading - this.yaw);
      this.spin = bound(this.spin + diff * 12 * dt, -8, 8);
      this.yaw = angle(this.yaw + this.spin * dt);
    }

    const cueTime = this.cue ? now - this.cue.start : null;
    this.current = this.present(pose, cueTime, now);
    this.frame = { time: now, mouse: { ...mouse }, screen: { ...screen } };
    return { center: { ...this.center }, moment: this.current };
  }

  private personalOffset(mouse: Point, screen: Rect, size: number): Point | null {
    const d = distance(mouse, this.center);
    if (d > size * 1.8 || d < size * 0.35) return null;
    const angleToMouse = Math.atan2(mouse.x - this.center.x, mouse.y - this.center.y);
    return {
      x: this.center.x + Math.sin(angleToMouse) * size * 0.55,
      y: this.center.y + Math.cos(angleToMouse) * size * 0.55,
    };
  }
}