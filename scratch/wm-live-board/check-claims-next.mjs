#!/usr/bin/env node
/**
 * Trial checks: claims table shows per-claim next sentence from openClaims data.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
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

const EXPECTED_CLAIMS = [
  {
    page: "90.50.00.0001",
    pass: "05.01",
    step: "return",
    holder: "Cursor-1",
    next: "a checker (not the builder) runs wf check 90.50.00.0001 1",
  },
  {
    page: "90.50.10.0403",
    pass: "05.01",
    step: "return",
    holder: "Cursor-1",
    next: "a checker (not the builder) runs wf check 90.50.10.0403 1",
  },
  {
    page: "90.50.10.0424",
    pass: "05.03",
    step: "return",
    holder: "Grok-5",
    next: "a checker (not the builder) runs wf check 90.50.10.0424 3",
  },
];

function openClaimsFromRows(rows) {
  const claims = [];
  for (const row of rows) {
    if (row.unreadable || !row.openClaims) continue;
    for (const c of row.openClaims) {
      claims.push({ page: row.address, pass: c.pass, step: c.step, holder: c.holder, next: c.next });
    }
  }
  return claims.sort(
    (a, b) => a.page.localeCompare(b.page) || a.pass.localeCompare(b.pass),
  );
}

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

const claims = openClaimsFromRows(payload.rows || []);
if (claims.length !== 3) {
  failMsg(`expected 3 claimed passes on fixture, got ${claims.length}`);
} else {
  pass("fixture has 3 claimed passes");
}

if (JSON.stringify(claims) !== JSON.stringify(EXPECTED_CLAIMS)) {
  failMsg("openClaims list mismatch vs expected fixture claims");
} else {
  pass("all three fixture claims match expected page, pass, step, holder, and next");
}

for (const c of claims) {
  if (typeof c.next !== "string" || !c.next.trim()) {
    failMsg(`${c.page} ${c.pass}: openClaim missing next sentence`);
  }
}
if (claims.length === 3 && claims.every((c) => typeof c.next === "string" && c.next.trim())) {
  pass("every openClaim carries a non-empty next sentence");
}

const claimsBlock = html.match(/id="claims-table"[\s\S]*?<\/table>/);
if (!claimsBlock) {
  failMsg("claims-table not found in index.html");
} else if (
  claimsBlock[0].includes("<th>Claimed by</th>") &&
  claimsBlock[0].includes("<th>Next</th>")
) {
  pass("claims table has Claimed by and Next column headers");
} else {
  failMsg("claims table missing Next column header");
}

if (html.includes("Passes with a claim (from log)")) {
  pass("claims section title unchanged");
} else failMsg("claims section title changed or missing");

if (boardJs.includes("c.next") && boardJs.includes('colspan="5"')) {
  pass("board.js renders claim next and empty-row colspan 5");
} else failMsg("board.js missing claim next render or colspan 5");

if (
  html.includes("<th>Lock held by</th>") &&
  html.includes('id="board-table"') &&
  !html.includes("<th>Held / lock</th>")
) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-claims-next: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);