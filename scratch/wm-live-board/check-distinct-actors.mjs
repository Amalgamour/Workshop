#!/usr/bin/env node
/**
 * Trial checks: distinct-log-actors groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  distinctLogActorCountFromRow,
  pagesByClaimEntryCountFromRows,
  pagesByDistinctLogActorsFromRows,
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
  2: ["90.50.10.0426"],
  4: [
    "90.50.00.0001",
    "90.50.10.0403",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0419",
    "90.50.10.0423",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
  5: ["90.50.10.0407", "90.50.10.0424", "90.50.10.0703"],
  6: ["90.50.10.0404", "90.50.10.0702"],
  7: ["90.50.10.0701"],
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

if (!payload.pagesByDistinctLogActors) failMsg("payload missing pagesByDistinctLogActors");
else {
  const expected = pagesByDistinctLogActorsFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByDistinctLogActors) !== JSON.stringify(expected)) {
    failMsg("pagesByDistinctLogActors mismatch vs pagesByDistinctLogActorsFromRows(rows)");
  } else {
    pass(
      `pagesByDistinctLogActors matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.distinctLogActorCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} distinct-log-actors groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} distinct-log-actors groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const count = Number(countKey);
    const got = byCount.get(count);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} distinct-log-actors group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} distinct-log-actors group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const distinctLogActorCount = distinctLogActorCountFromRow(row);
    const group = byCount.get(distinctLogActorCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: distinct-log-actors group does not list this page (distinctLogActorCount=${distinctLogActorCount})`,
      );
    }
  }
  pass("every readable row appears in its distinct-log-actors group");

  const row0701 = payload.rows.find((r) => r.address === "90.50.10.0701");
  if (distinctLogActorCountFromRow(row0701) !== 7) {
    failMsg("90.50.10.0701 distinct log actor count expected 7");
  } else if (row0701?.claimedBy !== "none") {
    failMsg("90.50.10.0701 claimed by expected none (sanity)");
  } else pass("90.50.10.0701 has 7 distinct log actors and claimed by none");

  const row0426 = payload.rows.find((r) => r.address === "90.50.10.0426");
  if (distinctLogActorCountFromRow(row0426) !== 2) {
    failMsg("90.50.10.0426 distinct log actor count expected 2");
  } else if (row0426?.claimedBy !== "none") {
    failMsg("90.50.10.0426 claimed by expected none (sanity)");
  } else pass("90.50.10.0426 has 2 distinct log actors (Claude and matthew)");
}

if (
  JSON.stringify(pagesByClaimEntryCountFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByClaimEntryCount)
) {
  pass("pagesByClaimEntryCountFromRows still matches payload");
} else failMsg("pagesByClaimEntryCountFromRows regression vs payload");

if (
  html.includes("<strong>Pages by distinct log actors</strong>") &&
  html.includes('id="distinct-log-actors-list"')
) {
  pass("distinct-log-actors section present in index.html");
} else failMsg("distinct-log-actors section missing in index.html");

if (
  boardJs.includes("function renderPagesByDistinctLogActors") &&
  boardJs.includes("data.pagesByDistinctLogActors")
) {
  pass("board.js renders pagesByDistinctLogActors from payload");
} else failMsg("board.js missing pagesByDistinctLogActors render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-distinct-actors: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);