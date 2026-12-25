import { type Island, isWay, news, open, sew, sharpness, way } from "./island.ts";
import type { Look } from "./look.ts";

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

function drags(touch: HTMLElement, island: Island, walks: () => boolean): void {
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
    if (far > STILL) island.look((-across / touch.clientWidth) * turn, (down / touch.clientHeight) * tilt);
  });
  touch.addEventListener("pointercancel", ({ pointerId }) => held.delete(pointerId));
  touch.addEventListener("pointerup", ({ pointerId, clientX, clientY }) => {
    const from = held.get(pointerId);
    held.delete(pointerId);
    if (!from || from.far > STILL || !walks()) return;
    const { left, top, width, height } = touch.getBoundingClientRect();
    island.tap((clientX - left) / width, (clientY - top) / height);
  });
}

function keys(stage: HTMLElement, island: Island, walks: () => boolean, leave: () => void): () => void {
  const held = new Set<string>();
  let hurry = false;
  const steer = () => island.steer(...way(held), hurry);
  const drop = () => {
    held.clear();
    steer();
  };
  stage.addEventListener("keydown", (event) => {
    const { code, target, shiftKey, metaKey, ctrlKey, altKey } = event;
    if (!walks() || metaKey || ctrlKey || altKey) return;
    hurry = shiftKey;
    if (code === "Escape") leave();
    else if (code === "Space" && !(target instanceof HTMLButtonElement)) island.act("jump");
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

function controls(island: Island): void {
  const [stage, touch] = [found("stage", HTMLElement), found("touch", HTMLElement)];
  const [walk, acts, how] = [found("walk", HTMLButtonElement), found("acts", HTMLElement), found("how", HTMLElement)];
  let walking = false;
  const turn = (on: boolean) => {
    walking = on;
    island.play(on);
    touch.classList.toggle("walks", on);
    walk.textContent = on ? "Change" : "Walk";
    [acts.hidden, how.hidden] = [!on, !on];
    if (on) touch.focus({ preventScroll: true });
    else drop();
  };
  const walks = () => walking;
  const drop = keys(stage, island, walks, () => {
    turn(false);
    walk.focus({ preventScroll: true });
  });
  drags(touch, island, walks);
  walk.addEventListener("click", () => turn(!walking));
  for (const button of acts.querySelectorAll<HTMLButtonElement>("[data-act]")) {
    button.addEventListener("click", () => island.act(button.dataset["act"] ?? ""));
  }
  [touch.hidden, found("moves", HTMLElement).hidden] = [false, false];
}

export async function raise(first: () => Look, { counted, stopped }: Watcher): Promise<Stage | undefined> {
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
  const listen = (island: Island) => {
    if (island.trouble() !== undefined) return stop();
    const now = news(island);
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
        controls(island);
        island.act("wave");
      }
    } else if (now.busy && !busy) note.textContent = "Sewing…";
    busy = now.busy || !now.shown;
    setTimeout(listen, EVERY, island);
  };

  watching.observe(stage);
  size();
  note.textContent = "Setting up the island…";
  try {
    const island = await open(canvas, first());
    sew(island, first());
    listen(island);
    return { wear: (look) => sew(island, look) };
  } catch {
    stop();
    return undefined;
  }
}
