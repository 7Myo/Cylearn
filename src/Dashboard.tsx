import { invoke } from "@tauri-apps/api/core";
import { ArrowUpRight, FolderKanban, History } from "lucide-react";
import { useEffect, useState } from "react";
import type { Copy } from "./copy.ts";

const platforms = [
  ["Root-Me", "rootMe"],
  ["Hack The Box", "hackTheBox"],
  ["TryHackMe", "tryHackMe"],
] as const;

export function Dashboard({ labels, weeklyGoal }: { labels: Copy; weeklyGoal?: number }) {
  const [openError, setOpenError] = useState(false);
  const hour = new Date().getHours();
  const [sessions, setSessions] = useState<{ id: number; title: string; createdAt: number; elapsedSeconds: number; completedAt: number | null }[]>();
  useEffect(() => {
    let active = true;
    invoke<typeof sessions>("session_list").then((value) => { if (active) setSessions(value); }, () => { if (active) setOpenError(true); });
    return () => { active = false; };
  }, []);
  const weekStart = new Date();
  weekStart.setHours(0, 0, 0, 0);
  weekStart.setDate(weekStart.getDate() - ((weekStart.getDay() + 6) % 7));
  const minutes = sessions && Math.floor(sessions.filter((session) => session.createdAt * 1000 >= weekStart.getTime()).reduce((sum, session) => sum + session.elapsedSeconds, 0) / 60);
  const completed = sessions?.filter((session) => session.completedAt !== null).length;

  async function openPlatform(platform: typeof platforms[number][1]) {
    setOpenError(false);
    try {
      await invoke("open_platform", { platform });
    } catch {
      setOpenError(true);
    }
  }

  return (
    <>
      <section className="welcome pane" aria-labelledby="welcome-heading">
        <div>
          <p className="greeting">{hour < 18 ? labels.morning : labels.evening}</p>
          <h1 id="welcome-heading">{labels.welcome}</h1>
          <p className="lede">{labels.welcomeText}</p>
          <a className="primary" href="#espaces"><FolderKanban size={17} aria-hidden="true" />{labels.visitSpaces}</a>
        </div>
      </section>
      <div className="dashboard-grid">
        <section className="about pane">
          <h2>{labels.weekly}</h2>
          <dl className="week-figures">
            <div><dt>{labels.goal}</dt><dd>{weeklyGoal && minutes !== undefined ? `${minutes} / ${weeklyGoal} ${labels.shortMinutes}` : "—"}</dd></div>
            <div><dt>{labels.completed}</dt><dd>{completed ?? "—"}</dd></div>
          </dl>
          {weeklyGoal && <progress aria-label={labels.goal} value={Math.min(minutes ?? 0, weeklyGoal)} max={weeklyGoal} />}
        </section>
        <section className="about pane">
          <h2>{labels.recent}</h2>
          {sessions?.length ? sessions.slice(0, 5).map((session) => <p className="empty-row" key={session.id}><History size={17} aria-hidden="true" />{session.title || `CTF #${session.id}`}</p>) : <p className="empty-row"><History size={17} aria-hidden="true" />{sessions ? labels.noSessions : labels.loading}</p>}
        </section>
        <section className="about pane platform-card">
          <h2>{labels.platforms}</h2>
          <div className="platforms">
            {platforms.map(([name, platform]) => (
              <button type="button" key={name} className="secondary" onClick={() => void openPlatform(platform)}>
                {name}<ArrowUpRight size={15} aria-hidden="true" />
              </button>
            ))}
          </div>
          {openError && <p role="alert" className="inline-error">{labels.platformError}</p>}
        </section>
      </div>
    </>
  );
}
