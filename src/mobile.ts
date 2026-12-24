import { btn, call, h, say, store } from "./core";

interface Rom { name: string; uri: string }

export function mobileLibrary(root: HTMLElement) {
  const list = h("div");
  const q = h("input", { placeholder: "Buscar jogo", className: "grow" });
  const draw = () => {
    const games: Rom[] = JSON.parse(store.get("roms", "[]"));
    list.replaceChildren(...games.filter(g => g.name.toLowerCase().includes(q.value.toLowerCase())).map(g =>
      h("div", { className: "row" }, h("div", { className: "grow" }, g.name),
        btn("Jogar", () => call("android_open", { uri: g.uri })))));
    if (!games.length) list.textContent = "Nenhum jogo ainda. Escolha a pasta onde estão suas ISOs.";
  };
  q.oninput = draw;
  root.append(h("div", { className: "row" }, q, btn("Escolher pasta", async () => {
    const r = await call<{ games: Rom[] }>("android_pick");
    store.set("roms", JSON.stringify(r.games));
    say(`${r.games.length} jogos encontrados`);
    draw();
  })), list);
  draw();
}
