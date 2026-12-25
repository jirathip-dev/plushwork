import { type Live, isWay, news, open, sew, sharpness, way } from "./live.ts";
import type { Look } from "../cast/look.ts";

export interface Stage {
  wear(look: Look): void;
}

export interface Watcher {
  counted(cost: readonly number[]): void;
  stopped(): void;
}

const TURN = 3.6;
const TILT = 1.6;
const TOUCH = { turn: 4.6, tilt: 1.1 };
const STILL = 8;
const EVERY = 100;

const found = <T extends Element>(id: string, kind: new () => T): T => {
  const one = document.getElementById(id);
  if (!(one instanceof kind)) throw new Error(`the page has no ${id}`);
  return one;
};

function drags(touch: HTMLElement, live: Live, walks: () => boolean): void {
  const held = new Map<number, { x: number; y: number; far: number }>();
  touch.addEventListener("pointerdown", ({ pointerId, clientX: x, clientY: y }) => {
    held.set(pointerId, { x, y, far: 0 });
    touch.setPointerCapture(pointerId);
  });
  touch.addEventListener("pointermove", ({ pointerId, pointerType, clientX: x, clientY: y }) => {
    const from = held.get(pointerId);
    if (!from) return;
    const [across, down] = [x - from.x, y - from.y];
    const far = from.far + Math.hypot(across, down);
    held.set(pointerId, { x, y, far });
    const { turn, tilt } = pointerType === "touch" ? TOUCH : { turn: TURN, tilt: TILT };
    if (far > STILL) live.look((-across / touch.clientWidth) * turn, (down / touch.clientHeight) * tilt);
  });
  touch.addEventListener("pointercancel", ({ pointerId }) => held.delete(pointerId));
  touch.addEventListener("pointerup", ({ pointerId, clientX, clientY }) => {
    const from = held.get(pointerId);
    held.delete(pointerId);
    if (!from || from.far > STILL || !walks()) return;
    const { left, top, width, height } = touch.getBoundingClientRect();
    live.tap((clientX - left) / width, (clientY - top) / height);
  });
}

function keys(stage: HTMLElement, live: Live, walks: () => boolean, leave: () => void): () => void {
  const held = new Set<string>();
  let hurry = false;
  const steer = () => live.steer(...way(held), hurry);
  const drop = () => {
    held.clear();
    steer();
  };
  stage.addEventListener("keydown", (event) => {
    const { code, target, shiftKey, metaKey, ctrlKey, altKey } = event;
    if (!walks() || metaKey || ctrlKey || altKey) return;
    hurry = shiftKey;
    if (code === "Escape") leave();
    else if (code === "Space" && !(target instanceof HTMLButtonElement)) live.act("jump");
    else if (isWay(code)) held.add(code);
    else if (!code.startsWith("Shift")) return;
    event.preventDefault();
    steer();
  });
  stage.addEventListener("keyup", ({ code, shiftKey }) => {
    hurry = shiftKey;
    held.delete(code);
    steer();
  });
  stage.addEventListener("focusout", drop);
  return drop;
}

function controls(live: Live): void {
  const [stage, touch] = [found("stage", HTMLElement), found("touch", HTMLElement)];
  const [acts, how] = [found("acts", HTMLElement), found("how", HTMLElement)];
  const walk = document.querySelector<HTMLButtonElement>("#walk");
  let walking = false;
  const turn = (on: boolean) => {
    walking = on;
    live.play(on);
    touch.classList.toggle("walks", on);
    if (walk) walk.textContent = on ? "Change" : "Walk";
    [acts.hidden, how.hidden] = [!on, !on];
    if (on) touch.focus({ preventScroll: true });
    else drop();
  };
  const walks = () => walking;
  const drop = keys(stage, live, walks, () => {
    if (!walk) return touch.blur();
    turn(false);
    walk.focus({ preventScroll: true });
  });
  drags(touch, live, walks);
  walk?.addEventListener("click", () => turn(!walking));
  for (const button of acts.querySelectorAll<HTMLButtonElement>("[data-act]")) {
    button.addEventListener("click", () => live.act(button.dataset["act"] ?? ""));
  }
  [touch.hidden, found("moves", HTMLElement).hidden] = [false, false];
  if (!walk) turn(true);
}

export async function raise(from: string, first: () => Look, { counted, stopped }: Watcher): Promise<Stage | undefined> {
  const [stage, canvas] = [found("stage", HTMLElement), found("live", HTMLCanvasElement)];
  const [note, moves] = [found("note", HTMLElement), found("moves", HTMLElement)];
  const acts = moves.querySelectorAll("[data-act]");
  let [plain, shown, busy] = [0, false, true];

  const size = () => {
    const share = sharpness(stage.clientWidth, stage.clientHeight, devicePixelRatio, plain);
    canvas.style.width = `${share * 100}%`;
    canvas.style.height = `${share * 100}%`;
    canvas.style.transform = `scale(${1 / share})`;
  };
  const watching = new ResizeObserver(size);
  const stop = () => {
    watching.disconnect();
    canvas.remove();
    found("touch", HTMLElement).remove();
    found("how", HTMLElement).remove();
    moves.remove();
    note.textContent = "";
    stopped();
  };
  const listen = (live: Live) => {
    if (live.trouble() !== undefined) return stop();
    const now = news(live);
    if (now.plain !== plain) {
      plain = now.plain;
      size();
    }
    for (const act of acts) act.setAttribute("aria-disabled", String(now.afloat));
    if (now.shown && !now.busy && busy) {
      note.textContent = "";
      counted(now.cost);
      if (!shown) {
        shown = true;
        canvas.classList.add("shown");
        controls(live);
        live.act("wave");
      }
    } else if (now.busy && !busy) note.textContent = "Sewing…";
    busy = now.busy || !now.shown;
    setTimeout(listen, EVERY, live);
  };

  watching.observe(stage);
  size();
  note.textContent = note.dataset["wait"] ?? "";
  try {
    const live = await open(from, canvas, first());
    sew(live, first());
    listen(live);
    return { wear: (look) => sew(live, look) };
  } catch {
    stop();
    return undefined;
  }
}
