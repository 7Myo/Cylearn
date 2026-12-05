import { useEffect, useRef, useState } from "react";
import init, { Notebook as RustNotebook, History as RustHistory, Catalog as RustCatalog } from "./rust-ui/cylearn_ui.js";
import wasmUrl from "./rust-ui/cylearn_ui_bg.wasm?url";

let ready: Promise<unknown> | undefined;
export function Catalog({ english }: { english: boolean }) {
  const host = useRef<HTMLDivElement>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    let view: RustCatalog | undefined;
    ready ??= init({ module_or_path: wasmUrl });
    void ready.then(() => {
      if (active && host.current) view = new RustCatalog(host.current, english);
    }).catch(() => { if (active) setFailed(true); });
    return () => { active = false; view?.free(); };
  }, [english]);
  return <>{failed && <p role="alert">{english ? "Catalog unavailable." : "Catalogue indisponible."}</p>}<div ref={host} /></>;
}
export function Notebook({ sessionId, english }: { sessionId: number; english: boolean }) {
  const host = useRef<HTMLDivElement>(null);
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    let view: RustNotebook | undefined;
    ready ??= init({ module_or_path: wasmUrl });
    void ready.then(() => {
      if (active && host.current) view = new RustNotebook(host.current, BigInt(sessionId), english);
    }).catch(() => { if (active) setFailed(true); });
    return () => { active = false; view?.free(); };
  }, [sessionId, english]);
  return <>{failed && <p role="alert">{english ? "Notebook unavailable." : "Carnet indisponible."}</p>}<div ref={host} /></>;
}

export function History({ sessions, onSelect, english }: { sessions: unknown[]; onSelect: (id: number) => void; english: boolean }) {
  const host = useRef<HTMLDivElement>(null);
  const callback = useRef(onSelect);
  callback.current = onSelect;
  const [failed, setFailed] = useState(false);
  useEffect(() => {
    let active = true;
    let view: RustHistory | undefined;
    ready ??= init({ module_or_path: wasmUrl });
    void ready.then(() => {
      if (active && host.current) view = new RustHistory(host.current, sessions, (id: number) => callback.current(id), english);
    }).catch(() => { if (active) setFailed(true); });
    return () => { active = false; view?.free(); };
  }, [sessions, english]);
  return <>{failed && <p role="alert">{english ? "History unavailable." : "Historique indisponible."}</p>}<div ref={host} /></>;
}
