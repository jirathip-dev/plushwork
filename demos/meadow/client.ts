import { FIRST, link, linked } from "../../stage/cast/look.ts";
import { begin } from "../../stage/page/begin.ts";
import { type Stage, raise } from "../../stage/page/stage.ts";
import { hint } from "./hint.ts";
import { read } from "./shelf.ts";
import { type Part, type Speaker, browser, isPart, speaker } from "./sound.ts";

const field = document.querySelector<HTMLElement>("#field");
const line = document.querySelector<HTMLElement>("#hint");
const mute = document.querySelector<HTMLButtonElement>("#mute");
const change = document.querySelector<HTMLAnchorElement>("#change");
const LIVE = new URL("live/live.js", import.meta.url).href;

const shelf = read({ ...field?.dataset });
let look = linked(location.hash, FIRST, shelf);
let stage: Stage | undefined;
let shown = false;
let over = false;
let met = false;

const GREETS = 9000;

function say(words: string): void {
  if (line && line.textContent !== words) line.textContent = words;
}

function follow(part: Part, sound: Speaker): void {
  if (over) return;
  sound.play(part.rang());
  const gone = [...part.gone()];
  if (!met && gone[1] === 3) {
    met = true;
    setTimeout(() => (shown = false), GREETS);
  }
  say(shown ? hint(gone) : "");
  requestAnimationFrame(() => follow(part, sound));
}

function hear(part: Part): void {
  const sound = speaker(part, browser);
  for (const touch of ["pointerup", "keydown"]) addEventListener(touch, () => sound.wake());
  let quiet = false;
  mute?.addEventListener("click", () => {
    quiet = !quiet;
    sound.mute(quiet);
    mute.setAttribute("aria-pressed", String(quiet));
    mute.textContent = quiet ? "Sound off" : "Sound on";
  });
  if (mute) mute.hidden = false;
  follow(part, sound);
}

function flat(): void {
  over = true;
  say("");
  if (mute) mute.hidden = true;
  const why = document.querySelector<HTMLElement>("#flat");
  if (why) why.hidden = false;
}

async function start(): Promise<void> {
  stage = await raise(LIVE, () => look, { counted: () => (shown = true), stopped: flat });
  const part: unknown = stage && (await import(LIVE));
  if (isPart(part)) hear(part);
}

function dress(): void {
  if (change) change.hash = link(look);
}

addEventListener("hashchange", () => {
  look = linked(location.hash, look, shelf);
  dress();
  stage?.wear(look);
});

dress();
begin({ start: () => void start(), ask: dress, never: flat });
