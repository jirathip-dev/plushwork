import type { Shelf } from "../../stage/cast/look.ts";

const GAP = " ";
const IS = ":";

export type Written = Readonly<Record<"toys" | "outfits" | "fabrics" | "wears", string>>;

export function written({ toys, outfits, fabrics, wears }: Shelf): Written {
  const dressed = toys.filter((toy) => wears(toy)).map((toy) => toy + IS + wears(toy));
  return { toys: toys.join(GAP), outfits: outfits.join(GAP), fabrics: fabrics.join(GAP), wears: dressed.join(GAP) };
}

export function read(facts: Readonly<Record<string, string | undefined>>): Shelf {
  const list = (name: string) => (facts[name] ?? "").split(GAP).filter(Boolean);
  const wears = new Map(list("wears").map((pair): [string, string] => [pair.split(IS)[0] ?? "", pair.split(IS)[1] ?? ""]));
  return { toys: list("toys"), outfits: list("outfits"), fabrics: list("fabrics"), wears: (toy) => wears.get(toy) ?? "" };
}
