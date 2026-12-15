#!/usr/bin/env node
/**
 * Keeper / anchor passage matcher for redraft benchmark.
 * No npm deps. Token bigram Jaccard on normalized text.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";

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

function normalize(s) {
  return s
    .normalize("NFC")
    .replace(/[\u2018\u2019]/g, "'")
    .replace(/[\u201C\u201D]/g, '"')
    .replace(/\[([^\]]+)\]\([^)]+\)/g, "$1")
    .replace(/`([^`]+)`/g, "$1")
    .replace(/\s+/g, " ")
    .trim()
    .toLowerCase();
}

function bigrams(s) {
  const set = new Set();
  const t = s.replace(/[^a-z0-9']+/g, " ").trim();
  if (t.length < 2) return set;
  for (let i = 0; i < t.length - 1; i++) {
    set.add(t.slice(i, i + 2));
  }
  return set;
}

function jaccard(a, b) {
  const A = bigrams(a);
  const B = bigrams(b);
  if (!A.size && !B.size) return 1;
  let inter = 0;
  for (const x of A) if (B.has(x)) inter++;
  const union = A.size + B.size - inter;
  return union ? inter / union : 0;
}

/** Best score of passage against sliding windows in haystack (by char length). */
function bestWindowScore(passage, haystackNorm) {
  const p = normalize(passage);
  if (!p) return { score: 0, excerpt: "" };
  const h = haystackNorm;
  if (h.includes(p)) return { score: 1, excerpt: passage };
  const len = p.length;
  if (len > h.length) {
    return { score: jaccard(p, h), excerpt: h.slice(0, 200) };
  }
  let best = 0;
  let bestEx = "";
  const step = Math.max(1, Math.floor(len / 8));
  for (let i = 0; i <= h.length - len; i += step) {
    const w = h.slice(i, i + len);
    const s = jaccard(p, w);
    if (s > best) {
      best = s;
      bestEx = w;
    }
  }
  return { score: best, excerpt: bestEx };
}

function grade(score) {
  if (score >= 0.92) return "KEPT";
  if (score >= 0.75) return "CHANGED";
  return "LOST";
}

const baselinePath = values.baseline ?? positionals[0];
const keepersPath = values.keepers;
const candidatePath = values.candidate ?? positionals[2];
const anchorText = values.anchor;

if (!baselinePath || !candidatePath) usage();

const baselineRaw = readFileSync(baselinePath, "utf8");
const candidateRaw = readFileSync(candidatePath, "utf8");
const candidateNorm = normalize(candidateRaw);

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