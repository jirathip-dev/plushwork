import type { Html } from "./html.ts";

export interface Demo {
  readonly title: string;
  readonly summary: string;
  readonly order: number;
  readonly front: boolean;
  body(): Html;
}

export interface Placed {
  readonly address: string;
  readonly demo: Demo;
}

interface Shelf {
  readonly front: Html;
  readonly others: readonly Placed[];
}

export interface Page {
  readonly file: string;
  readonly title: string;
  readonly summary: string;
  readonly showsFront: boolean;
  body(shelf: Shelf): Html;
}

function says(x: unknown, words: readonly string[], flag: string): boolean {
  if (typeof x !== "object" || x === null) return false;
  const all = new Map(Object.entries(x));
  return (
    words.every((word) => typeof all.get(word) === "string") &&
    typeof all.get(flag) === "boolean" &&
    typeof all.get("body") === "function"
  );
}

export function isDemo(x: unknown): x is Demo {
  return says(x, ["title", "summary"], "front") && typeof x === "object" && x !== null && "order" in x;
}

export function isPage(x: unknown): x is Page {
  return says(x, ["file", "title", "summary"], "showsFront");
}
