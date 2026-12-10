#!/usr/bin/env node
/**
 * Trial checks: tool-entry-count groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  logEntryCountFromRow,
  pagesByPersonEntryCountFromRows,
  pagesByToolEntryCountFromRows,
  personEntryCountFromRow,
  toolEntryCountFromRow,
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
  1: [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0704",
  ],
  2: [
    "90.50.10.0407",
    "90.50.10.0419",
    "90.50.10.0423",
    "90.50.10.0424",
    "90.50.10.0703",
    "90.50.10.0705",
  ],
  3: ["90.50.10.0404", "90.50.10.0702"],
  5: ["90.50.10.0701"],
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

if (!payload.pagesByToolEntryCount) failMsg("payload missing pagesByToolEntryCount");
else {
  const expected = pagesByToolEntryCountFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByToolEntryCount) !== JSON.stringify(expected)) {
    failMsg("pagesByToolEntryCount mismatch vs pagesByToolEntryCountFromRows(rows)");
  } else {
    pass(
      `pagesByToolEntryCount matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.toolEntryCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} tool-entry-count groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} tool-entry-count groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const toolEntryCount = Number(countKey);
    const got = byCount.get(toolEntryCount);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} tool-entry-count group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} tool entr${toolEntryCount === 1 ? "y" : "ies"} group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const toolEntryCount = toolEntryCountFromRow(row);
    const group = byCount.get(toolEntryCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: tool-entry-count group does not list this page (toolEntryCount=${toolEntryCount})`,
      );
    }
  }
  pass("every readable row appears in its tool-entry-count group");

  const row0426 = payload.rows.find((r) => r.address === "90.50.10.0426");
  if (toolEntryCountFromRow(row0426) !== 0) {
    failMsg("90.50.10.0426 tool entry count expected 0");
  } else if (logEntryCountFromRow(row0426) !== 8) {
    failMsg("90.50.10.0426 log entry count expected 8 (sanity: tool entries ≠ log entries)");
  } else pass("90.50.10.0426 has 0 tool entries and 8 log entries");

  const row0701 = payload.rows.find((r) => r.address === "90.50.10.0701");
  if (toolEntryCountFromRow(row0701) !== 5) {
    failMsg("90.50.10.0701 tool entry count expected 5");
  } else pass("90.50.10.0701 has 5 tool entries");

  const row0424 = payload.rows.find((r) => r.address === "90.50.10.0424");
  if (toolEntryCountFromRow(row0424) !== 2) {
    failMsg("90.50.10.0424 tool entry count expected 2");
  } else if (personEntryCountFromRow(row0424) !== 3) {
    failMsg("90.50.10.0424 person entry count expected 3 (sanity: tool entries ≠ person entries)");
  } else pass("90.50.10.0424 has 2 tool entries and 3 person entries");
}

if (
  JSON.stringify(pagesByPersonEntryCountFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByPersonEntryCount)
) {
  pass("pagesByPersonEntryCountFromRows still matches payload");
} else failMsg("pagesByPersonEntryCountFromRows regression vs payload");

if (
  html.includes("<strong>Pages by tool entry count</strong>") &&
  html.includes('id="tool-entry-count-list"')
) {
  pass("tool-entry-count section present in index.html");
} else failMsg("tool-entry-count section missing in index.html");

if (
  boardJs.includes("function renderPagesByToolEntryCount") &&
  boardJs.includes("data.pagesByToolEntryCount")
) {
  pass("board.js renders pagesByToolEntryCount from payload");
} else failMsg("board.js missing pagesByToolEntryCount render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-tool-count: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);