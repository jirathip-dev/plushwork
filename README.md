# Plushwork

The website of [Plush](https://github.com/jirathip-dev/plush), which sews stuffed toys from short Rust patterns, and of
Loomwork, the 3D engine that draws them ([still called Loom](https://github.com/jirathip-dev/loom) in its code). It is also
the home of their demos.

Everything here is experimental. The sewing table shows pictures drawn ahead of time. Sewing a toy live in the browser
comes next.

## Run it

Needs Node 24.

```sh
npm ci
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
