import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { test } from "node:test";

const files = globSync("{site,stage,demos}/**/*.{ts,json,css}").toSorted();

test("only site/facts knows what the engine's repo and crates are called", () => {
  const named = files.filter((file) => /loom(?!work)/i.test(readFileSync(file, "utf8")));
  assert.deepEqual(named, ["site/facts/projects.ts"]);
});

test("Rust code names the engine once, apart from patterns shown as Plush has them", () => {
  const rust = globSync("{stage,demos}/**/*.{rs,toml}").filter((file) => !file.endsWith("/pattern.rs"));
  const named = rust.filter((file) => /loom/i.test(readFileSync(file, "utf8")));
  assert.deepEqual(named.toSorted(), ["stage/live/src/lib.rs"]);
});

test("a demo uses its own folder, the stage and the site's kit and facts, never another demo", () => {
  const wrong: string[] = [];
  for (const file of files.filter((one) => one.startsWith("demos/") && one.endsWith(".ts"))) {
    const [, id] = file.split("/");
    for (const [, from] of readFileSync(file, "utf8").matchAll(/from "(\.[^"]+)"/g)) {
      const to = new URL(from ?? "", `file:///${file}`).pathname;
      if (![`/demos/${id}/`, "/stage/", "/site/kit/", "/site/facts/"].some((home) => to.startsWith(home))) wrong.push(`${file}: ${to}`);
    }
  }
  assert.deepEqual(wrong, []);
});
