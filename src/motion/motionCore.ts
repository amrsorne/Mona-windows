import { bound } from "../shared/math";

export function maxSpeed(size: number): number {
  return bound(600 * Math.sqrt(Math.max(1, size) / 78), 360, 1050);
}

export function maxAcceleration(size: number): number {
  return maxSpeed(size) * 5;
}

export const AUTOMATIC_NAP = -1;
export const USUAL_NAP = 4.3;