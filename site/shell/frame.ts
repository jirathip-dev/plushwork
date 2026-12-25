import { engine, plush, site } from "../facts/projects.ts";
import { type Html, html } from "../kit/html.ts";

export interface Sheet {
  readonly title: string;
  readonly summary: string;
  readonly address: string;
  readonly look: string;
  readonly styles: readonly string[];
  readonly scripts: readonly string[];
  readonly body: Html;
}

export function frame(sheet: Sheet): string {
  const title = sheet.title.includes(plush.name) ? sheet.title : `${sheet.title} · ${site.name}`;
  const page = html`<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>${title}</title>
<meta name="description" content="${sheet.summary}">
<meta property="og:title" content="${title}">
<meta property="og:description" content="${sheet.summary}">
<meta property="og:type" content="website">
<meta property="og:url" content="${site.address}${sheet.address}">
<meta property="og:image" content="${site.address}/site/shell/toys.jpg">
<meta name="twitter:card" content="summary_large_image">
<link rel="icon" href="/icon.svg" type="image/svg+xml">
<link rel="preload" href="/fonts/bagel-fat-one.woff2" as="font" type="font/woff2" crossorigin>
${sheet.styles.map((href) => html`<link rel="stylesheet" href="${href}">\n`)}${sheet.scripts.map((src) => html`<script type="module" src="${src}"></script>\n`)}</head>
<body class="${sheet.look}">
<header class="wrap top"><a class="brand" href="/">${site.name}</a><nav><a href="/loomwork/">${engine.name}</a><a href="${plush.repo}">${plush.name} on GitHub</a><a href="${engine.repo}">${engine.name} on GitHub</a></nav></header>
<main>
${sheet.body}
</main>
<footer class="wrap"><p>${plush.name} makes the characters and ${engine.name} draws them. Both are open source, experimental and without a stable release yet.</p></footer>
</body>
</html>
`;
  return page.text;
}
