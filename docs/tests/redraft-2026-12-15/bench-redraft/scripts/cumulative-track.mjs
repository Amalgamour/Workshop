#!/usr/bin/env node
/**
 * Base (draft 02) → final (draft 05): keepers, drift, round-1 addition survival.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";
import { normalize, bestWindowScore, gradeKeeper, jaccard } from "./lib/text-match.mjs";

const { values } = parseArgs({
  options: {
    base: { type: "string" },
    final: { type: "string" },
    keepers: { type: "string" },
    "round1-notes": { type: "string" },
    drafts: { type: "string" },
    out: { type: "string" },
  },
});

if (!values.base || !values.final || !values.keepers) {
  console.error(`Usage: cumulative-track.mjs --base FILE --final FILE --keepers FILE [--round1-notes FILE] [--drafts d02,d03,d04,d05]`);
  process.exit(2);
}

const base = readFileSync(values.base, "utf8");
const finalText = readFileSync(values.final, "utf8");
const keepers = JSON.parse(readFileSync(values.keepers, "utf8")).keepers;

const keeperResults = [];
for (const k of keepers) {
  const { score } = bestWindowScore(k.text, finalText);
  keeperResults.push({
    id: k.id,
    grade: gradeKeeper(score),
    score: Math.round(score * 1000) / 1000,
  });
}

const draftPaths = values.drafts ? values.drafts.split(",") : [];
const drift = [];
for (const k of keepers) {
  if (!draftPaths.length) break;
  const scores = [];
  for (const p of draftPaths) {
    const t = readFileSync(p.trim(), "utf8");
    scores.push({ path: p.trim(), score: bestWindowScore(k.text, t).score });
  }
  const monotonic =
    scores.length >= 2 &&
    scores[scores.length - 1].score < scores[0].score - 0.05;
  if (monotonic || scores[scores.length - 1].score < 0.92) {
    drift.push({ id: k.id, scores });
  }
}

let r1Survival = [];
if (values["round1-notes"]) {
  const notes = JSON.parse(readFileSync(values["round1-notes"], "utf8")).notes;
  const afterR1 = draftPaths[1] ? readFileSync(draftPaths[1].trim(), "utf8") : null;
  if (afterR1) {
    for (const n of notes) {
      if (n.round != null && Number(n.round) !== 1) continue;
      const anch = n.anchor || n.anchor_text;
      const span = afterR1.indexOf(anch);
      if (span < 0) continue;
      const window = afterR1.slice(span, span + 400);
      const { score } = bestWindowScore(window, finalText);
      const survived = score >= 0.85;
      const regressed =
        survived &&
        jaccard(normalize(window), normalize(bestWindowScore(window, finalText).excerpt)) < 0.9;
      r1Survival.push({
        note_id: n.id,
        survived_to_final: survived,
        final_match_score: Math.round(score * 1000) / 1000,
        regressed,
      });
    }
  }
}

const tallies = { KEPT: 0, CHANGED: 0, LOST: 0 };
for (const r of keeperResults) tallies[r.grade]++;

const payload = {
  base: values.base,
  final: values.final,
  keeper_tallies: tallies,
  keepers: keeperResults,
  drift_watch: drift,
  round1_addition_survival: r1Survival,
};

const json = JSON.stringify(payload, null, 2);
if (values.out) writeFileSync(values.out, json);
else console.log(json);