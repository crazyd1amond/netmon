import { currentMonitor } from "@tauri-apps/api/window";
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

const LABEL = "pet";
let frameTimer: number | null = null;
let walkTimer: number | null = null;
let walkResumeTimer: number | null = null;
let dragging = false;
let currentSpecies: string | null = null;
let currentX = 0;
let currentY = 0;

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

async function setPosition(x: number, y: number) {
  currentX = x;
  currentY = y;
  await invoke("overlay_set_position", { label: LABEL, x, y });
}

async function walkRandomly() {
  if (dragging) return;
  const monitor = await currentMonitor();
  if (!monitor) return;
  const scale = monitor.scaleFactor;
  const screenW = monitor.size.width / scale;
  const screenH = monitor.size.height / scale;

  const dx = (Math.random() - 0.5) * 200;
  const dy = (Math.random() - 0.5) * 100;
  let nx = Math.round(currentX + dx);
  let ny = Math.round(currentY + dy);

  nx = Math.max(0, Math.min(nx, screenW - 128));
  ny = Math.max(0, Math.min(ny, screenH - 128));

  await setPosition(nx, ny);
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
    const scale = monitor.scaleFactor;
    const x = Math.floor(monitor.size.width / scale - 200);
    const y = Math.floor(monitor.size.height / scale - 200);
    await setPosition(x, y);
  }

  await invoke("overlay_show", { label: LABEL });
  startWalkTimer();
}

async function hidePet() {
  currentSpecies = null;
  if (frameTimer !== null) { clearInterval(frameTimer); frameTimer = null; }
  if (walkTimer !== null) { clearInterval(walkTimer); walkTimer = null; }
  await invoke("overlay_hide", { label: LABEL });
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

  let dragStartScreenX = 0;
  let dragStartScreenY = 0;
  let dragStartPetX = 0;
  let dragStartPetY = 0;

  pet.addEventListener("mousedown", (e) => {
    dragging = true;
    stopWalkTimer();
    dragStartScreenX = e.screenX;
    dragStartScreenY = e.screenY;
    dragStartPetX = currentX;
    dragStartPetY = currentY;
  });

  window.addEventListener("mousemove", (e) => {
    if (!dragging) return;
    const nx = dragStartPetX + (e.screenX - dragStartScreenX);
    const ny = dragStartPetY + (e.screenY - dragStartScreenY);
    currentX = nx;
    currentY = ny;
    invoke("overlay_set_position", { label: LABEL, x: nx, y: ny });
  });

  window.addEventListener("mouseup", () => {
    if (!dragging) return;
    dragging = false;
    walkResumeTimer = window.setTimeout(() => startWalkTimer(), 30000);
  });
});
