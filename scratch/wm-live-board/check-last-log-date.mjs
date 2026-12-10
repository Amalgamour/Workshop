#!/usr/bin/env node
/**
 * Trial checks: last-log-date groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  lastLogDateFromRow,
  pagesByLastLogDateFromRows,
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
  "2026-11-19": ["90.50.00.0001", "90.50.10.0403"],
  "2026-11-23": [
    "90.50.10.0404",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0426",
    "90.50.10.0702",
    "90.50.10.0703",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
  "2026-11-25": ["90.50.10.0407", "90.50.10.0419", "90.50.10.0423", "90.50.10.0701"],
  "2026-12-08": ["90.50.10.0424"],
};

const { root } = resolvePagesRoot();
const pagePaths = listPageLogPaths(root);
if (!pagePaths.length) {
  failMsg("no fixture page logs found — checks are not valid with 0 pages");
}

const payload = loadBoardPayload();
if (!payload.rows.length) {
  failMsg("loadBoardPayload() returned 0 rows");
} else {
  pass(`board payload has ${payload.rows.length} page rows (${payload.meta.sourceLabel})`);
}

if (!payload.pagesByLastLogDate) failMsg("payload missing pagesByLastLogDate");
else {
  const expected = pagesByLastLogDateFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByLastLogDate) !== JSON.stringify(expected)) {
    failMsg("pagesByLastLogDate mismatch vs pagesByLastLogDateFromRows(rows)");
  } else {
    pass(
      `pagesByLastLogDate matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byDate = new Map(expected.groups.map((g) => [g.lastLogDate, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} last-log-date groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} last-log-date groups`);

  for (const [dateKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const got = byDate.get(dateKey);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${dateKey} last-log-date group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${dateKey} last-log-date group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const lastLogDate = lastLogDateFromRow(row);
    const group = byDate.get(lastLogDate);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: last-log-date group does not list this page (lastLogDate=${lastLogDate})`,
      );
    }
  }
  pass("every readable row appears in its last-log-date group");
}

if (
  html.includes("<strong>Pages by last log date</strong>") &&
  html.includes('id="last-log-date-list"')
) {
  pass("last-log-date section present in index.html");
} else failMsg("last-log-date section missing in index.html");

if (
  boardJs.includes("function renderPagesByLastLogDate") &&
  boardJs.includes("data.pagesByLastLogDate")
) {
  pass("board.js renders pagesByLastLogDate from payload");
} else failMsg("board.js missing pagesByLastLogDate render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-last-log-date: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);