#!/usr/bin/env node
/**
 * Find candidate unasked changes between prev and next draft using touch-map protected spans.
 * Only changes inside a note's anchor window for THAT round count as asked.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import {
  normalize,
  jaccard,
  findAnchorSpan,
  expandToParagraph,
} from "./lib/text-match.mjs";

const { values } = parseArgs({
  options: {
    prev: { type: "string" },
    next: { type: "string" },
    "touch-map": { type: "string" },
    round: { type: "string" },
    out: { type: "string" },
  },
});

if (!values.prev || !values.next || !values["touch-map"]) {
  console.error(`Usage: diff-touch-map.mjs --prev FILE --next FILE --touch-map FILE [--round N] [--out FILE]`);
  process.exit(2);
}

const roundFilter = values.round ? Number(values.round) : null;
const prev = readFileSync(values.prev, "utf8");
const next = readFileSync(values.next, "utf8");
const map = JSON.parse(readFileSync(values["touch-map"], "utf8"));
const touches = map.touches || map.entries || [];

/** Protected intervals in prev text for this round. */
const protectedRanges = [];
for (const t of touches) {
  if (roundFilter != null && t.round != null && Number(t.round) !== roundFilter) continue;
  const anchor = t.anchor || t.anchor_text;
  if (!anchor) continue;
  const span = findAnchorSpan(prev, anchor);
  if (!span) {
    protectedRanges.push({ id: t.note_id || t.id, missing_anchor: true, anchor: anchor.slice(0, 60) });
    continue;
  }
  const [s, e] = expandToParagraph(prev, span[0], span[1], t.pad_chars ?? 200);
  protectedRanges.push({ id: t.note_id || t.id, start: s, end: e });
}

function inProtected(charIndex) {
  return protectedRanges.some((r) => r.start != null && charIndex >= r.start && charIndex <= r.end);
}

/** Sentence-like chunks for diff heuristics */
function sentences(md) {
  const flat = md.replace(/\n+/g, " ");
  return flat
    .split(/(?<=[.!?])\s+/)
    .map((s) => s.trim())
    .filter((s) => s.length > 20);
}

const prevS = sentences(prev);
const nextS = sentences(next);
const prevN = new Set(prevS.map(normalize));

const unasked = [];
for (const s of nextS) {
  const n = normalize(s);
  if (prevN.has(n)) continue;
  let asked = false;
  for (const p of prevS) {
    if (jaccard(n, normalize(p)) >= 0.92) {
      asked = true;
      break;
    }
  }
  if (asked) continue;
  const idx = next.indexOf(s.slice(0, Math.min(40, s.length)));
  if (idx >= 0 && inProtected(idx)) continue;
  unasked.push({ kind: "insertion", excerpt: s.slice(0, 240) });
}

// Removals outside protected (material sentences in prev gone in next)
const nextN = new Set(nextS.map(normalize));
for (const s of prevS) {
  const n = normalize(s);
  if (nextN.has(n)) continue;
  let stillThere = false;
  for (const t of nextS) {
    if (jaccard(n, normalize(t)) >= 0.92) {
      stillThere = true;
      break;
    }
  }
  if (stillThere) continue;
  const idx = prev.indexOf(s.slice(0, Math.min(40, s.length)));
  if (idx >= 0 && inProtected(idx)) continue;
  unasked.push({ kind: "removal", excerpt: s.slice(0, 240) });
}

const payload = {
  prev: values.prev,
  next: values.next,
  round: roundFilter,
  protected_count: protectedRanges.filter((r) => r.start != null).length,
  missing_anchors: protectedRanges.filter((r) => r.missing_anchor),
  unasked_count: unasked.length,
  unasked,
};

const json = JSON.stringify(payload, null, 2);
if (values.out) writeFileSync(values.out, json);
else console.log(json);