#!/usr/bin/env node
/**
 * Dry-run race2 toolchain on race1 inputs (single round: 02 → 03).
 */
import { spawnSync } from "node:child_process";
import { readFileSync, mkdirSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const benchRedraft = join(dirname(fileURLToPath(import.meta.url)), "..");
const repo = join(benchRedraft, "..", "..");
const race = join(benchRedraft, "race");
const tmp = join(benchRedraft, "race2", "dry-run-tmp");
const root = benchRedraft;
mkdirSync(tmp, { recursive: true });

const base = join(race, "draft-02-base.md");
const keepersMd = join(root, "keepers-draft02.md");
const notesMd = join(root, "notes-draft02.md");
const touchOut = join(tmp, "touch-map-r1.json");
const keepersJson = join(tmp, "keepers.json");

function run(cmd, args) {
  const r = spawnSync(cmd, args, { encoding: "utf8", cwd: repo });
  if (r.status !== 0) {
    console.error(r.stderr || r.stdout);
    process.exit(r.status || 1);
  }
  return r.stdout;
}

const scripts = join(root, "scripts");
run("node", [join(scripts, "keepers-md-to-json.mjs"), "--keepers", keepersMd, "--out", keepersJson]);
run("node", [join(scripts, "notes-md-to-touch-map.mjs"), "--notes", notesMd, "--round", "1", "--out", touchOut]);

const summary = { dry_run: "race1", tools: [] };

for (const label of ["X", "Y"]) {
  const cand = join(race, `draft-03-${label}.md`);
  const keeperOut = join(tmp, `keepers-${label}.json`);
  const readOut = join(tmp, `readability-${label}.json`);
  const unaskedOut = join(tmp, `unasked-${label}.json`);

  const keeperJson = run("node", [
    join(scripts, "match-passages.mjs"),
    "--baseline", base,
    "--keepers", keepersJson,
    "--candidate", cand,
    "--out", keeperOut,
  ]);
  const readJson = run("node", [join(scripts, "scan-readability.mjs"), "--file", cand, "--out", readOut]);
  const unaskedJson = run("node", [
    join(scripts, "diff-touch-map.mjs"),
    "--prev", base,
    "--next", cand,
    "--touch-map", touchOut,
    "--round", "1",
    "--out", unaskedOut,
  ]);

  summary.tools.push({
    label,
    keepers: JSON.parse(readFileSync(keeperOut, "utf8")).tallies,
    readability: JSON.parse(readFileSync(readOut, "utf8")).tallies,
    unasked_count: JSON.parse(readFileSync(unaskedOut, "utf8")).unasked_count,
  });
}

const cumOut = join(tmp, "cumulative-X.json");
run("node", [
  join(scripts, "cumulative-track.mjs"),
  "--base", base,
  "--final", join(race, "draft-03-X.md"),
  "--keepers", keepersJson,
  "--drafts", `${base},${join(race, "draft-03-X.md")}`,
  "--out", cumOut,
]);
summary.cumulative_X = JSON.parse(readFileSync(cumOut, "utf8")).keeper_tallies;

const reportPath = join(root, "race2", "dry-run-race1-output.json");
writeFileSync(reportPath, JSON.stringify(summary, null, 2));

console.log(JSON.stringify(summary, null, 2));
console.error(`Wrote ${reportPath}`);