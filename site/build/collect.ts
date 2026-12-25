import { existsSync } from "node:fs";
import type { Placed } from "../kit/entry.ts";
import { type Demo, type Page, isDemo, isPage } from "../kit/entry.ts";
import { folders } from "../kit/facts.ts";

export const ROOT = new URL("../../", import.meta.url);

export interface Found<T> {
  readonly folder: string;
  readonly entry: T;
}

async function gather<T>(dir: string, name: string, is: (x: unknown) => x is T): Promise<Found<T>[]> {
  const found: Found<T>[] = [];
  for (const id of folders(new URL(dir, ROOT))) {
    const folder = `${dir}${id}/`;
    const read: unknown = await import(new URL(`${folder}${name}.ts`, ROOT).href);
    const entry = new Map(Object.entries(read ?? {})).get(name);
    if (!is(entry)) throw new Error(`${folder}${name}.ts should export \`${name}\``);
    found.push({ folder, entry });
  }
  return found;
}

export async function demos(): Promise<Found<Demo>[]> {
  const all = await gather("demos/", "demo", isDemo);
  return all.toSorted((a, b) => a.entry.order - b.entry.order || a.folder.localeCompare(b.folder));
}

export function pages(): Promise<Found<Page>[]> {
  return gather("site/pages/", "page", isPage);
}

export function sorted(all: readonly Found<Demo>[]): { front: Found<Demo>; others: Placed[] } {
  const [front, second] = all.filter(({ entry }) => entry.front);
  if (!front || second) throw new Error("exactly one demo should have `front: true`");
  const others = all.filter((one) => one !== front);
  return { front, others: others.map(({ folder, entry }) => ({ address: `/${folder}`, demo: entry })) };
}

export function brings(folder: string): { styles: string[]; scripts: string[] } {
  const has = (file: string) => existsSync(new URL(folder + file, ROOT));
  const styles = has("style.css") ? [`/${folder}style.css`] : [];
  return {
    styles: has("live/") ? ["/stage/page/style.css", ...styles] : styles,
    scripts: has("client.ts") ? [`/${folder}client.js`] : [],
  };
}
