const clampUnit = (value: number) => {
  if (Number.isNaN(value)) return 0.5;
  return Math.min(1, Math.max(0, value));
};
const smoothstep = (edge0: number, edge1: number, x: number) => {
  const t = clampUnit((x - edge0) / (edge1 - edge0));
  return t * t * (3 - 2 * t);
};

const FIXTURE_COUNT = 16;
export const DEFAULT_VISIBLE_FIXTURE_COUNT = 12;
const STAGE_DIMMER_THRESHOLD = 0.001;
const isFiniteTuple = (values: readonly number[]) => values.length === 3 && values.every(Number.isFinite);

export function isDefaultStageFixtureSlot(slot: number): boolean {
  return Number.isInteger(slot) && slot >= 1 && slot <= DEFAULT_VISIBLE_FIXTURE_COUNT;
}

export function isStageFixtureLit(slot: number, dimmer: number): boolean {
  if (!Number.isInteger(slot) || slot < 1 || slot > FIXTURE_COUNT) return false;
  return Number.isFinite(dimmer) && dimmer > STAGE_DIMMER_THRESHOLD;
}

export type CameraPreset = "front" | "side" | "top";

export interface CameraPose {
  yaw: number;
  pitch: number;
  radius: number;
}

export const CAMERA_PRESETS: Record<CameraPreset, CameraPose> = {
  front: { yaw: 0, pitch: 0.03, radius: 18 },
  side: { yaw: 0.9, pitch: 0.28, radius: 20 },
  top: { yaw: 0, pitch: 1.1, radius: 22 },
};

export const STAGE_FLOOR_Y = -1.5;
export const BEAM_LENGTH = 24;
export const BEAM_BASE_RADIUS = 0.095;
export const BEAM_END_RADIUS = 0.88;

export interface FloorSpotProjection {
  x: number;
  z: number;
  yaw: number;
  minorRadius: number;
  majorRadius: number;
  intensity: number;
}

export function fixturePosition(index: number): [number, number, number] {
  const safeIndex = Number.isFinite(index) ? Math.trunc(index) : index === Number.POSITIVE_INFINITY ? FIXTURE_COUNT - 1 : 0;
  const boundedIndex = Math.min(FIXTURE_COUNT - 1, Math.max(0, safeIndex));
  const x = boundedIndex < 12 ? boundedIndex - 5.5 : [-7.5, -6.5, 6.5, 7.5][boundedIndex - 12];
  return [x * 0.38, 1.7, -5];
}

export function beamDirection(pan: number, tilt: number): [number, number, number] {
  const yaw = (clampUnit(pan) - 0.5) * 0.17;
  const pitch = (clampUnit(tilt) - 0.5) * 2.4 + 0.16;
  const horizontal = Math.cos(pitch);
  return [Math.sin(yaw) * horizontal, Math.sin(pitch), Math.cos(yaw) * horizontal];
}

export function projectBeamFloorSpot(
  origin: readonly [number, number, number],
  direction: readonly [number, number, number],
  floorY = STAGE_FLOOR_Y,
  maxLength = BEAM_LENGTH,
  baseRadius = BEAM_BASE_RADIUS,
  endRadius = BEAM_END_RADIUS,
): FloorSpotProjection | null {
  const [ox, oy, oz] = origin;
  const [dx, dy, dz] = direction;
  if (
    !isFiniteTuple(origin)
    || !isFiniteTuple(direction)
    || !Number.isFinite(floorY)
    || !Number.isFinite(maxLength)
    || !Number.isFinite(baseRadius)
    || !Number.isFinite(endRadius)
    || maxLength <= 0
    || baseRadius <= 0
    || endRadius <= 0
    || oy <= floorY
    || dy >= -0.02
  ) return null;

  const distance = (floorY - oy) / dy;
  if (!Number.isFinite(distance) || distance <= 0 || distance > maxLength * 1.35) {
    return null;
  }

  const along = Math.min(1.25, distance / maxLength);
  const perpRadius = baseRadius + (endRadius - baseRadius) * along;
  const sinIncidence = Math.max(0.24, -dy);
  const minorRadius = perpRadius * 1.18;
  const majorRadius = (perpRadius / sinIncidence) * 1.18;

  const distanceFade = 1 - smoothstep(maxLength * 0.55, maxLength * 1.3, distance);
  const incidenceFade = Math.min(1, Math.pow(-dy, 0.35) * 1.15);
  const intensity = clampUnit(distanceFade * incidenceFade);
  if (intensity <= 0.005) return null;

  return {
    x: ox + dx * distance,
    z: oz + dz * distance,
    yaw: Math.atan2(dx, dz),
    minorRadius,
    majorRadius,
    intensity,
  };
}
