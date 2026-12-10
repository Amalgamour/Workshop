#!/usr/bin/env node
/**
 * Trial checks: face-entry-count groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  faceEntryCountFromRow,
  logEntryCountFromRow,
  pagesByFaceEntryCountFromRows,
  pagesByFirstLogDateFromRows,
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
  3: [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0704",
  ],
  4: ["90.50.10.0416"],
  5: ["90.50.10.0404", "90.50.10.0426", "90.50.10.0703"],
  6: ["90.50.10.0419", "90.50.10.0705"],
  7: ["90.50.10.0423", "90.50.10.0702"],
  10: ["90.50.10.0424"],
  12: ["90.50.10.0701"],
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

if (!payload.pagesByFaceEntryCount) failMsg("payload missing pagesByFaceEntryCount");
else {
  const expected = pagesByFaceEntryCountFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByFaceEntryCount) !== JSON.stringify(expected)) {
    failMsg("pagesByFaceEntryCount mismatch vs pagesByFaceEntryCountFromRows(rows)");
  } else {
    pass(
      `pagesByFaceEntryCount matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.faceEntryCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} face-entry-count groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} face-entry-count groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const count = Number(countKey);
    const got = byCount.get(count);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} face-entry-count group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} face-entry-count group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const faceEntryCount = faceEntryCountFromRow(row);
    const group = byCount.get(faceEntryCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: face-entry-count group does not list this page (faceEntryCount=${faceEntryCount})`,
      );
    }
  }
  pass("every readable row appears in its face-entry-count group");

  const row0426 = payload.rows.find((r) => r.address === "90.50.10.0426");
  if (faceEntryCountFromRow(row0426) !== 5) {
    failMsg(`90.50.10.0426 face entry count expected 5`);
  } else if (logEntryCountFromRow(row0426) !== 8) {
    failMsg(`90.50.10.0426 log entry count expected 8 (sanity)`);
  } else pass("90.50.10.0426 has 5 face entries and 8 log entries");

  const row0001 = payload.rows.find((r) => r.address === "90.50.00.0001");
  if (faceEntryCountFromRow(row0001) !== 3) {
    failMsg(`90.50.00.0001 face entry count expected 3`);
  } else if (logEntryCountFromRow(row0001) !== 9) {
    failMsg(`90.50.00.0001 log entry count expected 9 (sanity)`);
  } else pass("90.50.00.0001 has 3 face entries and 9 log entries");
}

if (
  JSON.stringify(pagesByFirstLogDateFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByFirstLogDate)
) {
  pass("pagesByFirstLogDateFromRows still matches payload");
} else failMsg("pagesByFirstLogDateFromRows regression vs payload");

if (
  html.includes("<strong>Pages by face entry count</strong>") &&
  html.includes('id="face-entry-count-list"')
) {
  pass("face-entry-count section present in index.html");
} else failMsg("face-entry-count section missing in index.html");

if (
  boardJs.includes("function renderPagesByFaceEntryCount") &&
  boardJs.includes("data.pagesByFaceEntryCount")
) {
  pass("board.js renders pagesByFaceEntryCount from payload");
} else failMsg("board.js missing pagesByFaceEntryCount render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-face-count: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);