import { getCurrentWindow, currentMonitor } from "@tauri-apps/api/window";
import { PhysicalPosition } from "@tauri-apps/api/dpi";
import { listen } from "@tauri-apps/api/event";
import { invoke } from "@tauri-apps/api/core";

import bitling1 from "./assets/sprites/bitling/idle_01.png";
import bitling2 from "./assets/sprites/bitling/idle_02.png";
import bitling3 from "./assets/sprites/bitling/idle_03.png";
import bitling4 from "./assets/sprites/bitling/idle_04.png";
import cachix1 from "./assets/sprites/cachix/idle_01.png";
import cachix2 from "./assets/sprites/cachix/idle_02.png";
import cachix3 from "./assets/sprites/cachix/idle_03.png";
import cachix4 from "./assets/sprites/cachix/idle_04.png";

const FRAMES: Record<string, string[]> = {
  bitling: [bitling1, bitling2, bitling3, bitling4],
  cachix: [cachix1, cachix2, cachix3, cachix4],
};

type EncounterPayload = {
  species_id: string;
  name: string;
  rarity: string;
  asset_dir: string;
  hostname: string;
  ts: number;
};

type State = "idle" | "active" | "catching" | "resolved";
let state: State = "idle";
let currentEncounter: EncounterPayload | null = null;
let frameTimer: number | null = null;
let escapeTimer: number | null = null;

const win = getCurrentWindow();

function dlog(msg: string) {
  console.log("[encounter]", msg);
  invoke("debug_log", { source: "encounter", msg }).catch(() => {});
}

dlog("script loaded");

function $(id: string): HTMLElement {
  return document.getElementById(id)!;
}

function startIdleAnimation(speciesId: string) {
  const sprite = $("sprite");
  const frames = FRAMES[speciesId];
  if (!frames) {
    sprite.style.background = "#0ff";
    return;
  }
  let i = 0;
  sprite.style.backgroundImage = `url(${frames[0]})`;
  frameTimer = window.setInterval(() => {
    i = (i + 1) % frames.length;
    sprite.style.backgroundImage = `url(${frames[i]})`;
  }, 200);
}

function stopIdleAnimation() {
  if (frameTimer !== null) {
    clearInterval(frameTimer);
    frameTimer = null;
  }
}

async function resetWindow() {
  state = "idle";
  currentEncounter = null;
  stopIdleAnimation();
  if (escapeTimer !== null) {
    clearTimeout(escapeTimer);
    escapeTimer = null;
  }
  $("sprite").className = "hidden";
  $("sprite").style.cssText = "";
  $("ball").className = "hidden";
  $("ball").style.cssText = "";
  $("label").className = "hidden";
  $("label").textContent = "";
  await win.hide();
}

async function positionNearCursor() {
  const monitor = await currentMonitor();
  if (!monitor) return;
  const { width, height } = monitor.size;
  const scale = monitor.scaleFactor;
  const winW = 180 * scale;
  const winH = 180 * scale;

  try {
    const cursor = await win.cursorPosition();
    const offsetX = (Math.random() - 0.5) * 200 * scale;
    const offsetY = (Math.random() - 0.5) * 200 * scale;
    let x = Math.round(cursor.x + offsetX - winW / 2);
    let y = Math.round(cursor.y + offsetY - winH / 2);
    x = Math.max(0, Math.min(x, width - winW));
    y = Math.max(0, Math.min(y, height - winH));
    await win.setPosition(new PhysicalPosition(x, y));
  } catch {
    // Fallback to random if cursor position unavailable
    const margin = 40 * scale;
    const x = Math.floor(Math.random() * Math.max(0, width - winW - margin)) + Math.floor(margin / 2);
    const y = Math.floor(Math.random() * Math.max(0, height - winH - margin)) + Math.floor(margin / 2);
    await win.setPosition(new PhysicalPosition(x, y));
  }
}

async function showEncounter(payload: EncounterPayload) {
  dlog(`showEncounter species=${payload.species_id}`);
  if (state !== "idle") {
    dlog(`busy, dropping ${payload.species_id}`);
    return;
  }
  state = "active";
  currentEncounter = payload;

  // Render sprite BEFORE showing window so macOS has pixels on first frame.
  const sprite = $("sprite");
  sprite.className = "idle";
  startIdleAnimation(payload.species_id);
  // Label stays hidden until catch.

  await positionNearCursor();
  await win.setAlwaysOnTop(true);
  await win.show();
  await win.setFocus();
  dlog("shown");

  escapeTimer = window.setTimeout(() => {
    dlog("timed out, fleeing");
    flee();
  }, 30_000);
}

async function attemptCatch(clickX: number, clickY: number) {
  if (state !== "active" || !currentEncounter) return;
  state = "catching";

  if (escapeTimer !== null) {
    clearTimeout(escapeTimer);
    escapeTimer = null;
  }

  const ball = $("ball");
  ball.className = "";
  ball.style.left = `${clickX}px`;
  ball.style.top = `${clickY}px`;

  await new Promise(requestAnimationFrame);
  const rect = $("stage").getBoundingClientRect();
  ball.style.left = `${rect.width / 2}px`;
  ball.style.top = `${rect.height / 2}px`;

  await new Promise((r) => setTimeout(r, 450));

  ball.className = "hidden";
  const sprite = $("sprite");
  stopIdleAnimation();
  sprite.classList.remove("idle");
  sprite.style.animation = "shake 0.35s linear 3";

  await new Promise((r) => setTimeout(r, 1050));
  sprite.style.animation = "";

  let result: { success: boolean; instance_id: number | null };
  try {
    result = await invoke("attempt_catch", {
      speciesId: currentEncounter.species_id,
      hostname: currentEncounter.hostname,
    });
  } catch (e) {
    dlog(`attempt_catch error: ${e}`);
    await flee();
    return;
  }

  const label = $("label");
  if (result.success) {
    dlog(`caught! id=${result.instance_id}`);
    label.textContent = `✓ 已捕获 ${currentEncounter.name}！`;
    label.className = "";
    sprite.classList.add("fade-out");
    await new Promise((r) => setTimeout(r, 1200));
  } else {
    dlog("escaped");
    label.textContent = "逃跑了…";
    label.className = "";
    await new Promise((r) => setTimeout(r, 600));
    await flee(false);
    return;
  }

  await resetWindow();
}

async function flee(hideLabel = true) {
  state = "resolved";
  stopIdleAnimation();
  const sprite = $("sprite");
  sprite.classList.remove("idle");
  sprite.classList.add("flee");
  if (hideLabel) $("label").className = "hidden";
  await new Promise((r) => setTimeout(r, 650));
  await resetWindow();
}

window.addEventListener("DOMContentLoaded", () => {
  $("stage").addEventListener("click", (e) => {
    if (state !== "active") return;
    const rect = $("stage").getBoundingClientRect();
    attemptCatch(e.clientX - rect.left, e.clientY - rect.top);
  });
});

listen<EncounterPayload>("encounter:new", (event) => {
  dlog(`got encounter:new ${event.payload.species_id}@${event.payload.hostname}`);
  showEncounter(event.payload);
}).then(() => dlog("listener attached"));
