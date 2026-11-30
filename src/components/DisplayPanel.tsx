import { useEffect, useState } from "react";
import { commands } from "../ipc";
import {
  fixtureChannelRows,
  fixtureDmxStart,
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
import type {
  FrameSnapshot,
  RunCommand,
  ShapeCategory,
  ShapeDirection,
  ShapeInterleave,
  ShapeParams,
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
  useEffect(() => {
    setEditing(null);
  }, [view.kind]);
  const params: ShapeParams = frame.shapeParams ?? defaultShapeParams();
  const selectedFixtures = frame.fixtures.filter((fixture) => fixture.selected);
  const selected = selectedFixtures[0];
  const recorded = frame.recordedSlots ?? [];

  const commitParam = (key: NumericParam, text: string) => {
    if (text.trim() === "") return;
    const parsed = Number(text);
    if (!Number.isFinite(parsed)) return;
    const next: ShapeParams = { ...params };
    if (key === "size") next.size = displayToSize(parsed);
    else if (key === "bpm") next.bpm = clamp(parsed, 1, 240);
    else if (key === "repeat") next.repeat = degreesToRepeat(parsed);
    else next.spread = displayToSpread(parsed);
    void run("shape-param", () => commands.setShape(frame.shapeKind, next));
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
      commands.setShape(frame.shapeKind, { ...params, interleave: value }),
    );
  };

  const setDirection = (value: ShapeDirection) => {
    void run("shape-direction", () =>
      commands.setShape(frame.shapeKind, { ...params, direction: value }),
    );
  };

  const playShape = (active: boolean) => {
    void run(active ? "shape-play" : "shape-stop", async () => {
      await commands.setShape(frame.shapeKind, params);
      return commands.shapePlay(active);
    });
  };

  const selectCategory = (category: ShapeCategory, stayInParams = false) => {
    const kind = primaryKindForCategory(category, frame.shapeKind);
    const next = defaultShapeParams(category);
    void run("shape-category", () => commands.setShape(kind, next));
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
    if (view.kind === "record") return slotPicker("RECORD / PILIH SLOT");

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
                const category = categoryForKind(frame.shapeKind);
                if (item.id === "playback-shape" || item.id === "edit-shape") {
                  onView({ kind: "shape-category" });
                } else if (item.id === "shape-param" || item.id === "playback-param") {
                  onView({ kind: "shape-params", category });
                } else if (item.id === "delete-shape") {
                  void run("shape-stop", () => commands.shapePlay(false));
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
      const currentCategory = categoryForKind(frame.shapeKind);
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
                aria-pressed={frame.shapeKind === kind}
                onClick={() => {
                  void run("shape-kind", () => commands.setShape(kind, params));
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
      const currentCategory = categoryForKind(frame.shapeKind);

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
              className={`kl-key kl-shape-toggle${frame.shapePlaying ? " is-playing" : ""}`}
              onClick={() => playShape(!frame.shapePlaying)}
            >
              {frame.shapePlaying ? "■ STOP SHAPE" : "▶ PLAY SHAPE"}
            </button>
          </div>
        </div>
      );
    }

    if (view.kind === "time") {
      const speedVal = Number((params.bpm ?? 6).toFixed(2));
      return (
        <div className="kl-time-screen">
          <p className="kl-prompt">TIME / SHAPE BPM</p>
          <div className="kl-param-grid">
            {paramCard("bpm", "size-speed", "B", `SPEED : ${speedVal} BPM`, "Speed")}
          </div>
          <p className="kl-note">Klik kartu atau putar encoder B untuk atur BPM shape.</p>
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
        </div>
      );
    }

    if (selected) {
      const startAdr = fixtureDmxStart(selected.slot);
      const adrStart = formatDmxAddress(startAdr);
      const adrEnd = formatDmxAddress(startAdr + 7);
      const rows = fixtureChannelRows(selected.slot, frame.dmx, frame.channelValues);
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
              <span className="kl-fixture-dmx num">{`Adr DMX ${adrStart}`}</span>
              <span className="kl-fixture-range num">{`DMX ${adrStart}-${adrEnd} (8CH)`}</span>
            </div>
          </div>
          <div className="kl-channel-grid" role="table" aria-label="Channel DMX fixture">
            {rows.map((row) => (
              <div className="kl-channel-row" role="row" key={row.channel}>
                <span className="kl-channel-ch num" role="cell">{row.channel}</span>
                <span className="kl-channel-name" role="cell">{row.name}</span>
                <span className="kl-channel-val num" role="cell">{row.value}</span>
              </div>
            ))}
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
