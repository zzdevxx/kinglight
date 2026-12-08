import {
  useEffect,
  useRef,
  useState,
  type KeyboardEvent as ReactKeyboardEvent,
  type PointerEvent as ReactPointerEvent,
} from "react";
import { DisplayPanel } from "./DisplayPanel";
import { EncoderDeck } from "./EncoderDeck";
import { commands } from "../ipc";
import {
  clampPanelHeight,
  clampPanelPosition,
  pageNumbers,
  type DisplayView,
  type EncoderPair,
  type PanelPosition,
} from "../lib/console";
import {
  faderDefinitions,
  MASTER_ATTRIBUTE,
  SLOT_NUMBERS,
  type ConsoleMode,
} from "../lib/faders";
import { clamp } from "../lib/format";
import type { FrameSnapshot, RunCommand } from "../types";

interface ConsolePanelProps {
  frame: FrameSnapshot;
  run: RunCommand;
  compact: boolean;
  fullscreen: boolean;
  view: DisplayView;
  encoderPair: EncoderPair;
  onCompact: (compact: boolean) => void;
  onToggleFullscreen: () => void;
  onView: (view: DisplayView) => void;
  onSlot: (slot: number) => void;
  onEnter: () => void;
  onConsoleAction: (action: string, slot?: number, source?: number) => void;
  onPair: (pair: EncoderPair) => void;
  onOpenDialog: (name: "show" | "artnet" | "dmx") => void;
}

const GROUPS = [
  { value: 1, label: "GROUP A" },
  { value: 2, label: "GROUP B" },
  { value: 3, label: "GROUP C" },
  { value: 4, label: "GROUP D" },
];

function toByte(value16: number | undefined): number {
  if (typeof value16 !== "number" || !Number.isFinite(value16)) return 0;
  return Math.round(clamp(value16, 0, 65535) / 257);
}

