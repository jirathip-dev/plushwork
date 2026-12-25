import assert from "node:assert/strict";
import { test } from "node:test";
import { DYES, FIRST, type Look, type Shelf, changes, dress, isDye, link, linked, picture, swap } from "../stage/cast/look.ts";
import { fabrics, outfits, toys } from "../stage/cast/stock.ts";
import { poster } from "../demos/sewing-table/poster.ts";

const look: Look = { toy: "bear", outfit: "gown", fabric: "", dye: "", view: "turn" };
const shelf: Shelf = {
  toys: ["bear", "person"],
  outfits: ["gown", "farmer", "bare"],
  fabrics: ["tin"],
  wears: (toy) => (toy === "person" ? "farmer" : ""),
};

test("a shared link brings back the whole look", () => {
  for (const change of [{}, { fabric: "tin" }, { dye: "3a6ea5" }, { fabric: "tin", dye: "3a6ea5" }]) {
    const shared = { ...look, ...change };
    assert.deepEqual(linked(link(shared), FIRST, shelf), shared);
  }
});

test("a link without fabric and colour is as short as before", () => {
  assert.equal(link(look), "#bear-gown");
});

test("a link to something the table does not have is ignored", () => {
  for (const hash of ["", "#", "#bear", "#bear-hat", "#fox-gown"]) assert.equal(linked(hash, look, shelf), look, hash);
  assert.deepEqual(linked("#bear-gown-silk-red", look, shelf), look);
});

test("someone who should be dressed always is", () => {
  assert.equal(linked("#person-bare", look, shelf).outfit, "farmer");
  assert.equal(swap({ ...look, outfit: "bare" }, "person", shelf).outfit, "farmer");
  assert.equal(swap({ ...look, outfit: "bare" }, "bear", shelf).outfit, "bare");
});

test("a new character comes in its own fabric and colour", () => {
  assert.deepEqual(swap({ ...look, fabric: "tin", dye: "3a6ea5" }, "person", shelf), { ...look, toy: "person" });
});

test("dressing a toy leaves the close-up, which shows no clothes", () => {
  assert.deepEqual(dress({ ...look, view: "face" }, "coat"), { ...look, outfit: "coat" });
  assert.equal(dress({ ...look, view: "moves" }, "coat").view, "moves");
});

test("each view has its own picture, and only the first look has the island's", () => {
  assert.equal(picture(look), "/stage/cast/toys/bear/gown/turn.jpg");
  assert.equal(picture({ ...look, view: "face" }), "/stage/cast/toys/bear/face.jpg");
  assert.equal(poster(FIRST), "/demos/sewing-table/island.jpg");
  assert.equal(poster({ ...FIRST, dye: "3a6ea5" }), "/stage/cast/toys/knitted/gown/turn.jpg");
});

test("changes are told the way the pattern writes them", () => {
  assert.equal(changes(look), "");
  assert.equal(changes({ ...look, fabric: "tin", dye: "3a6ea5" }), "Your changes to the pattern: fabric: Fabric::TIN, colour: dye(0x3a6ea5)");
});

test("each toy says the fabric and colour its pattern uses", () => {
  const known = fabrics().map(({ id }) => id);
  for (const { id, fabric, colour, pattern, wears } of toys()) {
    assert.ok(known.includes(fabric), `${id}: ${fabric}`);
    assert.ok(pattern.includes(`Fabric::${fabric.toUpperCase()}`) || pattern.includes(`Build::${fabric.toUpperCase()}`), `${id}: ${fabric}`);
    assert.ok(pattern.replaceAll("_", "").includes(`0x00${colour.slice(1)}`), `${id}: ${colour}`);
    assert.ok(wears === "" || outfits().some((one) => one.id === wears), `${id}: ${wears}`);
  }
});

test("the first look and the dyes are ones the table has", () => {
  assert.ok(toys().some(({ id }) => id === FIRST.toy) && outfits().some(({ id }) => id === FIRST.outfit));
  for (const [name, dye] of Object.entries(DYES)) assert.ok(isDye(dye), name);
});
