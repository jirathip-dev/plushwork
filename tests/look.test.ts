import assert from "node:assert/strict";
import { test } from "node:test";
import { type Look, dress, link, linked, picture } from "../demos/sewing-table/look.ts";

const look: Look = { toy: "bear", outfit: "gown", view: "turn" };

test("a shared link brings back the toy and what it wears", () => {
  assert.deepEqual(linked(link(look), ["bear"], ["gown"]), { toy: "bear", outfit: "gown" });
});

test("a link to something the table does not have is ignored", () => {
  for (const hash of ["", "#", "#bear", "#bear-hat", "#fox-gown"]) {
    assert.equal(linked(hash, ["bear"], ["gown"]), undefined, hash);
  }
});

test("dressing a toy leaves the close-up, which shows no clothes", () => {
  assert.deepEqual(dress({ ...look, view: "face" }, "coat"), { toy: "bear", outfit: "coat", view: "turn" });
  assert.equal(dress({ ...look, view: "moves" }, "coat").view, "moves");
});

test("each view has its own picture", () => {
  assert.equal(picture(look), "toys/bear/gown/turn.jpg");
  assert.equal(picture({ ...look, view: "face" }), "toys/bear/face.jpg");
});
