import assert from "node:assert/strict";
import { test } from "node:test";
import { isWay, news, sharpness, way } from "../demos/sewing-table/island.ts";

test("keys held together add up, and opposite ones cancel", () => {
  assert.deepEqual(way(new Set(["KeyW", "ArrowRight"])), [1, 1]);
  assert.deepEqual(way(new Set(["KeyA", "KeyD"])), [0, 0]);
  assert.deepEqual(way(new Set(["KeyW", "ArrowUp"])), [0, 1]);
  assert.deepEqual([isWay("KeyS"), isWay("Tab")], [true, false]);
});

test("a big or slow screen gets a smaller drawing and a phone gets a whole one", () => {
  assert.equal(sharpness(390, 488, 3, 0), 1);
  const big = sharpness(1180, 708, 2, 0);
  assert.ok(big < 1 && 1180 * 708 * 4 * big * big <= 2_600_001, String(big));
  assert.equal(sharpness(390, 488, 3, 3), 0.5);
});

test("the island counts as shown once it has drawn a few pictures", () => {
  const told = (...all: number[]) => news({ told: () => all });
  assert.deepEqual(told(1, 0, 0), { busy: true, shown: false, plain: 0, afloat: false, cost: [] });
  assert.deepEqual(told(0, 9, 1, 1, 4, 3, 2, 1), { busy: false, shown: true, plain: 1, afloat: true, cost: [4, 3, 2, 1] });
});
