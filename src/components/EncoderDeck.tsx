import { useEffect, useRef } from "react";
import type { PointerEvent as ReactPointerEvent, WheelEvent as ReactWheelEvent } from "react";
import { commands } from "../ipc";
import {
  applyEncoderStep,
  chaseTempoStep,
  encoderDisplayValue,
  encoderPlateValue,
  encoderTargetLabel,
  encoderTargets,
  formatTempoPercent,
  nextEncoderPair,
  type EncoderPair,
  type EncoderTarget,
} from "../lib/console";
import { clamp } from "../lib/format";
import { defaultShapeParams } from "../lib/shapes";
import { getSelectedShape, type EncoderMode, type FrameSnapshot, type RunCommand } from "../types";

interface EncoderDeckProps {
  frame: FrameSnapshot;
  run: RunCommand;
  pair: EncoderPair;
  onPair: (pair: EncoderPair) => void;
}

const PAIR_SHORT_LABEL: Record<EncoderPair, string> = {
  "pan-tilt": "PAN/TILT",
  "size-speed": "SIZE/BPM",
  "rep-spr": "REP/SPR",
};

const ENCODER_MODES: EncoderMode[] = ["normal", "fine", "ultra"];

function maximumFor(target: EncoderTarget): number {
  if (target === "pan" || target === "tilt") return 65535;
  if (target === "size") return 255;
  if (target === "speed") return 240;
  if (target === "repeat") return 360;
  return 63;
}

function numericValue(text: string): number {
  const parsed = Number.parseFloat(text);
  return Number.isFinite(parsed) ? parsed : 0;
}

