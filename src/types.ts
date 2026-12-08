export type EncoderMode = "normal" | "fine" | "ultra";

export interface FixtureSnapshot {
  slot: number;
  id: string;
  label: string;
  selected: boolean;
  patched: boolean;
  pan: number;
  tilt: number;
  dimmer: number;
  color: [number, number, number];
}

export interface OutputStatus {
  armed: boolean;
  blackout: boolean;
  playing: boolean;
  target: string;
  portAddress: number;
  compatZero: boolean;
  sequence: number;
  sentFrames: number;
  lastError: string | null;
}

export interface PatchChannel {
  channel: number;
  name: string;
  kind: string;
  merge: string;
  slope: number;
}

export interface PatchedFixture {
  slot: number;
  label: string;
  patched: boolean;
  profileId: string;
  profileName: string;
  footprint: number;
  start: number;
  end: number;
  channels?: PatchChannel[];
}

export interface ChannelRow {
  channel: number;
  address: number;
  name: string;
  kind: string;
  merge: string;
  slope: number;
  value: number;
  edited: boolean;
}

export interface SceneTiming {
  mode: number;
  hwMs: number;
  hfMs: number;
  lwMs: number;
  lfMs: number;
}

export interface ChaseTiming {
  hwMs: number;
  hfMs: number;
  lwMs: number;
  lfMs: number;
  link: boolean;
}

export interface ChaseOptions {
  loopPlayback: boolean;
  skipFirst: number;
}

export interface ChaseSnapshot {
  slot: number;
  steps: number;
  currentStep: number;
  playing: boolean;
  waitingLink: boolean;
  finished: boolean;
  timing: ChaseTiming;
  options: ChaseOptions;
  stepTiming: ChaseTiming | null;
  connected: boolean;
  tempo: number;
}

export interface SlotShapeSnapshot {
  slot: number;
  shapeIndex: number;
  kind: string;
  targets: number[];
  sizeStatic: boolean;
  speedStatic: boolean;
}

export interface ShapeSnapshot {
  id: number;
  kind: string;
  params: ShapeParams;
  playing: boolean;
  targets: number[];
  owner: string;
  selected: boolean;
}

export interface FrameSnapshot {
  frameId: number;
  fixtures: FixtureSnapshot[];
  dmx: number[];
  output: OutputStatus;
  pageCount: number;
  activePage: number;
  channelBank: number;
  activeGroup: number;
  encoderMode: EncoderMode;
  master: number;
  playbackLevels: number[];
  recordedSlots: boolean[];
  playbackKinds: string[];
  programmerActive: boolean;
  channelValues: number[];
  patches: PatchedFixture[];
  channelRows: ChannelRow[];
  recordMode: string;
  shapes: ShapeSnapshot[];
  selectedShape: number | null;
  faderLabels: string[];
  faderValues: number[];
  faderEdits: boolean[];
  timings: SceneTiming[];
  chases: ChaseSnapshot[];
  slotShapes: SlotShapeSnapshot[];
}

export type ShapeInterleave = "none" | "even" | "odd";
export type ShapeDirection = "left" | "right" | "bounce" | "cross";

export interface ShapeParams {
  speed: number;
  bpm: number | null;
  size: number;
  spread: number;
  repeat: number;
  interleave: ShapeInterleave;
  direction: ShapeDirection;
  amplitude: number;
}

export const SHAPE_KINDS = [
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
] as const;

export type ShapeKind = (typeof SHAPE_KINDS)[number];

export const SHAPE_CATEGORIES = ["Tilt/Pan", "Dimmer", "RGB", "Color"] as const;
export type ShapeCategory = (typeof SHAPE_CATEGORIES)[number];

export type ConsoleSlotAction =
  | "record"
  | "merge"
  | "replace"
  | "include"
  | "copy"
  | "move"
  | "delete"
  | "off";
export type RecordMode = "channel" | "fixture";

export interface ProfileChannel {
  kind: string;
  name: string;
  htp: boolean;
}

export interface FixtureProfile {
  id: string;
  name: string;
  channels: ProfileChannel[];
}

export type RunCommand = <T>(
  key: string,
  action: () => Promise<T>,
) => Promise<T | undefined>;

export function getSelectedShape(frame: FrameSnapshot | null): ShapeSnapshot | null {
  if (!frame) return null;
  return (
    frame.shapes.find((shape) => shape.id === frame.selectedShape) ??
    frame.shapes.find((shape) => shape.selected) ??
    frame.shapes[0] ??
    null
  );
}

export function isFrameSnapshot(value: unknown): value is FrameSnapshot {
  if (typeof value !== "object" || value === null) return false;
  const candidate = value as Partial<FrameSnapshot>;
  return (
    typeof candidate.frameId === "number" &&
    Array.isArray(candidate.fixtures) &&
    Array.isArray(candidate.dmx) &&
    Array.isArray(candidate.patches) &&
    Array.isArray(candidate.shapes) &&
    Array.isArray(candidate.channelRows) &&
    Array.isArray(candidate.faderLabels) &&
    Array.isArray(candidate.faderValues) &&
    Array.isArray(candidate.recordedSlots) &&
    Array.isArray(candidate.playbackKinds) &&
    Array.isArray(candidate.playbackLevels) &&
    typeof candidate.output === "object" &&
    candidate.output !== null
  );
}
