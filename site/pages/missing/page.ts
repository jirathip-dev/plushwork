import type { Page } from "../../kit/entry.ts";
import { html } from "../../kit/html.ts";

export const page: Page = {
  file: "404.html",
  title: "Nothing here",
  summary: "This page does not exist.",
  showsFront: false,
  body: () => html`<div class="wrap intro">
<h1>Nothing sewn here</h1>
<p>This page does not exist. <a href="/">Go to the characters</a>.</p>
</div>`,
};
