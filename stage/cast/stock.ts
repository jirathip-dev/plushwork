import { Facts, files, folders, textIfAny } from "../../site/kit/facts.ts";
import { BARE } from "./look.ts";

export interface Outfit {
  readonly id: string;
  readonly order: number;
  readonly name: string;
  readonly words: string;
  readonly cloth: string;
  readonly deep: string;
  readonly trim: string | undefined;
  readonly swatch: { readonly fill: string; readonly edge: string } | undefined;
  readonly pattern: string | undefined;
}

export interface Cost {
  readonly near: number;
  readonly far: number;
  readonly fibres: number;
  readonly joints: number;
}

export interface Toy {
  readonly id: string;
  readonly order: number;
  readonly name: string;
  readonly trim: string;
  readonly fabric: string;
  readonly colour: string;
  readonly wears: string;
  readonly pattern: string;
}

export interface Fabric {
  readonly id: string;
  readonly order: number;
  readonly name: string;
}

const FABRICS = new URL("fabrics/", import.meta.url);
const OUTFITS = new URL("outfits/", import.meta.url);
const TOYS = new URL("toys/", import.meta.url);

function outfit(id: string): Outfit {
  const dir = new URL(`${id}/`, OUTFITS);
  const facts = new Facts(new URL("outfit.json", dir));
  const fill = facts.textIfAny("swatch");
  return {
    id,
    order: facts.number("order"),
    name: facts.text("name"),
    words: facts.text("words"),
    cloth: facts.text("cloth"),
    deep: facts.text("deep"),
    trim: facts.textIfAny("trim"),
    swatch: fill === undefined ? undefined : { fill, edge: facts.text("edge") },
    pattern: textIfAny(new URL("pattern.rs", dir)),
  };
}

export function fabrics(): Fabric[] {
  const all = files(FABRICS, ".json").map((id): Fabric => {
    const facts = new Facts(new URL(`${id}.json`, FABRICS));
    return { id, order: facts.number("order"), name: facts.text("name") };
  });
  return all.toSorted((a, b) => a.order - b.order);
}

export function outfits(): Outfit[] {
  return folders(OUTFITS)
    .map(outfit)
    .toSorted((a, b) => a.order - b.order);
}

export function cost(toy: Toy, worn: Outfit): Cost {
  const facts = new Facts(new URL(`${toy.id}/${worn.id}/cost.json`, TOYS));
  const [near, far] = [facts.number("near"), facts.number("far")];
  return { near, far, fibres: facts.number("fibres"), joints: facts.number("joints") };
}

export function fits({ wears }: Pick<Toy, "wears">, outfit: string): boolean {
  return outfit !== BARE || wears === "";
}

export function toys(): Toy[] {
  const all = folders(TOYS).map((id): Toy => {
    const facts = new Facts(new URL(`${id}/toy.json`, TOYS));
    const pattern = textIfAny(new URL(`${id}/pattern.rs`, TOYS));
    if (pattern === undefined) throw new Error(`toys/${id} has no pattern.rs`);
    const wears = facts.textIfAny("wears") ?? "";
    const looks = { trim: facts.text("trim"), fabric: facts.text("fabric"), colour: facts.text("colour") };
    return { id, order: facts.number("order"), name: facts.text("name"), ...looks, wears, pattern };
  });
  return all.toSorted((a, b) => a.order - b.order);
}
