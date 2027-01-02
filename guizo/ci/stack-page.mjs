// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

// Opens a folder that stack-page.sh made in a Chrome without a window, and uses the page as a person would.
// Usage: node stack-page.mjs FOLDER. The pictures before.png and after.png stay in the folder.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { browser, serve } from "../site/test/browser.mjs";

const folder = process.argv[2];
const module = await WebAssembly.compile(await readFile(join(folder, "counter.wasm")));
assert.deepEqual(WebAssembly.Module.imports(module), [], "the module asks the page for something");

const site = await serve(folder, "/", "http://nowhere/");
const chrome = await browser();
try {
  const page = await chrome.page();
  await page.look({ width: 480, height: 240 });
  await page.open(`${site.origin}/`);
  await page.until("document.querySelector('#app button') !== null", 20);
  const text = () => page.evaluate("document.getElementById('app').textContent");
  assert.equal(await text(), "Clicked: 0");
  await page.picture(join(folder, "before.png"));
  await page.evaluate("document.querySelector('#app button').click()");
  assert.equal(await text(), "Clicked: 1");
  // These keys go through the browser, as those of a person do.
  await page.key("Tab", 9);
  await page.key("Enter", 13, { text: "\r" });
  await page.until("document.getElementById('app').textContent === 'Clicked: 2'", 10);
  await page.evaluate("for (let i = 0; i < 1000; i += 1) document.querySelector('#app button').click()");
  assert.equal(await text(), "Clicked: 1002");
  await page.picture(join(folder, "after.png"));
  assert.deepEqual(page.errors.filter((it) => !it.includes("favicon.ico")), []);
} finally {
  await chrome.close();
  site.close();
}
console.log("The button counted from 0 to 1002 in the browser");
