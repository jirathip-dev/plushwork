export const VIEWS = { turn: "Turnaround", moves: "In motion", face: "Close-up" } as const;

export type View = keyof typeof VIEWS;

export interface Look {
  readonly toy: string;
  readonly outfit: string;
  readonly fabric: string;
  readonly dye: string;
  readonly view: View;
}

export interface Shelf {
  readonly toys: readonly string[];
  readonly outfits: readonly string[];
  readonly fabrics: readonly string[];
  readonly wears: (toy: string) => string;
}

export const BARE = "bare";
export const FIRST: Look = { toy: "knitted", outfit: "gown", fabric: "", dye: "", view: "turn" };
export const DYES = {
  Cherry: "b8323a",
  Rose: "e59aa5",
  Marigold: "e8b23a",
  Moss: "5f7d3a",
  Lagoon: "2f8f8a",
  Denim: "3a6ea5",
  Plum: "6b4a8c",
  Cream: "f0e4cc",
  Soot: "3b3a40",
} as const;
const OWN = "own";

export function isView(word: string): word is View {
  return word in VIEWS;
}

export function isDye(word: string): boolean {
  return /^[0-9a-f]{6}$/.test(word);
}

function decent(look: Look, { wears }: Pick<Shelf, "wears">): Look {
  return look.outfit === BARE && wears(look.toy) ? { ...look, outfit: wears(look.toy) } : look;
}

export function linked(hash: string, look: Look, shelf: Shelf): Look {
  const [toy = "", outfit = "", fabric = "", dye = ""] = hash.replace("#", "").split("-");
  if (!shelf.toys.includes(toy) || !shelf.outfits.includes(outfit)) return look;
  const kept = { fabric: shelf.fabrics.includes(fabric) ? fabric : "", dye: isDye(dye) ? dye : "" };
  return decent({ ...look, toy, outfit, ...kept }, shelf);
}

export function link({ toy, outfit, fabric, dye }: Look): string {
  const changed = fabric || dye ? `-${fabric || OWN}-${dye || OWN}` : "";
  return `#${toy}-${outfit}${changed}`;
}

export function swap(look: Look, toy: string, shelf: Shelf): Look {
  return decent({ ...look, toy, fabric: "", dye: "" }, shelf);
}

export function dress(look: Look, outfit: string): Look {
  return { ...look, outfit, view: look.view === "face" ? "turn" : look.view };
}

export function picture({ toy, outfit, view }: Pick<Look, "toy" | "outfit" | "view">): string {
  return view === "face" ? `toys/${toy}/face.jpg` : `toys/${toy}/${outfit}/${view}.jpg`;
}

export function poster(look: Look): string {
  return link(look) === link(FIRST) ? "island.jpg" : picture({ ...look, view: "turn" });
}

export function fitted({ toy, outfit, view }: Look, { wears }: Pick<Shelf, "wears">, live: boolean): string {
  return view === "face" && !live ? wears(toy) || BARE : outfit;
}

export function described(view: View, toy: string, wearing: string): string {
  if (view === "face") return `${toy}, close up, with three expressions`;
  const doing = view === "moves" ? "walking, sitting, falling, waving and talking" : "from three sides";
  return `${toy} ${wearing}, ${doing}`;
}

export function changes({ fabric, dye }: Look): string {
  const lines = [fabric && `fabric: Fabric::${fabric.toUpperCase()}`, dye && `colour: dye(0x${dye})`].filter(Boolean);
  return lines.length > 0 ? `Your changes to the pattern: ${lines.join(", ")}` : "";
}
