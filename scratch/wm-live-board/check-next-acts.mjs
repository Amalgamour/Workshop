#!/usr/bin/env node
/**
 * Trial checks: next-act groups on readable book rows; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { nextActsFromRows, normalizeNextActKind } from "./board-core.mjs";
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

const CHECKER_KIND = "a checker (not the builder) runs wf check";
const ISSUE_KIND = "Prime issues it: wf issue --as Claude";
const DRAFT_KIND = "Prime writes a 06 note, then wf draft";

const CHECKER_PAGES = ["90.50.00.0001", "90.50.10.0403", "90.50.10.0424"];
const ISSUE_PAGES = ["90.50.10.0426"];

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

if (!payload.nextActs) failMsg("payload missing nextActs");
else {
  const expected = nextActsFromRows(payload.rows);
  if (JSON.stringify(payload.nextActs) !== JSON.stringify(expected)) {
    failMsg("nextActs mismatch vs nextActsFromRows(rows)");
  } else {
    pass(
      `nextActs matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
  }

  const byKind = new Map(expected.groups.map((g) => [g.kind, g.pages]));
  const checker = byKind.get(CHECKER_KIND);
  const issue = byKind.get(ISSUE_KIND);
  const draft = byKind.get(DRAFT_KIND);

  if (expected.groups.length !== 3) {
    failMsg(`expected 3 next-act groups on fixture, got ${expected.groups.length}`);
  } else pass("fixture has 3 next-act groups");

  if (!checker || checker.length !== 3) {
    failMsg(`checker group: expected 3 pages, got ${checker?.length ?? 0}`);
  } else if (JSON.stringify(checker) !== JSON.stringify([...CHECKER_PAGES].sort())) {
    failMsg("checker group page list mismatch");
  } else pass(`checker group: ${checker.join(", ")}`);

  if (!issue || issue.length !== 1 || issue[0] !== ISSUE_PAGES[0]) {
    failMsg(`issue group: expected ${ISSUE_PAGES[0]}, got ${issue?.join(", ") ?? "none"}`);
  } else pass(`issue group: ${issue[0]}`);

  if (!draft || draft.length !== 12) {
    failMsg(`draft group: expected 12 pages, got ${draft?.length ?? 0}`);
  } else pass(`draft group: 12 pages`);

  for (const row of payload.rows) {
    if (row.unreadable) continue;
    const kind = normalizeNextActKind(row.next);
    const group = byKind.get(kind);
    if (!group || !group.includes(row.address)) {
      failMsg(`${row.address}: next-act group does not list this page`);
    }
  }
  pass("every readable row appears in its next-act group");
}

if (html.includes("<strong>Pages by next act</strong>") && html.includes('id="next-acts-list"')) {
  pass("next-acts section present in index.html");
} else failMsg("next-acts section missing in index.html");

if (boardJs.includes("function renderNextActs") && boardJs.includes("data.nextActs")) {
  pass("board.js renders nextActs from payload");
} else failMsg("board.js missing nextActs render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

console.log(`check-next-acts: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);