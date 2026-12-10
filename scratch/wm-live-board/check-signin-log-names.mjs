#!/usr/bin/env node
/**
 * Trial checks: wf log actor list for sign-in, unsecured local name unchanged,
 * book columns and claims section copy preserved.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadBoardPayload } from "./load-board.mjs";
import { logActorsFromEvents, parseLogJsonl } from "./board-core.mjs";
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

const payload = loadBoardPayload();
if (!Array.isArray(payload.logActors)) {
  failMsg("loadBoardPayload() missing logActors array");
} else {
  const { root } = resolvePagesRoot();
  const expected = new Set();
  for (const { logPath } of listPageLogPaths(root)) {
    const parsed = parseLogJsonl(fs.readFileSync(logPath, "utf8"));
    if (parsed.error) continue;
    for (const a of logActorsFromEvents(parsed.events)) expected.add(a);
  }
  const expectedSorted = [...expected].sort((a, b) => a.localeCompare(b));
  const same =
    payload.logActors.length === expectedSorted.length &&
    payload.logActors.every((v, i) => v === expectedSorted[i]);
  if (same) pass(`logActors match page logs (${payload.logActors.length} names)`);
  else {
    failMsg(
      `logActors mismatch: payload [${payload.logActors.join(", ")}] vs expected [${expectedSorted.join(", ")}]`,
    );
  }
}

if (html.includes("Sign-in is not secured.")) pass("sign-in banner still warns not secured");
else failMsg("missing Sign-in is not secured banner");

if (html.includes("Who is looking (local name)")) pass("local display name label unchanged");
else failMsg("missing Who is looking (local name) label");

if (html.includes("Names in wf page logs") && html.includes("log.jsonl")) {
  pass("wf log actors label distinguishes from local name");
} else failMsg("missing wf log actors label in sign-in section");

if (!html.includes("<th>Held / lock</th>") && html.includes("<th>Claimed by</th>") && html.includes("<th>Lock held by</th>")) {
  pass("book table still has separate Claimed by and Lock held by columns");
} else failMsg("book table columns not as expected");

if (html.includes("Passes with a claim (from log)")) {
  pass("claims section title unchanged");
} else failMsg("claims section title changed or missing");

if (boardJs.includes('localStorage.setItem(STORAGE_KEY') && !boardJs.match(/fetch\s*\([^)]*POST/i)) {
  pass("local sign-in uses localStorage only (no POST)");
} else failMsg("board.js may write sign-in outside localStorage");

if (boardJs.includes("renderLogActors") && boardJs.includes("data.logActors")) {
  pass("board renders logActors from payload");
} else failMsg("board.js missing logActors render path");

if (
  !boardJs.includes("fetch(") ||
  (!boardJs.includes('method: "POST"') && !boardJs.includes("method:'POST'") && !boardJs.includes('method: `POST`'))
) {
  pass("board.js does not POST (no log writes from the UI)");
} else failMsg("board.js uses fetch POST");

console.log(`check-signin-log-names: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);