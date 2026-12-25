import assert from "node:assert/strict";
import { existsSync, globSync, readFileSync } from "node:fs";
import { test } from "node:test";
import { FIRST, VIEWS, isView, picture, poster } from "../demos/sewing-table/look.ts";
import { fits, outfits, toys } from "../demos/sewing-table/stock.ts";

const pages = globSync("_site/**/*.html").toSorted();

function served(address: string): boolean {
  const path = `_site${address.replace(/[#?].*$/, "")}`;
  return existsSync(path.endsWith("/") ? `${path}index.html` : path);
}

test("the pages that must be there are built", () => {
  for (const page of ["index.html", "loomwork/index.html", "404.html"]) assert.ok(pages.includes(`_site/${page}`), page);
});

test("everything a page points at on this site is served", () => {
  for (const page of pages) {
    const found = readFileSync(page, "utf8").matchAll(/(?:href|src)="(\/[^"]*)"/g);
    const lost = [...found].flatMap(([, address]) => (address && !served(address) ? [address] : []));
    assert.deepEqual(lost, [], page);
  }
});

test("a page loads nothing from another site", () => {
  for (const page of pages) {
    const text = readFileSync(page, "utf8");
    assert.doesNotMatch(text, /src="(?:https?:)?\/{2}/, page);
    assert.doesNotMatch(text, /<link rel="(?:stylesheet|preload|icon)" href="(?:https?:)?\/{2}/, page);
  }
});

test("every toy has a picture in every outfit and view", () => {
  const worn = outfits();
  for (const toy of toys()) {
    for (const outfit of worn.filter(({ id }) => fits(toy, id))) {
      for (const view of Object.keys(VIEWS).filter(isView)) {
        const address = `/demos/sewing-table/${picture({ toy: toy.id, outfit: outfit.id, view })}`;
        assert.ok(served(address), address);
      }
    }
  }
});

test("the picture shown while the island gets ready is served", () => {
  assert.ok(served(`/demos/sewing-table/${poster(FIRST)}`));
});

test("nobody is shown undressed who should not be", () => {
  const dressed = toys().filter(({ wears }) => wears);
  assert.deepEqual(dressed.map(({ id }) => id), ["person"]);
  for (const { id } of dressed) assert.ok(!served(`/demos/sewing-table/toys/${id}/bare/turn.jpg`), id);
});
