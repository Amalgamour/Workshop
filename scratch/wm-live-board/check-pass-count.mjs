#!/usr/bin/env node
/**
 * Trial checks: pass-count groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { pagesByPassCountFromRows } from "./board-core.mjs";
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

const FIXTURE_GROUPS = {
  1: [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0426",
    "90.50.10.0704",
  ],
  2: ["90.50.10.0404", "90.50.10.0419", "90.50.10.0423", "90.50.10.0703", "90.50.10.0705"],
  3: ["90.50.10.0424", "90.50.10.0702"],
  4: ["90.50.10.0701"],
};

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

if (!payload.pagesByPassCount) failMsg("payload missing pagesByPassCount");
else {
  const expected = pagesByPassCountFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByPassCount) !== JSON.stringify(expected)) {
    failMsg("pagesByPassCount mismatch vs pagesByPassCountFromRows(rows)");
  } else {
    pass(
      `pagesByPassCount matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.passCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} pass-count groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} pass-count groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const count = Number(countKey);
    const got = byCount.get(count);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${count} pass(es) group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${count} pass(es) group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const count = Array.isArray(row.passes) ? row.passes.length : 0;
    const group = byCount.get(count);
    if (!group || !group.includes(row.address)) {
      failMsg(`${row.address}: pass-count group does not list this page (passCount=${count})`);
    }
  }
  pass("every readable row appears in its pass-count group");
}

if (
  html.includes("<strong>Pages by pass count</strong>") &&
  html.includes('id="pass-count-list"')
) {
  pass("pass-count section present in index.html");
} else failMsg("pass-count section missing in index.html");

if (
  boardJs.includes("function renderPagesByPassCount") &&
  boardJs.includes("data.pagesByPassCount")
) {
  pass("board.js renders pagesByPassCount from payload");
} else failMsg("board.js missing pagesByPassCount render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-pass-count: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);