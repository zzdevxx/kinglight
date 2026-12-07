import { useEffect, useState } from "react";
import { commands } from "../ipc";
import {
  firstFreeStart,
  formatDmxAddress,
  HOME_VIEW,
  viewBack,
  type DisplayView,
  type EncoderPair,
} from "../lib/console";
import { clamp } from "../lib/format";
import {
  categoryForKind,
  defaultShapeParams,
  degreesToRepeat,
  directionList,
  displayToSize,
  displayToSpread,
  interleaveList,
  kindsForCategory,
  primaryKindForCategory,
  repeatToDegrees,
  shapeCategoryList,
  shapeMenuLabel,
  sizeToDisplay,
  spreadToDisplay,
} from "../lib/shapes";
import {
  getSelectedShape,
  type ChaseOptions,
  type ChaseTiming,
  type FixtureProfile,
  type FrameSnapshot,
  type RunCommand,
  type SceneTiming,
  type ShapeCategory,
  type ShapeDirection,
  type ShapeInterleave,
  type ShapeParams,
} from "../types";

interface DisplayPanelProps {
  frame: FrameSnapshot;
  run: RunCommand;
  view: DisplayView;
  encoderPair: EncoderPair;
  onPair: (pair: EncoderPair) => void;
  onView: (view: DisplayView) => void;
  onSlot: (slot: number) => void;
  onEnter: () => void;
  onConsoleAction: (action: string, slot?: number, source?: number) => void;
  onOpenDialog: (name: "show" | "artnet" | "dmx") => void;
}

type NumericParam = "size" | "bpm" | "repeat" | "spread";

const SHAPE_MENU = [
  { id: "playback-shape", label: "1. PLAYBACK SHAPE" },
  { id: "shape-param", label: "2. SHAPE PARAMETER" },
  { id: "edit-shape", label: "3. EDIT SHAPE" },
  { id: "playback-param", label: "4. PLAYBACK PARAMETER" },
  { id: "delete-shape", label: "5. DELETE / OFF SHAPE" },
  { id: "include-scene", label: "6. INCLUDE SCENE UNTUK EDIT" },
] as const;

const CATEGORY_MENU_LABELS: Record<ShapeCategory, string> = {
  "Tilt/Pan": "1. TILT/PAN SHAPE",
  Dimmer: "2. DIMMER SHAPE",
  RGB: "3. RGB SHAPE",
  Color: "4. COLOR SHAPE",
};

const PILIH_SHAPE_LABELS: Record<ShapeCategory, string> = {
  "Tilt/Pan": "PAN/TILT",
  Dimmer: "DIMMER",
  RGB: "RGB",
  Color: "COLOR",
};

const DIRECTION_LABELS: Record<ShapeDirection, string> = {
  left: "Arah kiri",
  right: "Arah kanan",
  bounce: "Arah bolak balik",
  cross: "Arah silang",
};

const DIRECTION_GLYPHS: Record<ShapeDirection, string> = {
  left: "<-",
  right: "->",
  bounce: "<->",
  cross: "-><-",
};

const INTERLEAVE_LABELS: Record<ShapeInterleave, string> = {
  none: "NONE",
  even: "EVEN",
  odd: "ODD",
};

const PARAM_RANGES: Record<NumericParam, { min: number; max: number; step: number }> = {
  size: { min: 0, max: 255, step: 1 },
  bpm: { min: 1, max: 240, step: 0.1 },
  repeat: { min: 0, max: 360, step: 1 },
  spread: { min: 0, max: 63, step: 1 },
};

