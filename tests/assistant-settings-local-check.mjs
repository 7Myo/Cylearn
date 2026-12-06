import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import { access, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { basename, dirname, join, resolve } from "node:path";
import { setTimeout as delay } from "node:timers/promises";

assert.equal(process.platform, "win32", "Ce test utilise Microsoft WebView2.");
const executable = resolve(process.argv[2] ?? "src-tauri/target/release/cylearn.exe");
await access(executable);
const tempRoot = resolve(tmpdir());
const profile = await mkdtemp(join(tempRoot, "cylearn-smoke-"));
assert.equal(dirname(profile), tempRoot);
assert.ok(basename(profile).startsWith("cylearn-smoke-"));
const child = spawn(executable, {
  env: {
    ...process.env,
    WEBVIEW2_USER_DATA_FOLDER: profile,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: "--remote-debugging-port=0 --remote-debugging-address=127.0.0.1",
  },
  stdio: "ignore",
});
let ws;

async function eventually(check, timeout = 15_000) {
  const end = Date.now() + timeout;
  let error;
  do {
    try {
      const result = await check();
      if (result) return result;
    } catch (failure) {
      error = failure;
    }
    await delay(120);
  } while (Date.now() < end);
  throw new Error("État attendu absent dans la WebView", { cause: error });
}

try {
  await once(child, "spawn");
  const target = await eventually(async () => {
    assert.equal(child.exitCode, null, "Cylearn s’est arrêté au démarrage.");
    const portFile = await readFile(join(profile, "EBWebView", "DevToolsActivePort"), "utf8")
      .catch(() => readFile(join(profile, "DevToolsActivePort"), "utf8"));
    const port = Number(portFile.split(/\r?\n/, 1)[0]);
    assert.ok(port > 0 && port <= 65535);
    const response = await fetch(`http://127.0.0.1:${port}/json/list`, { signal: AbortSignal.timeout(1000) });
    return (await response.json()).find(({ type, url }) => type === "page" && /^https?:\/\/tauri\.localhost\//.test(url));
  });
  const endpoint = new URL(target.webSocketDebuggerUrl);
  assert.equal(endpoint.hostname, "127.0.0.1");
  ws = new WebSocket(endpoint);
  await once(ws, "open");
  let nextId = 0;
  const pending = new Map();
  ws.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    pending.get(message.id)?.(message);
  });

  async function send(method, params = {}) {
    const id = ++nextId;
    return new Promise((resolveResponse, rejectResponse) => {
      const timeout = setTimeout(() => {
        pending.delete(id);
        rejectResponse(new Error(`Délai dépassé pour ${method}`));
      }, 4000);
      pending.set(id, ({ result, error }) => {
        clearTimeout(timeout);
        pending.delete(id);
        if (error) rejectResponse(new Error(error.message));
        else resolveResponse(result);
      });
      ws.send(JSON.stringify({ id, method, params }));
    });
  }

  async function evaluate(expression) {
    const result = await send("Runtime.evaluate", { expression, returnByValue: true, awaitPromise: true });
    assert.ok(!result.exceptionDetails, result.exceptionDetails?.text);
    return result.result.value;
  }

  async function click(selector) {
    await evaluate(`(() => {
      const link = document.querySelector(${JSON.stringify(selector)});
      link.focus();
      link.click();
    })()`);
  }

  await eventually(async () => await evaluate("document.documentElement.style.getPropertyValue('--accent')"));
  const english = await evaluate("document.documentElement.lang === 'en'");
  async function expectHeading(french, translation) {
    const heading = english ? translation : french;
    await eventually(async () => (await evaluate("Array.from(document.querySelectorAll('main h1')).find(element => element.getClientRects().length)?.innerText")) === heading);
    console.log(`Écran vérifié : ${heading}`);
  }

  await expectHeading("Tout commence ici.", "It starts here.");
  await click("main a[href='#espaces']");
  await expectHeading("Capture the Flag", "Capture the Flag");
  assert.equal(await evaluate("document.querySelector('nav [aria-current=page]').getAttribute('href')"), "#espaces");
  await click("nav a[href='#a-propos']");
  await expectHeading("À propos", "About");
  const { version: packageVersion } = JSON.parse(await readFile(new URL("../package.json", import.meta.url), "utf8"));
  const version = process.env.CYLEARN_EXPECT_VERSION ?? packageVersion;
  await eventually(async () => (await evaluate("document.querySelector('.about dd')?.textContent")) === `v${version}`);
  console.log(`Version native vérifiée : v${version}`);
  await click(".search-trigger");
  await eventually(async () => await evaluate("document.querySelector('dialog:has(.search-input)').open"));
  await evaluate(`(() => {
    const input = document.querySelector("dialog:has(.search-input) input");
    Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(input, "CTF");
    input.dispatchEvent(new Event("input", { bubbles: true }));
  })()`);
  await eventually(async () => (await evaluate("document.querySelectorAll('dialog:has(.search-input) li').length")) === 1);
  await click("dialog a[href='#espaces']");
  await expectHeading("Capture the Flag", "Capture the Flag");
  assert.equal(await evaluate("document.querySelector('dialog:has(.search-input)').open"), false);
  console.log("Filtrage et navigation dans la recherche vérifiés");

  await click("nav a[href='#accueil']");
  await expectHeading("Tout commence ici.", "It starts here.");
  await click("nav a[href='#reglages']");
  await expectHeading("Réglages", "Settings");
  const initialAccent = await evaluate("document.querySelector('.color-custom input[type=text]').value");
  await click(initialAccent === "#64C99B" ? ".swatch-purple" : ".swatch-green");
  await eventually(async () => (await evaluate("document.documentElement.style.getPropertyValue('--accent')")) !== initialAccent);
  await click("nav a[href='#accueil']");
  await expectHeading("Tout commence ici.", "It starts here.");
  await eventually(async () => (await evaluate("document.documentElement.style.getPropertyValue('--accent')")) === initialAccent);
  console.log("Lecture des réglages et aperçu temporaire vérifiés");
  const fullscreen = ".traffic-fullscreen";
  await click(fullscreen);
  await eventually(async () => (await evaluate("document.querySelector('.traffic-fullscreen').getAttribute('aria-pressed')")) === "true");
  await click(fullscreen);
  await eventually(async () => (await evaluate("document.querySelector('.traffic-fullscreen').getAttribute('aria-pressed')")) === "false");
  console.log("Bascule plein écran vérifiée");


  await click("nav a[href='#reglages']");
  await expectHeading("Réglages", "Settings");
  await eventually(async () => (await evaluate("document.querySelector('.assistant-settings-status')?.textContent"))?.includes("Réglages chargés"));
  assert.equal(await evaluate("document.querySelector('.assistant-key').type"), "password");
  assert.equal(await evaluate("document.querySelector('.assistant-key').value"), "");
  const snapshot = join(tempRoot, 'cylearn-assistant-settings-original.json');
  if (process.env.CYLEARN_ASSISTANT_PHASE === 'reopen') {
    assert.equal(await evaluate("document.querySelector('.assistant-model').value"), 'qa-model');
    assert.equal(await evaluate("document.querySelector('.assistant-mode').value"), 'pedagogue');
    assert.equal(await evaluate("document.querySelector('.assistant-enabled').checked"), false);
    const original = JSON.parse(await readFile(snapshot, 'utf8'));
    await evaluate(`window.__TAURI_INTERNALS__.invoke('assistant_settings_save', {settings:${JSON.stringify(original)}})`);
    console.log("Réglages IA retrouvés après redémarrage ; configuration d’origine restaurée.");
  } else {
    const original = await evaluate("window.__TAURI_INTERNALS__.invoke('assistant_settings_read', {})");
    await writeFile(snapshot, JSON.stringify(original));
    await evaluate("document.querySelector('.assistant-model').value = 'invalid model with spaces'");
    await click('.assistant-save');
    await eventually(async () => (await evaluate("document.querySelector('.assistant-settings-status').textContent"))?.includes('Vérifie le fournisseur'));
    await evaluate("document.querySelector('.assistant-enabled').checked = false; document.querySelector('.assistant-model').value = 'qa-model'; document.querySelector('.assistant-mode').value = 'pedagogue'");
    await click('.assistant-save');
    await eventually(async () => (await evaluate("document.querySelector('.assistant-settings-status').textContent")) === 'Réglages IA enregistrés.');
    console.log("Configuration IA Rust enregistrée, modèle invalide refusé, clé masquée et assistant désactivé ; aucune requête fournisseur.");
  }
  const closed = once(child, "exit", { signal: AbortSignal.timeout(8000) });
  await click(".traffic-close");
  const [exitCode] = await closed;
  assert.equal(exitCode, 0);
} finally {
  ws?.close();
  if (child.exitCode === null && child.pid) {
    const exit = once(child, "exit");
    child.kill();
    await exit;
  }
  await rm(profile, { recursive: true, force: true, maxRetries: 8, retryDelay: 200 });
}
