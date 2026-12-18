// Loads the server-rendered page of each server in headless Chrome, and reads the browser's own timings.
// usage: node browser.mjs OUTPUT ROUNDS NAME=URL...   It speaks the DevTools protocol, so it needs no package.
import { spawn } from "node:child_process";
import { mkdtempSync, writeFileSync } from "node:fs";

const [output, rounds, ...targets] = process.argv.slice(2);
const chrome = spawn(process.env.CHROME ?? "google-chrome", ["--headless=new", "--no-sandbox", "--disable-gpu", "--no-first-run",
  "--remote-debugging-port=0", `--user-data-dir=${mkdtempSync("/tmp/chrome-")}`, "about:blank"], { stdio: ["ignore", "ignore", "pipe"] });
const address = await new Promise((done, fail) => {
  let text = "";
  chrome.stderr.on("data", part => { text += part; const it = text.match(/DevTools listening on (\S+)/); if (it) done(it[1]); });
  chrome.on("exit", code => fail(new Error(`Chrome exited with ${code}: ${text}`)));
});
const socket = new WebSocket(address);
await new Promise(done => socket.onopen = done);
let last = 0;
const waiting = new Map();
socket.onmessage = event => { const it = JSON.parse(event.data); waiting.get(it.id)?.(it); waiting.delete(it.id); };
const send = (method, params = {}, sessionId) => new Promise((done, fail) => {
  waiting.set(++last, it => it.error ? fail(new Error(`${method}: ${it.error.message}`)) : done(it.result));
  socket.send(JSON.stringify({ id: last, method, params, sessionId }));
});
const PROBE = `new Promise(done => {
  const look = () => {
    const page = performance.getEntriesByType("navigation")[0];
    const paint = performance.getEntriesByName("first-contentful-paint")[0];
    if (!page || !page.loadEventEnd || !paint) return setTimeout(look, 5);
    done({ ttfb: page.responseStart - page.requestStart, response: page.responseEnd - page.requestStart, dom: page.domContentLoadedEventEnd, load: page.loadEventEnd, fcp: paint.startTime, rows: document.querySelectorAll("tr").length });
  };
  look();
})`;
const results = Object.fromEntries(targets.map(it => [it.split("=")[0], []]));
for (let round = -2; round < Number(rounds); round++) {
  for (const target of targets) {
    const at = target.indexOf("="), name = target.slice(0, at), url = target.slice(at + 1);
    const { targetId } = await send("Target.createTarget", { url: "about:blank" });
    const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
    await send("Page.enable", {}, sessionId);
    await send("Page.navigate", { url }, sessionId);
    const { result, exceptionDetails } = await send("Runtime.evaluate", { expression: PROBE, awaitPromise: true, returnByValue: true }, sessionId).catch(() => ({}));
    if (result?.value && !exceptionDetails && round >= 0) results[name].push(result.value);
    await send("Target.closeTarget", { targetId });
  }
}
writeFileSync(output, JSON.stringify(results));
socket.close();
chrome.removeAllListeners("exit");
chrome.kill();
