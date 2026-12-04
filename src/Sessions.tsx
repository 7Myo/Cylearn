import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import type { Copy } from "./copy.ts";

type Session = {
  id: number;
  title: string;
  target: string;
  objective: string;
  createdAt: number;
  elapsedSeconds: number;
  completedAt: number | null;
  durationSeconds: number;
  runningSince: number | null;
  alertMask: number;
};

export function Sessions({ labels, notifications }: { labels: Copy; notifications: boolean }) {
  const [sessions, setSessions] = useState<Session[]>([]);
  const [current, setCurrent] = useState<Session>();
  const [error, setError] = useState(false);
  const [busy, setBusy] = useState(false);
  const [running, setRunning] = useState(false);
  const [duration, setDuration] = useState(60);
  const [notices, setNotices] = useState<string[]>([]);
  type TimerState = { elapsedSeconds: number; durationSeconds: number; running: boolean; alerts: string[] };

  async function updateTimer(id: number, action: string, seconds?: number) {
    const state = await invoke<TimerState>("timer_checkpoint", { id, action, duration: seconds ?? null });
    setCurrent((session) => session?.id === id ? { ...session, elapsedSeconds: state.elapsedSeconds, durationSeconds: state.durationSeconds, runningSince: state.running ? Math.floor(Date.now() / 1000) : null } : session);
    setSessions((items) => items.map((session) => session.id === id ? { ...session, elapsedSeconds: state.elapsedSeconds, durationSeconds: state.durationSeconds, runningSince: state.running ? Math.floor(Date.now() / 1000) : null } : session));
    const messages: Record<string, string> = { half: labels.halfway, "15": labels.remaining15, "5": labels.remaining5, "30": labels.remaining30 };
    if (notifications) setNotices((items) => [...items, ...state.alerts.map((alert) => messages[alert]).filter(Boolean)]);
    return state;
  }

  useEffect(() => {
    if (!running || !current) return;
    let active = true;
    let pending = false;
    const id = current.id;
    const tick = async () => {
      if (pending) return;
      pending = true;
      try {
        await updateTimer(id, "tick");
      } catch {
        if (active) { setRunning(false); setError(true); }
      } finally {
        pending = false;
      }
    };
    void tick();
    const timer = window.setInterval(() => void tick(), 1000);
    return () => { active = false; window.clearInterval(timer); };
  }, [running, current?.id]);

  async function refresh() {
    try {
      setSessions(await invoke<Session[]>("session_list"));
      setError(false);
    } catch {
      setError(true);
    }
  }

  useEffect(() => { void refresh(); }, []);

  async function create() {
    setBusy(true);
    try {
      const session = await invoke<Session>("session_create");
      setRunning(false);
      setDuration(60);
      setCurrent(session);
      await refresh();
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  async function finish() {
    if (!current) return;
    setBusy(true);
    try {
      const state = await updateTimer(current.id, "pause");
      const finished = { ...current, elapsedSeconds: state.elapsedSeconds, completedAt: Math.floor(Date.now() / 1000), runningSince: null };
      await invoke("session_save", { session: finished });
      setCurrent(finished);
      setRunning(false);
      await refresh();
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  async function save() {
    if (!current) return;
    setBusy(true);
    try {
      await invoke("session_save", { session: current });
      await refresh();
    } catch {
      setError(true);
    } finally {
      setBusy(false);
    }
  }

  return (
    <>
      <header className="page-header"><h1>{labels.nav.espaces}</h1></header>
      <section className="about pane">
        <button type="button" className="primary" disabled={busy} onClick={() => void create()}>{labels.newSession}</button>
        {error && <p role="alert">{labels.storageError}</p>}
        <div className="platforms">
          {sessions.map((session) => <button type="button" className="secondary" key={session.id} onClick={() => { setRunning(session.runningSince !== null); setDuration(session.durationSeconds / 60); setNotices([]); setCurrent(session); }}>{session.title || `CTF #${session.id}`}</button>)}
        </div>
      </section>
      {current && <section className="about pane">
        <label className="field">{labels.sessionTitle}<input value={current.title} maxLength={200} onChange={(event) => setCurrent({ ...current, title: event.target.value })} /></label>
        <label className="field">{labels.sessionTarget}<input value={current.target} maxLength={500} onChange={(event) => setCurrent({ ...current, target: event.target.value })} /></label>
        <label className="field">{labels.sessionObjective}<textarea value={current.objective} maxLength={10000} onChange={(event) => setCurrent({ ...current, objective: event.target.value })} /></label>
        <p>{labels.elapsed} : {Math.floor(current.elapsedSeconds / 60)} min {current.elapsedSeconds % 60} s</p>
        <label className="field">{labels.duration}
          <input type="number" min="1" max="10080" value={duration} disabled={running}
            onChange={(event) => setDuration(Math.max(1, Math.min(10080, Number(event.target.value) || 1)))}
            onBlur={() => void updateTimer(current.id, "duration", duration * 60).catch(() => setError(true))} />
        </label>
        <button type="button" className="secondary" disabled={Boolean(current.completedAt)} onClick={() => void updateTimer(current.id, running ? "pause" : "start", duration * 60).then((state) => setRunning(state.running)).catch(() => setError(true))}>{running ? labels.pause : labels.start}</button>
        <div role="status">{notices.map((notice) => <p key={notice}>{notice}</p>)}</div>
        <div className="platforms">
          <button type="button" className="secondary" disabled={busy} onClick={() => void save()}>{labels.save}</button>
          {!current.completedAt && <button type="button" className="secondary" disabled={busy} onClick={() => void finish()}>{labels.finish}</button>}
        </div>
      </section>}
    </>
  );
}
