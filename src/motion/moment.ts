import type { PoseId } from "./pose";

export type Expression = {
  face: { x: number; y: number; z: number; w: number };
  body: { x: number; y: number; z: number; w: number };
  detail: { x: number; y: number; z: number; w: number };
};

export const emptyExpression = (): Expression => ({
  face: { x: 0, y: 0, z: 0, w: 0 },
  body: { x: 0, y: 0, z: 0, w: 0 },
  detail: { x: 0, y: 0, z: 0, w: 0 },
});

export type TrickId =
  | "none"
  | "knead"
  | "peek"
  | "catchAir"
  | "dance"
  | "hug"
  | "bounce"
  | "flop";

export type Moment = {
  pose: PoseId;
  time: number;
  facingLeft: boolean;
  yaw: number;
  previous?: PoseId;
  previousTime: number;
  blend: number;
  strideScale: number;
  lift: number;
  bank: number;
  confusion: number;
  spinSign: number;
  turnPhase: number;
  expression: Expression;
  touchPresence: number;
  edgeLeap: number;
  edgeHeight: number;
  trick: TrickId;
  trickPhase: number;
  trickSide: number;
  scroll: { x: number; y: number; z: number; w: number };
};

export function createMoment(pose: PoseId, time: number, yaw: number): Moment {
  return {
    pose,
    time: Math.max(0, time),
    facingLeft: Math.sin(yaw) < 0,
    yaw,
    previousTime: 0,
    blend: 1,
    strideScale: 1,
    lift: 0,
    bank: 0,
    confusion: 0,
    spinSign: 1,
    turnPhase: 0,
    expression: emptyExpression(),
    touchPresence: 0,
    edgeLeap: -1,
    edgeHeight: 0,
    trick: "none",
    trickPhase: 0,
    trickSide: 1,
    scroll: { x: 0, y: 0, z: 0, w: 0 },
  };
}