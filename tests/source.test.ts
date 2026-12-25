import assert from "node:assert/strict";
import { globSync, readFileSync } from "node:fs";
import { test } from "node:test";

const files = globSync("{site,demos}/**/*.{ts,json,css}").toSorted();

test("only site/facts knows what the engine's repo and crates are called", () => {
  const named = files.filter((file) => /loom(?!work)/i.test(readFileSync(file, "utf8")));
  assert.deepEqual(named, ["site/facts/projects.ts"]);
});

test("a demo uses its own folder and the site's kit and facts, never another demo", () => {
  const wrong: string[] = [];
  for (const file of files.filter((one) => one.startsWith("demos/") && one.endsWith(".ts"))) {
    const [, id] = file.split("/");
    for (const [, from] of readFileSync(file, "utf8").matchAll(/from "(\.[^"]+)"/g)) {
      const to = new URL(from ?? "", `file:///${file}`).pathname;
      if (![`/demos/${id}/`, "/site/kit/", "/site/facts/"].some((home) => to.startsWith(home))) wrong.push(`${file}: ${to}`);
    }
  }
  assert.deepEqual(wrong, []);
});
