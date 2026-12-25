import { cpSync, existsSync, mkdirSync, rmSync, statSync, writeFileSync } from "node:fs";
import { type Sheet, frame } from "../shell/frame.ts";
import { folders } from "../kit/facts.ts";
import { ROOT, brings, demos, pages, sorted } from "./collect.ts";

const OUT = new URL("_site/", ROOT);
const SERVED = /\.(css|jpg|webp|png|svg|wasm)$/;

function write(file: string, sheet: Omit<Sheet, "styles" | "scripts">, folders: readonly string[]): void {
  const all = ["site/shell/", ...folders].map(brings);
  const styles = all.flatMap((one) => one.styles);
  const scripts = all.flatMap((one) => one.scripts);
  const at = new URL(file, OUT);
  mkdirSync(new URL("./", at), { recursive: true });
  writeFileSync(at, frame({ ...sheet, styles, scripts }));
}

rmSync(OUT, { recursive: true, force: true });
cpSync(new URL("site/public/", ROOT), OUT, { recursive: true });
for (const dir of ["site/shell/", "site/pages/", "stage/", "demos/"]) {
  const filter = (from: string) => (statSync(from).isDirectory() ? !from.endsWith("/live") : SERVED.test(from));
  cpSync(new URL(dir, ROOT), new URL(dir, OUT), { recursive: true, filter });
}

const LIVE = new URL("target/live/", ROOT);
if (existsSync(LIVE)) {
  for (const id of folders(LIVE)) cpSync(new URL(`${id}/`, LIVE), new URL(`demos/${id}/live/`, OUT), { recursive: true });
}

const { front, others } = sorted(await demos());
const shelf = { front: front.entry.body(), others };

for (const { folder, entry } of await pages()) {
  const { title, summary, file } = entry;
  const look = folder.split("/").at(-2) ?? "";
  const address = `/${file.replace(/index\.html$/, "")}`;
  const shown = entry.showsFront ? [front.folder, folder] : [folder];
  write(file, { title, summary, address, look, body: entry.body(shelf) }, shown);
}

for (const { address, demo } of others) {
  const folder = address.slice(1);
  write(`${folder}index.html`, { title: demo.title, summary: demo.summary, address, look: "demo", body: demo.body() }, [folder]);
}
