import { plush } from "../../site/facts/projects.ts";
import type { Demo } from "../../site/kit/entry.ts";
import { type Html, html } from "../../site/kit/html.ts";
import { type Look, VIEWS, described, picture } from "./look.ts";
import { type Cost, type Outfit, type Toy, outfits, toys } from "./stock.ts";

const HOME = "/demos/sewing-table/";
const FIRST: Look = { toy: "knitted", outfit: "gown", view: "turn" };

const hidden = (is: boolean) => (is ? html` hidden` : "");
const count = (n: number) => n.toLocaleString("en-US");

function pick(kind: string, id: string, on: boolean, inner: Html | string, data: Html | string = ""): Html {
  return html`<button type="button" data-pick="${kind}" value="${id}" aria-pressed="${String(on)}"${data}>${inner}</button>`;
}

function row(name: string, buttons: readonly Html[]): Html {
  const id = `pick-${name.toLowerCase()}`;
  return html`<span id="${id}">${name}</span><div class="row" role="group" aria-labelledby="${id}">${buttons}</div>\n`;
}

function toyButton(toy: Toy): Html {
  const face = html`<img class="face" src="${HOME}toys/${toy.id}/thumb.jpg" alt="" width="40" height="40">${toy.name}`;
  return pick("toy", toy.id, toy.id === FIRST.toy, face, html` data-name="${toy.name}" data-trim="${toy.trim}"`);
}

function outfitButton(outfit: Outfit): Html {
  const { swatch, trim } = outfit;
  const dye = swatch
    ? html`<span class="dye" style="background:${swatch.fill};border-color:${swatch.edge}"></span>`
    : html`<span class="dye none"></span>`;
  const colours = html` data-words="${outfit.words}" data-cloth="${outfit.cloth}" data-deep="${outfit.deep}" data-trim="${trim ?? ""}"`;
  return pick("outfit", outfit.id, outfit.id === FIRST.outfit, html`${dye}${outfit.name}`, colours);
}

function costs(toy: Toy, cost: Cost): Html {
  const on = toy.id === FIRST.toy && cost.outfit === FIRST.outfit;
  const line = (n: number, what: string) => html`<div><dt>${what}</dt><dd>${count(n)}</dd></div>`;
  const all = [line(cost.near, "triangles close up"), line(cost.far, "far away"), line(cost.fibres, "fibres"), line(cost.joints, "joints")];
  return html`<dl class="costs" data-cost="${toy.id}-${cost.outfit}"${hidden(!on)}>${all}</dl>\n`;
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

function body(): Html {
  const worn = outfits();
  const all = toys(worn);
  const toy = all.find(({ id }) => id === FIRST.toy);
  const outfit = worn.find(({ id }) => id === FIRST.outfit);
  if (!toy || !outfit) throw new Error("the first look names a toy or outfit the table does not have");
  const views = Object.entries(VIEWS).map(([id, name]) => pick("view", id, id === FIRST.view, name));
  return html`<section class="wrap" id="table" data-home="${HOME}">
<figure class="stage"><img id="shot" src="${HOME}${picture(FIRST)}" alt="${described(FIRST.view, toy.name, outfit.words)}" width="1500" height="900"></figure>
${all.flatMap((one) => one.costs.map((cost) => costs(one, cost)))}<div class="bar">
${row("Toy", all.map(toyButton))}${row("Outfit", worn.map(outfitButton))}${row("View", views)}</div>
</section>
<section class="wrap split gap">
<div>
<h2>This is the whole pattern</h2>
<p>Body sizes, fabrics and dyes go in as plain values. ${plush.name} cuts the skin, lays the yarn, stitches the face and fits the clothes. The same outfit is cut again for each body.</p>
<div class="panel commands">${commands(FIRST.toy)}<button type="button" id="copy">Copy commands</button></div>
</div>
<div class="panel">
<div class="row tabs" role="group" aria-label="Pattern">${pick("tab", "toy", true, `toys/${FIRST.toy}.rs`)}${pick("tab", "outfit", false, `outfits/${FIRST.outfit}.rs`)}</div>
${all.map(({ id, pattern: text }) => pattern("toy", id, text, id === FIRST.toy))}${worn.map(({ id, pattern: text }) => pattern("outfit", id, text ?? "Outfit::default()", false))}</div>
</section>`;
}

export const demo: Demo = {
  title: "The sewing table",
  summary: "Pick a toy and dress it. The page takes on the outfit's colours and shows the pattern behind it.",
  order: 10,
  front: true,
  body,
};
