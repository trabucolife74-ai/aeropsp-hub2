import { check } from "@tauri-apps/plugin-updater";
import { btn, h, say, store } from "./core";

export function applyTheme() {
  const s = document.documentElement.style;
  s.cssText = "";
  document.documentElement.dataset.theme = store.get("theme", "neon");
  for (const [k, v] of Object.entries(JSON.parse(store.get("custom", "{}")))) if (k.startsWith("--")) s.setProperty(k, String(v));
  document.body.style.backgroundImage = store.get("wallpaper") ? `url("${store.get("wallpaper")}")` : "";
}
const picker = (accept: string, use: (f: File) => void) => {
  const i = h("input", { type: "file", accept, onchange: () => i.files?.[0] && use(i.files[0]) });
  return i;
};

export function settings(root: HTMLElement) {
  const theme = h("select", { onchange: () => { store.set("theme", theme.value); store.set("custom", "{}"); applyTheme(); } },
    ...[["neon", "Dark Neon"], ["xmb", "PSP XMB"], ["amoled", "AMOLED Batata"], ["light", "Light"]].map(([value, l]) => h("option", { value }, l)));
  theme.value = store.get("theme", "neon");
  root.append(
    h("div", { className: "row" }, "Tema", theme),
    h("label", { className: "row" }, "Tema JSON", picker(".json", async f => {
      try { const t = await f.text(); JSON.parse(t); store.set("custom", t); applyTheme(); } catch { say("JSON inválido"); }
    })),
    h("label", { className: "row" }, "Papel de parede", picker("image/*", f => {
      const r = new FileReader();
      r.onload = () => { store.set("wallpaper", String(r.result)); applyTheme(); };
      r.readAsDataURL(f);
    })),
    h("div", { className: "row" }, btn("Remover papel de parede", () => { store.set("wallpaper", ""); applyTheme(); }),
      btn("Procurar atualização do app", async () => {
        try {
          const u = await check();
          if (!u) return say("Você está na versão mais recente");
          say(`Baixando ${u.version}…`);
          await u.downloadAndInstall();
        } catch (e) { say(`Atualizador indisponível: ${e}`); }
      })));
}
