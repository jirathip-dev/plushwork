import assert from "node:assert/strict";
import { test } from "node:test";
import { html } from "../site/kit/html.ts";

test("values are escaped and markup is not", () => {
  const inner = html`<b>${"<script>"}</b>`;
  assert.equal(html`<p title="${'a"b'}">${[inner, 3]}</p>`.text, '<p title="a&quot;b"><b>&lt;script&gt;</b>3</p>');
});
