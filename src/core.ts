import { invoke } from "@tauri-apps/api/core";
export interface Game { path: string; title: string; game_id: string; region: string; size: number; sha256: string; icon?: string; favorite: boolean; collection: string }

export const store = {
  get: (k: string, d = "") => localStorage.getItem(k) ?? d,
  set: (k: string, v: string) => { try { localStorage.setItem(k, v); } catch { say("Arquivo grande demais para salvar"); } },
};
export const say = (m: unknown) => { document.querySelector("#status")!.textContent = String(m); };
export async function call<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  try { return await invoke<T>(cmd, args); } catch (e) { say(e); throw e; }
}
type Attrs = Record<string, unknown>;
export function h<K extends keyof HTMLElementTagNameMap>(tag: K, props: Attrs = {}, ...kids: (Node | string)[]) {
  const el = Object.assign(document.createElement(tag), props);
  el.append(...kids);
  return el;
}
export const btn = (label: string, onclick: () => unknown) => h("button", { onclick }, label);
