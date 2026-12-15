#!/usr/bin/env node
/**
 * Build touch-map JSON from reviewer notes markdown table (race1 format or round column).
 */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";

const { values } = parseArgs({
  options: {
    notes: { type: "string" },
    round: { type: "string" },
    out: { type: "string" },
  },
});

if (!values.notes) {
  console.error("Usage: notes-md-to-touch-map.mjs --notes FILE [--round N] --out FILE");
  process.exit(2);
}

const md = readFileSync(values.notes, "utf8");
const defaultRound = values.round ? Number(values.round) : 1;
const touches = [];

for (const line of md.split("\n")) {
  if (!line.startsWith("| N") && !line.startsWith("| R")) continue;
  if (line.includes("---")) continue;
  const cols = line.split("|").map((c) => c.trim()).filter(Boolean);
  if (cols.length < 4) continue;
  const id = cols[0];
  if (!/^[NR]\d+/.test(id)) continue;
  const anchor = cols[2].replace(/^`|`$/g, "");
  if (!anchor || anchor === "Anchor (quote)") continue;
  touches.push({
    note_id: id,
    round: defaultRound,
    anchor,
    instruction: cols[cols.length - 1] ?? "",
  });
}

const payload = { touches };
const json = JSON.stringify(payload, null, 2);
if (values.out) writeFileSync(values.out, json);
else console.log(json);