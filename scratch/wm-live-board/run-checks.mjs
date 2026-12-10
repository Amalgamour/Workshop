#!/usr/bin/env node
/**
 * Smoke checks for the live-board spike. Exits non-zero on failure.
 * Set PAGES_DIR to point at real pages/ when the repo has them.
 */
import { spawnSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const ROOT = path.dirname(fileURLToPath(import.meta.url));

function run(cmd, args, env = process.env) {
  const r = spawnSync(cmd, args, { cwd: ROOT, env, encoding: "utf8" });
  if (r.stdout) process.stdout.write(r.stdout);
  if (r.stderr) process.stderr.write(r.stderr);
  return r.status ?? 1;
}

const steps = [
  ["gen-board-data.mjs", () => run(process.execPath, ["gen-board-data.mjs"])],
  ["check-board.mjs", () => run(process.execPath, ["check-board.mjs"])],
  ["check-signin-log-names.mjs", () => run(process.execPath, ["check-signin-log-names.mjs"])],
  ["check-last-event.mjs", () => run(process.execPath, ["check-last-event.mjs"])],
  ["check-step-tally.mjs", () => run(process.execPath, ["check-step-tally.mjs"])],
  ["check-next-acts.mjs", () => run(process.execPath, ["check-next-acts.mjs"])],
  ["check-claims-next.mjs", () => run(process.execPath, ["check-claims-next.mjs"])],
  ["check-claimed-by.mjs", () => run(process.execPath, ["check-claimed-by.mjs"])],
  ["check-lock-held-by.mjs", () => run(process.execPath, ["check-lock-held-by.mjs"])],
  ["check-last-event-kind.mjs", () => run(process.execPath, ["check-last-event-kind.mjs"])],
  ["check-last-event-actor.mjs", () => run(process.execPath, ["check-last-event-actor.mjs"])],
  ["check-prime.mjs", () => run(process.execPath, ["check-prime.mjs"])],
  ["check-pass-count.mjs", () => run(process.execPath, ["check-pass-count.mjs"])],
  ["check-latest-pass-holder.mjs", () => run(process.execPath, ["check-latest-pass-holder.mjs"])],
  ["check-closed-count.mjs", () => run(process.execPath, ["check-closed-count.mjs"])],
  ["check-last-log-date.mjs", () => run(process.execPath, ["check-last-log-date.mjs"])],
  ["check-entry-count.mjs", () => run(process.execPath, ["check-entry-count.mjs"])],
  ["check-first-pass-holder.mjs", () => run(process.execPath, ["check-first-pass-holder.mjs"])],
  ["check-first-log-date.mjs", () => run(process.execPath, ["check-first-log-date.mjs"])],
  ["check-face-count.mjs", () => run(process.execPath, ["check-face-count.mjs"])],
  ["check-claim-count.mjs", () => run(process.execPath, ["check-claim-count.mjs"])],
  ["check-distinct-actors.mjs", () => run(process.execPath, ["check-distinct-actors.mjs"])],
  ["check-distinct-kinds.mjs", () => run(process.execPath, ["check-distinct-kinds.mjs"])],
  ["check-elevate-count.mjs", () => run(process.execPath, ["check-elevate-count.mjs"])],
  ["check-grant-count.mjs", () => run(process.execPath, ["check-grant-count.mjs"])],
  ["check-log-span.mjs", () => run(process.execPath, ["check-log-span.mjs"])],
  ["check-distinct-dates.mjs", () => run(process.execPath, ["check-distinct-dates.mjs"])],
  ["check-distinct-roles.mjs", () => run(process.execPath, ["check-distinct-roles.mjs"])],
  ["check-person-count.mjs", () => run(process.execPath, ["check-person-count.mjs"])],
  ["check-tool-count.mjs", () => run(process.execPath, ["check-tool-count.mjs"])],
  ["check-prime-count.mjs", () => run(process.execPath, ["check-prime-count.mjs"])],
  ["check-prima-count.mjs", () => run(process.execPath, ["check-prima-count.mjs"])],
];

let passed = 0;
let failed = 0;
for (const [name, fn] of steps) {
  const code = fn();
  if (code === 0) passed++;
  else {
    failed++;
    console.error(`run-checks: ${name} failed (${code})`);
  }
}
console.log(`run-checks: ${passed} passed, ${failed} failed`);
process.exit(failed ? 1 : 0);