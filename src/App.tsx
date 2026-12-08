import { useCallback, useEffect, useRef, useState } from "react";
import { ConsolePanel } from "./components/ConsolePanel";
import { DmxMonitor } from "./components/DmxMonitor";
import { OutputBar } from "./components/OutputBar";
import { ShowManager } from "./components/ShowManager";
import { StagePreview } from "./components/StagePreview";
import { useKinglight } from "./hooks/useKinglight";
import { commands } from "./ipc";
import { HOME_VIEW, viewBack, type DisplayView, type EncoderPair } from "./lib/console";
import { categoryForKind } from "./lib/shapes";
import { formatError } from "./lib/format";
import { getSelectedShape } from "./types";

type DialogName = "show" | "artnet" | "dmx";

export default function App() {
  const kinglight = useKinglight();
  const [compact, setCompact] = useState(true);
  const [view, setView] = useState<DisplayView>(HOME_VIEW);
  const [encoderPair, setEncoderPair] = useState<EncoderPair>("pan-tilt");
  const [dialog, setDialog] = useState<DialogName | null>(null);
  const [fullscreen, setFullscreen] = useState(false);
  const dialogRef = useRef<HTMLDialogElement | null>(null);

  useEffect(() => {
    const element = dialogRef.current;
    if (!element) return;
    if (dialog && !element.open) element.showModal();
    if (!dialog && element.open) element.close();
  }, [dialog]);

  useEffect(() => {
    const onFullscreenChange = () => setFullscreen(document.fullscreenElement !== null);
    document.addEventListener("fullscreenchange", onFullscreenChange);
    return () => document.removeEventListener("fullscreenchange", onFullscreenChange);
  }, []);

  const applyView = useCallback((next: DisplayView) => {
    setView(next);
    if (next.kind === "shape-params" || next.kind === "time") setEncoderPair("size-speed");
    else if (next.kind === "home") setEncoderPair("pan-tilt");
  }, []);

  const toggleFullscreen = useCallback(() => {
    const target = document.documentElement;
    if (document.fullscreenElement) {
      void document.exitFullscreen().catch((error: unknown) => {
        kinglight.notify("error", `Keluar layar penuh gagal: ${formatError(error)}`);
      });
      return;
    }
    void target.requestFullscreen().catch((error: unknown) => {
      kinglight.notify("error", `Layar penuh gagal: ${formatError(error)}`);
    });
  }, [kinglight]);

  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "F11") {
        event.preventDefault();
        toggleFullscreen();
        return;
      }
      if (dialog !== null) return;
      const target = event.target as HTMLElement | null;
      const isTextField =
        (target instanceof HTMLInputElement &&
          target.type !== "range" &&
          target.type !== "checkbox" &&
          target.type !== "radio" &&
          target.type !== "button") ||
        target instanceof HTMLTextAreaElement ||
        target instanceof HTMLSelectElement;
      if (event.key === "F2" && !isTextField) {
        event.preventDefault();
        setCompact((current) => !current);
        return;
      }
      if (event.key === "Escape" && !isTextField && view.kind !== "home") {
        event.preventDefault();
        applyView(viewBack(view));
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [applyView, dialog, toggleFullscreen, view]);

  const dispatch = useCallback(
    (action: string, slot?: number, source?: number) =>
      kinglight.run(`console-${action}`, () =>
        commands.consoleAction(action, slot, source),
      ),
    [kinglight],
  );

  const handleSlot = useCallback(
    (slot: number) => {
      if (view.kind === "record") {
        const frameNow = kinglight.frame;
        if (
          frameNow?.recordedSlots?.[slot - 1] &&
          frameNow.playbackKinds?.[slot - 1] === "scene"
        ) {
          applyView({ kind: "record-choice", slot });
          return;
        }
        void dispatch("record", slot).then((result) => {
          if (result) applyView(HOME_VIEW);
        });
        return;
      }
      if (view.kind === "record-chase") {
        void kinglight
          .run("record-chase-step", () => commands.recordChaseStep(slot))
          .then((result) => {
            if (result) applyView(HOME_VIEW);
          });
        return;
      }
      if (view.kind === "operation") {
        const { action, source } = view;
        if ((action === "copy" || action === "move") && source === undefined) {
          applyView({ kind: "operation", action, source: slot });
          return;
        }
        void dispatch(action, slot, source).then((result) => {
          if (result) applyView(HOME_VIEW);
        });
        return;
      }
      dispatch("locate", slot);
    },
    [applyView, dispatch, view],
  );

  const handleEnter = useCallback(() => {
    if (view.kind === "record" || view.kind === "operation") {
      kinglight.notify("error", "Pilih slot pada panel konsol.");
      return;
    }
    if (view.kind === "operation-pick") {
      applyView({ kind: "operation", action: "copy" });
      return;
    }
    if (view.kind === "shape-menu" || view.kind === "shape-category") {
      const kind = kinglight.frame ? getSelectedShape(kinglight.frame)?.kind : undefined;
      applyView({ kind: "shape-edit", category: kind ? categoryForKind(kind) : "Tilt/Pan" });
      return;
    }
    if (view.kind === "shape-edit") {
      applyView({ kind: "shape-params", category: view.category });
      return;
    }
    if (view.kind === "record-chase") {
      kinglight.notify("error", "Pilih slot chase pada panel konsol.");
      return;
    }
    if (view.kind === "record-choice") {
      kinglight.notify("error", "Pilih MERGE SCENE atau REPLACE SCENE.");
      return;
    }
    if (view.kind === "patch") {
      kinglight.notify("error", "Pilih unit, alamat DMX, lalu profil pada menu patch.");
      return;
    }
    if (view.kind === "off") {
      dispatch("off_fixture");
      return;
    }
    if (view.kind === "shape-params" || view.kind === "shape-list") {
      if (kinglight.frame) {
        const active = getSelectedShape(kinglight.frame)?.playing ?? false;
        const shapeId = getSelectedShape(kinglight.frame)?.id;
        void kinglight.run(active ? "shape-stop" : "shape-play", () =>
          commands.shapePlay(!active, shapeId),
        );
      }
      return;
    }
    if (view.kind === "time") {
      // ENTER pada view time ditangani DisplayPanel: commit draft lalu kembali ke home.
      return;
    }
    if (view.kind === "setup") {
      setDialog("show");
      return;
    }
    dispatch("locate");
  }, [applyView, dispatch, kinglight, view]);

  if (kinglight.loadState === "loading") {
    return (
      <main className="kl-boot" role="status">
        <h1>Kinglight</h1>
        <p>Menghubungkan ke engine.</p>
      </main>
    );
  }

  if (kinglight.loadState === "error" || !kinglight.frame) {
    return (
      <main className="kl-boot" role="alert">
        <h1>Kinglight</h1>
        <p>{kinglight.loadError ?? "Snapshot tidak diterima."}</p>
        <button type="button" className="kl-key" onClick={kinglight.retryConnection}>
          Hubungkan ulang
        </button>
      </main>
    );
  }

  const frame = kinglight.frame;

  return (
    <div className="kl-app">
      <StagePreview
        fixtures={frame.fixtures}
        armed={frame.output.armed}
        blackout={frame.output.blackout}
      />

      <ConsolePanel
        frame={frame}
        run={kinglight.run}
        compact={compact}
        fullscreen={fullscreen}
        view={view}
        encoderPair={encoderPair}
        onCompact={setCompact}
        onToggleFullscreen={toggleFullscreen}
        onView={applyView}
        onSlot={handleSlot}
        onEnter={handleEnter}
        onConsoleAction={dispatch}
        onPair={setEncoderPair}
        onOpenDialog={setDialog}
      />

      {kinglight.notice && !dialog ? (
        <div
          className={`kl-notice${kinglight.notice.kind === "error" ? " is-error" : ""}`}
          role={kinglight.notice.kind === "error" ? "alert" : "status"}
        >
          <span>{kinglight.notice.text}</span>
          <button type="button" className="kl-key kl-key-mini" onClick={kinglight.clearNotice}>
            Tutup
          </button>
        </div>
      ) : null}

      <dialog
        ref={dialogRef}
        className="kl-dialog"
        aria-label="Pengaturan Kinglight"
        onClose={() => setDialog(null)}
      >
        <div className="kl-dialog-head">
          <strong>{dialog === "show" ? "Show" : dialog === "artnet" ? "Art-Net" : "DMX"}</strong>
          <button type="button" className="kl-key kl-key-mini" onClick={() => setDialog(null)}>
            Tutup
          </button>
        </div>
        {kinglight.notice ? (
          <div
            className={`kl-notice kl-dialog-notice${kinglight.notice.kind === "error" ? " is-error" : ""}`}
            role={kinglight.notice.kind === "error" ? "alert" : "status"}
          >
            <span>{kinglight.notice.text}</span>
            <button type="button" className="kl-key kl-key-mini" onClick={kinglight.clearNotice}>
              Tutup
            </button>
          </div>
        ) : null}
        <div className="kl-dialog-body">
          {dialog === "show" ? (
            <ShowManager
              frame={frame}
              shows={kinglight.shows}
              run={kinglight.run}
              refreshShows={kinglight.refreshShows}
              busy={kinglight.busy}
              notify={kinglight.notify}
            />
          ) : dialog === "artnet" ? (
            <OutputBar frame={frame} run={kinglight.run} busy={kinglight.busy} />
          ) : dialog === "dmx" ? (
            <DmxMonitor frame={frame} />
          ) : null}
        </div>
        <div className="kl-dialog-foot">
          <button type="button" className="kl-key" onClick={() => setDialog(null)}>
            Selesai
          </button>
        </div>
      </dialog>
    </div>
  );
}
