import { clamp } from "./format";
import {
  displayToSize,
  displayToSpread,
  REPEAT_MAX,
  REPEAT_MIN,
  repeatToDegrees,
  sizeToDisplay,
  spreadToDisplay,
} from "./shapes";
import type {
  ConsoleSlotAction,
  EncoderMode,
  PatchedFixture,
  ShapeCategory,
  ShapeParams,
} from "../types";

export type DisplayView =
  | { kind: "home" }
  | { kind: "record" }
  | { kind: "record-chase" }
  | { kind: "record-choice"; slot: number }
  | { kind: "off" }
  | { kind: "operation-pick" }
  | { kind: "operation"; action: ConsoleSlotAction; source?: number }
  | { kind: "shape-menu" }
  | { kind: "shape-category" }
  | { kind: "shape-edit"; category: ShapeCategory }
  | { kind: "shape-params"; category: ShapeCategory }
  | { kind: "shape-list" }
  | { kind: "patch" }
  | { kind: "time" }
  | { kind: "setup" };

export type EncoderPair = "pan-tilt" | "size-speed" | "rep-spr";
export type EncoderTarget = "pan" | "tilt" | "size" | "speed" | "repeat" | "spread";

export const HOME_VIEW: DisplayView = { kind: "home" };

export function formatDmxAddress(address: number): string {
  return String(Math.round(clamp(address, 1, 256))).padStart(3, "0");
}

export function pageNumbers(pageCount: number): number[] {
  const count = pageCount === 6 ? 6 : 5;
  return Array.from({ length: count }, (_, index) => index + 1);
}

export function firstFreeStart(patches: PatchedFixture[], footprint: number): number | null {
  const end = 256 - footprint + 1;
  for (let start = 1; start <= end; start += 1) {
    const candidateEnd = start + footprint - 1;
    const overlaps = patches.some(
      (patch) =>
        patch.patched && start <= patch.end && patch.start <= candidateEnd,
    );
    if (!overlaps) return start;
  }
  return null;
}

export interface PanelPosition {
  x: number;
  y: number;
}

export const PANEL_VISIBLE_STRIP = 64;
export const PANEL_VISIBLE_STRIP_X = 160;
export const PANEL_MIN_HEIGHT = 240;

export function clampPanelPosition(
  value: PanelPosition,
  viewport: { width: number; height: number },
  panel: { width: number; height: number },
): PanelPosition {
  const minX = -(panel.width - PANEL_VISIBLE_STRIP_X);
  const maxX = viewport.width - PANEL_VISIBLE_STRIP_X;
  const maxY = Math.max(0, viewport.height - PANEL_VISIBLE_STRIP);
  return {
    x: Math.round(clamp(value.x, minX, maxX)),
    y: Math.round(clamp(value.y, 0, maxY)),
  };
}

export function clampPanelHeight(height: number, viewportHeight: number): number {
  return Math.round(clamp(height, PANEL_MIN_HEIGHT, Math.max(PANEL_MIN_HEIGHT, viewportHeight)));
}

export function nextEncoderPair(pair: EncoderPair): EncoderPair {
  if (pair === "pan-tilt") return "size-speed";
  if (pair === "size-speed") return "rep-spr";
  return "pan-tilt";
}

export function viewBack(view: DisplayView): DisplayView {
  switch (view.kind) {
    case "record-choice":
      return { kind: "record" };
    case "shape-params":
      return { kind: "shape-edit", category: view.category };
    case "shape-edit":
      return { kind: "shape-category" };
    case "shape-category":
      return { kind: "shape-menu" };
    case "shape-menu":
    case "shape-list":
    case "patch":
    case "record":
    case "record-chase":
    case "operation-pick":
    case "operation":
    case "time":
    case "setup":
      return HOME_VIEW;
    default:
      return HOME_VIEW;
  }
}

export function encoderTargets(pair: EncoderPair): [EncoderTarget, EncoderTarget] {
  if (pair === "size-speed") return ["size", "speed"];
  if (pair === "rep-spr") return ["repeat", "spread"];
  return ["pan", "tilt"];
}

export function encoderTargetLabel(target: EncoderTarget): string {
  switch (target) {
    case "pan":
      return "PAN";
    case "tilt":
      return "TILT";
    case "size":
      return "SIZE";
    case "speed":
      return "BPM";
    case "repeat":
      return "REP";
    case "spread":
      return "SPR";
  }
}

