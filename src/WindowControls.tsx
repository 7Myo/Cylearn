import { getCurrentWindow } from "@tauri-apps/api/window";
import { Maximize, Minimize, Minus, X } from "lucide-react";
import { useState } from "react";

export function WindowControls() {
  const [fullscreen, setFullscreen] = useState(false);
  const [error, setError] = useState("");

  async function run(action: "close" | "minimize" | "fullscreen") {
    setError("");
    try {
      const window = getCurrentWindow();
      if (action === "fullscreen") {
        await window.setFullscreen(!fullscreen);
        setFullscreen(!fullscreen);
      } else {
        await window[action]();
      }
    } catch {
      setError("Commande de fenêtre indisponible.");
    }
  }

  return (
    <div className="titlebar" data-tauri-drag-region>
      <div className="traffic" role="group" aria-label="Fenêtre">
        <button type="button" className="traffic-close" aria-label="Fermer la fenêtre" onClick={() => void run("close")}><X aria-hidden="true" /></button>
        <button type="button" className="traffic-minimize" aria-label="Réduire la fenêtre" onClick={() => void run("minimize")}><Minus aria-hidden="true" /></button>
        <button type="button" className="traffic-fullscreen" aria-pressed={fullscreen} aria-label="Plein écran" onClick={() => void run("fullscreen")}>
          {fullscreen ? <Minimize aria-hidden="true" /> : <Maximize aria-hidden="true" />}
        </button>
      </div>
      {error && <span role="alert" className="window-error">{error}</span>}
    </div>
  );
}