export function EncoderDeck({ frame, run, pair, onPair }: EncoderDeckProps) {
  const dragRef = useRef<{ axis: "a" | "b"; lastX: number; remainder: number } | null>(null);
  const chainRef = useRef<Promise<unknown>>(Promise.resolve());
  const enqueue = (action: () => Promise<unknown>) => {
    const next = chainRef.current.then(action);
    chainRef.current = next;
    return next;
  };
  const selectedShape = getSelectedShape(frame);
  const shapeParamsRef = useRef(selectedShape?.params ?? defaultShapeParams());
  const pendingShapeCountRef = useRef(0);
  const repeatAccRef = useRef(0);
  const repeatTargetRef = useRef<EncoderTarget | null>(null);
  const selected = frame.fixtures.find((fixture) => fixture.selected);
  const connectedChase =
    frame.chases?.find((chase) => chase.connected && chase.playing) ??
    frame.chases?.find((chase) => chase.connected);
  const tempoActive = pair === "size-speed" && connectedChase?.playing === true;
  const tempoRef = useRef(1);
  const tempoPendingRef = useRef(0);

  useEffect(() => {
    if (pendingShapeCountRef.current === 0) {
      shapeParamsRef.current = selectedShape?.params ?? defaultShapeParams();
    }
  }, [selectedShape]);

  useEffect(() => {
    if (tempoPendingRef.current === 0) {
      tempoRef.current = connectedChase?.tempo ?? 1;
    }
    // connectedChase adalah objek snapshot baru tiap frame; tempo dan slot yang menjadi kunci.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [connectedChase?.slot, connectedChase?.tempo]);
  const targets = encoderTargets(pair);

  const valueFor = (axis: "a" | "b") => {
    const target = axis === "a" ? targets[0] : targets[1];
    const pan = selected ? Math.round(selected.pan * 65535) : null;
    const tilt = selected ? Math.round(selected.tilt * 65535) : null;
    const params =
      pendingShapeCountRef.current > 0
        ? shapeParamsRef.current
        : (selectedShape?.params ?? defaultShapeParams());
    if (axis === "b" && tempoActive && connectedChase) {
      return {
        target,
        label: "TEMPO",
        ariaText: `Tempo chase ${formatTempoPercent(connectedChase.tempo)}`,
        plateText: String(Math.round(connectedChase.tempo * 100)),
      };
    }
    return {
      target,
      label: encoderTargetLabel(target),
      ariaText: encoderDisplayValue(target, params, pan, tilt),
      plateText: encoderPlateValue(target, params, pan, tilt),
    };
  };

  const emit = (axis: "a" | "b", sign: 1 | -1) => {
    if (axis === "b" && tempoActive && connectedChase) {
      const nextTempo = chaseTempoStep(tempoRef.current, sign, frame.encoderMode);
      tempoRef.current = nextTempo;
      tempoPendingRef.current += 1;
      const slot = connectedChase.slot;
      void enqueue(() =>
        run("chase-tempo", () => commands.setChaseTempo(slot, nextTempo)).finally(() => {
          tempoPendingRef.current = Math.max(0, tempoPendingRef.current - 1);
        }),
      );
      return;
    }
    const target = axis === "a" ? targets[0] : targets[1];
    if (target === "pan" || target === "tilt") {
      if (!selected) return;
      void enqueue(() =>
        run(`encoder-${axis}`, () => commands.setEncoder(axis, sign, frame.encoderMode)),
      );
      return;
    }
    if (repeatTargetRef.current !== target) {
      repeatTargetRef.current = target;
      repeatAccRef.current = 0;
    }
    let base =
      pendingShapeCountRef.current > 0
        ? shapeParamsRef.current
        : (selectedShape?.params ?? defaultShapeParams());
    if (target === "repeat") {
      const threshold =
        frame.encoderMode === "normal" ? 1 : frame.encoderMode === "fine" ? 3 : 8;
      repeatAccRef.current += sign;
      if (Math.abs(repeatAccRef.current) < threshold) return;
      const stepSign = (repeatAccRef.current > 0 ? 1 : -1) as 1 | -1;
      repeatAccRef.current -= stepSign * threshold;
      base = applyEncoderStep(base, target, stepSign, "normal");
    } else {
      base = applyEncoderStep(base, target, sign, frame.encoderMode);
    }
    const next = base;
    shapeParamsRef.current = next;
    pendingShapeCountRef.current += 1;
    void enqueue(() =>
      run("shape-encoder", () =>
        commands.setShape(selectedShape?.kind ?? "Circle", next, selectedShape?.id).finally(() => {
          pendingShapeCountRef.current = Math.max(0, pendingShapeCountRef.current - 1);
        }),
      ),
    );
  };

  const onPointerDown = (axis: "a" | "b") => (event: ReactPointerEvent<HTMLButtonElement>) => {
    event.currentTarget.setPointerCapture(event.pointerId);
    dragRef.current = { axis, lastX: event.clientX, remainder: 0 };
  };

  const onPointerMove = (event: ReactPointerEvent<HTMLButtonElement>) => {
    const drag = dragRef.current;
    if (!drag) return;
    drag.remainder += event.clientX - drag.lastX;
    drag.lastX = event.clientX;
    while (Math.abs(drag.remainder) >= 12) {
      const sign = drag.remainder > 0 ? 1 : -1;
      drag.remainder -= sign * 12;
      emit(drag.axis, sign);
    }
  };

  const endDrag = (event: ReactPointerEvent<HTMLButtonElement>) => {
    if (event.currentTarget.hasPointerCapture(event.pointerId)) {
      event.currentTarget.releasePointerCapture(event.pointerId);
    }
    dragRef.current = null;
  };

  const onWheel = (axis: "a" | "b") => (event: ReactWheelEvent<HTMLButtonElement>) => {
    if (event.deltaY === 0) return;
    emit(axis, event.deltaY < 0 ? 1 : -1);
  };

  return (
    <section className="encoder-deck" aria-label="Encoder A dan B">
      <div className="encoder-plate">
        <div className="encoder-body">
          {(["a", "b"] as const).map((axis) => {
            const { target, label, ariaText, plateText } = valueFor(axis);
            const maximum = axis === "b" && tempoActive ? 400 : maximumFor(target);
            const numeric = numericValue(plateText);
            const rotation = clamp(numeric / maximum, 0, 1) * 270 - 135;
            const disabled = (target === "pan" || target === "tilt") && !selected;
            return (
              <div className="encoder-unit" key={axis}>
                <button
                  type="button"
                  role="slider"
                  className="encoder-knob"
                  title="Seret horizontal, roda mouse, atau tombol panah untuk memutar encoder"
                  disabled={disabled}
                  aria-label={`Encoder ${axis.toUpperCase()} ${label}`}
                  aria-valuemin={0}
                  aria-valuemax={maximum}
                  aria-valuenow={numeric}
                  aria-valuetext={ariaText}
                  onPointerDown={onPointerDown(axis)}
                  onPointerMove={onPointerMove}
                  onPointerUp={endDrag}
                  onPointerCancel={endDrag}
                  onWheel={onWheel(axis)}
                  onKeyDown={(event) => {
                    if (event.key === "ArrowUp" || event.key === "ArrowRight") {
                      event.preventDefault();
                      emit(axis, 1);
                    } else if (event.key === "ArrowDown" || event.key === "ArrowLeft") {
                      event.preventDefault();
                      emit(axis, -1);
                    }
                  }}
                >
                  <span className="encoder-center-dot" aria-hidden="true" />
                  <span className="encoder-marker-track" style={{ transform: `rotate(${rotation}deg)` }}>
                    <span className="encoder-marker" aria-hidden="true" />
                  </span>
                </button>
                <div className="encoder-caption">
                  <span className="encoder-axis">{axis.toUpperCase()}</span>
                  <output className="encoder-value num">
                    {label === "TEMPO" ? `${label} : ${plateText}%` : `${label} : ${plateText}`}
                  </output>
                </div>
              </div>
            );
          })}
          <div className="encoder-center-col">
            <div className="encoder-resolution" role="group" aria-label="Resolusi encoder">
              {ENCODER_MODES.map((mode) => (
                <button
                  key={mode}
                  type="button"
                  className="kl-key kl-res-btn"
                  aria-pressed={frame.encoderMode === mode}
                  onClick={() => void run("encoder-mode", () => commands.setEncoderMode(mode))}
                >
                  {mode.toUpperCase()}
                </button>
              ))}
            </div>
            <button
              type="button"
              className="encoder-pair-pill"
              title="Ganti pasangan parameter Encoder A/B"
              aria-label={`Pasangan encoder aktif: ${PAIR_SHORT_LABEL[pair]}. Klik untuk ganti.`}
              onClick={() => onPair(nextEncoderPair(pair))}
            >
              {PAIR_SHORT_LABEL[pair]}
            </button>
          </div>
        </div>
      </div>
    </section>
  );
}
