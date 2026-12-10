#!/usr/bin/env node
/** Compare live book rows against wf board reference (step + claimed by + lock + next). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { loadBoardPayload } from "./load-board.mjs";

const ROOT = path.dirname(fileURLToPath(import.meta.url));
const data = loadBoardPayload();
const refPath = path.join(ROOT, "fixture", "wf-board-reference.txt");
const ref = fs.readFileSync(refPath, "utf8");

function parseRefLine(line) {
  const m = line.match(
    /^  (\S+)\s+(.+?)\s+entries (\d+), last ([^|]+)\| claimed by (\S+) \|(?: lock held by (\S+) \|)? step (\S+) \| next: (.+?) \|/,
  );
  if (!m) return null;
  return {
    address: m[1],
    claimedBy: m[5],
    lockHeldBy: m[6] || null,
    step: m[7],
    next: m[8].trim(),
  };
}

const refByAddr = new Map();
for (const line of ref.split("\n")) {
  const p = parseRefLine(line);
  if (p) refByAddr.set(p.address, p);
}

let ok = 0;
let fail = 0;
for (const row of data.rows) {
  const r = refByAddr.get(row.address);
  if (!r) {
    console.error(`FAIL ${row.address}: missing from wf reference`);
    fail++;
    continue;
  }
  if (row.unreadable) {
    console.error(`FAIL ${row.address}: unreadable but wf had a line`);
    fail++;
    continue;
  }
  const issues = [];
  if (row.claimedBy !== r.claimedBy) issues.push(`claimed ${row.claimedBy} vs ${r.claimedBy}`);
  if (row.step !== r.step) issues.push(`step ${row.step} vs ${r.step}`);
  if (row.next !== r.next) issues.push(`next mismatch`);
  if ((row.lockHeldBy || null) !== r.lockHeldBy) {
    issues.push(`lock ${row.lockHeldBy || "none"} vs ${r.lockHeldBy || "none"}`);
  }
  if (issues.length) {
    console.error(`FAIL ${row.address}: ${issues.join("; ")}`);
    fail++;
  } else {
    ok++;
  }
}
console.log(
  `check-board: ${ok} ok, ${fail} fail, ${data.rows.length} rows (${data.meta.sourceLabel})`,
);
process.exit(fail ? 1 : 0);