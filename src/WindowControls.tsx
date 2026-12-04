import { getCurrentWindow } from "@tauri-apps/api/window";
import { Maximize, Minimize, Minus, X } from "lucide-react";
import { useState } from "react";
import type { Copy } from "./copy.ts";

export function WindowControls({ labels }: { labels: Copy }) {
  const [fullscreen, setFullscreen] = useState(false);
  const [error, setError] = useState(false);

  async function run(action: "close" | "minimize" | "fullscreen") {
    setError(false);
    try {
      const window = getCurrentWindow();
      if (action === "fullscreen") {
        await window.setFullscreen(!fullscreen);
        setFullscreen(!fullscreen);
      } else {
        await window[action]();
      }
    } catch {
      setError(true);
    }
  }

  return (
    <div className="titlebar" data-tauri-drag-region>
      <div className="traffic" role="group" aria-label={labels.window}>
        <button type="button" className="traffic-close" aria-label={labels.closeWindow} onClick={() => void run("close")}><X aria-hidden="true" /></button>
        <button type="button" className="traffic-minimize" aria-label={labels.minimize} onClick={() => void run("minimize")}><Minus aria-hidden="true" /></button>
        <button type="button" className="traffic-fullscreen" aria-pressed={fullscreen} aria-label={labels.fullscreen} onClick={() => void run("fullscreen")}>
          {fullscreen ? <Minimize aria-hidden="true" /> : <Maximize aria-hidden="true" />}
        </button>
      </div>
      {error && <span role="alert" className="window-error">{labels.windowError}</span>}
    </div>
  );
}
