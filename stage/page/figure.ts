import { type Html, html } from "../../site/kit/html.ts";

export interface Words {
  readonly poster: string;
  readonly alt: string;
  readonly label: string;
  readonly start: string;
  readonly wait: string;
  readonly walks: "at once" | "when asked";
  readonly keys: string;
  readonly taps: string;
}

const act = (id: string, name: string) => html`<button type="button" data-act="${id}">${name}</button>`;

export function figure({ poster, alt, label, start, wait, walks, keys, taps }: Words): Html {
  const walk = walks === "at once" ? "" : html`<button type="button" id="walk">Walk</button>`;
  return html`<figure class="stage" id="stage">
<img id="shot" src="${poster}" alt="${alt}" width="1500" height="900">
<canvas id="live" aria-hidden="true"></canvas>
<div id="touch" tabindex="-1" role="application" aria-label="${label}" hidden></div>
<p id="note" role="status" data-wait="${wait}"></p>
<div class="moves" id="moves" hidden>${walk}<span class="row" id="acts" hidden>${act("jump", "Jump")}${act("wave", "Wave")}${act("sit", "Sit")}</span></div>
<button type="button" id="begin" hidden>${start}</button>
</figure>
<p id="how" hidden><span class="keys">${keys}</span><span class="taps">${taps}</span></p>
<p id="flat" hidden>These are pictures. To walk around, open this page in a browser with WebGPU, such as a recent Chrome, Edge or Safari.</p>`;
}
