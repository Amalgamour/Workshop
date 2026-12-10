#!/usr/bin/env node
/**
 * Trial checks: Log column last-event kind (+ actor when present) matches each page log;
 * book columns, claims section, and sign-in list unchanged.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadBoardPayload } from "./load-board.mjs";
import { parseLogJsonl } from "./board-core.mjs";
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

function expectedLastEvent(events) {
  const last = events[events.length - 1];
  const kind = last.kind || "unknown";
  const actor =
    last && typeof last.actor === "string" && last.actor.trim() ? last.actor.trim() : null;
  return { kind, actor };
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

for (const row of payload.rows) {
  const found = pagePaths.find((p) => p.addr === row.address);
  if (!found) {
    failMsg(`${row.address}: no log file under pages root`);
    continue;
  }
  const parsed = parseLogJsonl(fs.readFileSync(found.logPath, "utf8"));
  if (parsed.error) {
    if (row.unreadable) pass(`${row.address}: unreadable row preserved`);
    else failMsg(`${row.address}: log parse error but row was readable`);
    continue;
  }
  if (row.unreadable) {
    failMsg(`${row.address}: unreadable in payload but log parses`);
    continue;
  }
  const exp = expectedLastEvent(parsed.events);
  const kindOk = row.lastEventKind === exp.kind;
  const actorOk = (row.lastEventActor || null) === exp.actor;
  if (kindOk && actorOk) {
    pass(`${row.address}: last event ${exp.kind}${exp.actor ? ` · ${exp.actor}` : ""}`);
  } else {
    failMsg(
      `${row.address}: last event payload kind=${row.lastEventKind} actor=${row.lastEventActor} vs log kind=${exp.kind} actor=${exp.actor}`,
    );
  }
}

if (html.includes("Sign-in is not secured.")) pass("sign-in banner still warns not secured");
else failMsg("missing Sign-in is not secured banner");

if (html.includes("Who is looking (local name)")) pass("local display name label unchanged");
else failMsg("missing Who is looking (local name) label");

if (html.includes("Names in wf page logs") && html.includes("log-actors")) {
  pass("wf log actors sign-in list unchanged");
} else failMsg("sign-in wf log actors list missing or changed");

if (!html.includes("<th>Held / lock</th>") && html.includes("<th>Claimed by</th>") && html.includes("<th>Lock held by</th>")) {
  pass("book table still has separate Claimed by and Lock held by columns");
} else failMsg("book table columns not as expected");

if (html.includes("Passes with a claim (from log)")) {
  pass("claims section title unchanged");
} else failMsg("claims section title changed or missing");

if (boardJs.includes("function logCell") && boardJs.includes("lastEventKind")) {
  pass("board.js renders last-event line in Log column");
} else failMsg("board.js missing last-event render");

if (boardJs.includes("renderLogActors") && boardJs.includes("data.logActors")) {
  pass("board still renders logActors from payload");
} else failMsg("board.js missing logActors render path");

console.log(`check-last-event: ${ok} ok, ${fail} fail`);
process.exit(fail ? 1 : 0);