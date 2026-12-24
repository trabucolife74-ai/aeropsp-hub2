import { open } from "@tauri-apps/plugin-dialog";
import { Game, btn, call, h, say, store } from "./core";

export async function library(root: HTMLElement) {
  let games = await call<Game[]>("list_games");
  const list = h("div");
  const q = h("input", { placeholder: "Buscar título, ID ou coleção", className: "grow" });
  const fav = h("input", { type: "checkbox" });
  const draw = () => {
    const t = q.value.toLowerCase();
    list.replaceChildren(...games
      .filter(g => (!fav.checked || g.favorite) && `${g.title} ${g.game_id} ${g.collection} ${g.region}`.toLowerCase().includes(t))
      .map(row));
    if (!games.length) list.textContent = "Biblioteca vazia. Escaneie uma pasta para começar.";
  };
  const save = (g: Game) => call("update_game", { path: g.path, favorite: g.favorite, collection: g.collection });
  const row = (g: Game) => h("div", { className: "row" },
    h("img", { src: g.icon ?? "", alt: "" }),
    h("div", { className: "grow", title: `SHA-256: ${g.sha256}` }, h("b", {}, g.title), h("br"),
      `${g.game_id || "ID não detectado"}, ${g.region}, ${(g.size / 1048576).toFixed(1)} MB`),
    h("input", { value: g.collection, placeholder: "Coleção", onchange: (e: Event) => { g.collection = (e.target as HTMLInputElement).value; save(g); } }),
    btn(g.favorite ? "★ Favorito" : "☆ Favoritar", () => { g.favorite = !g.favorite; save(g); draw(); }),
    btn("Jogar", async () => {
      await call("launch", { exe: store.get("exe"), rom: g.path, fullscreen: true });
      say(`Iniciando ${g.title}`);
    }));
  q.oninput = fav.onchange = draw;
  root.append(h("div", { className: "row" }, q, h("label", {}, fav, " Favoritos"),
    btn("Escanear pasta", async () => {
      const dir = await open({ directory: true });
      if (!dir) return;
      say("Escaneando e calculando hashes…");
      games = await call<Game[]>("scan", { dir });
      say(`${games.length} jogos na biblioteca`);
      draw();
    })), list);
  draw();
}
