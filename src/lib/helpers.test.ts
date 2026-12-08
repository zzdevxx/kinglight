import { describe, expect, it } from "vitest";
import {
  applyEncoderStep,
  channelSlopeLabel,
  chaseTempoStep,
  clampPanelHeight,
  clampPanelPosition,
  encoderDisplayValue,
  encoderPlateValue,
  encoderTargets,
  firstFreeStart,
  formatDmxAddress,
  formatTempoPercent,
  HOME_VIEW,
  nextChannelMergeMode,
  nextChannelSlope,
  nextEncoderPair,
  pageNumbers,
  viewBack,
} from "./console";
import { faderDefinitions } from "./faders";
import { byteTo16, clamp16, formatChannelValue, formatError } from "./format";
import {
  categoryForKind,
  defaultShapeParams,
  degreesToRepeat,
  displayToSize,
  displayToSpread,
  kindsForCategory,
  primaryKindForCategory,
  repeatToDegrees,
  shapeCategoryList,
  shapeKindList,
  shapeLabel,
  shapeMenuLabel,
  sizeToDisplay,
  spreadToDisplay,
} from "./shapes";
import { SHAPE_KINDS } from "../types";

describe("panel position", () => {
  it("lets the panel slide down until only a 64px strip stays visible to open the preview", () => {
    expect(
      clampPanelPosition({ x: -20, y: 9999 }, { width: 1000, height: 700 }, { width: 300, height: 500 }),
    ).toEqual({ x: -20, y: 636 });
    expect(
      clampPanelPosition({ x: 5000, y: -1 }, { width: 1000, height: 700 }, { width: 300, height: 500 }),
    ).toEqual({ x: 840, y: 0 });
    expect(
      clampPanelPosition({ x: -9999, y: 9999 }, { width: 1000, height: 700 }, { width: 300, height: 500 }),
    ).toEqual({ x: -140, y: 636 });
  });

  it("clamps panel height between the minimum and the viewport height", () => {
    expect(clampPanelHeight(10, 700)).toBe(240);
    expect(clampPanelHeight(9999, 700)).toBe(700);
    expect(clampPanelHeight(100, 200)).toBe(240);
    expect(clampPanelHeight(400, 700)).toBe(400);
  });
});

describe("shape helpers", () => {
  it("keeps the eleven contract shape names in order", () => {
    expect(shapeKindList()).toEqual([...SHAPE_KINDS]);
    expect(shapeKindList()).toEqual([
      "Circle",
      "CircleTwoWay",
      "Figure8",
      "Spiral",
      "Square",
      "Diamond",
      "PanSwing",
      "TiltSwing",
      "Dimmer",
      "RGB",
      "Color",
    ]);
  });

  it("uses the original console labels", () => {
    expect(SHAPE_KINDS.map(shapeLabel)).toEqual([
      "Circle",
      "Circle2Arah",
      "Figure8",
      "Spiral",
      "Square",
      "Diamond",
      "PanSwing",
      "TiltSwing",
      "Dimmer",
      "RGB",
      "Color",
    ]);
    expect(shapeLabel("CustomShape")).toBe("CustomShape");
    expect(shapeLabel("toString")).toBe("toString");
    expect(shapeLabel("constructor")).toBe("constructor");
  });

  it("groups shapes into the four video categories", () => {
    expect(shapeCategoryList()).toEqual(["Tilt/Pan", "Dimmer", "RGB", "Color"]);
    expect(kindsForCategory("Tilt/Pan")).toHaveLength(8);
    expect(kindsForCategory("Dimmer")).toEqual(["Dimmer"]);
    expect(categoryForKind("RGB")).toBe("RGB");
    expect(categoryForKind("Unknown")).toBe("Tilt/Pan");
  });

  it("chooses a native kind for every category press", () => {
    expect(primaryKindForCategory("Tilt/Pan")).toBe("Circle");
    expect(primaryKindForCategory("Tilt/Pan", "PanSwing")).toBe("PanSwing");
    expect(primaryKindForCategory("Tilt/Pan", "Dimmer")).toBe("Circle");
    expect(primaryKindForCategory("Dimmer")).toBe("Dimmer");
    expect(primaryKindForCategory("RGB")).toBe("RGB");
    expect(primaryKindForCategory("Color")).toBe("Color");
  });

  it("creates the video defaults for each category", () => {
    expect(defaultShapeParams()).toEqual({
      speed: 1,
      bpm: 6,
      size: 25 / 255,
      spread: 1,
      repeat: 8,
      interleave: "none",
      direction: "left",
      amplitude: 0.5,
    });

    const intensity = defaultShapeParams("Dimmer");
    expect(intensity.bpm).toBe(60);
    expect(intensity.size).toBe(1);
    expect(intensity.repeat).toBe(0);
    expect(intensity.spread).toBe(0);
    expect(defaultShapeParams("RGB")).toEqual(intensity);
    expect(defaultShapeParams("Color")).toEqual(intensity);
  });

  it("maps size, repeat and spread to the display ranges", () => {
    expect(sizeToDisplay(defaultShapeParams().size)).toBe(25);
    expect(repeatToDegrees(8)).toBe(180);
    expect(repeatToDegrees(0)).toBe(0);
    expect(repeatToDegrees(16)).toBe(360);
    expect(degreesToRepeat(180)).toBe(8);
    expect(degreesToRepeat(0)).toBe(0);
    expect(degreesToRepeat(360)).toBe(16);
    expect(spreadToDisplay(defaultShapeParams().spread)).toBe(63);
    expect(displayToSize(255)).toBe(1);
    expect(displayToSpread(63)).toBe(1);
  });
});

