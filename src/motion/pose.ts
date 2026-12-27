export type PoseId =
  | "idle"
  | "walk"
  | "run"
  | "sniff"
  | "sit"
  | "left"
  | "right"
  | "both"
  | "yarn"
  | "roll"
  | "lie"
  | "sleep"
  | "stretch"
  | "meow"
  | "purr"
  | "dizzy"
  | "creep"
  | "trot"
  | "sprint"
  | "brake"
  | "pivot"
  | "groom"
  | "loading"
  | "wake";

export type Clip = { frames: number; seconds: number; loop: boolean };

export const POSE_CLIPS: Record<PoseId, Clip> = {
  creep: { frames: 24, seconds: 1.32, loop: true },
  trot: { frames: 16, seconds: 0.55, loop: true },
  sprint: { frames: 12, seconds: 0.32, loop: true },
  brake: { frames: 12, seconds: 0.32, loop: false },
  pivot: { frames: 12, seconds: 0.27, loop: false },
  groom: { frames: 192, seconds: 9.6, loop: false },
  idle: { frames: 32, seconds: 4.0, loop: true },
  loading: { frames: 32, seconds: 3.2, loop: true },
  wake: { frames: 42, seconds: 2.8, loop: false },
  walk: { frames: 16, seconds: 0.72, loop: true },
  run: { frames: 12, seconds: 0.44, loop: true },
  sniff: { frames: 20, seconds: 1.05, loop: false },
  left: { frames: 16, seconds: 0.42, loop: false },
  right: { frames: 16, seconds: 0.42, loop: false },
  both: { frames: 20, seconds: 0.52, loop: false },
  yarn: { frames: 16, seconds: 0.72, loop: true },
  roll: { frames: 24, seconds: 0.64, loop: true },
  sleep: { frames: 32, seconds: 3.6, loop: true },
  stretch: { frames: 24, seconds: 2.8, loop: true },
  meow: { frames: 28, seconds: 1.1, loop: false },
  dizzy: { frames: 48, seconds: 3.6, loop: false },
  sit: { frames: 32, seconds: 4.0, loop: true },
  purr: { frames: 40, seconds: 2.6, loop: false },
  lie: { frames: 32, seconds: 2.1, loop: false },
};

export function isGait(p: PoseId): boolean {
  return p === "creep" || p === "walk" || p === "trot" || p === "run" || p === "sprint";
}

export function isPaw(p: PoseId): boolean {
  return p === "left" || p === "right" || p === "both";
}

export function isAtRest(p: PoseId): boolean {
  return p === "sit" || p === "groom" || p === "lie" || p === "sleep";
}

export function poseProgress(pose: PoseId, seconds: number): number {
  const clip = POSE_CLIPS[pose];
  const x = Math.max(0, seconds) / clip.seconds;
  return clip.loop ? x % 1 : Math.min(1, x);
}