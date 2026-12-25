# Working here

A static site. `site/build/main.ts` gathers the folders below, writes the pages into `_site`, and `tsc` turns each
`client.ts` into plain JavaScript. No framework and no bundler. PRs go to `staging`.

## Where things go

**Adding something only adds files.** If a new entry makes you edit a shared list, fix the list.

| To add | Add | Example |
| --- | --- | --- |
| A demo | a folder in `demos` whose `demo.ts` exports `demo`. It gets its own address and a card on the first page | `sewing-table` |
| A page | a folder in `site/pages` whose `page.ts` exports `page` | `loomwork` |
| A look or code for either | `style.css` or `client.ts` in the same folder. The build finds them | `sewing-table` |
| A toy on the sewing table | a folder in `demos/sewing-table/toys` with a `toy.json`, then `npm run refresh` for the rest | `knitted` |
| An outfit | a folder in `demos/sewing-table/outfits` with an `outfit.json`, and one of the same name inside each toy | `gown` |
| A file served as it is | `site/public/` | `icon.svg` |

| Layer | Holds | May use |
| --- | --- | --- |
| `site/kit` | markup, entry types, reading facts | nothing |
| `site/facts` | names and addresses of the projects | nothing |
| `site/shell` | the document around a page, shared style | kit, facts |
| `site/pages`, `demos` | the entries | kit, facts |
| `site/build` | gathers entries and writes files | kit, shell |

What the fields of an entry mean (`site/kit/entry.ts`):

- `order` puts entries in line, lowest first. Leave gaps, so another fits between.
- `front` marks the one demo the first page opens with. The build stops if there is not exactly one.
- `showsFront` marks a page that shows that demo, and so needs its look and code.
- `file` is what a page is written to, such as `index.html`.

A fact missing from a JSON file stops the build and names the file.

## The engine's name

Its public name is Loomwork. Its repo and crates are still called Loom. When they are renamed:

1. Change `code` in `site/facts/projects.ts`. Links, crate names and commands follow, and the note about the old name goes.
2. Run `npm run refresh` with a Plush checkout that uses the new crate names, since the patterns shown import them.
3. When Rust code arrives here, name the engine's crates once, in the root manifest, under names of our own such as
   `engine-render = { package = "…" }`. Then only that file changes.

## The sewing table's pictures

They are drawn by Plush's own example. In a Plush checkout, run
`SEWN_OUT=<folder> cargo run -p plush-sewn --example pictures > <log>`, then here
`npm run refresh -- <checkout> <folder> <log>`. It copies the patterns, pictures and counts. It needs macOS for `sips`,
and leaves alone any picture the folder lacks. The picture of all the toys, `site/shell/toys.jpg`, is the example's
`group-near` and is copied by hand.

## Testing

- `npm test` checks the links, the pictures and the logic of the built site.
- For a change to a `client.ts` or a look, also click through it in a browser at phone and desktop width.
- `./.gatekeeper/run check` before a PR.
