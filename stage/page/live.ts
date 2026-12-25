import type { Look } from "../cast/look.ts";

export interface Live {
  default(): Promise<unknown>;
  start(canvas: string): void;
  wear(toy: string, outfit: string, fabric: string, dye: number): void;
  look(across: number, up: number): void;
  tap(across: number, down: number): void;
  steer(right: number, ahead: number, hurry: boolean): void;
  play(playing: boolean): void;
  act(name: string): void;
  told(): Iterable<number>;
  trouble(): string | undefined;
}

export interface News {
  readonly busy: boolean;
  readonly shown: boolean;
  readonly plain: number;
  readonly afloat: boolean;
  readonly cost: readonly number[];
}

const PARTS = ["default", "start", "wear", "look", "tap", "steer", "play", "act", "told", "trouble"];
const SETTLED = 2;

function isLive(x: unknown): x is Live {
  return typeof x === "object" && x !== null && PARTS.every((part) => typeof Reflect.get(x, part) === "function");
}

export function sew(live: Live, { toy, outfit, fabric, dye }: Look): void {
  live.wear(toy, outfit, fabric, dye ? Number.parseInt(dye, 16) : -1);
}

export function news(live: Pick<Live, "told">): News {
  const [busy = 1, frames = 0, plain = 0, afloat = 0, ...cost] = live.told();
  return { busy: busy !== 0, shown: frames > SETTLED, plain, afloat: afloat !== 0, cost };
}

export async function open(live: string, canvas: HTMLCanvasElement, look: Look): Promise<Live> {
  const read: unknown = await import(live);
  if (!isLive(read)) throw new Error("the live part is not the one this page was written for");
  await read.default();
  sew(read, look);
  read.start(canvas.id);
  return read;
}

const SHARPNESS = [1, 0.8, 0.65, 0.5];
const MOST_PIXELS = 2_600_000;

export function sharpness(width: number, height: number, density: number, plain: number): number {
  const pixels = Math.max(1, width * height * density * density);
  return Math.min(1, Math.sqrt(MOST_PIXELS / pixels)) * (SHARPNESS[plain] ?? 0.5);
}

const WAYS: Record<string, readonly [number, number]> = {
  KeyW: [0, 1],
  ArrowUp: [0, 1],
  KeyS: [0, -1],
  ArrowDown: [0, -1],
  KeyA: [-1, 0],
  ArrowLeft: [-1, 0],
  KeyD: [1, 0],
  ArrowRight: [1, 0],
};

export function isWay(code: string): boolean {
  return code in WAYS;
}

export function way(held: ReadonlySet<string>): readonly [number, number] {
  let [right, ahead] = [0, 0];
  for (const code of held) {
    const [x, y] = WAYS[code] ?? [0, 0];
    right += x;
    ahead += y;
  }
  return [Math.sign(right), Math.sign(ahead)];
}
