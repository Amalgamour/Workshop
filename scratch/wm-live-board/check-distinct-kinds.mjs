#!/usr/bin/env node
/**
 * Trial checks: distinct-log-kinds groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  distinctLogKindCountFromRow,
  pagesByDistinctLogActorsFromRows,
  pagesByDistinctLogKindsFromRows,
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
  4: ["90.50.10.0426"],
  7: ["90.50.00.0001", "90.50.10.0403"],
  9: [
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0702",
    "90.50.10.0703",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
  10: ["90.50.10.0407", "90.50.10.0419", "90.50.10.0423", "90.50.10.0701"],
  11: ["90.50.10.0404"],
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

if (!payload.pagesByDistinctLogKinds) failMsg("payload missing pagesByDistinctLogKinds");
else {
  const expected = pagesByDistinctLogKindsFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByDistinctLogKinds) !== JSON.stringify(expected)) {
    failMsg("pagesByDistinctLogKinds mismatch vs pagesByDistinctLogKindsFromRows(rows)");
  } else {
    pass(
      `pagesByDistinctLogKinds matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.distinctLogKindCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} distinct-log-kinds groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} distinct-log-kinds groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const count = Number(countKey);
    const got = byCount.get(count);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} distinct-log-kinds group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} distinct-log-kinds group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const distinctLogKindCount = distinctLogKindCountFromRow(row);
    const group = byCount.get(distinctLogKindCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: distinct-log-kinds group does not list this page (distinctLogKindCount=${distinctLogKindCount})`,
      );
    }
  }
  pass("every readable row appears in its distinct-log-kinds group");

  const row0424 = payload.rows.find((r) => r.address === "90.50.10.0424");
  if (distinctLogKindCountFromRow(row0424) !== 15) {
    failMsg("90.50.10.0424 distinct log kind count expected 15");
  } else if (row0424?.entries !== 57) {
    failMsg("90.50.10.0424 log entry count expected 57 (sanity)");
  } else pass("90.50.10.0424 has 15 distinct log kinds and 57 log entries");

  const row0426 = payload.rows.find((r) => r.address === "90.50.10.0426");
  if (distinctLogKindCountFromRow(row0426) !== 4) {
    failMsg("90.50.10.0426 distinct log kind count expected 4");
  } else if (row0426?.entries !== 8) {
    failMsg("90.50.10.0426 log entry count expected 8 (sanity)");
  } else pass("90.50.10.0426 has 4 distinct log kinds and 8 log entries");
}

if (
  JSON.stringify(pagesByDistinctLogActorsFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByDistinctLogActors)
) {
  pass("pagesByDistinctLogActorsFromRows still matches payload");
} else failMsg("pagesByDistinctLogActorsFromRows regression vs payload");

if (
  html.includes("<strong>Pages by distinct log kinds</strong>") &&
  html.includes('id="distinct-log-kinds-list"')
) {
  pass("distinct-log-kinds section present in index.html");
} else failMsg("distinct-log-kinds section missing in index.html");

if (
  boardJs.includes("function renderPagesByDistinctLogKinds") &&
  boardJs.includes("data.pagesByDistinctLogKinds")
) {
  pass("board.js renders pagesByDistinctLogKinds from payload");
} else failMsg("board.js missing pagesByDistinctLogKinds render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-distinct-kinds: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);