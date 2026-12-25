import { existsSync, readFileSync, readdirSync } from "node:fs";
import { fileURLToPath } from "node:url";

export function folders(dir: URL): string[] {
  const inside = readdirSync(dir, { withFileTypes: true });
  return inside
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name)
    .toSorted();
}

export function files(dir: URL, ending: string): string[] {
  const inside = readdirSync(dir).filter((name) => name.endsWith(ending));
  return inside.map((name) => name.slice(0, -ending.length)).toSorted();
}

export function textIfAny(file: URL): string | undefined {
  return existsSync(file) ? readFileSync(file, "utf8") : undefined;
}

export class Facts {
  readonly #file: string;
  readonly #all: Map<string, unknown>;

  constructor(file: URL) {
    this.#file = fileURLToPath(file);
    const read: unknown = JSON.parse(readFileSync(file, "utf8"));
    this.#all = new Map(Object.entries(typeof read === "object" && read !== null ? read : {}));
  }

  #missing(name: string, kind: string): Error {
    return new Error(`${this.#file}: "${name}" should be ${kind}`);
  }

  text(name: string): string {
    const value = this.#all.get(name);
    if (typeof value !== "string") throw this.#missing(name, "text");
    return value;
  }

  textIfAny(name: string): string | undefined {
    return this.#all.has(name) ? this.text(name) : undefined;
  }

  number(name: string): number {
    const value = this.#all.get(name);
    if (typeof value !== "number") throw this.#missing(name, "a number");
    return value;
  }
}