export function encoderDisplayValue(
  target: EncoderTarget,
  params: ShapeParams,
  pan: number | null,
  tilt: number | null,
): string {
  switch (target) {
    case "pan":
      return pan === null ? "-----" : String(Math.round(clamp(pan, 0, 65535)));
    case "tilt":
      return tilt === null ? "-----" : String(Math.round(clamp(tilt, 0, 65535)));
    case "size":
      return `${sizeToDisplay(params.size)}/255`;
    case "speed":
      return `${Number((params.bpm ?? 6).toFixed(2))} BPM`;
    case "repeat":
      return `${repeatToDegrees(params.repeat)}/360`;
    case "spread":
      return `${spreadToDisplay(params.spread)}/63`;
  }
}

export function encoderPlateValue(
  target: EncoderTarget,
  params: ShapeParams,
  pan: number | null,
  tilt: number | null,
): string {
  switch (target) {
    case "pan":
      return pan === null ? "-----" : String(Math.round(clamp(pan, 0, 65535)));
    case "tilt":
      return tilt === null ? "-----" : String(Math.round(clamp(tilt, 0, 65535)));
    case "size":
      return String(sizeToDisplay(params.size));
    case "speed":
      return String(Number((params.bpm ?? 6).toFixed(2)));
    case "repeat":
      return String(repeatToDegrees(params.repeat));
    case "spread":
      return String(spreadToDisplay(params.spread));
  }
}

function precision(value: number, digits: number): number {
  const factor = 10 ** digits;
  return Math.round(value * factor) / factor;
}

export type ChannelMergeMode = "auto" | "htp" | "ltp";

export function nextChannelMergeMode(mode: string): ChannelMergeMode {
  if (mode === "auto") return "htp";
  if (mode === "htp") return "ltp";
  return "auto";
}

export const CHANNEL_SLOPE_LABELS = ["LINEAR", "EASE IN", "EASE OUT", "SMOOTH"] as const;

export function channelSlopeLabel(slope: number): string {
  if (!Number.isInteger(slope) || slope < 0 || slope >= CHANNEL_SLOPE_LABELS.length) {
    return CHANNEL_SLOPE_LABELS[0];
  }
  return CHANNEL_SLOPE_LABELS[slope];
}

export function nextChannelSlope(slope: number): number {
  if (!Number.isInteger(slope) || slope < 0 || slope >= CHANNEL_SLOPE_LABELS.length) {
    return 0;
  }
  return (slope + 1) % CHANNEL_SLOPE_LABELS.length;
}

export const CHASE_TEMPO_MIN = 0.25;
export const CHASE_TEMPO_MAX = 4;

export function chaseTempoStep(tempo: number, sign: 1 | -1, mode: EncoderMode): number {
  const step = mode === "normal" ? 0.05 : mode === "fine" ? 0.01 : 0.005;
  const base = Number.isFinite(tempo) ? tempo : 1;
  return precision(clamp(base + sign * step, CHASE_TEMPO_MIN, CHASE_TEMPO_MAX), 3);
}

export function formatTempoPercent(tempo: number): string {
  const base = Number.isFinite(tempo) ? tempo : 1;
  return `${Math.round(base * 100)}%`;
}

export function applyEncoderStep(
  params: ShapeParams,
  target: EncoderTarget,
  sign: 1 | -1,
  mode: EncoderMode,
): ShapeParams {
  const scale = mode === "normal" ? 1 : mode === "fine" ? 0.1 : 0.01;
  switch (target) {
    case "size":
      return {
        ...params,
        size: displayToSize(precision(sizeToDisplay(params.size) + sign * scale, 2)),
      };
    case "speed":
      return { ...params, bpm: precision(clamp((params.bpm ?? 6) + sign * scale, 1, 240), 2) };
    case "repeat":
      return {
        ...params,
        repeat: Math.round(clamp(params.repeat + sign, REPEAT_MIN, REPEAT_MAX)),
      };
    case "spread":
      return {
        ...params,
        spread: displayToSpread(precision(spreadToDisplay(params.spread) + sign * scale, 2)),
      };
    default:
      return params;
  }
}
