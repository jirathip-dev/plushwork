import { engine, plush } from "../../facts/projects.ts";
import type { Page } from "../../kit/entry.ts";
import { html } from "../../kit/html.ts";

const PARTS = [
  ["core", "Ticks, state hashes, input logs and saves, with pathfinding, steering and production lines a game can call."],
  ["streams", "One seed, and a separate stream of random numbers for each part of a game."],
  ["procgen", "Terrain, soft shapes, fibre textures and skies, made from a seed and a recipe."],
  ["render", "Skinned figures with coats of fibres, shadows, bounced light and depth of field, to a window or an image."],
  ["audio", "A stereo mixer for clips and made sounds, placed in space, with fades."],
  ["ui", "Cards, buttons, badges and text, drawn over the picture."],
  ["app", "The window, the frame loop and input."],
] as const;

const naming = engine.renamed ? "" : html`<p class="note">The engine was called ${engine.formerly} until now. Its repository and crates still carry that name.</p>`;

export const page: Page = {
  file: "loomwork/index.html",
  title: engine.name,
  summary: `${engine.name} is a 3D engine in Rust that runs a whole game without a window and draws cloth, yarn and fur.`,
  showsFront: false,
  body: () => html`<div class="wrap intro">
<h1>${engine.name}</h1>
<p>The 3D engine behind the characters. Written in Rust, it runs a whole game without a window and draws cloth, yarn and fur.</p>
</div>
<img class="wide" src="/site/shell/toys.jpg" alt="Twelve toys sewn by ${plush.name}, standing together in soft light" width="1500" height="900">
<section class="wrap cols points">
<p><b>Runs without a window</b>A game plays its whole world headless, so tests can run it from start to finish.</p>
<p><b>Repeats itself</b>On one platform and build, the same seed and inputs give the same state hash.</p>
<p><b>Knows no game</b>It holds no characters and no rules. A game brings its own, and ${plush.name} is one place to get the characters.</p>
</section>
<section class="wrap gap parts">
<div><h2>Take the parts you need</h2>${naming}</div>
<dl>${PARTS.map(([part, what]) => html`<div><dt>${engine.crate(part)}</dt><dd>${what}</dd></div>\n`)}</dl>
</section>
<section class="wrap gap parts">
<div><h2>Try it</h2><p class="note">There is no release yet. This runs the engine's own tests.</p></div>
<div class="commands"><pre tabindex="0">git clone -b staging ${engine.repo}
cd ${engine.folder}
cargo test --workspace --locked</pre></div>
</section>`,
};
