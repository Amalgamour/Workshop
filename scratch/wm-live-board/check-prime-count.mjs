#!/usr/bin/env node
/**
 * Trial checks: prime-entry-count groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  logEntryCountFromRow,
  pagesByPrimeEntryCountFromRows,
  pagesByToolEntryCountFromRows,
  primeEntryCountFromRow,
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
  5: ["90.50.00.0001", "90.50.10.0403"],
  6: [
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0704",
  ],
  7: ["90.50.10.0416", "90.50.10.0426"],
  11: ["90.50.10.0404", "90.50.10.0703"],
  12: ["90.50.10.0419", "90.50.10.0705"],
  13: ["90.50.10.0423"],
  16: ["90.50.10.0702"],
  19: ["90.50.10.0424"],
  24: ["90.50.10.0701"],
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

if (!payload.pagesByPrimeEntryCount) failMsg("payload missing pagesByPrimeEntryCount");
else {
  const expected = pagesByPrimeEntryCountFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByPrimeEntryCount) !== JSON.stringify(expected)) {
    failMsg("pagesByPrimeEntryCount mismatch vs pagesByPrimeEntryCountFromRows(rows)");
  } else {
    pass(
      `pagesByPrimeEntryCount matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.primeEntryCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} prime-entry-count groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} prime-entry-count groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const primeEntryCount = Number(countKey);
    const got = byCount.get(primeEntryCount);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} prime-entry-count group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} prime entr${primeEntryCount === 1 ? "y" : "ies"} group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const primeEntryCount = primeEntryCountFromRow(row);
    const group = byCount.get(primeEntryCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: prime-entry-count group does not list this page (primeEntryCount=${primeEntryCount})`,
      );
    }
  }
  pass("every readable row appears in its prime-entry-count group");

  const row0701 = payload.rows.find((r) => r.address === "90.50.10.0701");
  if (primeEntryCountFromRow(row0701) !== 24) {
    failMsg("90.50.10.0701 prime entry count expected 24");
  } else if (logEntryCountFromRow(row0701) !== 42) {
    failMsg("90.50.10.0701 log entry count expected 42 (sanity: prime entries ≠ log entries)");
  } else pass("90.50.10.0701 has 24 prime entries and 42 log entries");

  const row0424 = payload.rows.find((r) => r.address === "90.50.10.0424");
  if (primeEntryCountFromRow(row0424) !== 19) {
    failMsg("90.50.10.0424 prime entry count expected 19");
  } else if (logEntryCountFromRow(row0424) !== 57) {
    failMsg("90.50.10.0424 log entry count expected 57 (sanity: prime entries ≠ log entries)");
  } else pass("90.50.10.0424 has 19 prime entries and 57 log entries");

  const row0426 = payload.rows.find((r) => r.address === "90.50.10.0426");
  if (primeEntryCountFromRow(row0426) !== 7) {
    failMsg("90.50.10.0426 prime entry count expected 7");
  } else if (logEntryCountFromRow(row0426) !== 8) {
    failMsg("90.50.10.0426 log entry count expected 8");
  } else if (row0426.prime !== "Claude") {
    failMsg("90.50.10.0426 page prime expected Claude (sanity: prime entries ≠ page prime field)");
  } else pass("90.50.10.0426 has 7 prime entries, 8 log entries, and page prime Claude");
}

if (
  JSON.stringify(pagesByToolEntryCountFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByToolEntryCount)
) {
  pass("pagesByToolEntryCountFromRows still matches payload");
} else failMsg("pagesByToolEntryCountFromRows regression vs payload");

if (
  html.includes("<strong>Pages by prime entry count</strong>") &&
  html.includes('id="prime-entry-count-list"')
) {
  pass("prime-entry-count section present in index.html");
} else failMsg("prime-entry-count section missing in index.html");

if (
  boardJs.includes("function renderPagesByPrimeEntryCount") &&
  boardJs.includes("data.pagesByPrimeEntryCount")
) {
  pass("board.js renders pagesByPrimeEntryCount from payload");
} else failMsg("board.js missing pagesByPrimeEntryCount render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-prime-count: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);