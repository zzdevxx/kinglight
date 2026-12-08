import { Channel, invoke } from "@tauri-apps/api/core";
import type {
  ChaseOptions,
  ChaseTiming,
  EncoderMode,
  FixtureProfile,
  FrameSnapshot,
  RecordMode,
  SceneTiming,
  ShapeParams,
} from "./types";

export async function subscribeFrames(
  onFrame: (snapshot: FrameSnapshot) => void,
): Promise<() => void> {
  const channel = new Channel<FrameSnapshot>();
  channel.onmessage = onFrame;
  await invoke<void>("subscribe_frames", { onFrame: channel });
  return () => {
    channel.onmessage = () => undefined;
  };
}

export const commands = {
  getSnapshot: () => invoke<FrameSnapshot>("get_snapshot"),

  selectFixture: (slot: number) =>
    invoke<FrameSnapshot>("select_fixture", { slot }),

  setGroup: (group: number) =>
    invoke<FrameSnapshot>("set_group", { group }),

  setPage: (page: number) =>
    invoke<FrameSnapshot>("set_page", { page }),

  setPageCount: (pageCount: number) =>
    invoke<FrameSnapshot>("set_page_count", { pageCount }),

  setBank: (bank: number) =>
    invoke<FrameSnapshot>("set_bank", { bank }),

  setFader: (attribute: string, value: number) =>
    invoke<FrameSnapshot>("set_fader", { attribute, value }),

  setRecordMode: (mode: RecordMode) =>
    invoke<FrameSnapshot>("set_record_mode", { mode }),

  applyPatch: (slot: number, profileId: string, start: number) =>
    invoke<FrameSnapshot>("apply_patch", { slot, profileId, start }),

  clearPatch: (slot: number) =>
    invoke<FrameSnapshot>("clear_patch", { slot }),

  listProfiles: () => invoke<FixtureProfile[]>("list_profiles"),

  setPlayback: (slot: number, value: number) =>
    invoke<FrameSnapshot>("set_playback", { slot, value }),

  setFlash: (slot: number, active: boolean) =>
    invoke<FrameSnapshot>("set_flash", { slot, active }),

  togglePlayback: (slot: number) =>
    invoke<FrameSnapshot>("toggle_playback", { slot }),

  setSceneTiming: (slot: number, timing: SceneTiming) =>
    invoke<FrameSnapshot>("set_scene_timing", { slot, timing }),

  setChaseTiming: (slot: number, timing: ChaseTiming, options: ChaseOptions) =>
    invoke<FrameSnapshot>("set_chase_timing", { slot, timing, options }),

  setChaseStepTiming: (slot: number, step: number, timing: ChaseTiming | null) =>
    invoke<FrameSnapshot>("set_chase_step_timing", { slot, step, timing }),

  recordChaseStep: (slot: number) =>
    invoke<FrameSnapshot>("record_chase_step", { slot }),

  setChaseStep: (slot: number, step: number, insert: boolean) =>
    invoke<FrameSnapshot>("set_chase_step", { slot, step, insert }),

  includeChaseStep: (slot: number, step: number) =>
    invoke<FrameSnapshot>("include_chase_step", { slot, step }),

  deleteChaseStep: (slot: number, step: number) =>
    invoke<FrameSnapshot>("delete_chase_step", { slot, step }),

  clearChase: (slot: number) => invoke<FrameSnapshot>("clear_chase", { slot }),

  setChannelMergeMode: (slot: number, channel: number, mode: number) =>
    invoke<FrameSnapshot>("set_channel_merge_mode", { slot, channel, mode }),

  setChannelSlope: (slot: number, channel: number, slope: number) =>
    invoke<FrameSnapshot>("set_channel_slope", { slot, channel, slope }),

  mergeChaseStep: (slot: number, step: number) =>
    invoke<FrameSnapshot>("merge_chase_step", { slot, step }),

  connectChase: (slot: number) =>
    invoke<FrameSnapshot>("connect_chase", { slot }),

  setChaseTempo: (slot: number, tempo: number) =>
    invoke<FrameSnapshot>("set_chase_tempo", { slot, tempo }),

  saveChaseSpeed: (slot: number) =>
    invoke<FrameSnapshot>("save_chase_speed", { slot }),

  chaseAdvance: (slot: number) => invoke<FrameSnapshot>("chase_advance", { slot }),

  setSlotShapePlayback: (
    slot: number,
    shapeIndex: number,
    sizeStatic: boolean,
    speedStatic: boolean,
  ) =>
    invoke<FrameSnapshot>("set_slot_shape_playback", {
      slot,
      shapeIndex,
      sizeStatic,
      speedStatic,
    }),

  wipeData: (scope: "playback" | "all") =>
    invoke<FrameSnapshot>("wipe_data", { scope }),

  consoleAction: (action: string, slot?: number, source?: number) =>
    invoke<FrameSnapshot>("console_action", {
      action,
      slot: slot ?? null,
      source: source ?? null,
    }),

  setEncoder: (axis: "a" | "b", delta: number, mode: EncoderMode) =>
    invoke<FrameSnapshot>("set_encoder", { axis, delta, mode }),

  setEncoderMode: (mode: EncoderMode) =>
    invoke<FrameSnapshot>("set_encoder", { axis: "a", delta: 0, mode }),

  setShape: (kind: string, params: ShapeParams, shapeId?: number) =>
    invoke<FrameSnapshot>("set_shape", {
      kind,
      params,
      shapeId: shapeId ?? null,
    }),

  addShape: (kind: string, params: ShapeParams) =>
    invoke<FrameSnapshot>("add_shape", { kind, params }),

  selectShape: (shapeId: number) =>
    invoke<FrameSnapshot>("select_shape", { shapeId }),

  deleteShape: (shapeId: number) =>
    invoke<FrameSnapshot>("delete_shape", { shapeId }),

  shapePlay: (active: boolean, shapeId?: number) =>
    invoke<FrameSnapshot>("shape_play", {
      active,
      shapeId: shapeId ?? null,
    }),

  setBlackout: (active: boolean) =>
    invoke<FrameSnapshot>("set_blackout", { active }),

  toggleBlackout: () => invoke<FrameSnapshot>("toggle_blackout"),

  setPlaying: (active: boolean) =>
    invoke<FrameSnapshot>("set_playing", { active }),

  configureOutput: (
    target: string,
    portAddress: number,
    compatZero: boolean,
  ) =>
    invoke<FrameSnapshot>("configure_output", {
      target,
      portAddress,
      compatZero,
    }),

  armOutput: () => invoke<FrameSnapshot>("arm_output"),

  stopOutput: () => invoke<FrameSnapshot>("stop_output"),

  saveShow: (name: string) => invoke<string>("save_show", { name }),

  loadShow: (name: string) => invoke<FrameSnapshot>("load_show", { name }),

  listShows: () => invoke<string[]>("list_shows"),

  deleteShow: (name: string) => invoke<string>("delete_show", { name }),
};
