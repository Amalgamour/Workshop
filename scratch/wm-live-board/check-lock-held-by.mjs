#!/usr/bin/env node
/**
 * Trial checks: lock-held-by groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { pagesByLockHeldByFromRows } from "./board-core.mjs";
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

const GROK5_LOCK_PAGE = "90.50.10.0424";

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

if (!payload.pagesByLockHeldBy) failMsg("payload missing pagesByLockHeldBy");
else {
  const expected = pagesByLockHeldByFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByLockHeldBy) !== JSON.stringify(expected)) {
    failMsg("pagesByLockHeldBy mismatch vs pagesByLockHeldByFromRows(rows)");
  } else {
    pass(
      `pagesByLockHeldBy matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  const byHolder = new Map(expected.groups.map((g) => [g.lockHeldBy, g.pages]));
  const grok5 = byHolder.get("Grok-5");
  const none = byHolder.get("none");

  if (expected.groups.length !== 2) {
    failMsg(`expected 2 lock-held-by groups on fixture, got ${expected.groups.length}`);
  } else pass("fixture has 2 lock-held-by groups");

  if (!grok5 || grok5.length !== 1 || grok5[0] !== GROK5_LOCK_PAGE) {
    failMsg(`Grok-5 group: expected ${GROK5_LOCK_PAGE}, got ${grok5?.join(", ") ?? "none"}`);
  } else pass(`Grok-5 group: ${grok5[0]}`);

  if (!none || none.length !== 15) {
    failMsg(`none group: expected 15 pages, got ${none?.length ?? 0}`);
  } else pass("none group: 15 pages");

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const label =
      typeof row.lockHeldBy === "string" && row.lockHeldBy.trim() ? row.lockHeldBy.trim() : "none";
    const group = byHolder.get(label);
    if (!group || !group.includes(row.address)) {
      failMsg(`${row.address}: lock-held-by group does not list this page (lockHeldBy=${label})`);
    }
  }
  pass("every readable row appears in its lock-held-by group");
}

if (
  html.includes("<strong>Pages by lock held by</strong>") &&
  html.includes('id="lock-held-by-list"')
) {
  pass("lock-held-by section present in index.html");
} else failMsg("lock-held-by section missing in index.html");

if (
  boardJs.includes("function renderPagesByLockHeldBy") &&
  boardJs.includes("data.pagesByLockHeldBy")
) {
  pass("board.js renders pagesByLockHeldBy from payload");
} else failMsg("board.js missing pagesByLockHeldBy render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-lock-held-by: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);