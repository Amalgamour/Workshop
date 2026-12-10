#!/usr/bin/env node
/**
 * Trial checks: last-event-kind groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { pagesByLastEventKindFromRows } from "./board-core.mjs";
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
  close: [
    "90.50.10.0404",
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0419",
    "90.50.10.0701",
    "90.50.10.0702",
    "90.50.10.0703",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
  elevate: ["90.50.00.0001", "90.50.10.0403"],
  grant: ["90.50.10.0423"],
  pack: ["90.50.10.0426"],
  return: ["90.50.10.0424"],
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

if (!payload.pagesByLastEventKind) failMsg("payload missing pagesByLastEventKind");
else {
  const expected = pagesByLastEventKindFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByLastEventKind) !== JSON.stringify(expected)) {
    failMsg("pagesByLastEventKind mismatch vs pagesByLastEventKindFromRows(rows)");
  } else {
    pass(
      `pagesByLastEventKind matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byKind = new Map(expected.groups.map((g) => [g.lastEventKind, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} last-event-kind groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} last-event-kind groups`);

  for (const [kind, pages] of Object.entries(FIXTURE_GROUPS)) {
    const got = byKind.get(kind);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(`${kind} group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`);
    } else pass(`${kind} group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const label =
      typeof row.lastEventKind === "string" && row.lastEventKind.trim()
        ? row.lastEventKind.trim()
        : "unknown";
    const group = byKind.get(label);
    if (!group || !group.includes(row.address)) {
      failMsg(`${row.address}: last-event-kind group does not list this page (lastEventKind=${label})`);
    }
  }
  pass("every readable row appears in its last-event-kind group");
}

if (
  html.includes("<strong>Pages by last event kind</strong>") &&
  html.includes('id="last-event-kind-list"')
) {
  pass("last-event-kind section present in index.html");
} else failMsg("last-event-kind section missing in index.html");

if (
  boardJs.includes("function renderPagesByLastEventKind") &&
  boardJs.includes("data.pagesByLastEventKind")
) {
  pass("board.js renders pagesByLastEventKind from payload");
} else failMsg("board.js missing pagesByLastEventKind render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-last-event-kind: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);