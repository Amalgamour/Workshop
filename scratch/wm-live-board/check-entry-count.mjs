#!/usr/bin/env node
/**
 * Trial checks: log-entry-count groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  logEntryCountFromRow,
  pagesByLogEntryCountFromRows,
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
  8: ["90.50.10.0426"],
  9: ["90.50.00.0001", "90.50.10.0403"],
  11: ["90.50.10.0408", "90.50.10.0415", "90.50.10.0704"],
  12: ["90.50.10.0407", "90.50.10.0416"],
  20: ["90.50.10.0703"],
  21: ["90.50.10.0705"],
  22: ["90.50.10.0404", "90.50.10.0419"],
  23: ["90.50.10.0423"],
  29: ["90.50.10.0702"],
  42: ["90.50.10.0701"],
  57: ["90.50.10.0424"],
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

if (!payload.pagesByLogEntryCount) failMsg("payload missing pagesByLogEntryCount");
else {
  const expected = pagesByLogEntryCountFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByLogEntryCount) !== JSON.stringify(expected)) {
    failMsg("pagesByLogEntryCount mismatch vs pagesByLogEntryCountFromRows(rows)");
  } else {
    pass(
      `pagesByLogEntryCount matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.entryCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} log-entry-count groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} log-entry-count groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const count = Number(countKey);
    const got = byCount.get(count);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} log-entry-count group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} log-entry-count group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const entryCount = logEntryCountFromRow(row);
    const group = byCount.get(entryCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: log-entry-count group does not list this page (entryCount=${entryCount})`,
      );
    }
  }
  pass("every readable row appears in its log-entry-count group");
}

if (
  html.includes("<strong>Pages by log entry count</strong>") &&
  html.includes('id="log-entry-count-list"')
) {
  pass("log-entry-count section present in index.html");
} else failMsg("log-entry-count section missing in index.html");

if (
  boardJs.includes("function renderPagesByLogEntryCount") &&
  boardJs.includes("data.pagesByLogEntryCount")
) {
  pass("board.js renders pagesByLogEntryCount from payload");
} else failMsg("board.js missing pagesByLogEntryCount render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-entry-count: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);