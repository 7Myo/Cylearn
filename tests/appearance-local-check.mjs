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
  await eventually(async () => await evaluate("Boolean(document.querySelector('.appearance-settings'))"));
  console.log("Réglages et composant d’apparence Rust chargés.");
  const fullscreen = ".traffic-fullscreen";
  await click(fullscreen);
  await eventually(async () => (await evaluate("document.querySelector('.traffic-fullscreen').getAttribute('aria-pressed')")) === "true");
  await click(fullscreen);
  await eventually(async () => (await evaluate("document.querySelector('.traffic-fullscreen').getAttribute('aria-pressed')")) === "false");
  console.log("Bascule plein écran vérifiée");


  const snapshot = process.env.CYLEARN_APPEARANCE_SNAPSHOT ?? join(tempRoot,'cylearn-appearance-v091-original.json');
  await click("nav a[href='#reglages']");
  await expectHeading('Réglages','Settings');
  await eventually(async()=>await evaluate("Boolean(document.querySelector('.appearance-mode'))"));
  if(process.env.CYLEARN_APPEARANCE_PHASE==='reopen'){
    const saved=await evaluate("window.__TAURI_INTERNALS__.invoke('appearance_read',{})");
    assert.equal(saved.preset,'custom');assert.equal(saved.primary,'#123456');assert.equal(saved.secondary,'#abcdef');assert.equal(saved.glass,75);assert.equal(saved.radius,80);assert.equal(saved.textSize,'large');
    assert.equal(await evaluate("document.documentElement.style.getPropertyValue('--r-window')"),'27px');
    await click('.appearance-reset');
    await eventually(async()=>await evaluate("document.querySelector('.appearance-status').getAttribute('data-saved')==='true'"));
    const reset=await evaluate("window.__TAURI_INTERNALS__.invoke('appearance_read',{})");
    assert.equal(reset.primary,'#7a5bd6');assert.equal(reset.secondary,'#1f8a9c');assert.equal(reset.tint,'#8a94a8');assert.equal(reset.radius,50);assert.equal(reset.glass,50);assert.equal(reset.textSize,'normal');
    await click('.theme-card[data-preset=graphite]');
    await eventually(async()=>await evaluate("document.querySelector('.appearance-status').getAttribute('data-saved')==='true'"));
    assert.equal(await evaluate("document.documentElement.style.getPropertyValue('--r-window')"),'');
    assert.equal(await evaluate("document.documentElement.style.getPropertyValue('--fs-md')"),'');
    const original=JSON.parse(await readFile(snapshot,'utf8'));
    await evaluate(`window.__TAURI_INTERNALS__.invoke('appearance_save',{settings:${JSON.stringify(original)}})`);
    await evaluate("document.documentElement.dataset.qaReload='old'");
    await send('Page.reload');
    await eventually(async()=>await evaluate(`document.documentElement.dataset.qaReload!=='old'&&document.documentElement.dataset.appTheme===${JSON.stringify(original.preset)}`));

    console.log('Personnalisation conservée après redémarrage, remise par défaut et suppression des variables résiduelles validées ; original restauré.');
  }else{
    const original=await evaluate("window.__TAURI_INTERNALS__.invoke('appearance_read',{})");await writeFile(snapshot,JSON.stringify(original));
    const ids=await evaluate("Array.from(document.querySelectorAll('.theme-card')).map(c=>c.dataset.preset)");
    assert.equal(ids.length,8);
    assert.ok(await evaluate("new Set(Array.from(document.querySelectorAll('.theme-card__preview')).map(e=>getComputedStyle(e).getPropertyValue('--preview-primary'))).size>=6"));
    for(const id of ids){
      await click(`.theme-card[data-preset=${id}]`);
      assert.equal(await evaluate("document.documentElement.getAttribute('data-app-theme')"),id);
    }
    await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-color-scheme',value:'light'}]});
    await evaluate("document.querySelector('.appearance-mode').value='system';document.querySelector('.appearance-mode').dispatchEvent(new Event('change',{bubbles:true}))");
    await eventually(async()=>await evaluate("document.documentElement.getAttribute('data-theme')==='light'"));
    assert.equal(await evaluate("getComputedStyle(document.querySelector('.theme-card[data-preset=graphite] .theme-card__preview')).backgroundColor"),'rgb(236, 236, 239)');
    await send('Emulation.setEmulatedMedia',{features:[{name:'prefers-color-scheme',value:'dark'}]});
    await eventually(async()=>await evaluate("document.documentElement.getAttribute('data-theme')==='dark'"));
    await evaluate("document.querySelector('.appearance-mode').value='dark';document.querySelector('.appearance-mode').dispatchEvent(new Event('change',{bubbles:true}));document.querySelector('.theme-custom').open=true");
    for(const [name,value] of [['primary','#123456'],['secondary','#abcdef'],['tint','#876543'],['glass','75'],['radius','80']]){
      await evaluate(`document.querySelector('.appearance-${name}').value=${JSON.stringify(value)};document.querySelector('.appearance-${name}').dispatchEvent(new Event('input',{bubbles:true}))`);
    }
    await evaluate("document.querySelector('.appearance-text-size').value='large';document.querySelector('.appearance-text-size').dispatchEvent(new Event('change',{bubbles:true}))");
    await eventually(async()=>await evaluate("document.querySelector('.appearance-status').getAttribute('data-saved')==='true'"));
    assert.equal(await evaluate("document.documentElement.style.getPropertyValue('--accent')"),'#123456');
    assert.equal(await evaluate("document.documentElement.style.getPropertyValue('--r-window')"),'27px');
    if(process.env.CYLEARN_APPEARANCE_IMAGE)await writeFile(process.env.CYLEARN_APPEARANCE_IMAGE,Buffer.from((await send('Page.captureScreenshot',{format:'png'})).data,'base64'));
    console.log('Palettes, mode système clair/sombre, aperçu, verre, arrondis, texte et enregistrement temporisé exécutés dans Windows.');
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