describe("value formatting", () => {
  it("maps bytes and clamps 16-bit values", () => {
    expect(byteTo16(0)).toBe(0);
    expect(byteTo16(255)).toBe(65535);
    expect(byteTo16(undefined)).toBe(0);
    expect(clamp16(70000)).toBe(65535);
    expect(clamp16(-4)).toBe(0);
  });

  it("formats DMX channel values with fixed width", () => {
    expect(formatChannelValue(7)).toBe("007");
    expect(formatChannelValue(255)).toBe("255");
    expect(formatChannelValue(undefined)).toBe("---");
  });

  it("formats IPC errors without swallowing context", () => {
    expect(formatError(new Error("arm failed"))).toBe("arm failed");
    expect(formatError("load failed")).toBe("load failed");
    expect(formatError({ code: "INVALID_PATCH" })).toBe('{"code":"INVALID_PATCH"}');
  });
});

describe("fader mapping", () => {
  it("maps bank 1 to channels 1-16 with absolute attributes", () => {
    const first = faderDefinitions("fixture", 1, 1);
    expect(first).toHaveLength(16);
    expect(first[0].attribute).toBe("ch1");
    expect(first[7].attribute).toBe("ch8");
    expect(first[15].attribute).toBe("ch16");
    expect(first.every((strip) => !strip.disabled)).toBe(true);
  });

  it("keeps bank 2 attributes absolute (17-32)", () => {
    const second = faderDefinitions("fixture", 2, 1);
    expect(second[0].channel).toBe(17);
    expect(second[15].channel).toBe(32);
    expect(second[0].attribute).toBe("ch17");
    expect(second[7].attribute).toBe("ch24");
    expect(second[15].attribute).toBe("ch32");
  });

  it("maps playback strips to the active page and slot", () => {
    const strips = faderDefinitions("playback", 1, 3);
    expect(strips).toHaveLength(16);
    expect(strips[0].slot).toBe(1);
    expect(strips[15].slot).toBe(16);
    expect(strips[0].attribute).toBe("playback.3.1");
    expect(strips[0].disabled).toBe(false);
  });
});

