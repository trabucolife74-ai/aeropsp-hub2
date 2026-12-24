import { listen } from "@tauri-apps/api/event";
import { btn, call, h, say, store } from "./core";

interface Item { id: string; title: string; description: string; license: string; file: string; url: string; sha256: string }
const bars = new Map<string, { bar: HTMLProgressElement; text: HTMLSpanElement }>();
const active = new Set<string>();
listen<{ id: string; done: number; total: number; mbps: number; eta: number }>("progress", ({ payload: p }) => {
  const ui = bars.get(p.id);
  if (!ui) return;
  const pct = p.total ? (p.done / p.total) * 100 : 0;
  ui.bar.value = pct;
  ui.text.textContent = `${pct.toFixed(1)}% a ${p.mbps.toFixed(2)} MB/s, faltam ${p.eta}s`;
});

export function shop(root: HTMLElement) {
  const url = h("input", { className: "grow", value: store.get("catalog"), placeholder: "URL https do catalog.json" });
  const list = h("div");
  const load = async () => {
    store.set("catalog", url.value);
    const c = await call<{ items: Item[] }>("fetch_catalog", { url: url.value });
    list.replaceChildren(...c.items.map(i => {
      const ui = { bar: h("progress", { max: 100, value: 0 }), text: h("span") };
      bars.set(i.id, ui);
      return h("div", { className: "row" },
        h("div", { className: "grow" }, h("b", {}, i.title), h("br"), `${i.description} (${i.license})`),
        ui.bar, ui.text,
        btn("Baixar ou retomar", async () => {
          if (active.has(i.id)) return;
          active.add(i.id);
          try { await call("download", { item: i }); say(`${i.title} adicionado à biblioteca`); }
          finally { active.delete(i.id); }
        }));
    }));
  };
  root.append(h("div", { className: "row" }, url, btn("Atualizar catálogo", load)), list);
  if (url.value) load();
}