export function DisplayPanel({
  frame,
  run,
  view,
  encoderPair,
  onPair,
  onView,
  onSlot,
  onEnter,
  onConsoleAction,
  onOpenDialog,
}: DisplayPanelProps) {
  const [editing, setEditing] = useState<{ key: NumericParam; text: string } | null>(null);
  const [profiles, setProfiles] = useState<FixtureProfile[]>([]);
  const [timeSlot, setTimeSlot] = useState(1);
  const [timeStep, setTimeStep] = useState(1);
  const [timeScope, setTimeScope] = useState<"global" | "step">("global");
  const [timeDraft, setTimeDraft] = useState({ hw: "0", hf: "0", lw: "0", lf: "500" });
  useEffect(() => {
    if (view.kind !== "time") return;
    const chase = frame.chases?.find((item) => item.slot === timeSlot);
    const source = chase
      ? timeScope === "step"
        ? (chase.stepTiming ?? chase.timing)
        : chase.timing
      : frame.timings?.[timeSlot - 1];
    if (source) {
      setTimeDraft({
        hw: String(source.hwMs),
        hf: String(source.hfMs),
        lw: String(source.lwMs),
        lf: String(source.lfMs),
      });
    }
    // Draft hanya disinkronkan saat slot, step, atau scope berubah agar ketikan tidak ter-reset oleh frame tick.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [view.kind, timeSlot, timeStep, timeScope]);
  useEffect(() => {
    setEditing(null);
  }, [view.kind]);
  useEffect(() => {
    let alive = true;
    void commands
      .listProfiles()
      .then((list) => {
        if (alive) setProfiles(list);
      })
      .catch(() => undefined);
    return () => {
      alive = false;
    };
  }, []);
  const selectedShape = getSelectedShape(frame);
  const shapeKind = selectedShape?.kind ?? "Circle";
  const shapeId = selectedShape?.id;
  const shapePlaying = selectedShape?.playing ?? false;
  const params: ShapeParams = selectedShape?.params ?? defaultShapeParams();
  const selectedFixtures = frame.fixtures.filter((fixture) => fixture.selected);
  const selected = selectedFixtures[0];
  const recorded = frame.recordedSlots ?? [];
  const playbackKinds = frame.playbackKinds ?? [];
  const timeTiming: SceneTiming = frame.timings?.[timeSlot - 1] ?? {
    mode: 0,
    hwMs: 0,
    hfMs: 0,
    lwMs: 0,
    lfMs: 0,
  };
  const timeChase = frame.chases?.find((chase) => chase.slot === timeSlot);
  const selectedStep = clamp(timeStep, 1, Math.max(timeChase?.steps ?? 1, 1));
  const parseDraftTiming = (): ChaseTiming | null => {
    const hw = Number(timeDraft.hw);
    const hf = Number(timeDraft.hf);
    const lw = Number(timeDraft.lw);
    const lf = Number(timeDraft.lf);
    if (![hw, hf, lw, lf].every(Number.isFinite)) return null;
    return {
      hwMs: clamp(Math.round(hw), 0, 3600000),
      hfMs: clamp(Math.round(hf), 0, 3600000),
      lwMs: clamp(Math.round(lw), 0, 3600000),
      lfMs: clamp(Math.round(lf), 0, 3600000),
      link: timeChase?.timing.link ?? true,
    };
  };
  const commitSceneTiming = (mode?: number) => {
    const hw = Number(timeDraft.hw);
    const hf = Number(timeDraft.hf);
    const lw = Number(timeDraft.lw);
    const lf = Number(timeDraft.lf);
    if (![hw, hf, lw, lf].every(Number.isFinite)) return;
    void run("scene-timing", () =>
      commands.setSceneTiming(timeSlot, {
        mode: mode ?? timeTiming.mode,
        hwMs: clamp(Math.round(hw), 0, 3600000),
        hfMs: clamp(Math.round(hf), 0, 3600000),
        lwMs: clamp(Math.round(lw), 0, 3600000),
        lfMs: clamp(Math.round(lf), 0, 3600000),
      }),
    );
  };
  const commitChaseGlobal = (
    timingPatch?: Partial<ChaseTiming>,
    optionsPatch?: Partial<ChaseOptions>,
  ) => {
    if (!timeChase) return;
    const timing: ChaseTiming = {
      ...(parseDraftTiming() ?? timeChase.timing),
      ...timingPatch,
    };
    const options: ChaseOptions = {
      loopPlayback: timeChase.options.loopPlayback,
      skipFirst: timeChase.options.skipFirst,
      ...optionsPatch,
    };
    void run("chase-timing", () => commands.setChaseTiming(timeSlot, timing, options));
  };
  const commitStepTiming = (simple: boolean) => {
    if (!timeChase) return;
    if (simple) {
      void run("chase-step-timing", () =>
        commands.setChaseStepTiming(timeSlot, selectedStep, null),
      );
      return;
    }
    const timing = parseDraftTiming();
    if (!timing) return;
    void run("chase-step-timing", () =>
      commands.setChaseStepTiming(timeSlot, selectedStep, timing),
    );
  };

  const commitParam = (key: NumericParam, text: string) => {
    if (text.trim() === "") return;
    const parsed = Number(text);
    if (!Number.isFinite(parsed)) return;
    const next: ShapeParams = { ...params };
    if (key === "size") next.size = displayToSize(parsed);
    else if (key === "bpm") next.bpm = clamp(parsed, 1, 240);
    else if (key === "repeat") next.repeat = degreesToRepeat(parsed);
    else next.spread = displayToSpread(parsed);
    void run("shape-param", () => commands.setShape(shapeKind, next, shapeId));
  };

  const currentParamNumber = (key: NumericParam): string => {
    if (key === "size") return String(sizeToDisplay(params.size));
    if (key === "bpm") return String(Number((params.bpm ?? 6).toFixed(2)));
    if (key === "repeat") return String(repeatToDegrees(params.repeat));
    return String(spreadToDisplay(params.spread));
  };

  const startEditing = (key: NumericParam) => {
    onPair(key === "size" || key === "bpm" ? "size-speed" : "rep-spr");
    setEditing({ key, text: currentParamNumber(key) });
  };

  const paramCard = (
    key: NumericParam,
    pair: EncoderPair,
    axisLabel: "A" | "B",
    displayText: string,
    ariaTitle: string,
  ) => {
    const active = encoderPair === pair;
    const isEditing = editing?.key === key;
    const meta = PARAM_RANGES[key];

    if (isEditing) {
      return (
        <div className={`kl-param-card is-editing${active ? " is-active" : ""}`}>
          <input
            className="kl-param-inline-input num"
            type="number"
            min={meta.min}
            max={meta.max}
            step={meta.step}
            autoFocus
            value={editing.text}
            aria-label={`${ariaTitle} (${meta.min} sampai ${meta.max})`}
            onChange={(event) => setEditing({ key, text: event.target.value })}
            onBlur={() => {
              commitParam(key, editing.text);
              setEditing(null);
            }}
            onKeyDown={(event) => {
              if (event.key === "Enter") {
                event.preventDefault();
                commitParam(key, editing.text);
                setEditing(null);
              } else if (event.key === "Escape") {
                event.preventDefault();
                event.stopPropagation();
                setEditing(null);
              }
            }}
          />
          <span className="kl-param-axis">{axisLabel}</span>
        </div>
      );
    }

    return (
      <button
        type="button"
        className={`kl-param-card${active ? " is-active" : ""}`}
        aria-pressed={active}
        title="Klik untuk pilih encoder, klik ganda untuk ketik nilai"
        onClick={() => onPair(pair)}
        onDoubleClick={() => startEditing(key)}
        onKeyDown={(event) => {
          if (event.key === "F2") {
            event.preventDefault();
            event.stopPropagation();
            startEditing(key);
          }
        }}
      >
        <span className="kl-param-readout num">{displayText}</span>
        <span className="kl-param-axis">{axisLabel}</span>
      </button>
    );
  };

  const setInterleave = (value: ShapeInterleave) => {
    void run("shape-interleave", () =>
      commands.setShape(shapeKind, { ...params, interleave: value }, shapeId),
    );
  };

  const setDirection = (value: ShapeDirection) => {
    void run("shape-direction", () =>
      commands.setShape(shapeKind, { ...params, direction: value }, shapeId),
    );
  };

  const playShape = (active: boolean) => {
    void run(active ? "shape-play" : "shape-stop", async () => {
      await commands.setShape(shapeKind, params, shapeId);
      return commands.shapePlay(active, shapeId);
    });
  };

  const selectCategory = (category: ShapeCategory, stayInParams = false) => {
    const kind = primaryKindForCategory(category, shapeKind);
    const next = defaultShapeParams(category);
    void run("shape-category", () => commands.setShape(kind, next, shapeId));
    if (!stayInParams && category === "Tilt/Pan") {
      onView({ kind: "shape-edit", category });
    } else {
      onView({ kind: "shape-params", category });
    }
  };

  const slotPicker = (prompt: string) => (
    <div className="kl-picker">
      <p className="kl-prompt">{prompt}</p>
      <div className="kl-slot-grid" role="group" aria-label={prompt}>
        {Array.from({ length: 16 }, (_, index) => index + 1).map((slot) => (
          <button
            key={slot}
            type="button"
            className={`kl-key kl-key-slot num${recorded[slot - 1] ? " is-recorded" : ""}`}
            aria-label={`Slot ${slot}${recorded[slot - 1] ? ", tersimpan" : ""}`}
            onClick={() => onSlot(slot)}
          >
            {String(slot).padStart(2, "0")}
          </button>
        ))}
      </div>
    </div>
  );

  const renderScreen = () => {
    if (view.kind === "record") {
      return (
        <div>
          <div className="kl-btn-row kl-btn-row-3" role="group" aria-label="Mode record">
            <button
              type="button"
              className="kl-key kl-screen-btn"
              aria-pressed={frame.recordMode === "channel"}
              onClick={() => void run("record-mode", () => commands.setRecordMode("channel"))}
            >
              BY CHANNEL
            </button>
            <button
              type="button"
              className="kl-key kl-screen-btn"
              aria-pressed={frame.recordMode === "fixture"}
              onClick={() => void run("record-mode", () => commands.setRecordMode("fixture"))}
            >
              BY FIXTURE
            </button>
          </div>
          <button
            type="button"
            className="kl-key kl-screen-btn"
            onClick={() => onView({ kind: "record-chase" })}
          >
            REKAM CHASE STEP
          </button>
          {slotPicker("RECORD / PILIH SLOT")}
        </div>
      );
    }

    if (view.kind === "record-chase") {
      return (
        <div>
          <p className="kl-note">Programmer saat ini direkam sebagai step berikutnya pada chase terpilih.</p>
          {slotPicker("RECORD CHASE STEP / PILIH SLOT")}
        </div>
      );
    }

    if (view.kind === "operation-pick") {
      return (
        <div className="kl-menu" role="group" aria-label="Copy atau Include">
          <p className="kl-prompt">COPY / INCLUDE</p>
          <button
            type="button"
            className="kl-key kl-menu-key"
            onClick={() => onView({ kind: "operation", action: "copy" })}
          >
            1. COPY
          </button>
          <button
            type="button"
            className="kl-key kl-menu-key"
            onClick={() => onView({ kind: "operation", action: "include" })}
          >
            2. INCLUDE
          </button>
        </div>
      );
    }

    if (view.kind === "operation") {
      if (view.action === "copy" || view.action === "move") {
        if (view.source === undefined) return slotPicker(`${view.action.toUpperCase()} / SLOT ASAL`);
        return slotPicker(`${view.action.toUpperCase()} / SLOT TUJUAN DARI ${view.source}`);
      }
      return slotPicker(`${view.action.toUpperCase()} / PILIH SLOT`);
    }

    if (view.kind === "shape-menu") {
      return (
        <div className="kl-menu" role="group" aria-label="Shape Menu">
          <p className="kl-prompt">SHAPE MENU</p>
          {SHAPE_MENU.map((item) => (
            <button
              key={item.id}
              type="button"
              className="kl-key kl-menu-key"
              onClick={() => {
                const category = categoryForKind(shapeKind);
                if (item.id === "playback-shape" || item.id === "edit-shape") {
                  onView({ kind: "shape-category" });
                } else if (item.id === "shape-param" || item.id === "playback-param") {
                  onView({ kind: "shape-params", category });
                } else if (item.id === "delete-shape") {
                  if (shapeId !== undefined) {
                    void run("shape-delete", async () => {
                      await commands.shapePlay(false, shapeId);
                      return commands.deleteShape(shapeId);
                    });
                  }
                  onView(HOME_VIEW);
                } else {
                  onView({ kind: "operation", action: "include" });
                }
              }}
            >
              {item.label}
            </button>
          ))}
        </div>
      );
    }

    if (view.kind === "shape-category") {
      const currentCategory = categoryForKind(shapeKind);
      return (
        <div className="kl-menu" role="group" aria-label="Playback Shape">
          <p className="kl-prompt">PLAYBACK SHAPE</p>
          {shapeCategoryList().map((category) => (
            <button
              key={category}
              type="button"
              className={`kl-key kl-menu-key${category === currentCategory ? " is-current" : ""}`}
              aria-pressed={category === currentCategory}
              onClick={() => selectCategory(category, false)}
            >
              {CATEGORY_MENU_LABELS[category]}
            </button>
          ))}
        </div>
      );
    }

    if (view.kind === "shape-edit") {
      const category = view.category;
      return (
        <div className="kl-shape-screen">
          <p className="kl-prompt">{`${category.toUpperCase()} SHAPE`}</p>
          <div className="kl-shape-grid" role="group" aria-label={`Bentuk ${category}`}>
            {kindsForCategory(category).map((kind, index) => (
              <button
                key={kind}
                type="button"
                className="kl-key kl-shape-key"
                aria-pressed={shapeKind === kind}
                onClick={() => {
                  void run("shape-kind", () => commands.setShape(kind, params, shapeId));
                  onView({ kind: "shape-params", category });
                }}
              >
                {`${index + 1}. ${shapeMenuLabel(kind)}`}
              </button>
            ))}
          </div>
        </div>
      );
    }

    if (view.kind === "shape-params") {
      const sizeVal = sizeToDisplay(params.size);
      const speedVal = Number((params.bpm ?? 6).toFixed(2));
      const repVal = repeatToDegrees(params.repeat);
      const sprVal = spreadToDisplay(params.spread);
      const sprSuffix = params.interleave !== "none" ? ` ${params.interleave.toUpperCase()}` : "";
      const sprText = sprVal === 0 ? "SPR : NONE" : `SPR : ${sprVal} / 63${sprSuffix}`;
      const currentCategory = categoryForKind(shapeKind);

      return (
        <div className="kl-shape-screen">
          <p className="kl-prompt">SHAPE PARAMETER</p>
          <div className="kl-params">
            <div className="kl-param-grid">
              {paramCard("size", "size-speed", "A", `SIZE : ${sizeVal} / 255`, "Size")}
              {paramCard("bpm", "size-speed", "B", `SPEED : ${speedVal} BPM`, "Speed")}
              {paramCard("repeat", "rep-spr", "A", `REP : ${repVal} / 360`, "Repeat")}
              {paramCard("spread", "rep-spr", "B", sprText, "Spread")}
            </div>

            <div className="kl-param-section">
              <span className="kl-section-title">INTERLEAVE</span>
              <div className="kl-btn-row kl-btn-row-3" role="group" aria-label="Interleave">
                {interleaveList().map((value) => (
                  <button
                    key={value}
                    type="button"
                    className="kl-key kl-screen-btn"
                    aria-pressed={params.interleave === value}
                    onClick={() => setInterleave(value)}
                  >
                    {INTERLEAVE_LABELS[value]}
                  </button>
                ))}
              </div>
            </div>

            <div className="kl-param-section">
              <span className="kl-section-title">DIRECTION</span>
              <div className="kl-btn-row kl-btn-row-4" role="group" aria-label="Arah shape">
                {directionList().map((value) => (
                  <button
                    key={value}
                    type="button"
                    className="kl-key kl-screen-btn"
                    aria-label={DIRECTION_LABELS[value]}
                    aria-pressed={params.direction === value}
                    onClick={() => setDirection(value)}
                  >
                    {DIRECTION_GLYPHS[value]}
                  </button>
                ))}
              </div>
            </div>

            <div className="kl-param-section">
              <span className="kl-section-title">PILIH SHAPE</span>
              <div className="kl-btn-row kl-btn-row-4" role="group" aria-label="Pilih shape">
                {shapeCategoryList().map((category) => (
                  <button
                    key={category}
                    type="button"
                    className="kl-key kl-screen-btn kl-screen-btn-tight"
                    aria-pressed={currentCategory === category}
                    onClick={() => selectCategory(category, true)}
                  >
                    {PILIH_SHAPE_LABELS[category]}
                  </button>
                ))}
              </div>
            </div>

            <button
              type="button"
              className={`kl-key kl-shape-toggle${shapePlaying ? " is-playing" : ""}`}
              onClick={() => playShape(!shapePlaying)}
            >
              {shapePlaying ? "■ STOP SHAPE" : "▶ PLAY SHAPE"}
            </button>
            <button
              type="button"
              className="kl-key kl-screen-btn"
              onClick={() => onView({ kind: "shape-list" })}
            >
              {`SHAPE LAIN (${frame.shapes.length}/10)`}
            </button>
          </div>
        </div>
      );
    }

    if (view.kind === "shape-list") {
      return (
        <div className="kl-menu" role="group" aria-label="Daftar shape">
          <p className="kl-prompt">SHAPE AKTIF</p>
          {frame.shapes.map((shape) => (
            <div className="kl-shape-row" key={shape.id}>
              <button
                type="button"
                className={`kl-key kl-menu-key${shape.id === shapeId ? " is-current" : ""}`}
                aria-pressed={shape.id === shapeId}
                onClick={() => void run("shape-select", () => commands.selectShape(shape.id))}
              >
                {`${shape.id}. ${shapeMenuLabel(shape.kind)}${shape.playing ? " (PLAY)" : ""}`}
              </button>
              <button
                type="button"
                className="kl-key kl-screen-btn"
                aria-label={shape.playing ? `Stop shape ${shape.id}` : `Play shape ${shape.id}`}
                onClick={() =>
                  void run("shape-toggle", () =>
                    commands.shapePlay(!shape.playing, shape.id),
                  )
                }
              >
                {shape.playing ? "STOP" : "PLAY"}
              </button>
              <button
                type="button"
                className="kl-key kl-screen-btn"
                aria-label={`Hapus shape ${shape.id}`}
                onClick={() =>
                  void run("shape-delete", async () => {
                    await commands.shapePlay(false, shape.id);
                    return commands.deleteShape(shape.id);
                  })
                }
              >
                DEL
              </button>
            </div>
          ))}
          <button
            type="button"
            className="kl-key kl-menu-key"
            disabled={frame.shapes.length >= 10}
            onClick={() =>
              void run("shape-add", () => commands.addShape(shapeKind, params))
            }
          >
            + SHAPE BARU
          </button>
        </div>
      );
    }

    if (view.kind === "patch") {
      const target = selected ?? frame.fixtures[0];
      const patch = frame.patches.find((item) => item.slot === target?.slot);
      return (
        <div className="kl-menu" role="group" aria-label="Patch fixture">
          <p className="kl-prompt">PATCH FIXTURE</p>
          {target ? (
            <p className="kl-note">
              {`Unit ${target.slot} ${patch?.patched ? `${patch.profileName} ${patch.start}-${patch.end}` : "belum terpatch"}`}
            </p>
          ) : (
            <p className="kl-note">Tidak ada fixture.</p>
          )}
          {profiles.map((profile) => {
            const start = target
              ? firstFreeStart(
                  (frame.patches ?? []).filter((item) => item.slot !== target.slot),
                  profile.channels.length,
                )
              : null;
            return (
              <button
                key={profile.id}
                type="button"
                className={`kl-key kl-menu-key${patch?.profileId === profile.id ? " is-current" : ""}`}
                disabled={!target || start === null}
                onClick={() => {
                  if (!target || start === null) return;
                  void run("patch", () =>
                    commands.applyPatch(target.slot, profile.id, start),
                  );
                }}
              >
                {`${profile.name} (${profile.channels.length}CH)${start !== null ? ` @${start}` : ""}`}
              </button>
            );
          })}
          <button
            type="button"
            className="kl-key kl-menu-key"
            disabled={!target}
            onClick={() => {
              if (!target) return;
              void run("patch-clear", () => commands.clearPatch(target.slot));
            }}
          >
            CLEAR PATCH
          </button>
        </div>
      );
    }

    if (view.kind === "time") {
      const kindLabel = playbackKinds[timeSlot - 1] ?? "empty";
      const isChase = kindLabel === "chase" && timeChase !== undefined;
      const timeField = (label: string, key: "hw" | "hf" | "lw" | "lf") => (
        <label className="kl-time-field">
          <span>{label} (ms)</span>
          <input
            className="num"
            type="number"
            min={0}
            max={3600000}
            step={100}
            value={timeDraft[key]}
            aria-label={`${label} dalam milidetik`}
            onChange={(event) =>
              setTimeDraft((draft) => ({ ...draft, [key]: event.target.value }))
            }
          />
        </label>
      );
      const fields = (
        <div className="kl-time-fields">
          {timeField("HW", "hw")}
          {timeField("HF", "hf")}
          {timeField("LW", "lw")}
          {timeField("LF", "lf")}
        </div>
      );
      return (
        <div className="kl-time-screen">
          <p className="kl-prompt">{`TIME / SLOT ${timeSlot} ${kindLabel.toUpperCase()}`}</p>
          <div className="kl-slot-grid" role="group" aria-label="Pilih slot waktu">
            {Array.from({ length: 16 }, (_, index) => index + 1).map((slot) => (
              <button
                key={slot}
                type="button"
                className={`kl-key kl-key-slot num${recorded[slot - 1] ? " is-recorded" : ""}`}
                aria-pressed={slot === timeSlot}
                aria-label={`Slot waktu ${slot} ${playbackKinds[slot - 1] ?? "empty"}`}
                onClick={() => {
                  setTimeSlot(slot);
                  setTimeStep(1);
                }}
              >
                {String(slot).padStart(2, "0")}
              </button>
            ))}
          </div>
          {isChase && timeChase ? (
            <>
              <div className="kl-btn-row kl-btn-row-2" role="group" aria-label="Ruang lingkup waktu chase">
                <button
                  type="button"
                  className="kl-key kl-screen-btn"
                  aria-pressed={timeScope === "global"}
                  onClick={() => setTimeScope("global")}
                >
                  GLOBAL
                </button>
                <button
                  type="button"
                  className="kl-key kl-screen-btn"
                  aria-pressed={timeScope === "step"}
                  onClick={() => setTimeScope("step")}
                >
                  PER STEP
                </button>
              </div>
              {fields}
              {timeScope === "global" ? (
                <>
                  <div className="kl-btn-row kl-btn-row-3" role="group" aria-label="Opsi chase">
                    <button
                      type="button"
                      className="kl-key kl-screen-btn"
                      aria-pressed={timeChase.timing.link}
                      onClick={() => commitChaseGlobal({ link: !timeChase.timing.link })}
                    >
                      {timeChase.timing.link ? "LINK ON" : "LINK OFF"}
                    </button>
                    <button
                      type="button"
                      className="kl-key kl-screen-btn"
                      aria-pressed={timeChase.options.loopPlayback}
                      onClick={() =>
                        commitChaseGlobal(undefined, {
                          loopPlayback: !timeChase.options.loopPlayback,
                        })
                      }
                    >
                      {timeChase.options.loopPlayback ? "LOOP" : "STOP FINAL"}
                    </button>
                    <button
                      type="button"
                      className="kl-key kl-screen-btn"
                      aria-label={`Lewati waktu pertama, saat ini ${timeChase.options.skipFirst}`}
                      onClick={() =>
                        commitChaseGlobal(undefined, {
                          skipFirst: (timeChase.options.skipFirst + 1) % 3,
                        })
                      }
                    >
                      {`SKIP1: ${timeChase.options.skipFirst}`}
                    </button>
                  </div>
                  <button
                    type="button"
                    className="kl-key kl-screen-btn"
                    onClick={() => commitChaseGlobal()}
                  >
                    SAVE GLOBAL TIME
                  </button>
                </>
              ) : (
                <>
                  <p className="kl-note">
                    {timeChase.stepTiming
                      ? "Complex step: step ini punya waktu sendiri."
                      : "Simple step: step ini memakai waktu global."}
                  </p>
                  <div className="kl-btn-row kl-btn-row-3" role="group" aria-label="Pilih step chase">
                    <button
                      type="button"
                      className="kl-key kl-screen-btn"
                      disabled={selectedStep <= 1}
                      onClick={() => setTimeStep(selectedStep - 1)}
                    >
                      STEP -
                    </button>
                    <span className="kl-note num">{`STEP ${selectedStep}/${timeChase.steps}`}</span>
                    <button
                      type="button"
                      className="kl-key kl-screen-btn"
                      disabled={selectedStep >= timeChase.steps}
                      onClick={() => setTimeStep(selectedStep + 1)}
                    >
                      STEP +
                    </button>
                  </div>
                  <div className="kl-btn-row kl-btn-row-2" role="group" aria-label="Simpan waktu step">
                    <button
                      type="button"
                      className="kl-key kl-screen-btn"
                      onClick={() => commitStepTiming(false)}
                    >
                      SAVE STEP TIME
                    </button>
                    <button
                      type="button"
                      className="kl-key kl-screen-btn"
                      onClick={() => commitStepTiming(true)}
                    >
                      SIMPLE / GLOBAL
                    </button>
                  </div>
                </>
              )}
              <div className="kl-btn-row kl-btn-row-2" role="group" aria-label="Edit step chase">
                <button
                  type="button"
                  className="kl-key kl-screen-btn"
                  onClick={() =>
                    void run("chase-include-step", () =>
                      commands.includeChaseStep(timeSlot, selectedStep),
                    )
                  }
                >
                  INCLUDE STEP
                </button>
                <button
                  type="button"
                  className="kl-key kl-screen-btn"
                  disabled={!timeChase.waitingLink}
                  onClick={() => void run("chase-advance", () => commands.chaseAdvance(timeSlot))}
                >
                  NEXT STEP
                </button>
              </div>
              <div className="kl-btn-row kl-btn-row-2" role="group" aria-label="Tulis step chase dari programmer">
                <button
                  type="button"
                  className="kl-key kl-screen-btn"
                  onClick={() =>
                    void run("chase-overwrite-step", () =>
                      commands.setChaseStep(timeSlot, selectedStep, false),
                    )
                  }
                >
                  OVERWRITE STEP
                </button>
                <button
                  type="button"
                  className="kl-key kl-screen-btn"
                  onClick={() =>
                    void run("chase-insert-step", () =>
                      commands.setChaseStep(timeSlot, selectedStep, true),
                    )
                  }
                >
                  INSERT STEP
                </button>
              </div>
              <div className="kl-btn-row kl-btn-row-2" role="group" aria-label="Hapus chase">
                <button
                  type="button"
                  className="kl-key kl-screen-btn"
                  onClick={() =>
                    void run("chase-delete-step", () =>
                      commands.deleteChaseStep(timeSlot, selectedStep),
                    )
                  }
                >
                  DELETE STEP
                </button>
                <button
                  type="button"
                  className="kl-key kl-screen-btn"
                  onClick={() => void run("chase-clear", () => commands.clearChase(timeSlot))}
                >
                  CLEAR CHASE
                </button>
              </div>
              <p className="kl-note">
                {timeChase.waitingLink
                  ? "Link off: chase menunggu. Tekan NEXT STEP atau tombol slot chase."
                  : timeChase.finished
                    ? "Chase berhenti di step akhir."
                    : `Step berjalan: ${timeChase.currentStep || 1}/${timeChase.steps}`}
              </p>
            </>
          ) : (
            <>
              <div className="kl-btn-row kl-btn-row-4" role="group" aria-label="Mode waktu scene">
                {[0, 1, 2, 3].map((mode) => (
                  <button
                    key={mode}
                    type="button"
                    className="kl-key kl-screen-btn num"
                    aria-pressed={timeTiming.mode === mode}
                    onClick={() => commitSceneTiming(mode)}
                  >
                    {mode}
                  </button>
                ))}
              </div>
              {fields}
              <button
                type="button"
                className="kl-key kl-screen-btn"
                onClick={() => commitSceneTiming()}
              >
                SAVE SCENE TIME
              </button>
              <p className="kl-note">
                Mode 0 mengikuti fader. Mode 1 fade HTP dan LTP. Mode 2 LTP dari data awal mengikuti fader. Mode 3 LTP awal 0 mengikuti fader.
              </p>
            </>
          )}
        </div>
      );
    }

    if (view.kind === "setup") {
      return (
        <div className="kl-menu" role="group" aria-label="Setup">
          <p className="kl-prompt">SETUP</p>
          <button type="button" className="kl-key kl-menu-key" onClick={() => onOpenDialog("show")}>
            1. SHOW MANAGER
          </button>
          <button type="button" className="kl-key kl-menu-key" onClick={() => onOpenDialog("artnet")}>
            2. ART-NET OUTPUT
          </button>
          <button type="button" className="kl-key kl-menu-key" onClick={() => onOpenDialog("dmx")}>
            3. DMX MONITOR
          </button>
          <button type="button" className="kl-key kl-menu-key" onClick={() => onView({ kind: "patch" })}>
            4. PATCH FIXTURE
          </button>
        </div>
      );
    }

    if (selected) {
      const patch = frame.patches.find((item) => item.slot === selected.slot);
      const rows = frame.channelRows ?? [];
      const leftRows = rows.filter((_, index) => index % 2 === 0);
      const rightRows = rows.filter((_, index) => index % 2 === 1);
      const renderRow = (row: (typeof rows)[number]) => (
        <div className={`kl-channel-row${row.edited ? " is-edited" : ""}`} role="row" key={row.channel}>
          <span className="kl-channel-ch num" role="cell">{`${formatDmxAddress(row.address)} :`}</span>
          <span className="kl-channel-name" role="cell">{row.name}</span>
          <span className="kl-channel-val num" role="cell">{String(row.value).padStart(3, "0")}</span>
        </div>
      );
      return (
        <div className="kl-home-fixture">
          <div className="kl-fixture-head">
            <div className="kl-fixture-id">
              <span className="kl-fixture-kicker">FIXTURE</span>
              <strong className="kl-fixture-slot num">{selected.slot}</strong>
              {selectedFixtures.length > 1 ? (
                <span className="kl-fixture-more num">+{selectedFixtures.length - 1}</span>
              ) : null}
            </div>
            <div className="kl-fixture-adr">
              {patch?.patched ? (
                <>
                  <span className="kl-fixture-dmx num">{`Adr DMX ${formatDmxAddress(patch.start)}`}</span>
                  <span className="kl-fixture-range num">{`DMX ${formatDmxAddress(patch.start)}-${formatDmxAddress(patch.end)} (${patch.footprint}CH)`}</span>
                </>
              ) : (
                <span className="kl-fixture-dmx num">UNPATCHED</span>
              )}
            </div>
          </div>
          <div className="kl-channel-cols" role="table" aria-label="Channel DMX fixture">
            <div className="kl-channel-col">{leftRows.map(renderRow)}</div>
            <div className="kl-channel-col">{rightRows.map(renderRow)}</div>
          </div>
          {frame.programmerActive ? <p className="kl-home-prog num">PROGRAMMER ACTIVE</p> : null}
          <span className="kl-brand">Kinglight</span>
        </div>
      );
    }

    return (
      <div className="kl-home">
        <p className="kl-home-main">
          <span>NO FIXTURE</span>
          <span>SELECTED</span>
        </p>
        <span className="kl-brand">Kinglight</span>
      </div>
    );
  };

  return (
    <div className="kl-display" data-view={view.kind}>
      <div className="kl-screen" aria-live="polite">
        {renderScreen()}
      </div>
      <div className="kl-display-actions" role="group" aria-label="Aksi display">
        <button type="button" className="kl-key kl-action-key" onClick={() => onView(viewBack(view))}>
          EXIT
        </button>
        <button type="button" className="kl-key kl-action-key" onClick={() => onView({ kind: "record" })}>
          RECORD
        </button>
        <button type="button" className="kl-key kl-action-key" onClick={onEnter}>
          ENTER
        </button>
        <button type="button" className="kl-key kl-action-key" onClick={() => onConsoleAction("clear")}>
          CLEAR
        </button>
      </div>
    </div>
  );
}
