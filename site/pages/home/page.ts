import { engine, plush } from "../../facts/projects.ts";
import type { Page, Placed } from "../../kit/entry.ts";
import { type Html, html } from "../../kit/html.ts";

function more(others: readonly Placed[]): Html | string {
  if (others.length === 0) return "";
  const card = ({ address, demo }: Placed) => html`<a class="panel" href="${address}"><b>${demo.title}</b>${demo.summary}</a>\n`;
  return html`<section class="wrap gap"><h2>More to play with</h2><div class="demos">
${others.map(card)}</div></section>`;
}

export const page: Page = {
  file: "index.html",
  title: `${plush.name}: toys sewn from code`,
  summary: "A short Rust pattern becomes a stuffed toy with fur, seams, clothes and a walk of its own. Pick one and dress it.",
  showsFront: true,
  body: ({ front, others }) => html`<div class="wrap intro">
<h1>Toys sewn from code</h1>
<p>${plush.name} turns a short Rust pattern into a stuffed toy with fur, seams, clothes and a walk of its own. No modelling tool and no model files.</p>
</div>
${front}
${more(others)}
<section class="lit engine">
<img class="wide" src="/site/shell/toys.jpg" alt="Twelve toys together: bears, rabbits, cubs, frogs, birds and hedgehogs in four outfits" width="1500" height="900" loading="lazy">
<div class="wrap cols">
<div><h2>${engine.name} draws them</h2><p class="on"><a href="/loomwork/">About the engine</a></p></div>
<p><b>Tested without a window</b>A game built on ${engine.name} runs its whole world headless. On one platform and build, the same seed and inputs give the same state hash.</p>
<p><b>Light made for cloth</b>Fibre coats, soft shadows, bounced light, ambient occlusion and depth of field, through wgpu.</p>
</div>
</section>`,
};
