#!/usr/bin/env node
/**
 * Trial checks: claimed-by groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { pagesByClaimedByFromRows } from "./board-core.mjs";
import { loadBoardPayload } from "./load-board.mjs";
import { listPageLogPaths, resolvePagesRoot } from "./pages-root.mjs";

const ROOT = path.dirname(fileURLToPath(import.meta.url));
const html = fs.readFileSync(path.join(ROOT, "index.html"), "utf8");
const boardJs = fs.readFileSync(path.join(ROOT, "board.js"), "utf8");

let ok = 0;
let fail = 0;

function pass(msg) {
  ok++;
  console.log(`ok: ${msg}`);
}
function failMsg(msg) {
  fail++;
  console.error(`FAIL: ${msg}`);
}

const CURSOR1_PAGES = ["90.50.00.0001", "90.50.10.0403"];
const GROK5_PAGES = ["90.50.10.0424"];

const { root } = resolvePagesRoot();
const pagePaths = listPageLogPaths(root);
if (!pagePaths.length) {
  failMsg("no fixture page logs found — checks are not valid with 0 pages");
}

const payload = loadBoardPayload();
if (!payload.rows.length) {
  failMsg("loadBoardPayload() returned 0 rows");
} else {
  pass(`board payload has ${payload.rows.length} page rows (${payload.meta.sourceLabel})`);
}

if (!payload.pagesByClaimedBy) failMsg("payload missing pagesByClaimedBy");
else {
  const expected = pagesByClaimedByFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByClaimedBy) !== JSON.stringify(expected)) {
    failMsg("pagesByClaimedBy mismatch vs pagesByClaimedByFromRows(rows)");
  } else {
    pass(
      `pagesByClaimedBy matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  const byHolder = new Map(expected.groups.map((g) => [g.claimedBy, g.pages]));
  const cursor1 = byHolder.get("Cursor-1");
  const grok5 = byHolder.get("Grok-5");
  const none = byHolder.get("none");

  if (expected.groups.length !== 3) {
    failMsg(`expected 3 claimed-by groups on fixture, got ${expected.groups.length}`);
  } else pass("fixture has 3 claimed-by groups");

  if (!cursor1 || cursor1.length !== 2) {
    failMsg(`Cursor-1 group: expected 2 pages, got ${cursor1?.length ?? 0}`);
  } else if (JSON.stringify(cursor1) !== JSON.stringify([...CURSOR1_PAGES].sort())) {
    failMsg(`Cursor-1 group page list mismatch: ${cursor1.join(", ")}`);
  } else pass(`Cursor-1 group: ${cursor1.join(", ")}`);

  if (!grok5 || grok5.length !== 1 || grok5[0] !== GROK5_PAGES[0]) {
    failMsg(`Grok-5 group: expected ${GROK5_PAGES[0]}, got ${grok5?.join(", ") ?? "none"}`);
  } else pass(`Grok-5 group: ${grok5[0]}`);

  if (!none || none.length !== 13) {
    failMsg(`none group: expected 13 pages, got ${none?.length ?? 0}`);
  } else pass("none group: 13 pages");

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const label = row.claimedBy ?? "none";
    const group = byHolder.get(label);
    if (!group || !group.includes(row.address)) {
      failMsg(`${row.address}: claimed-by group does not list this page (claimedBy=${label})`);
    }
  }
  pass("every readable row appears in its claimed-by group");
}

if (
  html.includes("<strong>Pages by claimed by</strong>") &&
  html.includes('id="claimed-by-list"')
) {
  pass("claimed-by section present in index.html");
} else failMsg("claimed-by section missing in index.html");

if (
  boardJs.includes("function renderPagesByClaimedBy") &&
  boardJs.includes("data.pagesByClaimedBy")
) {
  pass("board.js renders pagesByClaimedBy from payload");
} else failMsg("board.js missing pagesByClaimedBy render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-claimed-by: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);