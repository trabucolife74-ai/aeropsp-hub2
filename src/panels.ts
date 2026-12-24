import { open } from "@tauri-apps/plugin-dialog";
import { Game, btn, call, h, say, store } from "./core";

interface Cheat { name: string; enabled: boolean; lines: string[] }

export async function cheats(root: HTMLElement) {
  const games = (await call<Game[]>("list_games")).filter(g => g.game_id);
  const sel = h("select", {}, ...games.map(g => h("option", { value: g.game_id }, `${g.title} (${g.game_id})`)));
  const text = h("textarea", { placeholder: "_C0 Nome do cheat\n_L 0x00000000 0x00000000", ariaLabel: "Códigos" });
  const toggles = h("div");
  const args = () => ({ memstick: store.get("memstick"), gameId: sel.value });
  const check = async () => {
    const list = await call<Cheat[]>("parse_cheats", { text: text.value, gameId: sel.value });
    const write = () => { text.value = list.map(c => `_C${+c.enabled} ${c.name}\n${c.lines.join("\n")}`).join("\n"); };
    toggles.replaceChildren(...list.map(c => h("label", { className: "row" },
      h("input", { type: "checkbox", checked: c.enabled, onchange: (e: Event) => { c.enabled = (e.target as HTMLInputElement).checked; write(); } }), c.name)));
    write();
    say(`${list.length} cheats válidos`);
  };
  const load = async () => { text.value = await call<string>("load_cheats", args()); toggles.replaceChildren(); if (text.value) await check(); };
  const file = h("input", { type: "file", accept: ".db,.ini,.txt", onchange: async () => {
    const f = file.files?.[0];
    if (f) { text.value = await f.text(); await check(); }
  } });
  sel.onchange = load;
  root.append(h("div", { className: "row" }, sel, h("label", {}, "Importar cheat.db ", file)), toggles, text,
    h("div", { className: "row" }, btn("Validar", check),
      btn("Salvar no PPSSPP", async () => say(`${await call("save_cheats", { ...args(), text: text.value })} cheats salvos`)),
      btn("Exportar", () => h("a", { href: URL.createObjectURL(new Blob([text.value])), download: `${sel.value}.db` }).click())));
  if (games.length) load();
}

export async function performance(root: HTMLElement) {
  const hw = await call<{ cpu: string; ram: string; profile: string }>("hardware");
  const profile = h("select", {}, ...[["batata", "Modo Batata"], ["equilibrado", "Equilibrado"], ["fps60", "60 FPS (requer patch do jogo)"], ["hd", "Alta Definição"]]
    .map(([value, label]) => h("option", { value }, label)));
  profile.value = hw.profile;
  const api = h("select", {}, ...["vulkan", "opengl", "d3d11"].map(v => h("option", { value: v }, v)));
  const path = (key: string, label: string, directory: boolean) => {
    const input = h("input", { className: "grow", value: store.get(key), placeholder: label, onchange: () => store.set(key, input.value) });
    return h("div", { className: "row" }, input, btn("Escolher", async () => {
      const p = await open({ directory });
      if (p) store.set(key, (input.value = p));
    }));
  };
  root.append(h("p", {}, `${hw.cpu} threads e ${hw.ram} GB de RAM. Sugestão: ${hw.profile}.`),
    path("exe", "Executável do PPSSPP", false), path("memstick", "Pasta memstick (a que contém PSP)", true),
    h("div", { className: "row" }, profile, api, btn("Aplicar perfil", async () =>
      say(await call("apply_preset", { memstick: store.get("memstick"), profile: profile.value, backend: api.value })))),
    h("p", {}, "Feche o PPSSPP antes de aplicar, senão ele sobrescreve o arquivo ao sair."));
}
