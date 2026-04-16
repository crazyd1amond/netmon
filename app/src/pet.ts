import { getCurrentWindow, currentMonitor } from "@tauri-apps/api/window";
import { PhysicalPosition } from "@tauri-apps/api/dpi";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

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

type CompanionPayload = {
  id: number;
  species_id: string;
  species_name: string;
  rarity: string;
  asset_dir: string;
  nickname: string | null;
  caught_at: number;
  caught_from: string;
  is_companion: boolean;
} | null;

const win = getCurrentWindow();
let frameTimer: number | null = null;
let walkTimer: number | null = null;
let walkResumeTimer: number | null = null;
let dragging = false;
let currentSpecies: string | null = null;

function dlog(msg: string) {
  console.log("[pet]", msg);
  invoke("debug_log", { source: "pet", msg }).catch(() => {});
}

function startIdleAnimation(speciesId: string) {
  const pet = document.getElementById("pet")!;
  const frames = FRAMES[speciesId];
  if (!frames) {
    pet.style.background = "#0ff";
    return;
  }
  let i = 0;
  pet.style.backgroundImage = `url(${frames[0]})`;
  if (frameTimer !== null) clearInterval(frameTimer);
  frameTimer = window.setInterval(() => {
    i = (i + 1) % frames.length;
    pet.style.backgroundImage = `url(${frames[i]})`;
  }, 250);
}

async function walkRandomly() {
  if (dragging) return;
  const monitor = await currentMonitor();
  if (!monitor) return;
  const { width, height } = monitor.size;
  const scale = monitor.scaleFactor;
  const pos = await win.outerPosition();

  const dx = (Math.random() - 0.5) * 200 * scale;
  const dy = (Math.random() - 0.5) * 100 * scale;
  let nx = Math.round(pos.x + dx);
  let ny = Math.round(pos.y + dy);

  nx = Math.max(0, Math.min(nx, width - 128 * scale));
  ny = Math.max(0, Math.min(ny, height - 128 * scale));

  await win.setPosition(new PhysicalPosition(nx, ny));
}

function stopWalkTimer() {
  if (walkTimer !== null) { clearInterval(walkTimer); walkTimer = null; }
  if (walkResumeTimer !== null) { clearTimeout(walkResumeTimer); walkResumeTimer = null; }
}

function startWalkTimer() {
  if (walkTimer !== null) clearInterval(walkTimer);
  const interval = (10 + Math.random() * 10) * 1000;
  walkTimer = window.setInterval(() => walkRandomly(), interval);
}

async function showPet(speciesId: string) {
  if (currentSpecies === speciesId) return;
  currentSpecies = speciesId;
  dlog(`showing pet: ${speciesId}`);

  startIdleAnimation(speciesId);

  const monitor = await currentMonitor();
  if (monitor) {
    const { width, height } = monitor.size;
    const scale = monitor.scaleFactor;
    const x = Math.floor(width - 200 * scale);
    const y = Math.floor(height - 200 * scale);
    await win.setPosition(new PhysicalPosition(x, y));
  }

  await win.setAlwaysOnTop(true);
  await win.show();
  startWalkTimer();
}

async function hidePet() {
  currentSpecies = null;
  if (frameTimer !== null) { clearInterval(frameTimer); frameTimer = null; }
  if (walkTimer !== null) { clearInterval(walkTimer); walkTimer = null; }
  await win.hide();
}

async function loadCompanion() {
  try {
    const companion: CompanionPayload = await invoke("get_companion");
    if (companion) {
      await showPet(companion.species_id);
    } else {
      await hidePet();
    }
  } catch (e) {
    dlog(`loadCompanion error: ${e}`);
  }
}

listen<CompanionPayload>("companion:changed", async (event) => {
  dlog(`companion:changed → ${event.payload?.species_id ?? "none"}`);
  if (event.payload) {
    await showPet(event.payload.species_id);
  } else {
    await hidePet();
  }
});

window.addEventListener("DOMContentLoaded", () => {
  loadCompanion();
  const pet = document.getElementById("pet")!;
  pet.addEventListener("mousedown", () => {
    dragging = true;
    stopWalkTimer();
    win.startDragging();
  });
  pet.addEventListener("mouseup", () => {
    dragging = false;
    walkResumeTimer = window.setTimeout(() => startWalkTimer(), 30000);
  });
});
