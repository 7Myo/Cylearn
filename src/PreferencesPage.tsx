import { AppearanceSettingsView, AssistantPreferences, RootMeSettings } from "./Notebook.tsx";
import { useState, type FormEvent } from "react";
import type { Copy } from "./copy.ts";
import { type Locale, type Preferences } from "./preferences.ts";

export function PreferencesPage({ initial, labels, onSave }: {
  initial: Preferences;
  labels: Copy;
  onSave: (preferences: Preferences) => Promise<void>;
}) {
  const [draft, setDraft] = useState(initial);
  const [saving, setSaving] = useState(false);
  const [message, setMessage] = useState<"saved" | "error">();

  function edit(update: Partial<Preferences>) {
    setDraft((current) => ({ ...current, ...update }));
    setMessage(undefined);
  }

  async function save(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    if (saving) return;
    setSaving(true);
    try {
      await onSave({ ...draft, accent: draft.accent.toUpperCase() });
      setMessage("saved");
    } catch {
      setMessage("error");
    } finally {
      setSaving(false);
    }
  }

  return (
    <>
      <header className="page-header"><h1>{labels.nav.reglages}</h1></header>
      <AppearanceSettingsView />
      <form className="settings" onSubmit={(event) => void save(event)}>
        <fieldset className="about pane" disabled={saving}>
          <legend className="visually-hidden">{labels.titleAppearance}</legend>
          <h2 aria-hidden="true">{labels.nav.accueil === "Home" ? "General" : "Général"}</h2>
          <label className="field">{labels.language}
            <select className="draft-locale" value={draft.locale} onChange={(event) => edit({ locale: event.currentTarget.value as Locale })}>
              <option value="fr">{labels.french}</option>
              <option value="en">{labels.english}</option>
            </select>
          </label>
        </fieldset>
        <fieldset className="about pane" disabled={saving}>
          <legend className="visually-hidden">{labels.training}</legend>
          <h2 aria-hidden="true">{labels.training}</h2>
          <label className="field">{labels.goal} ({labels.minutes})
            <input className="draft-weekly-goal" type="number" min="15" max="10080" required value={draft.weeklyGoalMinutes || ""}
              onChange={(event) => edit({ weeklyGoalMinutes: Number(event.currentTarget.value) })} />
          </label>
          <label className="check"><input className="draft-notifications" type="checkbox" checked={draft.notifications}
            onChange={(event) => edit({ notifications: event.currentTarget.checked })} />{labels.notifications}</label>
          <label className="check"><input className="draft-browser" type="checkbox" checked={draft.browser}
            onChange={(event) => edit({ browser: event.currentTarget.checked })} />{labels.browser}</label>
        </fieldset>
        <div className="settings-submit">
          <button type="submit" className="primary" disabled={saving}>{saving ? labels.saving : labels.save}</button>
          {message === "saved" && <span role="status">{labels.saved}</span>}
          {message === "error" && <span role="alert" className="inline-error">{labels.saveError}</span>}
        </div>
      </form>
      <RootMeSettings english={labels.nav.accueil === "Home"} />
      <AssistantPreferences english={labels.nav.accueil === "Home"} />
    </>
  );
}
