#!/usr/bin/env node
/**
 * Trial checks: distinct-log-roles groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  distinctLogActorCountFromRow,
  distinctLogKindCountFromRow,
  distinctLogRoleCountFromRow,
  logRolesFromEvents,
  pagesByDistinctLogDatesFromRows,
  pagesByDistinctLogRolesFromRows,
  parseLogJsonl,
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
  4: ["90.50.00.0001", "90.50.10.0403"],
  5: [
    "90.50.10.0404",
    "90.50.10.0407",
    "90.50.10.0408",
    "90.50.10.0415",
    "90.50.10.0416",
    "90.50.10.0419",
    "90.50.10.0423",
    "90.50.10.0701",
    "90.50.10.0702",
    "90.50.10.0703",
    "90.50.10.0704",
    "90.50.10.0705",
  ],
  6: ["90.50.10.0424"],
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

if (!payload.pagesByDistinctLogRoles) failMsg("payload missing pagesByDistinctLogRoles");
else {
  const expected = pagesByDistinctLogRolesFromRows(payload.rows);
  if (JSON.stringify(payload.pagesByDistinctLogRoles) !== JSON.stringify(expected)) {
    failMsg("pagesByDistinctLogRoles mismatch vs pagesByDistinctLogRolesFromRows(rows)");
  } else {
    pass(
      `pagesByDistinctLogRoles matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  if (expected.unreadablePages !== 0) {
    failMsg(`expected 0 unreadable pages on fixture, got ${expected.unreadablePages}`);
  } else pass("fixture unreadable pages: 0");

  const byCount = new Map(expected.groups.map((g) => [g.distinctLogRoleCount, g.pages]));
  if (expected.groups.length !== Object.keys(FIXTURE_GROUPS).length) {
    failMsg(
      `expected ${Object.keys(FIXTURE_GROUPS).length} distinct-log-roles groups on fixture, got ${expected.groups.length}`,
    );
  } else pass(`fixture has ${Object.keys(FIXTURE_GROUPS).length} distinct-log-roles groups`);

  for (const [countKey, pages] of Object.entries(FIXTURE_GROUPS)) {
    const distinctLogRoleCount = Number(countKey);
    const got = byCount.get(distinctLogRoleCount);
    const expSorted = [...pages].sort();
    if (!got || JSON.stringify(got) !== JSON.stringify(expSorted)) {
      failMsg(
        `${countKey} distinct-log-roles group mismatch: expected ${expSorted.join(", ")}, got ${got?.join(", ") ?? "none"}`,
      );
    } else pass(`${countKey} distinct log role(s) group: ${got.length} pages`);
  }

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const distinctLogRoleCount = distinctLogRoleCountFromRow(row);
    const group = byCount.get(distinctLogRoleCount);
    if (!group || !group.includes(row.address)) {
      failMsg(
        `${row.address}: distinct-log-roles group does not list this page (distinctLogRoleCount=${distinctLogRoleCount})`,
      );
    }
  }
  pass("every readable row appears in its distinct-log-roles group");

  const row0426 = payload.rows.find((r) => r.address === "90.50.10.0426");
  if (distinctLogRoleCountFromRow(row0426) !== 2) {
    failMsg("90.50.10.0426 distinct log role count expected 2");
  } else if (distinctLogActorCountFromRow(row0426) !== 2) {
    failMsg("90.50.10.0426 distinct log actor count expected 2 (sanity: roles ≠ actors)");
  } else {
    const logPath = pagePaths.find((p) => p.addr === "90.50.10.0426")?.logPath;
    if (logPath) {
      const roles = logRolesFromEvents(parseLogJsonl(fs.readFileSync(logPath, "utf8")).events);
      const expRoles = ["person", "prime"];
      if (JSON.stringify(roles) !== JSON.stringify(expRoles)) {
        failMsg(`90.50.10.0426 roles expected ${expRoles.join(", ")}, got ${roles.join(", ")}`);
      } else pass("90.50.10.0426 has 2 distinct log roles (person, prime), 2 distinct log actors");
    } else failMsg("90.50.10.0426 fixture log path missing");
  }

  const row0001 = payload.rows.find((r) => r.address === "90.50.00.0001");
  if (distinctLogRoleCountFromRow(row0001) !== 4) {
    failMsg("90.50.00.0001 distinct log role count expected 4");
  } else if (distinctLogKindCountFromRow(row0001) !== 7) {
    failMsg("90.50.00.0001 distinct log kind count expected 7 (sanity: roles ≠ kinds)");
  } else pass("90.50.00.0001 has 4 distinct log roles (builder, person, prime, tool), 7 distinct kinds");

  const row0424 = payload.rows.find((r) => r.address === "90.50.10.0424");
  if (distinctLogRoleCountFromRow(row0424) !== 6) {
    failMsg("90.50.10.0424 distinct log role count expected 6");
  } else {
    const logPath = pagePaths.find((p) => p.addr === "90.50.10.0424")?.logPath;
    if (logPath) {
      const roles = logRolesFromEvents(parseLogJsonl(fs.readFileSync(logPath, "utf8")).events);
      if (!roles.includes("worker")) {
        failMsg("90.50.10.0424 expected role worker among distinct log roles");
      } else pass("90.50.10.0424 has 6 distinct log roles including worker");
    } else failMsg("90.50.10.0424 fixture log path missing");
  }
}

if (
  JSON.stringify(pagesByDistinctLogDatesFromRows(payload.rows)) ===
  JSON.stringify(payload.pagesByDistinctLogDates)
) {
  pass("pagesByDistinctLogDatesFromRows still matches payload");
} else failMsg("pagesByDistinctLogDatesFromRows regression vs payload");

if (
  html.includes("<strong>Pages by distinct log roles</strong>") &&
  html.includes('id="distinct-log-roles-list"')
) {
  pass("distinct-log-roles section present in index.html");
} else failMsg("distinct-log-roles section missing in index.html");

if (
  boardJs.includes("function renderPagesByDistinctLogRoles") &&
  boardJs.includes("data.pagesByDistinctLogRoles")
) {
  pass("board.js renders pagesByDistinctLogRoles from payload");
} else failMsg("board.js missing pagesByDistinctLogRoles render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-distinct-roles: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);