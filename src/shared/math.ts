export type Point = { x: number; y: number };
export type Rect = { x: number; y: number; width: number; height: number };

export function bound(v: number, a = 0, b = 1): number {
  return Math.min(b, Math.max(a, v));
}

export function smooth(t: number): number {
  const u = bound(t);
  return u * u * (3 - 2 * u);
}

export function angle(a: number): number {
  return Math.atan2(Math.sin(a), Math.cos(a));
}

export function distance(p: Point, q: Point): number {
  return Math.hypot(q.x - p.x, q.y - p.y);
}

export function insetRect(r: Rect, dx: number, dy: number): Rect {
  return {
    x: r.x + dx,
    y: r.y + dy,
    width: Math.max(0, r.width - 2 * dx),
    height: Math.max(0, r.height - 2 * dy),
  };
}

export function rectFromWorkArea(work: Electron.Rectangle): Rect {
  return { x: work.x, y: work.y, width: work.width, height: work.height };
}