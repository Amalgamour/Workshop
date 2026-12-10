#!/usr/bin/env node
/**
 * Trial checks: prima-entry-count groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  logEntryCountFromRow,
  pagesByPrimaEntryCountFromRows,
  pagesByPrimeEntryCountFromRows,
  primaEntryCountFromRow,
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
  0: ["90.50.10.0426"],
  5: ["90.50.00.0001", "90.50.10.0403"],
  7: [
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0704",
  ],
  8: ["90.50.10.0416"],
  13: ["90.50.10.0404", "90.50.10.0703"],
  14: ["90.50.10.0419", "90.50.10.0705"],
  15: ["90.50.10.0423"],
  19: ["90.50.10.0702"],
  28: ["90.50.10.0701"],
  40: ["90.50.10.0424"],
};

const { root } = resolvePagesRoot();
const pagePaths = listPageLogPaths(root);
if (!pagePaths.length) {
  failMsg("no fixture page logs found — checks are not valid with 0 pages");
} else if (pagePaths.length !== 16) {
  failMsg(`expected 16 fixture page logs, got ${pagePaths.length}`);
} else pass("fixture has 16 page logs");

const payload = loadBoardPayload();
if (!payload.rows.length) {
  failMsg("loadBoardPayload() returned 0 rows");
} else {
  pass(`board payload has ${payload.rows.length} page rows (${payload.meta.sourceLabel})`);
}

if (!payload.pagesByPrimaEntryCount) failMsg("payload missing pagesByPrimaEntryCount");
else {
  const expected = pagesByPrimaEntryCountFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByPrimaEntryCount) !== JSON.stringify(expected)) {
    failMsg("pagesByPrimaEntryCount mismatch vs pagesByPrimaEntryCountFromRows(rows)");
  } else {
    pass(
      `pagesByPrimaEntryCount matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.primaEntryCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} prima-entry-count groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} prima-entry-count groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const primaEntryCount = Number(countKey);
    const got = byCount.get(primaEntryCount);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} prima-entry-count group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} prima entr${primaEntryCount === 1 ? "y" : "ies"} group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const primaEntryCount = primaEntryCountFromRow(row);
    const group = byCount.get(primaEntryCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: prima-entry-count group does not list this page (primaEntryCount=${primaEntryCount})`,
      );
    }
  }
  pass("every readable row appears in its prima-entry-count group");

  const row0701 = payload.rows.find((r) => r.address === "90.50.10.0701");
  if (primaEntryCountFromRow(row0701) !== 28) {
    failMsg("90.50.10.0701 prima entry count expected 28");
  } else if (logEntryCountFromRow(row0701) !== 42) {
    failMsg("90.50.10.0701 log entry count expected 42 (sanity: prima entries ≠ log entries)");
  } else pass("90.50.10.0701 has 28 prima entries and 42 log entries");

  const row0424 = payload.rows.find((r) => r.address === "90.50.10.0424");
  if (primaEntryCountFromRow(row0424) !== 40) {
    failMsg("90.50.10.0424 prima entry count expected 40");
  } else if (logEntryCountFromRow(row0424) !== 57) {
    failMsg("90.50.10.0424 log entry count expected 57 (sanity: prima entries ≠ log entries)");
  } else pass("90.50.10.0424 has 40 prima entries and 57 log entries");

  const row0426 = payload.rows.find((r) => r.address === "90.50.10.0426");
  if (primaEntryCountFromRow(row0426) !== 0) {
    failMsg("90.50.10.0426 prima entry count expected 0");
  } else if (logEntryCountFromRow(row0426) !== 8) {
    failMsg("90.50.10.0426 log entry count expected 8");
  } else pass("90.50.10.0426 has 0 prima entries and 8 log entries");
}

if (
  JSON.stringify(pagesByPrimeEntryCountFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByPrimeEntryCount)
) {
  pass("pagesByPrimeEntryCountFromRows still matches payload");
} else failMsg("pagesByPrimeEntryCountFromRows regression vs payload");

if (
  html.includes("<strong>Pages by prima entry count</strong>") &&
  html.includes('id="prima-entry-count-list"')
) {
  pass("prima-entry-count section present in index.html");
} else failMsg("prima-entry-count section missing in index.html");

if (
  boardJs.includes("function renderPagesByPrimaEntryCount") &&
  boardJs.includes("data.pagesByPrimaEntryCount")
) {
  pass("board.js renders pagesByPrimaEntryCount from payload");
} else failMsg("board.js missing pagesByPrimaEntryCount render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-prima-count: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);