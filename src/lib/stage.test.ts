import { describe, expect, it } from "vitest";
import {
  BEAM_BASE_RADIUS,
  BEAM_END_RADIUS,
  CAMERA_PRESETS,
  DEFAULT_VISIBLE_FIXTURE_COUNT,
  STAGE_FLOOR_Y,
  beamDirection,
  fixturePosition,
  isDefaultStageFixtureSlot,
  isStageFixtureLit,
  projectBeamFloorSpot,
} from "./stage";

describe("stage fixture calibration", () => {
  it("places the twelve demo fixtures symmetrically on one rear line", () => {
    const first = fixturePosition(0);
    const last = fixturePosition(11);
    expect(first[0]).toBeLessThan(0);
    expect(last[0]).toBe(-first[0]);
    expect(first.slice(1)).toEqual(last.slice(1));
  });

  it("points a centered fixture toward the audience with a unit direction", () => {
    const direction = beamDirection(0.5, 0.5);
    expect(direction[0]).toBeCloseTo(0);
    expect(direction[1]).toBeGreaterThan(0);
    expect(direction[2]).toBeGreaterThan(0.9);
    expect(Math.hypot(...direction)).toBeCloseTo(1);
  });

  it("keeps the additional four fixtures balanced outside the twelve demo fixtures", () => {
    const positions = Array.from({ length: 16 }, (_, index) => fixturePosition(index)[0]);
    expect(positions.reduce((sum, value) => sum + value, 0)).toBeCloseTo(0);
    expect(new Set(positions).size).toBe(16);
  });

  it("renders only the first twelve slots in the startup stage fan", () => {
    expect(DEFAULT_VISIBLE_FIXTURE_COUNT).toBe(12);
    expect(Array.from({ length: 16 }, (_, index) => isStageFixtureLit(
      index + 1,
      index < DEFAULT_VISIBLE_FIXTURE_COUNT ? 1 : 0,
    ))).toEqual([
      true, true, true, true, true, true, true, true,
      true, true, true, true, false, false, false, false,
    ]);
    expect(isStageFixtureLit(13, 0.9)).toBe(true);
    expect(isDefaultStageFixtureSlot(12)).toBe(true);
    expect(isDefaultStageFixtureSlot(13)).toBe(false);
  });

  it("mirrors the fan when pan is mirrored", () => {
    const left = beamDirection(0.15, 0.5);
    const right = beamDirection(0.85, 0.5);
    expect(left[0]).toBeCloseTo(-right[0]);
    expect(left[1]).toBeCloseTo(right[1]);
    expect(left[2]).toBeCloseTo(right[2]);
  });

  it("keeps the startup fan inside the reference stage width", () => {
    const left = beamDirection(0.08, 0.5);
    const right = beamDirection(0.92, 0.5);
    expect(Math.abs(left[0] / left[2])).toBeLessThan(0.075);
    expect(Math.abs(right[0] / right[2])).toBeLessThan(0.075);
    expect(left[0]).toBeCloseTo(-right[0]);
    expect(left[2]).toBeGreaterThan(0.9);
  });

  it("keeps out of range incoming positions finite and normalized", () => {
    for (const [pan, tilt] of [[-2, 5], [3, -1]]) {
      const direction = beamDirection(pan, tilt);
      expect(direction.every(Number.isFinite)).toBe(true);
      expect(Math.hypot(...direction)).toBeCloseTo(1);
    }
  });

  it("projects an elongated elliptical floor spot when beams point downward", () => {
    const origin = fixturePosition(5);
    const direction = beamDirection(0.5, 0.25);
    const spot = projectBeamFloorSpot(origin, direction);
    expect(spot).not.toBeNull();
    if (!spot) return;
    expect(spot.z).toBeGreaterThan(origin[2]);
    expect(spot.majorRadius).toBeGreaterThan(spot.minorRadius);
    expect(spot.minorRadius).toBeGreaterThan(BEAM_BASE_RADIUS);
    expect(spot.intensity).toBeGreaterThan(0.2);
    expect(spot.intensity).toBeLessThanOrEqual(1);
    expect(STAGE_FLOOR_Y).toBe(-1.5);
    expect(BEAM_END_RADIUS).toBeGreaterThan(BEAM_BASE_RADIUS);
  });

  it("omits floor spot projection for upward or horizontal beams", () => {
    const origin = fixturePosition(0);
    expect(projectBeamFloorSpot(origin, beamDirection(0.5, 0.5))).toBeNull();
    expect(projectBeamFloorSpot(origin, [0, 0, 1])).toBeNull();
    expect(CAMERA_PRESETS.front.pitch).toBeCloseTo(0.03);
  });

  it("clamps invalid fixture indices to finite fixture slots", () => {
    expect(fixturePosition(Number.NaN)).toEqual(fixturePosition(0));
    expect(fixturePosition(Number.NEGATIVE_INFINITY)).toEqual(fixturePosition(0));
    expect(fixturePosition(-1)).toEqual(fixturePosition(0));
    expect(fixturePosition(Number.POSITIVE_INFINITY)).toEqual(fixturePosition(15));
    expect(fixturePosition(16)).toEqual(fixturePosition(15));
    for (const index of [Number.NaN, Number.NEGATIVE_INFINITY, -1, 16, Number.POSITIVE_INFINITY]) {
      expect(fixturePosition(index).every(Number.isFinite)).toBe(true);
    }
  });

  it("keeps beam directions finite for non-finite controls", () => {
    for (const [pan, tilt] of [
      [Number.NaN, 0.5],
      [0.5, Number.NaN],
      [Number.POSITIVE_INFINITY, Number.NEGATIVE_INFINITY],
    ]) {
      const direction = beamDirection(pan, tilt);
      expect(direction.every(Number.isFinite)).toBe(true);
      expect(Math.hypot(...direction)).toBeCloseTo(1);
    }
  });

  it("rejects non-finite floor spot inputs and invalid projection bounds", () => {
    const origin = fixturePosition(5);
    const direction = beamDirection(0.5, 0.25);
    const invalidProjections = [
      projectBeamFloorSpot([Number.NaN, origin[1], origin[2]], direction),
      projectBeamFloorSpot(origin, [Number.NaN, direction[1], direction[2]]),
      projectBeamFloorSpot(origin, direction, Number.NaN),
      projectBeamFloorSpot(origin, direction, STAGE_FLOOR_Y, Number.NaN),
      projectBeamFloorSpot(origin, direction, STAGE_FLOOR_Y, Number.POSITIVE_INFINITY),
      projectBeamFloorSpot(origin, direction, STAGE_FLOOR_Y, 24, Number.NaN),
      projectBeamFloorSpot(origin, direction, STAGE_FLOOR_Y, 24, Number.POSITIVE_INFINITY),
      projectBeamFloorSpot(origin, direction, STAGE_FLOOR_Y, 24, 0),
      projectBeamFloorSpot(origin, direction, STAGE_FLOOR_Y, 24, BEAM_BASE_RADIUS, -1),
    ];
    expect(invalidProjections.every((projection) => projection === null)).toBe(true);
  });
});
