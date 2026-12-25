const github = "https://github.com/jirathip-dev";

export const site = { name: "Plushwork", address: "https://plushwork.pages.dev" };

export const plush = { name: "Plush", repo: `${github}/plush` };

const name = "Loomwork";
const code = "loom";

export const engine = {
  name,
  repo: `${github}/${code}`,
  folder: code,
  crate: (part: string) => `${code}-${part}`,
  renamed: [name.toLowerCase()].includes(code),
  formerly: "Loom",
};