export function ConsolePanel({
  frame,
  run,
  compact,
  fullscreen,
  view,
  encoderPair,
  onCompact,
  onToggleFullscreen,
  onView,
  onSlot,
  onEnter,
  onConsoleAction,
  onPair,
  onOpenDialog,
}: ConsolePanelProps) {
  const [mode, setMode] = useState<ConsoleMode>("fixture");
  const definitions = faderDefinitions(mode, frame.channelBank, frame.activePage);
  const selectedFixture = frame.fixtures.find((fixture) => fixture.selected) ?? null;
  const noFixture = mode === "fixture" && selectedFixture === null;
  const awaitingSlot = view.kind === "record" || view.kind === "operation";
  const levels = frame.playbackLevels ?? [];
  const faderValues = frame.faderValues ?? [];
  const faderLabels = frame.faderLabels ?? [];
  const faderEdits = frame.faderEdits ?? [];
  const recorded = frame.recordedSlots ?? [];
  const pages = pageNumbers(frame.pageCount ?? 5);
  const [panelPos, setPanelPos] = useState<PanelPosition | null>(null);
  const [panelHeight, setPanelHeight] = useState<number | null>(null);
  const dragRef = useRef<{
    pointerId: number;
    startX: number;
    startY: number;
    origin: PanelPosition;
    width: number;
    height: number;
  } | null>(null);
  const resizeRef = useRef<{ pointerId: number; startY: number; originHeight: number } | null>(
    null,
  );
  const deckStyle = {
    ...(panelPos ? { left: panelPos.x, top: panelPos.y } : undefined),
    ...(panelHeight !== null ? { height: panelHeight } : undefined),
  };
  const hasDeckStyle = panelPos !== null || panelHeight !== null;
  const flashRef = useRef(new Map<number, { startedAt: number }>());
  const flashChainRef = useRef(new Map<number, Promise<unknown>>());
  const suppressClickRef = useRef(new Set<number>());
  const anchorRef = useRef<number | null>(null);
  const canFlash = (slot: number) =>
    mode === "playback" &&
    !awaitingSlot &&
    recorded[slot - 1] === true &&
    frame.playbackKinds?.[slot - 1] === "scene";
  const enqueueFlash = (slot: number, active: boolean) => {
    const previous = flashChainRef.current.get(slot) ?? Promise.resolve();
    const next = previous.then(() =>
      run(`flash-${slot}`, () => commands.setFlash(slot, active)),
    );
    flashChainRef.current.set(slot, next);
    return next;
  };
  const startFlash = (slot: number) => {
    if (!canFlash(slot) || flashRef.current.has(slot)) return;
    suppressClickRef.current.delete(slot);
    flashRef.current.set(slot, { startedAt: performance.now() });
    void enqueueFlash(slot, true);
  };
  const endFlash = (slot: number) => {
    const flash = flashRef.current.get(slot);
    if (!flash) return;
    flashRef.current.delete(slot);
    void enqueueFlash(slot, false);
    if (performance.now() - flash.startedAt >= 250) {
      suppressClickRef.current.add(slot);
      window.setTimeout(() => suppressClickRef.current.delete(slot), 100);
    }
  };
  useEffect(() => {
    if (mode === "playback") return;
    const pending = [...flashRef.current.keys()];
    flashRef.current.clear();
    for (const slot of pending) void enqueueFlash(slot, false);
    // enqueueFlash membaca run dari render saat ini; cleanup mode hanya perlu berjalan saat mode berubah.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [mode]);
  useEffect(
    () => () => {
      for (const slot of flashRef.current.keys()) {
        void commands.setFlash(slot, false).catch(() => undefined);
      }
      flashRef.current.clear();
    },
    [],
  );
  const selectFixtureRange = (from: number, to: number) => {
    const [lo, hi] = from <= to ? [from, to] : [to, from];
    for (let slot = lo; slot <= hi; slot += 1) {
      if (!frame.fixtures.some((fixture) => fixture.slot === slot && fixture.selected)) {
        void run(`fixture-${slot}`, () => commands.selectFixture(slot));
      }
    }
  };
  const pressPlayback = (slot: number) => {
    if (suppressClickRef.current.has(slot)) {
      suppressClickRef.current.delete(slot);
      return;
    }
    const chase = frame.chases?.find((item) => item.slot === slot);
    if (chase?.waitingLink || chase?.finished) {
      void run(`chase-advance-${slot}`, () => commands.chaseAdvance(slot));
      return;
    }
    if (chase?.playing && !chase.connected) {
      void run(`chase-connect-${slot}`, () => commands.connectChase(slot));
      return;
    }
    void run(`playback-${slot}`, () => commands.togglePlayback(slot));
  };
  const onHandlePointerDown = (event: ReactPointerEvent<HTMLButtonElement>) => {
    if (event.button !== 0) return;
    const rect = event.currentTarget.closest(".console-deck")?.getBoundingClientRect();
    if (!rect) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    dragRef.current = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      origin: panelPos ?? { x: rect.left, y: rect.top },
      width: rect.width,
      height: rect.height,
    };
  };
  const onHandlePointerMove = (event: ReactPointerEvent<HTMLButtonElement>) => {
    const drag = dragRef.current;
    if (!drag || drag.pointerId !== event.pointerId) return;
    setPanelPos(
      clampPanelPosition(
        {
          x: drag.origin.x + event.clientX - drag.startX,
          y: drag.origin.y + event.clientY - drag.startY,
        },
        { width: window.innerWidth, height: window.innerHeight },
        { width: drag.width, height: drag.height },
      ),
    );
  };
  const endHandleDrag = (event: ReactPointerEvent<HTMLButtonElement>) => {
    if (dragRef.current?.pointerId !== event.pointerId) return;
    dragRef.current = null;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  };
  const onHandleKeyDown = (event: ReactKeyboardEvent<HTMLButtonElement>) => {
    const directions: Record<string, [number, number]> = {
      ArrowLeft: [-1, 0],
      ArrowRight: [1, 0],
      ArrowUp: [0, -1],
      ArrowDown: [0, 1],
    };
    const direction = directions[event.key];
    if (!direction) return;
    const rect = event.currentTarget.closest(".console-deck")?.getBoundingClientRect();
    if (!rect) return;
    event.preventDefault();
    const step = event.shiftKey ? 24 : 8;
    const origin = panelPos ?? { x: rect.left, y: rect.top };
    setPanelPos(
      clampPanelPosition(
        { x: origin.x + direction[0] * step, y: origin.y + direction[1] * step },
        { width: window.innerWidth, height: window.innerHeight },
        { width: rect.width, height: rect.height },
      ),
    );
  };
  const onResizePointerDown = (event: ReactPointerEvent<HTMLButtonElement>) => {
    if (event.button !== 0) return;
    const rect = event.currentTarget.closest(".console-deck")?.getBoundingClientRect();
    if (!rect) return;
    event.currentTarget.setPointerCapture(event.pointerId);
    resizeRef.current = {
      pointerId: event.pointerId,
      startY: event.clientY,
      originHeight: panelHeight ?? rect.height,
    };
  };
  const onResizePointerMove = (event: ReactPointerEvent<HTMLButtonElement>) => {
    const resize = resizeRef.current;
    if (!resize || resize.pointerId !== event.pointerId) return;
    setPanelHeight(
      clampPanelHeight(
        resize.originHeight + event.clientY - resize.startY,
        window.innerHeight,
      ),
    );
  };
  const endResizeDrag = (event: ReactPointerEvent<HTMLButtonElement>) => {
    if (resizeRef.current?.pointerId !== event.pointerId) return;
    resizeRef.current = null;
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
  };
  const onResizeKeyDown = (event: ReactKeyboardEvent<HTMLButtonElement>) => {
    if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
    const rect = event.currentTarget.closest(".console-deck")?.getBoundingClientRect();
    if (!rect) return;
    event.preventDefault();
    const step = event.shiftKey ? 24 : 8;
    const delta = event.key === "ArrowDown" ? step : -step;
    setPanelHeight(
      clampPanelHeight((panelHeight ?? rect.height) + delta, window.innerHeight),
    );
  };

  const sendByte = (attribute: string, byte: number) => {
    void run(attribute, () => commands.setFader(attribute, byte * 257));
  };

  const masterByte = toByte(frame.master);

  return (
    <section
      className={`console-deck${compact ? " is-compact" : ""}`}
      aria-label="Konsol Kinglight"
      style={hasDeckStyle ? deckStyle : undefined}
    >
      <button
        type="button"
        className="kl-drag-handle"
        aria-label="Geser panel konsol. Seret untuk menggeser, tombol panah memindahkan panel, klik ganda mengembalikan posisi."
        title="Seret untuk geser panel"
        onPointerDown={onHandlePointerDown}
        onPointerMove={onHandlePointerMove}
        onPointerUp={endHandleDrag}
        onPointerCancel={endHandleDrag}
        onKeyDown={onHandleKeyDown}
        onDoubleClick={() => setPanelPos(null)}
      >
        <span aria-hidden="true" />
        <span aria-hidden="true" />
        <span aria-hidden="true" />
      </button>
      <button
        type="button"
        className="kl-resize-handle"
        aria-label="Ubah tinggi panel konsol. Seret ke atas atau bawah, tombol panah mengubah tinggi, klik ganda mengembalikan tinggi bawaan."
        title="Seret untuk ubah tinggi panel"
        onPointerDown={onResizePointerDown}
        onPointerMove={onResizePointerMove}
        onPointerUp={endResizeDrag}
        onPointerCancel={endResizeDrag}
        onKeyDown={onResizeKeyDown}
        onDoubleClick={() => setPanelHeight(null)}
      >
        <span aria-hidden="true" />
        <span aria-hidden="true" />
        <span aria-hidden="true" />
      </button>
      <div className="console-faders" aria-hidden={compact}>
        <div className="console-row console-top-row">
          <div className="console-cluster console-mode-cluster" role="group" aria-label="Mode dan bank channel">
            <button
              type="button"
              className={`kl-key kl-mode-toggle ${mode === "fixture" ? "is-fixture" : "is-playback"}`}
              aria-pressed={mode === "playback"}
              title="Klik untuk beralih mode FIXTURE / PLAYBACK"
              onClick={() => setMode((current) => (current === "fixture" ? "playback" : "fixture"))}
            >
              {mode === "fixture" ? "FIXTURE" : "PLAYBACK"}
            </button>
            <div className="kl-bank-stack" role="group" aria-label="Bank channel">
              <button
                type="button"
                className="kl-key kl-bank-pill"
                aria-pressed={frame.channelBank === 1}
                onClick={() => void run("bank", () => commands.setBank(1))}
              >
                <span className="kl-pill-dot" aria-hidden="true" />
                <span>1-16</span>
              </button>
              <button
                type="button"
                className="kl-key kl-bank-pill"
                aria-pressed={frame.channelBank === 2}
                onClick={() => void run("bank", () => commands.setBank(2))}
              >
                <span className="kl-pill-dot" aria-hidden="true" />
                <span>17-32</span>
              </button>
            </div>
          </div>

          <div className="console-cluster page-keys" role="group" aria-label="Halaman playback">
            <span className="cluster-label">PLAYBACK PAGE</span>
            <div className="page-key-row">
              {pages.map((page) => (
                <button
                  key={page}
                  type="button"
                  className="kl-key kl-key-blue kl-page-key num"
                  aria-pressed={frame.activePage === page}
                  onClick={() => void run("page", () => commands.setPage(page))}
                >
                  {page}
                </button>
              ))}
            </div>
          </div>

          <div className="console-cluster operation-keys" role="group" aria-label="Operasi programmer">
            <button
              type="button"
              className="kl-key kl-key-blue kl-op-key"
              onClick={() => onView({ kind: "operation", action: "move" })}
            >
              MOVE
            </button>
            <button
              type="button"
              className="kl-key kl-key-blue kl-op-key kl-op-twoline"
              onClick={() => onView({ kind: "operation-pick" })}
            >
              <span>COPY</span>
              <span>INCLUDE</span>
            </button>
            <button
              type="button"
              className="kl-key kl-key-blue kl-op-key kl-op-twoline"
              title={mode === "fixture" ? "Mode fixture: menu Off programmer" : "Mode playback: hapus scene atau chase"}
              onClick={() =>
                onView(mode === "fixture" ? { kind: "off" } : { kind: "operation", action: "delete" })
              }
            >
              <span>DELETE</span>
              <span>OFF</span>
            </button>
            <button
              type="button"
              className="kl-key kl-key-blue kl-op-key"
              onClick={() => onView({ kind: "time" })}
            >
              TIME
            </button>
            <button
              type="button"
              className="kl-key kl-key-blue kl-op-key"
              onClick={() => onView({ kind: "shape-menu" })}
            >
              SHAPE
            </button>
            <button
              type="button"
              className="kl-key kl-key-blue kl-op-key"
              onClick={() => onView({ kind: "setup" })}
            >
              SETUP
            </button>
          </div>
        </div>

        <div className="console-row console-group-row">
          <div className="console-cluster" role="group" aria-label="Grup fixture">
            {GROUPS.map((group) => {
              const pressed = frame.activeGroup === group.value;
              return (
                <button
                  key={group.value}
                  type="button"
                  className="kl-key kl-key-blue kl-group-key"
                  aria-pressed={pressed}
                  onClick={() => void run("group", () => commands.setGroup(pressed ? 0 : group.value))}
                >
                  {group.label}
                </button>
              );
            })}
            <button
              type="button"
              className="kl-key kl-key-blue kl-group-util"
              onClick={() => onConsoleAction("select_all")}
            >
              ALL
            </button>
            <button
              type="button"
              className="kl-key kl-key-blue kl-group-util"
              onClick={() => onConsoleAction("locate")}
            >
              LOC
            </button>
          </div>
        </div>

        <div className="console-row kl-unit-row">
          <button
            type="button"
            className={`kl-key kl-blackout${frame.output.blackout ? " is-on" : ""}`}
            aria-pressed={frame.output.blackout}
            onClick={() => void run("blackout", () => commands.setBlackout(!frame.output.blackout))}
          >
            <span>BLACK</span>
            <span>OUT</span>
          </button>
          {SLOT_NUMBERS.map((slot) => {
            const selected = frame.fixtures.some((fixture) => fixture.slot === slot && fixture.selected);
            const cued = recorded[slot - 1] === true;
            const patched = frame.patches[slot - 1]?.patched ?? false;
            const chaseConnected =
              mode === "playback" &&
              (frame.chases?.find((item) => item.slot === slot)?.connected ?? false);
            return (
              <button
                key={slot}
                type="button"
                className={`kl-key kl-unit-key num ${patched ? "is-standard" : "is-extended"}${selected ? " is-selected" : ""}${cued ? " is-cued" : ""}${chaseConnected ? " is-connected" : ""}`}
                {...(mode === "fixture" && !awaitingSlot ? { "aria-pressed": selected } : {})}
                aria-label={
                  awaitingSlot
                    ? `Pilih slot target ${slot}`
                    : mode === "playback"
                      ? `${frame.playbackKinds?.[slot - 1] === "chase" ? "Chase" : "Slot playback"} ${slot}`
                      : `Unit ${slot}`
                }
                title={
                  mode === "playback" && canFlash(slot)
                    ? "Klik: toggle playback. Klik chase berjalan: hubungkan ke kontrol. Tahan: flash momenter"
                    : mode === "fixture"
                      ? "Klik: pilih fixture. Shift+klik: pilih rentang dari klik terakhir"
                      : undefined
                }
                onPointerDown={() => startFlash(slot)}
                onPointerUp={() => endFlash(slot)}
                onPointerCancel={() => endFlash(slot)}
                onPointerLeave={() => endFlash(slot)}
                onClick={(event) => {
                  if (awaitingSlot) {
                    onSlot(slot);
                  } else if (mode === "fixture") {
                    if (event.shiftKey && anchorRef.current !== null) {
                      selectFixtureRange(anchorRef.current, slot);
                    } else {
                      anchorRef.current = slot;
                      void run(`fixture-${slot}`, () => commands.selectFixture(slot));
                    }
                  } else {
                    pressPlayback(slot);
                  }
                }}
              >
                <span className="kl-unit-led" aria-hidden="true" />
                <span className="kl-unit-num">{slot}</span>
              </button>
            );
          })}
        </div>

        <div className="kl-fader-bank" role="group" aria-label="Master dan 16 fader">
          <div className="kl-fader-strip is-master">
            <output className="kl-fader-value num" aria-label="Master value">
              {masterByte}
            </output>
            <input
              className="kl-fader-track is-master-track"
              type="range"
              min={0}
              max={255}
              step={1}
              value={masterByte}
              aria-label="Fader master"
              onChange={(event) => sendByte(MASTER_ATTRIBUTE, Number(event.target.value))}
            />
            <button
              type="button"
              className="kl-key kl-fader-key is-full-btn"
              onClick={() => sendByte(MASTER_ATTRIBUTE, 255)}
            >
              FULL
            </button>
          </div>
          {definitions.map((definition) => {
            const byte =
              definition.channel === null
                ? toByte(levels[definition.index])
                : (faderValues[definition.index] ?? 0);
            const clampedByte = Math.round(clamp(byte, 0, 255));
            const addressLabel = faderLabels[definition.index] ?? "---";
            const isUnassigned =
              definition.channel !== null && addressLabel === "---";
            const unavailable = definition.disabled || noFixture || isUnassigned;
            const buttonLabel =
              definition.channel === null ? definition.label : addressLabel;
            const readoutText = definition.disabled
              ? "---"
              : noFixture
                ? "0"
                : String(clampedByte);
            const slotChaseConnected =
              definition.slot !== null &&
              (frame.chases?.find((item) => item.slot === definition.slot)?.connected ?? false);

            return (
              <div className="kl-fader-strip" key={definition.key}>
                <output className="kl-fader-value num" aria-label={`${definition.label} value`}>
                  {readoutText}
                </output>
                <input
                  className="kl-fader-track"
                  type="range"
                  min={0}
                  max={255}
                  step={1}
                  value={unavailable ? 0 : clampedByte}
                  disabled={unavailable}
                  aria-label={`Fader ${definition.label}`}
                  onChange={(event) => {
                    const value = Number(event.target.value);
                    if (definition.channel === null && definition.slot !== null) {
                      if (value > 0 && recorded[definition.slot - 1] !== true) return;
                      void run(`playback-${definition.slot}`, () =>
                        commands.setPlayback(definition.slot as number, value * 257),
                      );
                    } else {
                      sendByte(definition.attribute, value);
                    }
                  }}
                />
                <button
                  type="button"
                  className={`kl-key kl-fader-key num${isUnassigned ? " is-unassigned" : ""}${faderEdits[definition.index] ? " is-edited" : ""}${slotChaseConnected ? " is-connected" : ""}`}
                  disabled={unavailable}
                  aria-label={`Tombol ${buttonLabel}`}
                  onPointerDown={() => {
                    if (mode === "playback" && definition.slot !== null) startFlash(definition.slot);
                  }}
                  onPointerUp={() => {
                    if (mode === "playback" && definition.slot !== null) endFlash(definition.slot);
                  }}
                  onPointerCancel={() => {
                    if (mode === "playback" && definition.slot !== null) endFlash(definition.slot);
                  }}
                  onPointerLeave={() => {
                    if (mode === "playback" && definition.slot !== null) endFlash(definition.slot);
                  }}
                  onClick={() => {
                    if (mode === "fixture") {
                      sendByte(definition.attribute, clampedByte > 0 ? 0 : 255);
                    } else if (definition.slot !== null) {
                      if (awaitingSlot) onSlot(definition.slot);
                      else pressPlayback(definition.slot);
                    }
                  }}
                >
                  {buttonLabel}
                </button>
              </div>
            );
          })}
        </div>
      </div>

      <aside className="console-side">
        <DisplayPanel
          frame={frame}
          run={run}
          view={view}
          encoderPair={encoderPair}
          onPair={onPair}
          onView={onView}
          onSlot={onSlot}
          onEnter={onEnter}
          onConsoleAction={onConsoleAction}
          onOpenDialog={onOpenDialog}
        />
        <EncoderDeck frame={frame} run={run} pair={encoderPair} onPair={onPair} />
      </aside>

      <footer className={`console-footer${frame.output.armed ? " has-live-output" : ""}`} role="toolbar" aria-label="Utilitas konsol">
        <button
          type="button"
          className="kl-footer-pill is-mode-pill"
          aria-pressed={!compact}
          title="Beralih antara Compact dan Konsol Penuh (F2)"
          onClick={() => onCompact(!compact)}
        >
          {compact ? "Konsol penuh" : "Compact"}
        </button>
        <button type="button" className="kl-footer-pill" onClick={() => onOpenDialog("show")}>
          Shows
        </button>
        <button type="button" className="kl-footer-pill" onClick={() => onOpenDialog("artnet")}>
          Art-Net
        </button>
        <button type="button" className="kl-footer-pill" onClick={() => onOpenDialog("dmx")}>
          DMX
        </button>
        <button
          type="button"
          className="kl-footer-pill"
          aria-pressed={fullscreen}
          title="Layar penuh (F11)"
          onClick={onToggleFullscreen}
        >
          {fullscreen ? "Keluar" : "Layar penuh"}
        </button>
        {frame.output.armed ? (
          <div className="kl-footer-live" role="group" aria-label="Kontrol output langsung">
            <button
              type="button"
              className={`kl-footer-pill kl-footer-bo${frame.output.blackout ? " is-on" : ""}`}
              aria-pressed={frame.output.blackout}
              onClick={() => void run("blackout", () => commands.toggleBlackout())}
            >
              BO
            </button>
            <button
              type="button"
              className="kl-footer-pill kl-footer-stop"
              onClick={() => void run("stop-output", () => commands.stopOutput())}
            >
              Stop
            </button>
          </div>
        ) : null}
      </footer>
    </section>
  );
}
