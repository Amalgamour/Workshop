#!/usr/bin/env node
/**
 * Trial checks: first-log-date groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  firstLogDateFromRow,
  lastLogDateFromRow,
  pagesByFirstLogDateFromRows,
  pagesByFirstPassHolderFromRows,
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
  "2026-11-19": [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0404",
    "90.50.10.0415",
    "90.50.10.0701",
    "90.50.10.0702",
    "90.50.10.0703",
  ],
  "2026-11-23": [
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0416",
    "90.50.10.0419",
    "90.50.10.0423",
    "90.50.10.0424",
    "90.50.10.0426",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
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

if (!payload.pagesByFirstLogDate) failMsg("payload missing pagesByFirstLogDate");
else {
  const expected = pagesByFirstLogDateFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByFirstLogDate) !== JSON.stringify(expected)) {
    failMsg("pagesByFirstLogDate mismatch vs pagesByFirstLogDateFromRows(rows)");
  } else {
    pass(
      `pagesByFirstLogDate matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byDate = new Map(expected.groups.map((g) => [g.firstLogDate, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} first-log-date groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} first-log-date groups`);

  for (const [dateKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const got = byDate.get(dateKey);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${dateKey} first-log-date group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${dateKey} first-log-date group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const firstLogDate = firstLogDateFromRow(row);
    const group = byDate.get(firstLogDate);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: first-log-date group does not list this page (firstLogDate=${firstLogDate})`,
      );
    }
  }
  pass("every readable row appears in its first-log-date group");

  const row0404 = payload.rows.find((r) => r.address === "90.50.10.0404");
  if (firstLogDateFromRow(row0404) !== "2026-11-19") {
    failMsg(`90.50.10.0404 first log date expected 2026-11-19`);
  } else if (lastLogDateFromRow(row0404) !== "2026-11-23") {
    failMsg(`90.50.10.0404 last log date expected 2026-11-23 (sanity)`);
  } else pass("90.50.10.0404 first log date 2026-11-19, last log date 2026-11-23");

  const row0701 = payload.rows.find((r) => r.address === "90.50.10.0701");
  if (firstLogDateFromRow(row0701) !== "2026-11-19") {
    failMsg(`90.50.10.0701 first log date expected 2026-11-19`);
  } else if (lastLogDateFromRow(row0701) !== "2026-11-25") {
    failMsg(`90.50.10.0701 last log date expected 2026-11-25 (sanity)`);
  } else pass("90.50.10.0701 first log date 2026-11-19, last log date 2026-11-25");
}

if (
  JSON.stringify(pagesByFirstPassHolderFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByFirstPassHolder)
) {
  pass("pagesByFirstPassHolderFromRows still matches payload");
} else failMsg("pagesByFirstPassHolderFromRows regression vs payload");

if (
  html.includes("<strong>Pages by first log date</strong>") &&
  html.includes('id="first-log-date-list"')
) {
  pass("first-log-date section present in index.html");
} else failMsg("first-log-date section missing in index.html");

if (
  boardJs.includes("function renderPagesByFirstLogDate") &&
  boardJs.includes("data.pagesByFirstLogDate")
) {
  pass("board.js renders pagesByFirstLogDate from payload");
} else failMsg("board.js missing pagesByFirstLogDate render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-first-log-date: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);