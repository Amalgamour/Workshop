#!/usr/bin/env node
/**
 * Trial checks: distinct-log-dates groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  distinctLogDateCountFromRow,
  distinctLogDatesFromEvents,
  logSpanDaysFromRow,
  pagesByDistinctLogDatesFromRows,
  pagesByLogSpanDaysFromRows,
  parseLogJsonl,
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
  1: [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0408",
    "90.50.10.0416",
    "90.50.10.0426",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
  2: [
    "90.50.10.0404",
    "90.50.10.0407",
    "90.50.10.0415",
    "90.50.10.0419",
    "90.50.10.0702",
    "90.50.10.0703",
  ],
  3: ["90.50.10.0423", "90.50.10.0424"],
  4: ["90.50.10.0701"],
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

if (!payload.pagesByDistinctLogDates) failMsg("payload missing pagesByDistinctLogDates");
else {
  const expected = pagesByDistinctLogDatesFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByDistinctLogDates) !== JSON.stringify(expected)) {
    failMsg("pagesByDistinctLogDates mismatch vs pagesByDistinctLogDatesFromRows(rows)");
  } else {
    pass(
      `pagesByDistinctLogDates matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.distinctLogDateCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} distinct-log-dates groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} distinct-log-dates groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const distinctLogDateCount = Number(countKey);
    const got = byCount.get(distinctLogDateCount);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} distinct-log-dates group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} distinct log date(s) group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const distinctLogDateCount = distinctLogDateCountFromRow(row);
    const group = byCount.get(distinctLogDateCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: distinct-log-dates group does not list this page (distinctLogDateCount=${distinctLogDateCount})`,
      );
    }
  }
  pass("every readable row appears in its distinct-log-dates group");

  const row0423 = payload.rows.find((r) => r.address === "90.50.10.0423");
  if (distinctLogDateCountFromRow(row0423) !== 3) {
    failMsg("90.50.10.0423 distinct log date count expected 3");
  } else if (logSpanDaysFromRow(row0423) !== 2) {
    failMsg("90.50.10.0423 log span days expected 2 (sanity: distinct dates ≠ span)");
  } else {
    const logPath = pagePaths.find((p) => p.addr === "90.50.10.0423")?.logPath;
    if (logPath) {
      const dates = distinctLogDatesFromEvents(parseLogJsonl(fs.readFileSync(logPath, "utf8")).events);
      const expDates = ["2026-11-23", "2026-11-24", "2026-11-25"];
      if (JSON.stringify(dates) !== JSON.stringify(expDates)) {
        failMsg(
          `90.50.10.0423 distinct UTC dates expected ${expDates.join(", ")}, got ${dates.join(", ")}`,
        );
      } else pass("90.50.10.0423 has 3 distinct UTC log dates (2026-11-23 … 2026-11-25), log span 2 days");
    } else failMsg("90.50.10.0423 fixture log path missing");
  }

  const row0701 = payload.rows.find((r) => r.address === "90.50.10.0701");
  if (distinctLogDateCountFromRow(row0701) !== 4) {
    failMsg("90.50.10.0701 distinct log date count expected 4");
  } else if (logSpanDaysFromRow(row0701) !== 6) {
    failMsg("90.50.10.0701 log span days expected 6 (sanity: distinct dates ≠ span)");
  } else pass("90.50.10.0701 has 4 distinct UTC log dates, log span 6 days");

  const row0424 = payload.rows.find((r) => r.address === "90.50.10.0424");
  if (distinctLogDateCountFromRow(row0424) !== 3) {
    failMsg("90.50.10.0424 distinct log date count expected 3");
  } else if (logSpanDaysFromRow(row0424) !== 15) {
    failMsg("90.50.10.0424 log span days expected 15 (sanity: distinct dates ≠ span)");
  } else pass("90.50.10.0424 has 3 distinct UTC log dates, log span 15 days");
}

if (
  JSON.stringify(pagesByLogSpanDaysFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByLogSpanDays)
) {
  pass("pagesByLogSpanDaysFromRows still matches payload");
} else failMsg("pagesByLogSpanDaysFromRows regression vs payload");

if (
  html.includes("<strong>Pages by distinct log dates</strong>") &&
  html.includes('id="distinct-log-dates-list"')
) {
  pass("distinct-log-dates section present in index.html");
} else failMsg("distinct-log-dates section missing in index.html");

if (
  boardJs.includes("function renderPagesByDistinctLogDates") &&
  boardJs.includes("data.pagesByDistinctLogDates")
) {
  pass("board.js renders pagesByDistinctLogDates from payload");
} else failMsg("board.js missing pagesByDistinctLogDates render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-distinct-dates: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);