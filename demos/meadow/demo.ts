import type { Demo } from "../../site/kit/entry.ts";
import { type Html, html } from "../../site/kit/html.ts";
import { fabrics, outfits, toys } from "../../stage/cast/stock.ts";
import { type Words, figure } from "../../stage/page/figure.ts";
import { written } from "./shelf.ts";

const HERE: Words = {
  poster: "/demos/meadow/meadow.jpg",
  alt: "A cub in a gown on faded quilted hills, with a green thread leading away over the grass",
  label: "The meadow. Arrow keys walk, Shift runs, Space jumps.",
  start: "Start the live meadow",
  wait: "Laying out the meadow…",
  walks: "at once",
  keys: "Click the ground, or use W A S D, to walk. Shift runs, Space jumps, and dragging looks around.",
  taps: "Tap the ground to walk. Drag any way to look around, even while walking.",
};

function body(): Html {
  const all = toys();
  const ids = (list: readonly { readonly id: string }[]) => list.map(({ id }) => id);
  const wears = (toy: string) => all.find(({ id }) => id === toy)?.wears ?? "";
  const shelf = written({ toys: ids(all), outfits: ids(outfits()), fabrics: ids(fabrics()), wears });
  return html`<div class="wrap intro">
<h1>The meadow</h1>
<p>Its colour has come undone. Follow the loose thread and wind it back.</p>
</div>
<section class="wrap">
<div class="field" id="field" data-toys="${shelf.toys}" data-outfits="${shelf.outfits}" data-fabrics="${shelf.fabrics}" data-wears="${shelf.wears}">
${figure(HERE)}
<p id="hint" role="status"></p>
<button type="button" id="mute" aria-pressed="false" hidden>Sound on</button>
</div>
<p><a id="change" href="/">Change character</a></p>
</section>`;
}

export const demo: Demo = {
  title: "The meadow",
  summary: "Follow a loose thread through a faded quilted meadow and bring its colour back.",
  order: 20,
  front: false,
  body,
};
