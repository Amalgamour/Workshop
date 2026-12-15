#!/usr/bin/env node
/**
 * Readability defects: mid-sentence line breaks, broken pipe tables, draft note marks.
 */
import { readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";

const { values } = parseArgs({
  options: {
    file: { type: "string" },
    out: { type: "string" },
  },
});

if (!values.file) {
  console.error("Usage: scan-readability.mjs --file PATH [--out PATH]");
  process.exit(2);
}

const text = readFileSync(values.file, "utf8");
const lines = text.split("\n");

const issues = [];

// Mid-sentence hard breaks: line ends without sentence end; next continues lowercase
for (let i = 0; i < lines.length - 1; i++) {
  const a = lines[i].trim();
  const b = lines[i + 1].trim();
  if (!a || !b) continue;
  if (a.startsWith("|") || a.startsWith("#") || a.startsWith("-") || a.startsWith("```")) continue;
  if (/^[#|*`>\-\d]/.test(b)) continue;
  const endsMid =
    /[a-z,;:]$/.test(a) &&
    !/\.$/.test(a) &&
    /^[a-z("'`]/.test(b);
  if (endsMid) {
    issues.push({
      kind: "mid_sentence_break",
      line: i + 1,
      excerpt: `${a.slice(-50)} / ${b.slice(0, 50)}`,
    });
  }
}

// Broken pipe tables: blank line inside a table run
let inTable = false;
for (let i = 0; i < lines.length; i++) {
  const t = lines[i].trim();
  if (t.startsWith("|") && t.endsWith("|")) {
    if (!inTable) inTable = true;
    continue;
  }
  if (inTable && t === "") {
    const next = lines[i + 1]?.trim() ?? "";
    if (next.startsWith("|")) {
      issues.push({
        kind: "broken_table_gap",
        line: i + 1,
        excerpt: "blank line between table rows",
      });
    }
    inTable = false;
  } else if (inTable && t !== "") {
    inTable = false;
  }
}

// Orphan table rows: | row without header pipe line above within 3 lines
for (let i = 0; i < lines.length; i++) {
  const t = lines[i].trim();
  if (!t.startsWith("|") || t.includes("---")) continue;
  let seenHeader = false;
  for (let j = Math.max(0, i - 3); j < i; j++) {
    if (lines[j].trim().startsWith("|")) seenHeader = true;
  }
  if (!seenHeader && i > 0 && lines[i - 1].trim() === "") {
    issues.push({
      kind: "orphan_table_row",
      line: i + 1,
      excerpt: t.slice(0, 80),
    });
  }
}

const noteMarkPatterns = [
  /\bSee sources? [A-D]\b/i,
  /\bSee source [A-D]\b/i,
  /\[NOTE\b/i,
  /FIXME/i,
  /TODO\s*:/i,
  /<<.*>>/,
  /\bstrike\b.*\bnote\b/i,
];

for (let i = 0; i < lines.length; i++) {
  for (const re of noteMarkPatterns) {
    if (re.test(lines[i])) {
      issues.push({
        kind: "leftover_mark",
        line: i + 1,
        excerpt: lines[i].trim().slice(0, 100),
      });
      break;
    }
  }
}

const tallies = {};
for (const x of issues) {
  tallies[x.kind] = (tallies[x.kind] || 0) + 1;
}

const payload = { file: values.file, issue_count: issues.length, tallies, issues: issues.slice(0, 200) };
const json = JSON.stringify(payload, null, 2);
if (values.out) writeFileSync(values.out, json);
else console.log(json);