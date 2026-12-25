# Engineering rules

[AGENTS.md](../AGENTS.md) says what goes where and how to test it.

- This repo is public. Name only public projects, and depend only on public repos at public addresses (enforced by: core/hygiene).
- Adding a demo, page, toy, fabric or outfit only adds files. An entry describes itself, and nothing else matches on its name. (enforced by: none)
- A demo uses its own folder, `site/kit` and `site/facts`, never another demo (enforced by: local/site).
- What the engine's repo and crates are called is written only in `site/facts/projects.ts`, the root manifests and patterns copied from Plush (enforced by: local/site).
- A page loads nothing from another site and has no server behind it (enforced by: local/site, core/arch).
- Numbers, patterns and pictures on a page come from a real run of the project they show. (enforced by: none)
- Files stay under 400 lines (enforced by: core/arch).
- Keep TypeScript free of comments except `// TODO(#N)`. Let names explain, and put the rest in AGENTS.md (enforced by: core/arch).
