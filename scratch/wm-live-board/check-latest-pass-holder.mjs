#!/usr/bin/env node
/**
 * Trial checks: latest-pass-holder groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  latestPassHolderLabelFromRow,
  pagesByLatestPassHolderFromRows,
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
  Claude: ["90.50.10.0702", "90.50.10.0705"],
  Codex: ["90.50.10.0703", "90.50.10.0704"],
  "Cursor-1": [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0404",
    "90.50.10.0415",
  ],
  "Grok-1": ["90.50.10.0407", "90.50.10.0416", "90.50.10.0701"],
  "Grok-2": ["90.50.10.0408", "90.50.10.0423"],
  "Grok-3": ["90.50.10.0419"],
  "Grok-5": ["90.50.10.0424"],
  none: ["90.50.10.0426"],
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

if (!payload.pagesByLatestPassHolder) failMsg("payload missing pagesByLatestPassHolder");
else {
  const expected = pagesByLatestPassHolderFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByLatestPassHolder) !== JSON.stringify(expected)) {
    failMsg("pagesByLatestPassHolder mismatch vs pagesByLatestPassHolderFromRows(rows)");
  } else {
    pass(
      `pagesByLatestPassHolder matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byHolder = new Map(expected.groups.map((g) => [g.latestPassHolder, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} latest-pass-holder groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} latest-pass-holder groups`);

  for (const [holder, pages] of Object.entries(FIXTURE_GROUPS)) {
    const got = byHolder.get(holder);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${holder} group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${holder} group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const label = latestPassHolderLabelFromRow(row);
    const group = byHolder.get(label);
    if (!group || !group.includes(row.address)) {
      failMsg(`${row.address}: latest-pass-holder group does not list this page (holder=${label})`);
    }
  }
  pass("every readable row appears in its latest-pass-holder group");
}

if (
  html.includes("<strong>Pages by latest pass holder</strong>") &&
  html.includes('id="latest-pass-holder-list"')
) {
  pass("latest-pass-holder section present in index.html");
} else failMsg("latest-pass-holder section missing in index.html");

if (
  boardJs.includes("function renderPagesByLatestPassHolder") &&
  boardJs.includes("data.pagesByLatestPassHolder")
) {
  pass("board.js renders pagesByLatestPassHolder from payload");
} else failMsg("board.js missing pagesByLatestPassHolder render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-latest-pass-holder: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);