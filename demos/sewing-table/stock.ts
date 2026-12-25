import { Facts, folders, textIfAny } from "../../site/kit/facts.ts";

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
  readonly outfit: string;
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
  readonly pattern: string;
  readonly costs: readonly Cost[];
}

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

export function outfits(): Outfit[] {
  return folders(OUTFITS)
    .map(outfit)
    .toSorted((a, b) => a.order - b.order);
}

function cost(toy: string, worn: string): Cost {
  const facts = new Facts(new URL(`${toy}/${worn}/cost.json`, TOYS));
  const [near, far] = [facts.number("near"), facts.number("far")];
  return { outfit: worn, near, far, fibres: facts.number("fibres"), joints: facts.number("joints") };
}

export function toys(worn: readonly Outfit[]): Toy[] {
  const all = folders(TOYS).map((id): Toy => {
    const facts = new Facts(new URL(`${id}/toy.json`, TOYS));
    const pattern = textIfAny(new URL(`${id}/pattern.rs`, TOYS));
    if (pattern === undefined) throw new Error(`toys/${id} has no pattern.rs`);
    const costs = worn.map((one) => cost(id, one.id));
    return { id, order: facts.number("order"), name: facts.text("name"), trim: facts.text("trim"), pattern, costs };
  });
  return all.toSorted((a, b) => a.order - b.order);
}
