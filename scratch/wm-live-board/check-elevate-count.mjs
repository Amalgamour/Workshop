#!/usr/bin/env node
/**
 * Trial checks: elevate-entry-count groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  elevateEntryCountFromRow,
  pagesByDistinctLogKindsFromRows,
  pagesByElevateEntryCountFromRows,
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
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0419",
    "90.50.10.0423",
    "90.50.10.0426",
    "90.50.10.0702",
    "90.50.10.0703",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
  1: [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0404",
    "90.50.10.0407",
    "90.50.10.0424",
    "90.50.10.0701",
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

if (!payload.pagesByElevateEntryCount) failMsg("payload missing pagesByElevateEntryCount");
else {
  const expected = pagesByElevateEntryCountFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByElevateEntryCount) !== JSON.stringify(expected)) {
    failMsg("pagesByElevateEntryCount mismatch vs pagesByElevateEntryCountFromRows(rows)");
  } else {
    pass(
      `pagesByElevateEntryCount matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.elevateEntryCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} elevate-entry-count groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} elevate-entry-count groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const count = Number(countKey);
    const got = byCount.get(count);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} elevate-entry-count group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} elevate entry(ies) group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const elevateEntryCount = elevateEntryCountFromRow(row);
    const group = byCount.get(elevateEntryCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: elevate-entry-count group does not list this page (elevateEntryCount=${elevateEntryCount})`,
      );
    }
  }
  pass("every readable row appears in its elevate-entry-count group");

  const row0424 = payload.rows.find((r) => r.address === "90.50.10.0424");
  const passCount0424 = Array.isArray(row0424?.passes) ? row0424.passes.length : 0;
  if (elevateEntryCountFromRow(row0424) !== 1) {
    failMsg("90.50.10.0424 elevate entry count expected 1");
  } else if (passCount0424 === elevateEntryCountFromRow(row0424)) {
    failMsg("90.50.10.0424: elevate entry count must not equal pass count alone (sanity)");
  } else pass("90.50.10.0424 has 1 elevate entry (step not decided by this count)");

  const row0426 = payload.rows.find((r) => r.address === "90.50.10.0426");
  const passCount0426 = Array.isArray(row0426?.passes) ? row0426.passes.length : 0;
  if (elevateEntryCountFromRow(row0426) !== 0) {
    failMsg("90.50.10.0426 elevate entry count expected 0");
  } else if (passCount0426 !== 1) {
    failMsg("90.50.10.0426 pass count expected 1 (sanity)");
  } else pass("90.50.10.0426 has 0 elevate entries and 1 pass");
}

if (
  JSON.stringify(pagesByDistinctLogKindsFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByDistinctLogKinds)
) {
  pass("pagesByDistinctLogKindsFromRows still matches payload");
} else failMsg("pagesByDistinctLogKindsFromRows regression vs payload");

if (
  html.includes("<strong>Pages by elevate entry count</strong>") &&
  html.includes('id="elevate-entry-count-list"')
) {
  pass("elevate-entry-count section present in index.html");
} else failMsg("elevate-entry-count section missing in index.html");

if (
  boardJs.includes("function renderPagesByElevateEntryCount") &&
  boardJs.includes("data.pagesByElevateEntryCount")
) {
  pass("board.js renders pagesByElevateEntryCount from payload");
} else failMsg("board.js missing pagesByElevateEntryCount render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-elevate-count: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);