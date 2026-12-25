import { type Look, described, dress, isView, link, linked, picture } from "./look.ts";

type Tab = "toy" | "outfit";

const table = document.querySelector<HTMLElement>("#table");
const shot = document.querySelector<HTMLImageElement>("#shot");
const commands = document.querySelector<HTMLElement>("#commands");
const buttons = [...document.querySelectorAll<HTMLButtonElement>("button[data-pick]")];

const ids = (kind: string) => buttons.filter((b) => b.dataset["pick"] === kind).map((b) => b.value);
const button = (kind: string, id: string) => buttons.find((b) => b.dataset["pick"] === kind && b.value === id);

function only(kind: "cost" | "pattern", id: string): void {
  for (const one of document.querySelectorAll<HTMLElement>(`[data-${kind}]`)) one.hidden = one.dataset[kind] !== id;
}

let look: Look = { toy: "knitted", outfit: "gown", view: "turn", ...linked(location.hash, ids("toy"), ids("outfit")) };
let tab: Tab = "toy";
let asked = 0;

function wear(outfit: DOMStringMap, bareTrim: string): void {
  const page = document.documentElement.style;
  page.setProperty("--cloth", outfit["cloth"] ?? "");
  page.setProperty("--deep", outfit["deep"] ?? "");
  page.setProperty("--trim", outfit["trim"] || bareTrim);
}

async function show(alt: string): Promise<void> {
  asked += 1;
  const mine = asked;
  const next = new Image();
  next.src = `${table?.dataset["home"] ?? ""}${picture(look)}`;
  await Promise.allSettled([next.decode()]);
  if (mine !== asked || !shot) return;
  shot.src = next.src;
  shot.alt = alt;
}

function draw(): void {
  const now: Record<string, string> = { ...look, tab };
  for (const b of buttons) b.setAttribute("aria-pressed", String(now[b.dataset["pick"] ?? ""] === b.value));
  const toy = button("toy", look.toy)?.dataset ?? {};
  const outfit = button("outfit", look.outfit)?.dataset ?? {};
  wear(outfit, toy["trim"] ?? "");
  only("cost", `${look.toy}-${look.view === "face" ? "bare" : look.outfit}`);
  only("pattern", tab === "toy" ? `toy-${look.toy}` : `outfit-${look.outfit}`);
  const names = { toy: `toys/${look.toy}.rs`, outfit: look.outfit === "bare" ? "no outfit" : `outfits/${look.outfit}.rs` };
  button("tab", "toy")?.replaceChildren(names.toy);
  button("tab", "outfit")?.replaceChildren(names.outfit);
  document.querySelector("#asked")?.replaceChildren(look.toy);
  void show(described(look.view, toy["name"] ?? "", outfit["words"] ?? ""));
}

const picks: Record<string, (id: string) => void> = {
  toy: (toy) => {
    look = { ...look, toy };
    tab = "toy";
  },
  outfit: (outfit) => {
    look = dress(look, outfit);
    tab = "outfit";
  },
  view: (view) => {
    if (isView(view)) look = { ...look, view };
  },
  tab: (id) => {
    tab = id === "outfit" ? "outfit" : "toy";
  },
};

for (const b of buttons) {
  b.addEventListener("click", () => {
    picks[b.dataset["pick"] ?? ""]?.(b.value);
    history.replaceState(null, "", link(look));
    draw();
  });
}

addEventListener("hashchange", () => {
  look = { ...look, ...linked(location.hash, ids("toy"), ids("outfit")) };
  draw();
});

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

draw();
