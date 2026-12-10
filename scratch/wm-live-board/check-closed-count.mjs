#!/usr/bin/env node
/**
 * Trial checks: closed-pass-count groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  closedPassCountFromRow,
  pagesByClosedPassCountFromRows,
} from "./board-core.mjs";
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
  0: ["90.50.00.0001", "90.50.10.0403", "90.50.10.0426"],
  1: [
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0424",
    "90.50.10.0704",
  ],
  2: ["90.50.10.0404", "90.50.10.0419", "90.50.10.0423", "90.50.10.0703", "90.50.10.0705"],
  3: ["90.50.10.0702"],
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

if (!payload.pagesByClosedPassCount) failMsg("payload missing pagesByClosedPassCount");
else {
  const expected = pagesByClosedPassCountFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByClosedPassCount) !== JSON.stringify(expected)) {
    failMsg("pagesByClosedPassCount mismatch vs pagesByClosedPassCountFromRows(rows)");
  } else {
    pass(
      `pagesByClosedPassCount matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byClosed = new Map(expected.groups.map((g) => [g.closedPassCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} closed-pass-count groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} closed-pass-count groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const closedCount = Number(countKey);
    const got = byClosed.get(closedCount);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${closedCount} closed group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${closedCount} closed group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const closedCount = closedPassCountFromRow(row);
    const group = byClosed.get(closedCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: closed-pass-count group does not list this page (closedPassCount=${closedCount})`,
      );
    }
  }
  pass("every readable row appears in its closed-pass-count group");
}

if (
  html.includes("<strong>Pages by closed pass count</strong>") &&
  html.includes('id="closed-pass-count-list"')
) {
  pass("closed-pass-count section present in index.html");
} else failMsg("closed-pass-count section missing in index.html");

if (
  boardJs.includes("function renderPagesByClosedPassCount") &&
  boardJs.includes("data.pagesByClosedPassCount")
) {
  pass("board.js renders pagesByClosedPassCount from payload");
} else failMsg("board.js missing pagesByClosedPassCount render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-closed-count: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);