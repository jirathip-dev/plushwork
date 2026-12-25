# Plushwork

The website of [Plush](https://github.com/jirathip-dev/plush), which sews characters from short Rust patterns, and of
Loomwork, the 3D engine that draws them ([still called Loom](https://github.com/jirathip-dev/loom) in its code). It is also
the home of their demos.

Everything here is experimental. The sewing table sews each character live and lets it walk round a small island. That
needs a browser with WebGPU. Others see pictures drawn ahead of time.

## Run it

Needs Node 24. The live island also needs Rust, `wasm-bindgen` 0.2.130 and `wasm-opt`. Without `npm run live` the site
still builds and shows its pictures.

```sh
npm ci
npm run live
npm run dev
```

`npm test` builds the site into `_site` and tests it. `./.gatekeeper/run check` runs every check.

## Layout

- `demos/`: one folder for each demo
- `site/pages/`: the pages around them
- `site/shell/`: what every page shares
- `site/facts/`: names and addresses of the projects

[AGENTS.md](AGENTS.md) explains how to add to each.

## Licence

[MIT](LICENSE). The fonts in `site/public/fonts/` are under the SIL Open Font License, kept beside each one.
