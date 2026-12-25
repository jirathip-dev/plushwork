import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync } from "node:fs";
import { homedir } from "node:os";
import { fileURLToPath } from "node:url";
import { folders } from "../kit/facts.ts";
import { ROOT } from "./collect.ts";

const TARGET = "wasm32-unknown-unknown";
const FEATURES = [
  "bulk-memory",
  "bulk-memory-opt",
  "nontrapping-float-to-int",
  "sign-ext",
  "mutable-globals",
  "reference-types",
  "multivalue",
  "simd",
];

const root = fileURLToPath(ROOT);
const jobs = process.env["LIVE_JOBS"];
const renamed = { [`${homedir()}/.cargo`]: "cargo", [`${homedir()}/.rustup`]: "rustup", [root]: "" };
const flags = Object.entries(renamed).map(([from, to]) => `--remap-path-prefix=${from}=${to}`);
const env = { ...process.env, RUSTFLAGS: flags.join(" ") };

function run(program: string, ...args: string[]): void {
  execFileSync(program, args, { cwd: root, env, stdio: "inherit" });
}

const live = folders(new URL("demos/", ROOT)).filter((id) => existsSync(new URL(`demos/${id}/live/Cargo.toml`, ROOT)));
rmSync(new URL("target/live/", ROOT), { recursive: true, force: true });
for (const id of live) {
  const out = `${root}target/live/${id}`;
  mkdirSync(out, { recursive: true });
  run("cargo", "build", "--locked", "--release", "--target", TARGET, "-p", id, ...(jobs ? ["-j", jobs] : []));
  const built = `target/${TARGET}/release/${id.replaceAll("-", "_")}.wasm`;
  run("wasm-bindgen", "--target", "web", "--no-typescript", "--out-name", "live", "--out-dir", out, built);
  const wasm = `${out}/live_bg.wasm`;
  run("wasm-opt", "-O3", ...FEATURES.map((one) => `--enable-${one}`), wasm, "-o", `${out}/small.wasm`);
  renameSync(`${out}/small.wasm`, wasm);
  if (readFileSync(wasm).includes(homedir())) throw new Error(`${id}: the built file names a folder on this machine`);
}
