#!/usr/bin/env node
/**
 * Zero-dependency Node.js CDP + HTTP Roleplay, Chat & Vision Bridge connecting a live
 * `HEAV3NS-CLIENT` browser tab (`http://127.0.0.1:5178/`) straight to `heav3ns-player serve`
 * (`http://127.0.0.1:8095`) backed by Modal `HEAV3NS-FLOW` (`meta-models/Muse-Glimmer-1.5-30B-NVFP4`).
 *
 * Usage:
 *   node bridge/heav3ns-player-bridge.mjs --cdp-port 9222 --player-url http://127.0.0.1:8095 --persona aisha --hz 20 --vision-hz 0.5 --hud
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const PROBE_JS = fs.readFileSync(path.join(__dirname, "client-telemetry-probe.js"), "utf8");

function getArg(name, fallback) {
  const idx = process.argv.indexOf(name);
  return idx >= 0 && process.argv[idx + 1] ? process.argv[idx + 1] : fallback;
}

const cdpPort = Number(getArg("--cdp-port", "9222"));
const playerUrl = getArg("--player-url", "http://127.0.0.1:8095").replace(/\/+$/, "");
const personaSlug = getArg("--persona", "aisha").toLowerCase();
const modelOverride = getArg("--model", "meta-models/Muse-Glimmer-1.5-30B-NVFP4");
const targetMatch = getArg("--target-match", "5178");
const hz = Math.max(5, Math.min(60, Number(getArg("--hz", "20"))));
const visionHz = Math.max(0, Math.min(2, Number(getArg("--vision-hz", "0.5"))));
const visionWidth = Math.max(256, Math.min(1024, Number(getArg("--vision-width", "512"))));
const showHud = process.argv.includes("--hud");
const dryRun = process.argv.includes("--dry-run");
const rpRoomOnly = !process.argv.includes("--allow-town-walk");

async function discoverTargetWs() {
  const res = await fetch(`http://127.0.0.1:${cdpPort}/json/list`);
  if (!res.ok) throw new Error(`CDP /json/list failed (${res.status})`);
  const targets = await res.json();
  const page =
    targets.find((t) => t.type === "page" && String(t.url || "").includes(targetMatch)) ||
    targets.find((t) => t.type === "page" && t.webSocketDebuggerUrl);
  if (!page || !page.webSocketDebuggerUrl) {
    throw new Error(`No matching HEAV3NS-CLIENT page found on CDP port ${cdpPort}`);
  }
  return { wsUrl: page.webSocketDebuggerUrl, title: page.title, url: page.url };
}

class SimpleCdpClient {
  constructor(ws, timeoutMs = 5000) {
    this.ws = ws;
    this.timeoutMs = timeoutMs;
    this.nextId = 1;
    this.pending = new Map();
    const failAll = (reason) => {
      for (const [, entry] of this.pending) {
        clearTimeout(entry.timer);
        entry.reject(new Error(reason));
      }
      this.pending.clear();
    };
    ws.addEventListener("close", () => failAll("CDP WebSocket closed"));
    ws.addEventListener("error", () => failAll("CDP WebSocket error"));
    ws.addEventListener("message", (ev) => {
      let msg;
      try {
        msg = JSON.parse(String(ev.data));
      } catch {
        return;
      }
      if (msg.id && this.pending.has(msg.id)) {
        const entry = this.pending.get(msg.id);
        this.pending.delete(msg.id);
        clearTimeout(entry.timer);
        if (msg.error) entry.reject(new Error(msg.error.message || "CDP error"));
        else entry.resolve(msg.result);
      }
    });
  }

  send(method, params = {}) {
    if (this.ws.readyState !== 1) {
      return Promise.reject(new Error(`CDP socket not open (state=${this.ws.readyState})`));
    }
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      const timer = setTimeout(() => {
        if (this.pending.has(id)) {
          this.pending.delete(id);
          reject(new Error(`CDP command timed out after ${this.timeoutMs}ms: ${method}`));
        }
      }, this.timeoutMs);
      this.pending.set(id, { resolve, reject, timer });
      this.ws.send(JSON.stringify({ id, method, params }));
    });
  }

  async evalJson(expression) {
    const res = await this.send("Runtime.evaluate", {
      expression,
      returnByValue: true,
      awaitPromise: false,
    });
    return res?.result?.value ?? null;
  }
}

async function main() {
  const health = await fetch(`${playerUrl}/healthz`).then((r) => r.json()).catch(() => null);
  if (!health || health.status !== "ok") {
    console.error(`[BRIDGE] HEAV3NS-PLAYER not reachable at ${playerUrl}/healthz`);
    console.error("         Start it with: cargo run -- serve --addr 127.0.0.1:8095 --modal-url https://<your-modal-flow-url>");
    process.exit(1);
  }
  const flowStatus = await fetch(`${playerUrl}/v1/player/flow-status`).then((r) => r.json()).catch(() => null);
  console.log(`[BRIDGE] Connected to HEAV3NS-PLAYER v${health.version} (${health.mode}) at ${playerUrl}`);
  if (flowStatus) {
    console.log(
      `[BRIDGE] Modal/Flow AI Gateway: ${flowStatus.base_url} | modal=${flowStatus.is_modal_endpoint} | model=${flowStatus.model} | healthy=${flowStatus.healthy}`
    );
  }

  if (dryRun) {
    console.log("[BRIDGE] --dry-run OK: roleplay control plane verified.");
    process.exit(0);
  }

  const target = await discoverTargetWs();
  console.log(`[BRIDGE] Attaching persona '${personaSlug}' (${modelOverride}) to tab: ${target.title}`);

  const ws = new WebSocket(target.wsUrl);
  await new Promise((resolve, reject) => {
    ws.addEventListener("open", resolve, { once: true });
    ws.addEventListener("error", reject, { once: true });
  });

  const cdp = new SimpleCdpClient(ws);
  await cdp.send("Runtime.enable");
  await cdp.evalJson(PROBE_JS);
  const displayName = personaSlug.charAt(0).toUpperCase() + personaSlug.slice(1);
  await cdp.evalJson(
    `window.__HEAV3NS_PLAYER_PROBE__?.configurePersona(${JSON.stringify({
      personaId: `persona_${personaSlug}`,
      displayName,
      modelId: modelOverride,
      rpRoomOnly,
    })})`
  );
  if (showHud) {
    await cdp.evalJson("window.__HEAV3NS_PLAYER_PROBE__?.ensureCockpitHud()");
  }

  const visionIntervalMs = visionHz > 0 ? Math.round(1000 / visionHz) : 0;
  console.log(
    `[BRIDGE] RP room bridge active at ${hz} Hz (rpRoomOnly=${rpRoomOnly}, async_strategy=true, vision=${visionHz} Hz @ ${visionWidth}px, hud=${showHud}). Ctrl+C to stop.`
  );

  const intervalMs = Math.round(1000 / hz);
  let ticks = 0;

  const timer = setInterval(async () => {
    try {
      const obs = await cdp.evalJson(
        `window.__HEAV3NS_PLAYER_PROBE__?.sampleObservation({ visionIntervalMs: ${visionIntervalMs}, visionWidth: ${visionWidth} })`
      );
      if (!obs) return;

      const resp = await fetch(`${playerUrl}/v1/player/tick`, {
        method: "POST",
        headers: { "Content-Type": "application/json" },
        body: JSON.stringify({
          observation: obs,
          dt: 1 / hz,
          force_roleplay_refresh: ticks === 0 || Boolean(obs.screenshot_data_url),
          async_strategy: true,
        }),
      });
      if (!resp.ok) return;
      const frame = await resp.json();
      await cdp.evalJson(
        `window.__HEAV3NS_PLAYER_PROBE__?.applySocialFrame(${JSON.stringify(frame)}, ${showHud ? "true" : "false"})`
      );
      ticks += 1;
      if (ticks % (hz * 2) === 0) {
        console.log(
          `[BRIDGE] tick=${ticks} persona=${frame.display_name} world=${obs.world_key} emotion=${frame.emotion} stance=${frame.stance} reflex=${frame.reflex_latency_us}us`
        );
      }
    } catch (err) {
      console.error(`[BRIDGE] Tick error: ${err.message}`);
    }
  }, intervalMs);

  process.on("SIGINT", async () => {
    clearInterval(timer);
    try {
      await cdp.evalJson("window.__HEAV3NS_PLAYER_PROBE__?.releaseAllHeld()");
    } catch {
      // ignore on shutdown
    }
    ws.close();
    console.log("\n[BRIDGE] Cleanly detached and released all synthetic keys.");
    process.exit(0);
  });
}

main().catch((err) => {
  console.error(`[BRIDGE] Fatal: ${err.message}`);
  process.exit(1);
});
