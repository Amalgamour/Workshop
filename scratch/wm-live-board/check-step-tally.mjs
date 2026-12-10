#!/usr/bin/env node
/**
 * Trial checks: step tally sums book row counts and pages-by-step; UI wiring present.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import {
  PASS_COUNT_KEYS,
  stepTallyFromRows,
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

function tallyFromRowsIndependent(rows) {
  const passCounts = Object.fromEntries(PASS_COUNT_KEYS.map((k) => [k, 0]));
  const pagesByStep = new Map();
  let readablePages = 0;
  let unreadablePages = 0;
  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const step = row.step ?? "none";
    pagesByStep.set(step, (pagesByStep.get(step) || 0) + 1);
    if (row.counts) {
      for (const k of PASS_COUNT_KEYS) passCounts[k] += row.counts[k] || 0;
    }
  }
  return {
    passCounts,
    pagesByStep: Object.fromEntries(
      [...pagesByStep.entries()].sort(([a], [b]) => a.localeCompare(b)),
    ),
    readablePages,
    unreadablePages,
  };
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

if (!payload.tally) failMsg("payload missing tally");
else {
  const expected = stepTallyFromRows(payload.rows);
  const alt = tallyFromRowsIndependent(payload.rows);
  for (const k of PASS_COUNT_KEYS) {
    if (payload.tally.passCounts[k] !== expected.passCounts[k]) {
      failMsg(`tally passCounts.${k} mismatch vs stepTallyFromRows`);
    }
  }
  const stepsMatch =
    JSON.stringify(payload.tally.pagesByStep) === JSON.stringify(expected.pagesByStep);
  if (!stepsMatch) failMsg("tally pagesByStep mismatch vs stepTallyFromRows");
  if (payload.tally.readablePages !== expected.readablePages) {
    failMsg("tally readablePages mismatch");
  }
  if (payload.tally.unreadablePages !== expected.unreadablePages) {
    failMsg("tally unreadablePages mismatch");
  }
  if (JSON.stringify(expected) !== JSON.stringify(alt)) {
    failMsg("stepTallyFromRows disagrees with independent rollup");
  } else {
    pass(
      `tally matches rows: ${expected.readablePages} readable, ${expected.unreadablePages} unreadable`,
    );
    const pc = expected.passCounts;
    pass(
      `pass counts draft=${pc.draft} packed=${pc.packed} ready=${pc.ready} open=${pc.open} return=${pc.return} review=${pc.review} closed=${pc.closed}`,
    );
    const pbs = Object.entries(expected.pagesByStep)
      .map(([s, n]) => `${s}=${n}`)
      .join(", ");
    pass(`pages by step: ${pbs || "(none)"}`);
  }
}

if (html.includes("<strong>Pass counts</strong>") && html.includes("<strong>Pages by current step</strong>")) {
  pass("tally section labels present in index.html");
} else failMsg("tally section labels missing");

if (html.includes('id="tally-pass-counts"') && html.includes('id="tally-pages-by-step"')) {
  pass("tally DL targets present");
} else failMsg("tally DL targets missing");

if (boardJs.includes("function renderStepTally") && boardJs.includes("data.tally")) {
  pass("board.js renders tally from payload");
} else failMsg("board.js missing tally render path");

if (html.includes("<th>Page</th>") && html.includes("<th>Step</th>") && !html.includes("<th>Held / lock</th>")) {
  pass("book table columns unchanged");
} else failMsg("book table columns changed unexpectedly");

if (html.includes("Passes with a claim (from log)")) pass("claims section title unchanged");
else failMsg("claims section title changed");

console.log(`check-step-tally: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);