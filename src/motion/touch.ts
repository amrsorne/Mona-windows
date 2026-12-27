import { bound, type Point } from "../shared/math";

export type TouchZone = "forehead" | "cheek" | "chin" | "ears" | "back" | "belly" | "tail" | "feet";

type Vec2 = { x: number; y: number };

function dot(a: Vec2, b: Vec2): number {
  return a.x * b.x + a.y * b.y;
}

function length(p: Vec2): number {
  return Math.hypot(p.x, p.y);
}

function near(point: Vec2, a: Vec2, b: Vec2, radius: number): boolean {
  const v = { x: b.x - a.x, y: b.y - a.y };
  const t = bound(dot({ x: point.x - a.x, y: point.y - a.y }, v) / Math.max(0.000001, dot(v, v)));
  const proj = { x: a.x + v.x * t, y: a.y + v.y * t };
  return length({ x: point.x - proj.x, y: point.y - proj.y }) < radius;
}

/** Atlas-friendly zone estimate (Mona TouchLandmarks.estimate). */
export function estimateTouchZone(p: Vec2, yaw: number): TouchZone | null {
  const s = Math.sin(yaw);
  const head = { x: 0.14 * s, y: 0.045 };
  const ear = { x: 0.1 * s, y: 0.255 };
  const spread = { x: 0.04 + 0.06 * Math.abs(Math.cos(yaw)), y: 0 };

  const face = (fp: Vec2, h: Vec2, nose: Vec2, left: Vec2, right: Vec2): TouchZone | null => {
    const d = { x: fp.x - h.x, y: fp.y - h.y };
    if (Math.min(length({ x: fp.x - left.x, y: fp.y - left.y }), length({ x: fp.x - right.x, y: fp.y - right.y })) < 0.075) {
      return "ears";
    }
    const norm = { x: (d.x - 0) / 0.19, y: (d.y - 0.032) / 0.207 };
    if (length(norm) > 1) return null;
    if (d.y > 0.052) return "forehead";
    if (fp.y < nose.y - 0.028 && d.y < -0.065) return "chin";
    return "cheek";
  };

  const nose = { x: head.x + 0.09 * s, y: head.y - 0.04 };
  const z =
    face(p, head, nose, { x: ear.x - spread.x, y: ear.y - spread.y }, { x: ear.x + spread.x, y: ear.y + spread.y }) ??
    null;
  if (z) return z;

  if (Math.abs(p.x) < 0.1 + 0.1 * Math.abs(s) && Math.abs(p.y + 0.26) < 0.066) return "feet";
  const hip = { x: -0.11 * s, y: -0.085 };
  if (near(p, { x: s * 0.08, y: -0.1 }, hip, 0.16)) {
    return p.y < -0.09 ? "belly" : "back";
  }
  const bend = { x: s > 0 ? -0.26 : 0.26, y: 0.09 };
  if (
    near(p, hip, bend, 0.066) ||
    near(p, bend, { x: bend.x, y: bend.y + 0.15 }, 0.066)
  ) {
    return "tail";
  }
  return null;
}

export type TouchState = {
  stroking: boolean;
  zone: TouchZone | null;
  irritation: number;
  warned: boolean;
};

export class TouchSense {
  private history: { t: number; x: number; y: number }[] = [];
  private lastDir = 0;
  private strokeLen = 0;
  private irritation = 0;

  reset(): void {
    this.history = [];
    this.lastDir = 0;
    this.strokeLen = 0;
  }

  sample(
    now: number,
    pointer: Point,
    catCenter: Point,
    spriteSize: number,
    yaw: number,
    movingCat: boolean,
  ): TouchState {
    const local = {
      x: (pointer.x - catCenter.x) / spriteSize,
      y: (pointer.y - catCenter.y) / spriteSize,
    };
    const zone = estimateTouchZone(local, yaw);
    this.history.push({ t: now, x: pointer.x, y: pointer.y });
    while (this.history.length > 1 && now - this.history[0].t > 0.35) this.history.shift();

    let stroking = false;
    if (zone && this.history.length >= 3 && !movingCat) {
      const a = this.history[this.history.length - 3];
      const b = this.history[this.history.length - 1];
      const travel = Math.hypot(b.x - a.x, b.y - a.y);
      const minStroke = Math.max(7, spriteSize * 0.105);
      const dir = Math.sign(b.x - a.x) || Math.sign(b.y - a.y);
      if (dir !== 0 && dir !== this.lastDir) this.strokeLen = 0;
      if (travel > 0.4) this.strokeLen += travel;
      this.lastDir = dir;
      stroking = this.strokeLen >= minStroke;
    } else {
      this.strokeLen = 0;
    }

    if (stroking) this.irritation = Math.min(1, this.irritation + 0.018);
    else this.irritation = Math.max(0, this.irritation - 0.012);

    return {
      stroking,
      zone,
      irritation: this.irritation,
      warned: this.irritation > 0.55,
    };
  }
}