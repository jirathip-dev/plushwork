import assert from "node:assert/strict";
import { test } from "node:test";
import { hint } from "../demos/meadow/hint.ts";
import { read, written } from "../demos/meadow/shelf.ts";
import { speaker } from "../demos/meadow/sound.ts";
import { linked } from "../stage/cast/look.ts";

const shelf = read(written({ toys: ["bear", "person"], outfits: ["bare", "farmer"], fabrics: ["tin"], wears: (toy) => (toy === "person" ? "farmer" : "") }));
const first = { toy: "bear", outfit: "farmer", fabric: "", dye: "", view: "turn" } as const;

test("a character arrives in the meadow as it was dressed, and never undressed when it should not be", () => {
  assert.deepEqual(linked("#bear-bare-tin-3a6ea5", first, shelf), { ...first, outfit: "bare", fabric: "tin", dye: "3a6ea5" });
  assert.equal(linked("#person-bare", first, shelf).outfit, "farmer");
  assert.equal(linked("#fox-gown", first, shelf), first);
});

test("the hint points at a spool that is out of view", () => {
  assert.match(hint([0, 0, 0.1, 0.5]), /glowing spool/);
  assert.match(hint([0, 0, 0.3, 0.5]), /glowing spool/);
  assert.match(hint([0, 0, 0.3, 0.2]), /→$/);
  assert.match(hint([0.4, 0, -1.2]), /^←/);
  assert.match(hint([0.4, 0, 1.2]), /→$/);
  assert.notEqual(hint([1, 0, 2]), hint([1, 3, 2]));
});

test("sound waits for a touch, is made once and stays off when muted", () => {
  const heard: string[] = [];
  const log = (what: string) => () => void heard.push(what);
  const part = {
    sound(number: number) {
      heard.push(`make ${number}`);
      return [number];
    },
  };
  const output = { rate: 8000, ready: () => true, wake: log("wake"), loud: (level: number) => void heard.push(`loud ${level}`) };
  const one = speaker(part, () => ({ ...output, keep: ([number]) => log(`play ${number}`) }));
  one.play([1]);
  assert.deepEqual(heard, []);
  one.wake();
  one.play([1, 1, 2]);
  one.mute(true);
  one.play([3]);
  assert.deepEqual(heard, ["loud 0.8", "make 1", "play 1", "play 1", "make 2", "play 2", "loud 0"]);
});
