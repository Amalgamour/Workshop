#!/usr/bin/env node
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";

const { values } = parseArgs({
  options: { keepers: { type: "string" }, out: { type: "string" } },
});

if (!values.keepers) {
  console.error("Usage: keepers-md-to-json.mjs --keepers FILE --out FILE");
  process.exit(2);
}

const md = readFileSync(values.keepers, "utf8");
const keepers = [];
const re = /\| (K\d+) \| `([^`]+)` \|/g;
let m;
while ((m = re.exec(md))) {
  keepers.push({ id: m[1], text: m[2] });
}

writeFileSync(values.out, JSON.stringify({ keepers }, null, 2));
console.error(`Wrote ${keepers.length} keepers to ${values.out}`);