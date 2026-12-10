#!/usr/bin/env node
/**
 * Trial checks: prime groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { pagesByPrimeFromRows } from "./board-core.mjs";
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
  Claude: ["90.50.10.0426"],
  prima: [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0404",
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0419",
    "90.50.10.0423",
    "90.50.10.0424",
    "90.50.10.0701",
    "90.50.10.0702",
    "90.50.10.0703",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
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

if (!payload.pagesByPrime) failMsg("payload missing pagesByPrime");
else {
  const expected = pagesByPrimeFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByPrime) !== JSON.stringify(expected)) {
    failMsg("pagesByPrime mismatch vs pagesByPrimeFromRows(rows)");
  } else {
    pass(
      `pagesByPrime matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byPrime = new Map(expected.groups.map((g) => [g.prime, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} prime groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} prime groups`);

  for (const [prime, pages] of Object.entries(FIXTURE_GROUPS)) {
    const got = byPrime.get(prime);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(`${prime} group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`);
    } else pass(`${prime} group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const label =
      typeof row.prime === "string" && row.prime.trim() ? row.prime.trim() : "none";
    const group = byPrime.get(label);
    if (!group || !group.includes(row.address)) {
      failMsg(`${row.address}: prime group does not list this page (prime=${label})`);
    }
  }
  pass("every readable row appears in its prime group");
}

if (html.includes("<strong>Pages by prime</strong>") && html.includes('id="prime-list"')) {
  pass("prime section present in index.html");
} else failMsg("prime section missing in index.html");

if (boardJs.includes("function renderPagesByPrime") && boardJs.includes("data.pagesByPrime")) {
  pass("board.js renders pagesByPrime from payload");
} else failMsg("board.js missing pagesByPrime render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-prime: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);