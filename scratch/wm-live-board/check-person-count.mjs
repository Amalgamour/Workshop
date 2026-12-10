#!/usr/bin/env node
/**
 * Trial checks: person-entry-count groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  grantEntryCountFromRow,
  pagesByDistinctLogRolesFromRows,
  pagesByPersonEntryCountFromRows,
  personEntryCountFromRow,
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
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0426",
    "90.50.10.0701",
    "90.50.10.0702",
    "90.50.10.0703",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
  2: ["90.50.10.0404", "90.50.10.0419", "90.50.10.0423"],
  3: ["90.50.10.0424"],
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

if (!payload.pagesByPersonEntryCount) failMsg("payload missing pagesByPersonEntryCount");
else {
  const expected = pagesByPersonEntryCountFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByPersonEntryCount) !== JSON.stringify(expected)) {
    failMsg("pagesByPersonEntryCount mismatch vs pagesByPersonEntryCountFromRows(rows)");
  } else {
    pass(
      `pagesByPersonEntryCount matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.personEntryCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} person-entry-count groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} person-entry-count groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const personEntryCount = Number(countKey);
    const got = byCount.get(personEntryCount);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} person-entry-count group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} person entry(ies) group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const personEntryCount = personEntryCountFromRow(row);
    const group = byCount.get(personEntryCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: person-entry-count group does not list this page (personEntryCount=${personEntryCount})`,
      );
    }
  }
  pass("every readable row appears in its person-entry-count group");

  const row0424 = payload.rows.find((r) => r.address === "90.50.10.0424");
  if (personEntryCountFromRow(row0424) !== 3) {
    failMsg("90.50.10.0424 person entry count expected 3");
  } else if (grantEntryCountFromRow(row0424) !== 1) {
    failMsg("90.50.10.0424 grant entry count expected 1 (sanity: person entries ≠ grant entries)");
  } else pass("90.50.10.0424 has 3 person entries and 1 grant entry");

  const row0404 = payload.rows.find((r) => r.address === "90.50.10.0404");
  if (personEntryCountFromRow(row0404) !== 2) {
    failMsg("90.50.10.0404 person entry count expected 2");
  } else if (grantEntryCountFromRow(row0404) !== 1) {
    failMsg("90.50.10.0404 grant entry count expected 1 (sanity: person entries ≠ grant entries)");
  } else pass("90.50.10.0404 has 2 person entries and 1 grant entry");

  const row0423 = payload.rows.find((r) => r.address === "90.50.10.0423");
  if (personEntryCountFromRow(row0423) !== 2) {
    failMsg("90.50.10.0423 person entry count expected 2");
  } else if (grantEntryCountFromRow(row0423) !== 1) {
    failMsg("90.50.10.0423 grant entry count expected 1 (sanity: person entries ≠ grant entries)");
  } else if (row0423?.lastEventKind !== "grant") {
    failMsg("90.50.10.0423 last event kind expected grant (sanity: person count ≠ last kind)");
  } else pass("90.50.10.0423 has 2 person entries, 1 grant entry, and last event kind grant");
}

if (
  JSON.stringify(pagesByDistinctLogRolesFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByDistinctLogRoles)
) {
  pass("pagesByDistinctLogRolesFromRows still matches payload");
} else failMsg("pagesByDistinctLogRolesFromRows regression vs payload");

if (
  html.includes("<strong>Pages by person entry count</strong>") &&
  html.includes('id="person-entry-count-list"')
) {
  pass("person-entry-count section present in index.html");
} else failMsg("person-entry-count section missing in index.html");

if (
  boardJs.includes("function renderPagesByPersonEntryCount") &&
  boardJs.includes("data.pagesByPersonEntryCount")
) {
  pass("board.js renders pagesByPersonEntryCount from payload");
} else failMsg("board.js missing pagesByPersonEntryCount render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-person-count: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);