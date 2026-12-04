import "@fontsource-variable/bricolage-grotesque";
import { getVersion } from "@tauri-apps/api/app";
import { ArrowDownRight, ChevronRight, FolderKanban, Home as HomeIcon, Info, Search } from "lucide-react";
import { StrictMode, useEffect, useRef, useState } from "react";
import { createRoot } from "react-dom/client";
import { routeFromHash, type Route } from "./navigation.ts";
import { WindowControls } from "./WindowControls.tsx";
import "./style.css";

const navigation = [
  { route: "accueil", label: "Accueil", icon: HomeIcon },
  { route: "espaces", label: "Espaces CTF", icon: FolderKanban },
  { route: "a-propos", label: "À propos", icon: Info },
] as const;

function App() {
  const [route, setRoute] = useState<Route>(() => routeFromHash(location.hash));
  const [version, setVersion] = useState<string>();
  const content = useRef<HTMLElement>(null);

  useEffect(() => {
    const navigate = () => {
      setRoute(routeFromHash(location.hash));
      content.current?.focus();
    };
    window.addEventListener("hashchange", navigate);
    return () => window.removeEventListener("hashchange", navigate);
  }, []);

  useEffect(() => {
    let mounted = true;
    getVersion().then(
      (value) => { if (mounted) setVersion(`v${value}`); },
      () => { if (mounted) setVersion("Version indisponible"); },
    );
    return () => { mounted = false; };
  }, []);

  function renderLink({ route: destination, label, icon: Icon }: typeof navigation[number]) {
    return (
      <a key={destination} href={`#${destination}`} aria-current={route === destination ? "page" : undefined}>
        <Icon size={17} aria-hidden="true" />{label}
      </a>
    );
  }

  return (
    <div className="shell">
      <aside className="sidebar pane">
        <WindowControls />
        <a className="brand" href="#accueil" aria-label="Cylearn, accueil">
          <span className="brand-mark" aria-hidden="true"><ArrowDownRight size={17} strokeWidth={2.6} /></span>
          Cylearn
        </a>
        <PageSearch onNavigate={() => content.current?.focus()} />
        <nav className="navigation" aria-label="Navigation principale">
          {navigation.slice(0, 2).map(renderLink)}
          <div className="sidebar-footer">{renderLink(navigation[2])}</div>
        </nav>
      </aside>

      <main className="stage pane" ref={content} tabIndex={-1}>
        <div className="stage-drag" data-tauri-drag-region />
        <div className="page">
          {route === "accueil" && <Home />}
          {route === "espaces" && <Spaces />}
          {route === "a-propos" && <About version={version} />}
        </div>
      </main>
    </div>
  );
}

function PageSearch({ onNavigate }: { onNavigate: () => void }) {
  const dialog = useRef<HTMLDialogElement>(null);
  const input = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState("");

  function open() {
    if (!dialog.current?.open) {
      dialog.current?.showModal();
      input.current?.focus();
    }
  }

  useEffect(() => {
    function keyboardShortcut(event: KeyboardEvent) {
      if (event.ctrlKey && event.key.toLowerCase() === "k") {
        event.preventDefault();
        open();
      }
    }
    window.addEventListener("keydown", keyboardShortcut);
    return () => window.removeEventListener("keydown", keyboardShortcut);
  }, []);

  const term = query.trim().toLocaleLowerCase("fr");
  const results = navigation.filter(({ label }) => label.toLocaleLowerCase("fr").includes(term));

  return (
    <>
      <button className="search-trigger" type="button" aria-haspopup="dialog" aria-keyshortcuts="Control+K" onClick={open}>
        <Search size={15} aria-hidden="true" />
        <span>Rechercher</span><kbd aria-hidden="true">Ctrl</kbd><kbd aria-hidden="true">K</kbd>
      </button>
      <dialog ref={dialog} className="page-search pane" aria-label="Rechercher une page" onClose={() => setQuery("")}>
        <div className="search-input">
          <Search size={17} aria-hidden="true" />
          <input ref={input} value={query} onChange={(event) => setQuery(event.target.value)} aria-label="Nom de la page" placeholder="Rechercher une page…" />
          <button type="button" onClick={() => dialog.current?.close()}>Fermer</button>
        </div>
        <ul>
          {results.map(({ route, label, icon: Icon }) => (
            <li key={route}>
              <a href={`#${route}`} onClick={() => { dialog.current?.close(); onNavigate(); }}>
                <Icon size={17} aria-hidden="true" />{label}<ChevronRight size={15} aria-hidden="true" />
              </a>
            </li>
          ))}
        </ul>
        {results.length === 0 && <p role="status">Aucune page trouvée.</p>}
      </dialog>
    </>
  );
}

function Home() {
  const hour = new Date().getHours();
  return (
    <section className="welcome pane" aria-labelledby="welcome-heading">
      <div>
        <p className="greeting">{hour < 18 ? "Bonjour." : "Bonsoir."}</p>
        <h1 id="welcome-heading">Tout commence ici.</h1>
        <p className="lede">Retrouve tes espaces CTF et prépare tes prochaines sessions d’apprentissage.</p>
        <a className="primary" href="#espaces"><FolderKanban size={17} aria-hidden="true" /> Voir les espaces CTF</a>
      </div>
    </section>
  );
}

function Spaces() {
  return (
    <>
      <header className="page-header"><h1>Espaces CTF</h1></header>
      <div className="empty pane">
        <FolderKanban size={25} aria-hidden="true" />
        <h2>Création d’espaces à venir</h2>
        <p>La création et la reprise de sessions sont prévues pour la V0.3.</p>
        <a className="secondary" href="#accueil">Retour à l’accueil</a>
      </div>
    </>
  );
}

function About({ version }: { version?: string }) {
  return (
    <>
      <header className="page-header"><h1>À propos</h1></header>
      <section className="about pane" aria-labelledby="about-heading">
        <h2 id="about-heading">Cylearn</h2>
        <p>Compagnon local et open source pour l’apprentissage de la cybersécurité et l’organisation de sessions CTF.</p>
        <dl><div><dt>Version</dt><dd>{version ?? "Chargement…"}</dd></div><div><dt>Licence</dt><dd>MIT</dd></div></dl>
      </section>
    </>
  );
}

createRoot(document.getElementById("root")!).render(<StrictMode><App /></StrictMode>);
