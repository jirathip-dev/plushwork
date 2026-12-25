import { plush } from "../../site/facts/projects.ts";
import type { Demo } from "../../site/kit/entry.ts";
import { type Html, html } from "../../site/kit/html.ts";
import { DYES, FIRST, VIEWS, described, poster } from "./look.ts";
import { type Fabric, type Outfit, type Toy, cost, fabrics, fits, outfits, toys } from "./stock.ts";

const HOME = "/demos/sewing-table/";

const hidden = (is: boolean) => (is ? html` hidden` : "");
const count = (n: number) => n.toLocaleString("en-US");

function pick(kind: string, id: string, on: boolean, inner: Html | string, data: Html | string = ""): Html {
  return html`<button type="button" data-pick="${kind}" value="${id}" aria-pressed="${String(on)}"${data}>${inner}</button>`;
}

function row(name: string, buttons: readonly Html[], only: "live" | "pictures" | "" = ""): Html {
  const id = `pick-${name.toLowerCase()}`;
  const when = only && html` data-only="${only}"`;
  return html`<span id="${id}"${when}>${name}</span><div class="row" role="group" aria-labelledby="${id}"${when}>${buttons}</div>\n`;
}

function toyButton(toy: Toy): Html {
  const { id, name, trim, wears, fabric, colour } = toy;
  const face = html`<img class="face" src="${HOME}toys/${id}/thumb.jpg" alt="" width="40" height="40">${name}`;
  const facts = html` data-name="${name}" data-trim="${trim}" data-wears="${wears}" data-fabric="${fabric}" data-colour="${colour}"`;
  return pick("toy", id, id === FIRST.toy, face, facts);
}

function outfitButton(outfit: Outfit): Html {
  const { swatch, trim } = outfit;
  const dye = swatch
    ? html`<span class="dye" style="background:${swatch.fill};border-color:${swatch.edge}"></span>`
    : html`<span class="dye none"></span>`;
  const colours = html` data-words="${outfit.words}" data-cloth="${outfit.cloth}" data-deep="${outfit.deep}" data-trim="${trim ?? ""}"`;
  return pick("outfit", outfit.id, outfit.id === FIRST.outfit, html`${dye}${outfit.name}`, colours);
}

function colours(toy: Toy): Html[] {
  const swatch = (id: string, name: string, fill: string) =>
    pick("dye", id, id === "", html`<span class="spot" style="background:${fill}"></span>`, html` class="swatch" aria-label="${name}" title="${name}"`);
  const own = swatch("", "As designed", toy.colour);
  const mix = html`<label class="mix"><input type="color" id="mix" value="${toy.colour}">Any colour</label>`;
  return [own, ...Object.entries(DYES).map(([name, dye]) => swatch(dye, name, `#${dye}`)), mix];
}

function costs(toy: Toy, outfit: Outfit): Html {
  const { near, far, fibres, joints } = cost(toy, outfit);
  const on = toy.id === FIRST.toy && outfit.id === FIRST.outfit;
  const line = (n: number, what: string) => html`<div><dt>${what}</dt><dd>${count(n)}</dd></div>`;
  const all = [line(near, "triangles close up"), line(far, "far away"), line(fibres, "fibres"), line(joints, "joints")];
  return html`<dl class="costs" data-cost="${toy.id}-${outfit.id}"${hidden(!on)}>${all}</dl>\n`;
}

function pattern(kind: string, id: string, text: string, on: boolean): Html {
  return html`<pre tabindex="0" data-pattern="${kind}-${id}"${hidden(!on)}>${text}</pre>\n`;
}

function commands(toy: string): Html {
  return html`<pre id="commands">git clone -b staging ${plush.repo}
cd ${plush.repo.split("/").at(-1) ?? ""} && mkdir -p out
SEWN_OUT=out cargo run -p plush-sewn \\
  --example pictures -- <span id="asked">${toy}</span></pre>`;
}

function stage(alt: string): Html {
  const act = (id: string, name: string) => html`<button type="button" data-act="${id}">${name}</button>`;
  return html`<figure class="stage" id="stage">
<img id="shot" src="${HOME}${poster(FIRST)}" alt="${alt}" width="1500" height="900">
<canvas id="live" aria-hidden="true"></canvas>
<div id="touch" tabindex="-1" role="application" aria-label="The island. Arrow keys walk, Shift runs, Space jumps, Escape goes back." hidden></div>
<p id="note" role="status"></p>
<div class="moves" id="moves" hidden><button type="button" id="walk">Walk</button><span class="row" id="acts" hidden>${act("jump", "Jump")}${act("wave", "Wave")}${act("sit", "Sit")}</span></div>
<button type="button" id="begin" hidden>Start the live island</button>
</figure>
<p id="how" hidden><span class="keys">Click the ground or the sea, or use W A S D, to walk and swim. Shift runs, Space jumps, and dragging looks around.</span><span class="taps">Tap the ground to walk or the sea to swim. Drag any way to look around, even while walking.</span></p>
<p id="flat" hidden>These are pictures. To walk around, open this page in a browser with WebGPU, such as a recent Chrome, Edge or Safari.</p>`;
}

const fabricButton = (first: Toy) => (fabric: Fabric) => pick("fabric", fabric.id, fabric.id === first.fabric, fabric.name);

function body(): Html {
  const worn = outfits();
  const all = toys();
  const toy = all.find(({ id }) => id === FIRST.toy);
  const outfit = worn.find(({ id }) => id === FIRST.outfit);
  if (!toy || !outfit) throw new Error("the first look names a toy or outfit the table does not have");
  const views = Object.entries(VIEWS).map(([id, name]) => pick("view", id, id === FIRST.view, name));
  const fitted = all.flatMap((one) => worn.filter(({ id }) => fits(one, id)).map((other) => costs(one, other)));
  return html`<section class="wrap" id="table" data-home="${HOME}" data-mode="pictures">
${stage(described(FIRST.view, toy.name, outfit.words))}
${fitted}<div class="bar">
${row("Character", all.map(toyButton))}${row("Outfit", worn.map(outfitButton))}${row("Fabric", fabrics().map(fabricButton(toy)), "live")}${row("Colour", colours(toy), "live")}${row("View", views, "pictures")}</div>
</section>
<section class="wrap split gap">
<div>
<h2>This is the whole pattern</h2>
<p>Body sizes, fabrics and dyes go in as plain values. ${plush.name} cuts the skin, lays the yarn, stitches the face and fits the clothes. The same outfit is cut again for each body.</p>
<div class="panel commands">${commands(FIRST.toy)}<button type="button" id="copy">Copy commands</button></div>
</div>
<div class="panel">
<div class="row tabs" role="group" aria-label="Pattern">${pick("tab", "toy", true, `toys/${FIRST.toy}.rs`)}${pick("tab", "outfit", false, `outfits/${FIRST.outfit}.rs`)}</div>
<p id="changes" hidden></p>
${all.map(({ id, pattern: text }) => pattern("toy", id, text, id === FIRST.toy))}${worn.map(({ id, pattern: text }) => pattern("outfit", id, text ?? "Outfit::default()", false))}</div>
</section>`;
}

export const demo: Demo = {
  title: "The sewing table",
  summary: "Pick a character, its fabric, its colour and its outfit, then walk it round a small island.",
  order: 10,
  front: true,
  body,
};
