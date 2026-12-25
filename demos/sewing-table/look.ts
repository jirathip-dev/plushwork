export const VIEWS = { turn: "Turnaround", moves: "In motion", face: "Close-up" } as const;

export type View = keyof typeof VIEWS;

export interface Look {
  readonly toy: string;
  readonly outfit: string;
  readonly view: View;
}

export function isView(word: string): word is View {
  return word in VIEWS;
}

export function linked(hash: string, toys: readonly string[], outfits: readonly string[]): Pick<Look, "toy" | "outfit"> | undefined {
  const [toy, outfit] = hash.replace("#", "").split("-");
  if (toy === undefined || outfit === undefined) return undefined;
  return toys.includes(toy) && outfits.includes(outfit) ? { toy, outfit } : undefined;
}

export function link(look: Look): string {
  return `#${look.toy}-${look.outfit}`;
}

export function dress(look: Look, outfit: string): Look {
  return { ...look, outfit, view: look.view === "face" ? "turn" : look.view };
}

export function picture({ toy, outfit, view }: Look): string {
  return view === "face" ? `toys/${toy}/face.jpg` : `toys/${toy}/${outfit}/${view}.jpg`;
}

export function described(view: View, toy: string, wearing: string): string {
  if (view === "face") return `${toy}, close up, with three expressions`;
  const doing = view === "moves" ? "walking, sitting, falling, waving and talking" : "from three sides";
  return `${toy} ${wearing}, ${doing}`;
}
