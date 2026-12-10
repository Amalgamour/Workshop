#!/usr/bin/env node
/**
 * Trial checks: log-span-days groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  firstLogDateFromRow,
  lastLogDateFromRow,
  logEntryCountFromRow,
  logSpanDaysFromRow,
  pagesByGrantEntryCountFromRows,
  pagesByLogSpanDaysFromRows,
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
  0: [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0408",
    "90.50.10.0416",
    "90.50.10.0426",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
  2: ["90.50.10.0407", "90.50.10.0419", "90.50.10.0423"],
  4: ["90.50.10.0404", "90.50.10.0415", "90.50.10.0702", "90.50.10.0703"],
  6: ["90.50.10.0701"],
  15: ["90.50.10.0424"],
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

if (!payload.pagesByLogSpanDays) failMsg("payload missing pagesByLogSpanDays");
else {
  const expected = pagesByLogSpanDaysFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByLogSpanDays) !== JSON.stringify(expected)) {
    failMsg("pagesByLogSpanDays mismatch vs pagesByLogSpanDaysFromRows(rows)");
  } else {
    pass(
      `pagesByLogSpanDays matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const bySpan = new Map(expected.groups.map((g) => [g.logSpanDays, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} log-span-days groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} log-span-days groups`);

  for (const [spanKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const span = Number(spanKey);
    const got = bySpan.get(span);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${spanKey} log-span-days group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${spanKey} log span day(s) group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const logSpanDays = logSpanDaysFromRow(row);
    const group = bySpan.get(logSpanDays);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: log-span-days group does not list this page (logSpanDays=${logSpanDays})`,
      );
    }
  }
  pass("every readable row appears in its log-span-days group");

  const row0001 = payload.rows.find((r) => r.address === "90.50.00.0001");
  if (logSpanDaysFromRow(row0001) !== 0) {
    failMsg("90.50.00.0001 log span days expected 0");
  } else pass("90.50.00.0001 log span days 0");

  const row0404 = payload.rows.find((r) => r.address === "90.50.10.0404");
  if (logSpanDaysFromRow(row0404) !== 4) {
    failMsg("90.50.10.0404 log span days expected 4");
  } else if (firstLogDateFromRow(row0404) !== "2026-11-19") {
    failMsg("90.50.10.0404 first log date expected 2026-11-19 (sanity)");
  } else if (lastLogDateFromRow(row0404) !== "2026-11-23") {
    failMsg("90.50.10.0404 last log date expected 2026-11-23 (sanity)");
  } else pass("90.50.10.0404 log span 4 days (2026-11-19 → 2026-11-23)");

  const row0424 = payload.rows.find((r) => r.address === "90.50.10.0424");
  if (logSpanDaysFromRow(row0424) !== 15) {
    failMsg("90.50.10.0424 log span days expected 15");
  } else if (firstLogDateFromRow(row0424) !== "2026-11-23") {
    failMsg("90.50.10.0424 first log date expected 2026-11-23 (sanity)");
  } else if (lastLogDateFromRow(row0424) !== "2026-12-08") {
    failMsg("90.50.10.0424 last log date expected 2026-12-08 (sanity)");
  } else if (logEntryCountFromRow(row0424) !== 57) {
    failMsg("90.50.10.0424 log entry count expected 57 (sanity: span ≠ entry count)");
  } else pass("90.50.10.0424 log span 15 days (2026-11-23 → 2026-12-08), 57 log entries");
}

if (
  JSON.stringify(pagesByGrantEntryCountFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByGrantEntryCount)
) {
  pass("pagesByGrantEntryCountFromRows still matches payload");
} else failMsg("pagesByGrantEntryCountFromRows regression vs payload");

if (
  html.includes("<strong>Pages by log span days</strong>") &&
  html.includes('id="log-span-days-list"')
) {
  pass("log-span-days section present in index.html");
} else failMsg("log-span-days section missing in index.html");

if (
  boardJs.includes("function renderPagesByLogSpanDays") &&
  boardJs.includes("data.pagesByLogSpanDays")
) {
  pass("board.js renders pagesByLogSpanDays from payload");
} else failMsg("board.js missing pagesByLogSpanDays render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-log-span: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);