describe("console menu helpers", () => {
  it("steps display views back through the shape menu", () => {
    const params = { kind: "shape-params", category: "Tilt/Pan" } as const;
    expect(viewBack(params)).toEqual({ kind: "shape-edit", category: "Tilt/Pan" });
    expect(viewBack(viewBack(params))).toEqual({ kind: "shape-category" });
    expect(viewBack({ kind: "shape-menu" })).toEqual(HOME_VIEW);
  });

  it("assigns encoder pairs and clamps shape parameter ticks", () => {
    expect(encoderTargets("pan-tilt")).toEqual(["pan", "tilt"]);
    expect(encoderTargets("size-speed")).toEqual(["size", "speed"]);
    expect(encoderTargets("rep-spr")).toEqual(["repeat", "spread"]);
    const params = defaultShapeParams();
    expect(sizeToDisplay(applyEncoderStep(params, "size", 1, "normal").size)).toBe(26);
    expect(applyEncoderStep(params, "speed", 1, "fine").bpm).toBe(6.1);
    expect(applyEncoderStep({ ...params, repeat: 16 }, "repeat", 1, "normal").repeat).toBe(16);
    expect(applyEncoderStep({ ...params, repeat: 0 }, "repeat", -1, "normal").repeat).toBe(0);
  });

  it("renders contextual encoder values", () => {
    const params = defaultShapeParams();
    expect(encoderDisplayValue("pan", params, null, null)).toBe("-----");
    expect(encoderDisplayValue("size", params, null, null)).toBe("25/255");
    expect(encoderDisplayValue("repeat", params, null, null)).toBe("180/360");
    expect(encoderDisplayValue("speed", { ...params, bpm: 6.1 }, null, null)).toBe("6.1 BPM");
    expect(encoderDisplayValue("speed", { ...params, bpm: 6.01 }, null, null)).toBe("6.01 BPM");
    expect(
      encoderDisplayValue("repeat", { ...params, repeat: 0 }, null, null),
    ).toBe("0/360");
  });

  it("computes page lists, first free patch start, and address labels", () => {
    expect(pageNumbers(5)).toEqual([1, 2, 3, 4, 5]);
    expect(pageNumbers(6)).toEqual([1, 2, 3, 4, 5, 6]);
    expect(formatDmxAddress(210)).toBe("210");

    const patches = [
      { slot: 1, label: "Unit 01", patched: true, profileId: "mh19-video", profileName: "MH19", footprint: 19, start: 1, end: 19 },
    ];
    expect(firstFreeStart(patches, 19)).toBe(20);
    expect(firstFreeStart(patches, 250)).toBeNull();
  });

  it("formats spaced shape menu labels, encoder plate values, and encoder pair cycling", () => {
    expect(shapeMenuLabel("CircleTwoWay")).toBe("Circle 2 Arah");
    expect(shapeMenuLabel("Figure8")).toBe("Figure 8");
    expect(shapeMenuLabel("PanSwing")).toBe("Pan Swing");
    expect(shapeMenuLabel("TiltSwing")).toBe("Tilt Swing");

    const params = defaultShapeParams();
    expect(encoderPlateValue("pan", params, 32768, 32768)).toBe("32768");
    expect(encoderPlateValue("size", params, null, null)).toBe("25");
    expect(encoderPlateValue("speed", params, null, null)).toBe("6");
    expect(encoderPlateValue("repeat", params, null, null)).toBe("180");
    expect(encoderPlateValue("spread", params, null, null)).toBe("63");

    expect(nextEncoderPair("pan-tilt")).toBe("size-speed");
    expect(nextEncoderPair("size-speed")).toBe("rep-spr");
    expect(nextEncoderPair("rep-spr")).toBe("pan-tilt");
  });

  it("handles fallback page counts and address clamping safely", () => {
    expect(pageNumbers(Number.NaN)).toEqual([1, 2, 3, 4, 5]);
    expect(pageNumbers(0)).toEqual([1, 2, 3, 4, 5]);
    expect(pageNumbers(6)).toEqual([1, 2, 3, 4, 5, 6]);
    expect(formatDmxAddress(0)).toBe("001");
    expect(formatDmxAddress(999)).toBe("256");

    expect(viewBack(HOME_VIEW)).toEqual(HOME_VIEW);
    expect(viewBack({ kind: "setup" })).toEqual(HOME_VIEW);
    expect(viewBack({ kind: "time" })).toEqual(HOME_VIEW);
    expect(viewBack({ kind: "operation", action: "copy" })).toEqual(HOME_VIEW);
  });
});

describe("channel merge, slope, and chase tempo helpers", () => {
  it("cycles channel merge mode auto, htp, ltp and falls back to auto", () => {
    expect(nextChannelMergeMode("auto")).toBe("htp");
    expect(nextChannelMergeMode("htp")).toBe("ltp");
    expect(nextChannelMergeMode("ltp")).toBe("auto");
    expect(nextChannelMergeMode("bogus")).toBe("auto");
  });

  it("cycles channel slope through four curves and labels invalid slope as linear", () => {
    expect(nextChannelSlope(0)).toBe(1);
    expect(nextChannelSlope(3)).toBe(0);
    expect(nextChannelSlope(99)).toBe(0);
    expect(channelSlopeLabel(0)).toBe("LINEAR");
    expect(channelSlopeLabel(1)).toBe("EASE IN");
    expect(channelSlopeLabel(2)).toBe("EASE OUT");
    expect(channelSlopeLabel(3)).toBe("SMOOTH");
    expect(channelSlopeLabel(42)).toBe("LINEAR");
  });

  it("steps chase tempo by encoder resolution and clamps to 0.25..4", () => {
    expect(chaseTempoStep(1, 1, "normal")).toBeCloseTo(1.05, 6);
    expect(chaseTempoStep(1, -1, "fine")).toBeCloseTo(0.99, 6);
    expect(chaseTempoStep(1, 1, "ultra")).toBeCloseTo(1.005, 6);
    expect(chaseTempoStep(4, 1, "normal")).toBe(4);
    expect(chaseTempoStep(0.25, -1, "normal")).toBe(0.25);
    expect(formatTempoPercent(1)).toBe("100%");
    expect(formatTempoPercent(1.25)).toBe("125%");
    expect(formatTempoPercent(0.5)).toBe("50%");
  });
});
