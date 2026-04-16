import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

import bitling1 from "./assets/sprites/bitling/idle_01.png";
import cachix1 from "./assets/sprites/cachix/idle_01.png";

const THUMB: Record<string, string> = {
  bitling: bitling1,
  cachix: cachix1,
};

type Instance = {
  id: number;
  species_id: string;
  species_name: string;
  rarity: string;
  asset_dir: string;
  nickname: string | null;
  caught_at: number;
  caught_from: string;
  is_companion: boolean;
};

async function refresh() {
  const list = document.getElementById("list")!;
  const empty = document.getElementById("empty")!;
  const count = document.getElementById("count")!;

  let instances: Instance[];
  try {
    instances = await invoke("get_all_instances");
  } catch (e) {
    console.error("get_all_instances failed:", e);
    return;
  }

  count.textContent = `共 ${instances.length} 只`;

  if (instances.length === 0) {
    list.innerHTML = "";
    empty.classList.remove("hidden");
    return;
  }

  empty.classList.add("hidden");
  list.innerHTML = instances
    .map((inst) => {
      const thumb = THUMB[inst.species_id] || "";
      const date = new Date(inst.caught_at * 1000).toLocaleDateString("zh-CN");
      const btnClass = inst.is_companion ? "card-btn active" : "card-btn";
      const btnText = inst.is_companion ? "当前桌宠" : "设为桌宠";
      const cardClass = inst.is_companion ? "card companion" : "card";
      return `
        <div class="${cardClass}" data-id="${inst.id}">
          <div class="card-sprite" style="background-image:url(${thumb})"></div>
          <div class="card-info">
            <div class="card-name">${inst.nickname || inst.species_name}</div>
            <div class="card-meta">${inst.rarity} · 来自 ${inst.caught_from} · ${date}</div>
          </div>
          <button class="${btnClass}" ${inst.is_companion ? "disabled" : ""}>${btnText}</button>
        </div>`;
    })
    .join("");

  list.querySelectorAll(".card-btn:not(.active)").forEach((btn) => {
    btn.addEventListener("click", async (e) => {
      const card = (e.target as HTMLElement).closest(".card")!;
      const id = Number(card.getAttribute("data-id"));
      try {
        await invoke("set_companion", { instanceId: id });
        await refresh();
      } catch (err) {
        console.error("set_companion failed:", err);
      }
    });
  });
}

window.addEventListener("DOMContentLoaded", refresh);
listen("collection:refresh", refresh);
