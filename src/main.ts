import { listen } from "@tauri-apps/api/event";
import "./themes.css";
import { btn, h, say } from "./core";
import { library } from "./library";
import { mobileLibrary } from "./mobile";
import { shop } from "./shop";
import { cheats, performance } from "./panels";
import { applyTheme, settings } from "./settings";

const tabs: [string, (el: HTMLElement) => unknown][] = [
  ["Biblioteca", /Android/.test(navigator.userAgent) ? mobileLibrary : library], ["Loja", shop], ["Cheats", cheats], ["Desempenho", performance], ["Ajustes", settings]];
const nav = document.querySelector("#xmb")!;
const view = document.querySelector("#view")!;
function show(i: number) {
  say("");
  [...nav.children].forEach((b, n) => b.classList.toggle("on", n === i));
  const page = h("section");
  view.replaceChildren(page);
  tabs[i][1](page);
}
nav.append(...tabs.map(([name], i) => btn(name, () => show(i))));
listen<string>("game-exit", e => say(e.payload));
applyTheme();
show(0);
