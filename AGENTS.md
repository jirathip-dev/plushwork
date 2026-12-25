# Working here

A static site. `site/build/main.ts` gathers the folders below, writes the pages into `_site`, and `tsc` turns each
`client.ts` into plain JavaScript. No framework and no bundler. A demo that draws live also has a Rust crate, which
`npm run live` builds for the browser. PRs go to `staging`.

## Where things go

**Adding something only adds files.** If a new entry makes you edit a shared list, fix the list.

| To add | Add | Example |
| --- | --- | --- |
| A demo | a folder in `demos` whose `demo.ts` exports `demo`. It gets its own address and a card on the first page | `sewing-table` |
| A page | a folder in `site/pages` whose `page.ts` exports `page` | `loomwork` |
| A look or code for either | `style.css` or `client.ts` in the same folder. The build finds them | `sewing-table` |
| A character | a folder in `stage/cast/toys` with a `toy.json`, then `npm run refresh` for the rest | `knitted` |
| A fabric | a file in `stage/cast/fabrics` named like the constant of `Fabric` in Plush | `velvet.json` |
| An outfit | a folder in `stage/cast/outfits` with an `outfit.json`, and one of the same name inside each toy | `gown` |
| A live part for a demo | a crate in its `live` folder, named like the demo. The page finds it at `live/live.js` | `sewing-table` |
| A file served as it is | `site/public/` | `icon.svg` |

| Layer | Holds | May use |
| --- | --- | --- |
| `site/kit` | markup, entry types, reading facts | nothing |
| `site/facts` | names and addresses of the projects | nothing |
| `site/shell` | the document around a page, shared style | kit, facts |
| `stage` | what live demos share: the characters (`cast`), the page's controls (`page`), and the Rust that sews, walks and films them (`live`) | kit, facts |
| `site/pages` | the pages | kit, facts |
| `demos` | the demos, each on its own | stage, kit, facts |
| `site/build` | gathers entries and writes files | kit, shell |

What the fields of an entry mean (`site/kit/entry.ts`):

- `order` puts entries in line, lowest first. Leave gaps, so another fits between.
- `front` marks the one demo the first page opens with. The build stops if there is not exactly one.
- `showsFront` marks a page that shows that demo, and so needs its look and code.
- `file` is what a page is written to, such as `index.html`.

In a `toy.json`, `fabric` and `colour` are the ones its pattern uses, and `wears` names the outfit a character always has at
least. The page then never offers or shows it undressed.

A fact missing from a JSON file stops the build and names the file.

## The engine's name

Its public name is Loomwork. Its repo and crates are still called Loom. When they are renamed:

1. Change `code` in `site/facts/projects.ts`. Links, crate names and commands follow, and the note about the old name goes.
2. Run `npm run refresh` with a Plush checkout that uses the new crate names, since the patterns shown import them.
3. Change the `package` names and addresses in the root `Cargo.toml`, the address in `deny.toml` and the first
   line of `stage/live/src/lib.rs`. All other Rust code here uses names of our own, such as `engine-render`.

## The live island

`stage/live` sews the same `pattern.rs` files the page shows, so page and island cannot differ. Its `build.rs` lists the
folders. A demo's own crate holds its land, which is an `impl Land`, and what happens there. The page calls the functions in
`talk.rs` and the demo's `start`, and `stage/page/live.ts` is the only TypeScript that knows them.

- `npm run live` needs the `wasm-bindgen` command at the version `Cargo.toml` pins, and `wasm-opt`. Set `LIVE_JOBS` to build
  with fewer cores. Without it the site still builds, and the page keeps its pictures.
- Plush and this repo must use the same revision of the engine, so move both pins together.
- The page keeps its pictures if the browser has no WebGPU or the island stops, and asks first if a visitor wants less
  motion or data.
- `island.jpg` and `meadow.jpg` are shown while their land gets ready. After a change to how one looks, take it again from the
  running page at 1500 by 900.
- One step of sewing can stop the picture for half a second on a slow phone. Sew what a demo needs while its picture shows,
  as the meadow does with its plushies.
- The meadow's sounds are made in its crate (`sound.rs`) as samples, and its `sound.ts` plays them after the first touch.

## The sewing table's pictures

They are drawn by Plush's own example. In a Plush checkout, run
`SEWN_OUT=<folder> cargo run -p plush-sewn --example pictures > <log>`, then here
`npm run refresh -- <checkout> <folder> <log>`. It copies the patterns, pictures and counts. It needs macOS for `sips`,
and leaves alone any picture the folder lacks. The picture of all the toys, `site/shell/toys.jpg`, is the example's
`group-near` and is copied by hand.

## Testing

- `npm test` checks the links, the pictures and the logic of the built site.
- `cargo test` checks how the characters walk, swim, fall and sit, and that each pattern can be sewn in each fabric.
- For a change to a `client.ts`, a live part or a look, also click through it in a browser at phone and desktop width.
- `./.gatekeeper/run check` before a PR.
