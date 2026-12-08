import { useEffect, useState } from "react";
import { commands } from "../ipc";
import type { FrameSnapshot, RunCommand } from "../types";

interface ShowManagerProps {
  frame: FrameSnapshot;
  shows: string[];
  run: RunCommand;
  refreshShows: () => Promise<void>;
  busy: string | null;
  notify: (kind: "ok" | "error", text: string) => void;
}

export function ShowManager({
  frame,
  shows,
  run,
  refreshShows,
  busy,
  notify,
}: ShowManagerProps) {
  const [name, setName] = useState("");
  const [selected, setSelected] = useState("");
  const [feedback, setFeedback] = useState<string | null>(null);
  const [confirmOverwrite, setConfirmOverwrite] = useState(false);
  const [confirmDelete, setConfirmDelete] = useState(false);

  useEffect(() => {
    if (shows.length === 0) {
      setSelected("");
      return;
    }
    if (!shows.includes(selected)) setSelected(shows[0]);
  }, [shows, selected]);

  const save = async () => {
    const trimmed = name.trim();
    if (!trimmed) {
      setFeedback("Enter a show name before saving.");
      return;
    }
    const stem = trimmed.replace(/\.kinglight$/i, "");
    const alreadyExists = shows.some(
      (show) => show.toLowerCase() === stem.toLowerCase(),
    );
    if (alreadyExists && !confirmOverwrite) {
      setConfirmOverwrite(true);
      setFeedback(`Show "${stem}" already exists. Click Save again to overwrite it.`);
      return;
    }
    const path = await run("save-show", () => commands.saveShow(trimmed));
    if (path) {
      setConfirmOverwrite(false);
      setFeedback(`Saved to ${path}`);
      notify("ok", "Show saved.");
      await refreshShows();
    }
  };

  const remove = async () => {
    if (!selected) {
      setFeedback("Select a saved show first.");
      return;
    }
    if (frame.output.armed) {
      setFeedback("Stop output before deleting a show.");
      return;
    }
    if (!confirmDelete) {
      setConfirmDelete(true);
      setFeedback(`Delete "${selected}" permanently? Click Delete again to confirm.`);
      return;
    }
    const result = await run("delete-show", () => commands.deleteShow(selected));
    if (result !== undefined) {
      setConfirmDelete(false);
      setFeedback(`Deleted ${selected}.`);
      notify("ok", "Show deleted.");
      await refreshShows();
    }
  };

  const load = async () => {
    if (!selected) {
      setFeedback("Select a saved show first.");
      return;
    }
    if (frame.output.armed) {
      setFeedback("Stop output before loading a show.");
      return;
    }
    const snapshot = await run("load-show", () => commands.loadShow(selected));
    if (snapshot) {
      setFeedback(`Loaded ${selected}. Output is disarmed.`);
      notify("ok", "Show loaded.");
      await refreshShows();
    }
  };

  return (
    <section className="panel show-panel" aria-labelledby="show-title">
      <div className="panel-head">
        <div>
          <h2 id="show-title" className="panel-title">Show manager</h2>
          <p className="panel-sub">Local show files</p>
        </div>
        <button
          type="button"
          className="btn"
          disabled={busy !== null}
          onClick={() => void refreshShows()}
        >
          Refresh
        </button>
      </div>

      <div className="show-form">
        <label className="field-label">
          Show name
          <input
            className="field"
            value={name}
            placeholder="show name"
            onChange={(event) => {
              setName(event.target.value);
              setConfirmOverwrite(false);
            }}
          />
        </label>
        <button
          type="button"
          className="btn"
          disabled={busy !== null || !name.trim()}
          aria-pressed={confirmOverwrite}
          onClick={() => void save()}
        >
          {confirmOverwrite ? "Overwrite?" : "Save"}
        </button>
      </div>

      <div className="show-form">
        <label className="field-label">
          Saved shows
          <select
            className="field"
            value={selected}
            onChange={(event) => {
              setSelected(event.target.value);
              setConfirmDelete(false);
            }}
          >
            <option value="">No show selected</option>
            {shows.map((show) => (
              <option key={show} value={show}>{show}</option>
            ))}
          </select>
        </label>
        <button
          type="button"
          className="btn btn-primary"
          disabled={busy !== null || !selected}
          onClick={() => void load()}
        >
          Load
        </button>
        <button
          type="button"
          className="btn"
          disabled={busy !== null || !selected}
          aria-pressed={confirmDelete}
          onClick={() => void remove()}
        >
          {confirmDelete ? "Confirm delete" : "Delete"}
        </button>
      </div>

      {shows.length === 0 ? (
        <p className="empty-inline" role="status">No saved shows found.</p>
      ) : null}
      {feedback ? <p className="feedback" role="status">{feedback}</p> : null}
    </section>
  );
}
