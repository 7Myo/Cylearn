import assert from "node:assert/strict";
import {spawn,execFileSync} from "node:child_process";
import {once} from "node:events";
import {mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {tmpdir} from "node:os";
import {resolve,join,dirname,basename} from "node:path";
import {setTimeout as delay} from "node:timers/promises";
import {createServer} from "node:http";
import {connect} from "node:net";
import {Transform} from "node:stream";

assert.equal(process.platform,"win32");
const executable=resolve(process.argv[2]);
const tempRoot=resolve(tmpdir());
const profile=await mkdtemp(join(tempRoot,"cylearn-update-e2e-"));
assert.equal(dirname(profile),tempRoot);assert.ok(basename(profile).startsWith("cylearn-update-e2e-"));
const metadata=JSON.parse(await readFile(join(tempRoot,"Cylearn-v091-QA.json"),"utf8"));
const title=`${metadata.prefix}-update`;
const note="Travail non enregistre avant mise a jour — QA Cylearn";
const question="Brouillon de conseil a conserver sans aucun envoi";
let denied=false,throttle=0,ws;
const tunnels=new Set();
const proxy=createServer((request,response)=>{response.writeHead(405);response.end();});
proxy.on("connect",(request,client,head)=>{
 const address=new URL(`http://${request.url}`);
 if(denied||!(address.hostname==="github.com"||address.hostname==="api.github.com"||address.hostname.endsWith(".githubusercontent.com"))){client.destroy();return;}
 const upstream=connect(Number(address.port)||443,address.hostname,()=>{client.write("HTTP/1.1 200 Connection Established\r\n\r\n");if(head.length)upstream.write(head);client.pipe(upstream);const slow=new Transform({transform(chunk,encoding,callback){setTimeout(()=>callback(null,chunk),throttle);}});upstream.pipe(slow).pipe(client);});
 for(const socket of [client,upstream]){tunnels.add(socket);socket.on("close",()=>tunnels.delete(socket));socket.on("error",()=>{client.destroy();upstream.destroy();});}
});
proxy.listen(0,"127.0.0.1");await once(proxy,"listening");
const child=spawn(executable,{env:{...process.env,WEBVIEW2_USER_DATA_FOLDER:profile,WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS:"--remote-debugging-port=0 --remote-debugging-address=127.0.0.1",HTTPS_PROXY:`http://127.0.0.1:${proxy.address().port}`},stdio:"ignore"});
let nextId=0;const requests=new Map();let newPid;
async function eventually(check,timeout=30000){const end=Date.now()+timeout;let failure;do{try{const result=await check();if(result)return result;}catch(error){failure=error;}await delay(150);}while(Date.now()<end);throw new Error("Updater e2e: expected state not reached",{cause:failure});}
async function attach(){
 const text=await readFile(join(profile,"EBWebView","DevToolsActivePort"),"utf8").catch(()=>readFile(join(profile,"DevToolsActivePort"),"utf8"));
 const port=Number(text.split(/\r?\n/,1)[0]);
 const targets=await (await fetch(`http://127.0.0.1:${port}/json/list`)).json();const page=targets.find(t=>t.type==="page");assert.ok(page?.webSocketDebuggerUrl);
 const candidate=new WebSocket(page.webSocketDebuggerUrl);await once(candidate,"open",{signal:AbortSignal.timeout(3000)});
 ws?.close();ws=candidate;requests.clear();
 ws.addEventListener("message",event=>{const message=JSON.parse(event.data);const request=requests.get(message.id);if(request){requests.delete(message.id);message.error?request.reject(new Error(message.error.message)):request.resolve(message.result);}});
 return true;
}
function send(method,params={}){return new Promise((resolve,reject)=>{const id=++nextId;requests.set(id,{resolve,reject});ws.send(JSON.stringify({id,method,params}));});}
async function evaluate(expression){const result=await send("Runtime.evaluate",{expression,returnByValue:true,awaitPromise:true});if(result.exceptionDetails)throw new Error(result.exceptionDetails.text);return result.result.value;}
async function click(selector){await evaluate(`document.querySelector(${JSON.stringify(selector)}).click()`);}
async function version(){return evaluate("window.__TAURI_INTERNALS__.invoke('plugin:app|version')");}
function runningPids(){const path=executable.replaceAll("'","''");const ids=JSON.parse(execFileSync("powershell.exe",["-NoProfile","-Command",`@((Get-Process cylearn -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq '${path}' -and $_.Id -ne ${child.pid} }).Id) | ConvertTo-Json -Compress`],{encoding:"utf8"})||"[]");return Array.isArray(ids)?ids:[ids];}
try{
 await once(child,"spawn");await eventually(attach);await eventually(async()=>await evaluate("Boolean(window.__TAURI_INTERNALS__)"));
 assert.equal(await version(),"0.9.0","Requires the instrumented QA bootstrap, not the public V0.9 binary");
 await eventually(async()=>{const s=await evaluate("window.__TAURI_INTERNALS__.invoke('update_status')");return s.version==="0.9.1"&&s.canInstall;},60000);
 assert.equal(await evaluate("document.querySelector('.update-dialog').open"),false);
 const originalAppearance=await evaluate("window.__TAURI_INTERNALS__.invoke('appearance_read')");
 const originalPreferences=await evaluate("window.__TAURI_INTERNALS__.invoke('preferences_read')");
 await click("nav a[href='#espaces']");await eventually(async()=>await evaluate("Array.from(document.querySelectorAll('main h1')).some(e=>e.getClientRects().length&&e.textContent==='Capture the Flag')"));
 await click("main .primary");await eventually(async()=>await evaluate("document.querySelector('.session-fields input')?.value===''&&!document.querySelector('main .primary').disabled"));
 const sessionId=Number(await evaluate("document.querySelector('.session-details').dataset.sessionId"));assert.ok(sessionId>0);
 await evaluate(`(() => {const e=document.querySelector('.session-fields input');Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(e,${JSON.stringify(title)});e.dispatchEvent(new Event('input',{bubbles:true}));})()`);
 await eventually(async()=>await evaluate("Boolean(document.querySelector('.note-content:not(:disabled)'))"));
 await evaluate(`document.querySelector('.note-content').value=${JSON.stringify(note)};document.querySelector('.assistant-question').value=${JSON.stringify(question)};document.querySelector('.assistant-question').dispatchEvent(new Event('input',{bubbles:true}));`);
 await eventually(async()=>await evaluate("!document.querySelector('.update-indicator').hidden"));
 assert.ok(tunnels.size>0,'The scoped HTTPS proxy must be in use');
 await click('.update-indicator');await eventually(async()=>await evaluate("document.querySelector('.update-dialog').open"));
 assert.ok(await evaluate("document.querySelector('.update-notes').textContent.length>100"));
 assert.equal(await evaluate("document.querySelector('.update-install').hidden"),false);
 denied=true;for(const socket of tunnels)socket.destroy();
 await click('.update-install');
 await eventually(async()=>await evaluate("document.querySelector('.update-error').textContent.includes('version actuelle reste utilisable')"),60000);
 assert.equal(child.exitCode,null);assert.ok(await evaluate(`document.querySelector('.note-content').value===${JSON.stringify(note)}`));
 console.log('Detection stable, notes, consentement unique, echec reseau sans installation et travail intact verifies.');
 denied=false;throttle=20;
 await eventually(async()=>await evaluate("!document.querySelector('.update-install').disabled"));
 await click('.update-install');
 await eventually(async()=>await evaluate("document.querySelector('.update-progress').hasAttribute('value')&&Number(document.querySelector('.update-progress').getAttribute('value'))>0"),60000);
 assert.equal(await evaluate("document.querySelector('.update-close').disabled"),true);
 console.log('Telechargement avec progression et fermeture protegee verifies.');
 await eventually(()=>child.exitCode!==null,120000);
 ws?.close();ws=undefined;
 newPid=await eventually(()=>runningPids()[0],60000);
 await eventually(attach,60000);
 await eventually(async()=>await version()==="0.9.1",30000);
 await eventually(async()=>await evaluate(`location.hash==='#espaces'&&document.querySelector('.session-details')?.dataset.sessionId===${JSON.stringify(String(sessionId))}`));
 await eventually(async()=>await evaluate(`document.querySelector('.note-content')?.value===${JSON.stringify(note)}&&document.querySelector('.assistant-question')?.value===${JSON.stringify(question)}`));
 assert.ok(await evaluate(`document.querySelector('.session-fields input').value===${JSON.stringify(title)}`));
 assert.deepEqual(await evaluate("window.__TAURI_INTERNALS__.invoke('appearance_read')"),originalAppearance);
 assert.deepEqual(await evaluate("window.__TAURI_INTERNALS__.invoke('preferences_read')"),originalPreferences);
 const report={from:"0.9.0 QA bootstrap with updater",to:"0.9.1 stable public",sessionId,title,networkFailureRecovered:true,progress:true,signatureVerifiedByUpdater:true,automaticRestartPid:newPid,draftsAndDataPreserved:true};
 await writeFile(join(tempRoot,'Cylearn-v091-updater-e2e.json'),JSON.stringify(report,null,2));
 console.log('Installation signee, relance automatique 0.9.1, session/titre/notes/brouillon IA et preferences conserves verifies.');
 await click('.traffic-close');
 await eventually(()=>!runningPids().includes(newPid),10000);
}finally{
 ws?.close();if(child.exitCode===null&&child.signalCode===null){child.kill();await once(child,"exit");}
 for(const socket of tunnels)socket.destroy();await new Promise(resolve=>proxy.close(resolve));
 if(!runningPids().filter(Boolean).length)await rm(profile,{recursive:true,force:true,maxRetries:8,retryDelay:200});
}
