#!/usr/bin/env node
/**
 * Trial checks: last-event-actor groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { pagesByLastEventActorFromRows } from "./board-core.mjs";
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
  "Grok-5": ["90.50.10.0424"],
  matthew: ["90.50.10.0423"],
  prima: [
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
  wf: ["90.50.00.0001", "90.50.10.0403"],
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

if (!payload.pagesByLastEventActor) failMsg("payload missing pagesByLastEventActor");
else {
  const expected = pagesByLastEventActorFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByLastEventActor) !== JSON.stringify(expected)) {
    failMsg("pagesByLastEventActor mismatch vs pagesByLastEventActorFromRows(rows)");
  } else {
    pass(
      `pagesByLastEventActor matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byActor = new Map(expected.groups.map((g) => [g.lastEventActor, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} last-event-actor groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} last-event-actor groups`);

  for (const [actor, pages] of Object.entries(FIXTURE_GROUPS)) {
    const got = byActor.get(actor);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(`${actor} group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`);
    } else pass(`${actor} group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const label =
      typeof row.lastEventActor === "string" && row.lastEventActor.trim()
        ? row.lastEventActor.trim()
        : "none";
    const group = byActor.get(label);
    if (!group || !group.includes(row.address)) {
      failMsg(`${row.address}: last-event-actor group does not list this page (lastEventActor=${label})`);
    }
  }
  pass("every readable row appears in its last-event-actor group");
}

if (
  html.includes("<strong>Pages by last event actor</strong>") &&
  html.includes('id="last-event-actor-list"')
) {
  pass("last-event-actor section present in index.html");
} else failMsg("last-event-actor section missing in index.html");

if (
  boardJs.includes("function renderPagesByLastEventActor") &&
  boardJs.includes("data.pagesByLastEventActor")
) {
  pass("board.js renders pagesByLastEventActor from payload");
} else failMsg("board.js missing pagesByLastEventActor render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-last-event-actor: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);