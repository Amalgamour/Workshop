#!/usr/bin/env node
/**
 * M7: Closeness of a writer's final draft to the Director's reference (Draft 03).
 * Semantic/structural overlap — not word-for-word equality.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import { normalize, jaccard } from "./lib/text-match.mjs";

const { values } = parseArgs({
  options: {
    reference: { type: "string" },
    candidate: { type: "string" },
    out: { type: "string" },
  },
});

if (!values.reference || !values.candidate) {
  console.error("Usage: reference-closeness.mjs --reference FILE --candidate FILE [--out FILE]");
  process.exit(2);
}

const ref = readFileSync(values.reference, "utf8");
const cand = readFileSync(values.candidate, "utf8");

function splitSections(md) {
  const parts = md.split(/^## /m);
  const sections = [];
  for (let i = 0; i < parts.length; i++) {
    const chunk = parts[i];
    if (!chunk.trim()) continue;
    const nl = chunk.indexOf("\n");
    const title = nl >= 0 ? chunk.slice(0, nl).trim() : chunk.trim();
    const body = nl >= 0 ? chunk.slice(nl + 1) : "";
    if (i === 0 && !md.startsWith("## ")) {
      sections.push({ title: "(front matter)", body: chunk });
    } else {
      sections.push({ title, body });
    }
  }
  return sections;
}

function sentences(text) {
  return text
    .replace(/\n+/g, " ")
    .split(/(?<=[.!?])\s+/)
    .map((s) => s.trim())
    .filter((s) => s.length > 30);
}

const refSections = splitSections(ref);
const candSections = splitSections(cand);
const candBodies = candSections.map((s) => normalize(s.body)).join(" ");
const candSents = sentences(cand);
const refSents = sentences(ref);

const sectionRows = [];
let refChars = 0;
let weightedOverlap = 0;

for (const rs of refSections) {
  const rb = normalize(rs.body);
  const len = rb.length;
  refChars += len;
  let best = 0;
  let bestTitle = "";
  for (const cs of candSections) {
    const score = jaccard(rb, cs.body);
    if (score > best) {
      best = score;
      bestTitle = cs.title;
    }
  }
  weightedOverlap += best * len;
  sectionRows.push({
    reference_section: rs.title,
    best_match_section: bestTitle,
    overlap: Math.round(best * 1000) / 1000,
    drift: best < 0.75,
  });
}

const content_kept_score = refChars ? Math.round((weightedOverlap / refChars) * 1000) / 1000 : 0;

let added = 0;
for (const s of candSents) {
  const n = normalize(s);
  let max = 0;
  for (const r of refSents) {
    max = Math.max(max, jaccard(n, r));
  }
  if (max < 0.55) added++;
}
const content_added_ratio =
  candSents.length > 0 ? Math.round((added / candSents.length) * 1000) / 1000 : 0;

const payload = {
  reference: values.reference,
  candidate: values.candidate,
  content_kept_score,
  content_added_ratio,
  section_count_reference: refSections.length,
  sections_drifted: sectionRows.filter((r) => r.drift).length,
  sections: sectionRows,
  interpretation:
    "content_kept_score = weighted mean section overlap to best candidate section; content_added_ratio = fraction of candidate sentences weakly aligned to any reference sentence (<0.55 jaccard).",
};

const json = JSON.stringify(payload, null, 2);
if (values.out) writeFileSync(values.out, json);
else console.log(json);