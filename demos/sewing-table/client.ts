import { type Look, FIRST, type Shelf, changes, described, dress, fitted, isView, link, linked, picture, swap } from "../../stage/cast/look.ts";
import { type Stage, raise } from "../../stage/page/stage.ts";
import { poster } from "./poster.ts";

type Tab = "toy" | "outfit";

const table = document.querySelector<HTMLElement>("#table");
const shot = document.querySelector<HTMLImageElement>("#shot");
const commands = document.querySelector<HTMLElement>("#commands");
const begin = document.querySelector<HTMLButtonElement>("#begin");
const mix = document.querySelector<HTMLInputElement>("#mix");
const changed = document.querySelector<HTMLElement>("#changes");
const buttons = [...document.querySelectorAll<HTMLButtonElement>("button[data-pick]")];

const ids = (kind: string) => buttons.filter((b) => b.dataset["pick"] === kind).map((b) => b.value);
const button = (kind: string, id: string) => buttons.find((b) => b.dataset["pick"] === kind && b.value === id);
const facts = (toy: string) => button("toy", toy)?.dataset ?? {};
const shelf: Shelf = {
  toys: ids("toy"),
  outfits: ids("outfit"),
  fabrics: ids("fabric"),
  wears: (toy) => facts(toy)["wears"] ?? "",
};

function only(kind: "cost" | "pattern", id: string): void {
  for (const one of document.querySelectorAll<HTMLElement>(`[data-${kind}]`)) one.hidden = one.dataset[kind] !== id;
}

let look = linked(location.hash, FIRST, shelf);
let tab: Tab = "toy";
let asked = 0;
let live = false;
let stage: Stage | undefined;

function tint(outfit: DOMStringMap, bareTrim: string): void {
  const page = document.documentElement.style;
  page.setProperty("--cloth", outfit["cloth"] ?? "");
  page.setProperty("--deep", outfit["deep"] ?? "");
  page.setProperty("--trim", outfit["trim"] || bareTrim);
}

async function show(alt: string): Promise<void> {
  asked += 1;
  const mine = asked;
  const next = new Image();
  next.src = live ? poster(look) : picture(look);
  await Promise.allSettled([next.decode()]);
  if (mine !== asked || !shot) return;
  shot.src = next.src;
  shot.alt = alt;
  shot.classList.toggle("three", next.src.endsWith("/turn.jpg"));
}

function press(toy: DOMStringMap): void {
  const now: Record<string, string> = { ...look, fabric: look.fabric || (toy["fabric"] ?? ""), tab };
  for (const b of buttons) b.setAttribute("aria-pressed", String(now[b.dataset["pick"] ?? ""] === b.value));
  const colour = toy["colour"] ?? "";
  button("dye", "")?.querySelector<HTMLElement>(".spot")?.style.setProperty("background", colour);
  if (mix) mix.value = look.dye ? `#${look.dye}` : colour;
  mix?.parentElement?.classList.toggle("on", look.dye !== "" && !ids("dye").includes(look.dye));
  const bare = button("outfit", "bare");
  if (bare) bare.hidden = shelf.wears(look.toy) !== "";
}

function draw(): void {
  const toy = facts(look.toy);
  const outfit = button("outfit", look.outfit)?.dataset ?? {};
  press(toy);
  tint(outfit, toy["trim"] ?? "");
  only("cost", `${look.toy}-${fitted(look, shelf, live)}`);
  only("pattern", tab === "toy" ? `toy-${look.toy}` : `outfit-${look.outfit}`);
  const names = { toy: `toys/${look.toy}.rs`, outfit: look.outfit === "bare" ? "no outfit" : `outfits/${look.outfit}.rs` };
  button("tab", "toy")?.replaceChildren(names.toy);
  button("tab", "outfit")?.replaceChildren(names.outfit);
  document.querySelector("#asked")?.replaceChildren(look.toy);
  const own = live && tab === "toy" ? changes(look) : "";
  changed?.replaceChildren(own);
  if (changed) changed.hidden = own === "";
  void show(described(live ? "turn" : look.view, toy["name"] ?? "", outfit["words"] ?? ""));
}

function choose(next: Look): void {
  const same = link(next) === link(look);
  look = next;
  history.replaceState(null, "", link(look));
  draw();
  if (!same) stage?.wear(look);
}

const picks: Record<string, (id: string) => Look> = {
  toy: (toy) => {
    tab = "toy";
    return swap(look, toy, shelf);
  },
  outfit: (outfit) => {
    tab = "outfit";
    return dress(look, outfit);
  },
  fabric: (id) => {
    tab = "toy";
    return { ...look, fabric: id === facts(look.toy)["fabric"] ? "" : id };
  },
  dye: (dye) => {
    tab = "toy";
    return { ...look, dye };
  },
  view: (view) => (isView(view) ? { ...look, view } : look),
  tab: (id) => {
    tab = id === "outfit" ? "outfit" : "toy";
    return look;
  },
};

for (const b of buttons) b.addEventListener("click", () => choose(picks[b.dataset["pick"] ?? ""]?.(b.value) ?? look));

let mixing: ReturnType<typeof setTimeout> | undefined;
mix?.addEventListener("input", () => {
  clearTimeout(mixing);
  mixing = setTimeout(() => choose({ ...look, dye: mix.value.slice(1) }), 200);
});

addEventListener("hashchange", () => choose(linked(location.hash, look, shelf)));

function mode(on: boolean): void {
  live = on;
  if (table) table.dataset["mode"] = on ? "live" : "pictures";
  draw();
}

function counted(cost: readonly number[]): void {
  const lines = document.querySelectorAll("[data-cost]:not([hidden]) dd");
  for (const [i, line] of [...lines].entries()) line.textContent = (cost[i] ?? 0).toLocaleString("en-US");
}

function flat(): void {
  stage = undefined;
  mode(false);
  const why = document.querySelector<HTMLElement>("#flat");
  if (why) why.hidden = false;
}

async function start(): Promise<void> {
  if (begin) begin.hidden = true;
  mode(true);
  stage = await raise(new URL("live/live.js", import.meta.url).href, () => look, { counted, stopped: flat });
}

function wantsLess(): boolean {
  const line: unknown = Reflect.get(navigator, "connection");
  const saves = typeof line === "object" && line !== null && Reflect.get(line, "saveData") === true;
  return saves || matchMedia("(prefers-reduced-motion: reduce)").matches || matchMedia("(prefers-reduced-data: reduce)").matches;
}

if (!("gpu" in navigator)) flat();
else if (wantsLess()) {
  mode(false);
  if (begin) begin.hidden = false;
  begin?.addEventListener("click", () => void start());
} else {
  mode(true);
  if (document.readyState === "complete") void start();
  else addEventListener("load", () => void start(), { once: true });
}

document.querySelector("#copy")?.addEventListener("click", async (event) => {
  const b = event.currentTarget;
  const copied = await navigator.clipboard.writeText(commands?.textContent ?? "").then(
    () => true,
    () => false,
  );
  if (!(b instanceof HTMLElement)) return;
  b.textContent = copied ? "Copied" : "Select the text to copy";
  setTimeout(() => b.replaceChildren("Copy commands"), 1600);
});
