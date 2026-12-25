import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath, pathToFileURL } from "node:url";
import { fits, outfits, toys } from "./stock.ts";

const HERE = new URL("./", import.meta.url);
const [checkout, drawn, log] = process.argv.slice(2);
if (!checkout || !drawn || !log) throw new Error("npm run refresh -- <plush checkout> <folder of pictures> <what the example printed>");

const sources = pathToFileURL(`${checkout}/crates/plush-sewn/tests/sewn/`);
const said = readFileSync(log, "utf8");
const worn = outfits();

function sips(...args: string[]): void {
  execFileSync("sips", args, { stdio: "ignore" });
}

function redraw(name: string, to: string): void {
  const from = `${drawn}/${name}.bmp`;
  if (existsSync(from)) sips("-s", "format", "jpeg", "-s", "formatOptions", "85", from, "--out", fileURLToPath(new URL(to, HERE)));
}

function printed(line: string, word: string): number | undefined {
  const at = said.split("\n").find((one) => one.startsWith(`${line} `) && one.includes(` ${word}=`));
  const found = at?.split(` ${word}=`)[1];
  return found === undefined ? undefined : Number.parseInt(found, 10);
}

function recount(name: string, to: string): void {
  const near = printed(`${name} near=true`, "tris");
  const fibres = printed(`${name} near=true`, "fibres");
  const far = printed(`${name} near=false`, "tris");
  const joints = printed(name, "joints");
  if ([near, fibres, far, joints].includes(undefined)) return;
  writeFileSync(new URL(to, HERE), `${JSON.stringify({ near, fibres, far, joints }, null, 2)}\n`);
}

for (const { id, pattern } of worn) {
  if (pattern !== undefined) copyFileSync(new URL(`outfits/${id}.rs`, sources), new URL(`outfits/${id}/pattern.rs`, HERE));
}

for (const toy of toys()) {
  const { id, wears } = toy;
  copyFileSync(new URL(`toys/${id}.rs`, sources), new URL(`toys/${id}/pattern.rs`, HERE));
  redraw(wears ? `${id}-${wears}-face` : `${id}-face`, `toys/${id}/face.jpg`);
  const face = fileURLToPath(new URL(`toys/${id}/face.jpg`, HERE));
  const thumb = fileURLToPath(new URL(`toys/${id}/thumb.jpg`, HERE));
  sips("-c", "484", "484", "--cropOffset", "183", "20", face, "--out", thumb);
  sips("-Z", "96", thumb);
  for (const outfit of worn.filter((one) => fits(toy, one.id))) {
    const at = `toys/${id}/${outfit.id}`;
    mkdirSync(new URL(at, HERE), { recursive: true });
    redraw(`${id}-${outfit.id}`, `${at}/turn.jpg`);
    redraw(`${id}-${outfit.id}-moves`, `${at}/moves.jpg`);
    recount(outfit.id === "bare" ? id : `${id}-${outfit.id}`, `${at}/cost.json`);
  }
}
