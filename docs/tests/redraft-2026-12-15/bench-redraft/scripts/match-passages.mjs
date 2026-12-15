#!/usr/bin/env node
/**
 * Keeper / anchor passage matcher for redraft benchmark.
 * No npm deps. Token bigram Jaccard on normalized text.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import { normalize, bestWindowScore, gradeKeeper as grade } from "./lib/text-match.mjs";

const { values, positionals } = parseArgs({
  options: {
    baseline: { type: "string" },
    keepers: { type: "string" },
    candidate: { type: "string" },
    anchor: { type: "string" },
    out: { type: "string" },
  },
  allowPositionals: true,
});

function usage() {
  console.error(`Usage:
  match-passages.mjs --baseline FILE --keepers FILE --candidate FILE [--out FILE]
  match-passages.mjs --baseline FILE --anchor TEXT --candidate FILE`);
  process.exit(2);
}

const baselinePath = values.baseline ?? positionals[0];
const keepersPath = values.keepers;
const candidatePath = values.candidate ?? positionals[2];
const anchorText = values.anchor;

if (!baselinePath || !candidatePath) usage();

const baselineRaw = readFileSync(baselinePath, "utf8");
const candidateRaw = readFileSync(candidatePath, "utf8");
const candidateNorm = normalize(candidateRaw); // eslint: used only for anchor mode single-arg bestWindowScore

if (anchorText) {
  const { score, excerpt } = bestWindowScore(anchorText, candidateNorm);
  console.log(JSON.stringify({ anchor: anchorText.slice(0, 80), score, grade: grade(score), excerpt_found: excerpt.slice(0, 200) }, null, 2));
  process.exit(0);
}

if (!keepersPath) usage();

let keepers;
try {
  keepers = JSON.parse(readFileSync(keepersPath, "utf8")).keepers;
} catch (e) {
  console.error("keepers file must be JSON: { \"keepers\": [ { \"id\", \"text\" } ] }");
  process.exit(1);
}

const results = [];
const tallies = { KEPT: 0, CHANGED: 0, LOST: 0 };

for (const k of keepers) {
  const { score, excerpt } = bestWindowScore(k.text, candidateNorm);
  const g = grade(score);
  tallies[g]++;
  results.push({
    id: k.id,
    grade: g,
    score: Math.round(score * 1000) / 1000,
    excerpt_baseline: k.text.slice(0, 240),
    excerpt_found: excerpt.slice(0, 240),
    section_hint: k.section_hint ?? null,
  });
}

const payload = { baseline: baselinePath, candidate: candidatePath, tallies, results };
const out = JSON.stringify(payload, null, 2);
if (values.out) writeFileSync(values.out, out);
else console.log(out);