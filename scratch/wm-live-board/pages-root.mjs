/**
 * Resolve where page logs live: pages/<addr>/log.jsonl under the Workshop run folder.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const SCRATCH_ROOT = path.dirname(fileURLToPath(import.meta.url));
export const REPO_ROOT = path.resolve(SCRATCH_ROOT, "../..");

const FALLBACK_PAGES = path.join(SCRATCH_ROOT, "../wm-board-spike/fixture/pages");

/**
 * @returns {{ root: string, label: string, fallback: boolean }}
 */
export function resolvePagesRoot() {
  if (process.env.PAGES_DIR) {
    const root = path.resolve(process.env.PAGES_DIR);
    return { root, label: `PAGES_DIR=${root}`, fallback: false };
  }
  const seated = path.join(REPO_ROOT, "pages");
  if (fs.existsSync(seated)) {
    return { root: seated, label: `${seated} (repo pages/)`, fallback: false };
  }
  return {
    root: FALLBACK_PAGES,
    label: `${FALLBACK_PAGES} (fixture fallback — no repo pages/)`,
    fallback: true,
  };
}

/** @param {string} pagesRoot */
export function listPageLogPaths(pagesRoot) {
  if (!fs.existsSync(pagesRoot)) return [];
  const addresses = fs
    .readdirSync(pagesRoot, { withFileTypes: true })
    .filter((d) => d.isDirectory())
    .map((d) => d.name)
    .sort();
  const out = [];
  for (const addr of addresses) {
    const logPath = path.join(pagesRoot, addr, "log.jsonl");
    if (fs.existsSync(logPath)) out.push({ addr, logPath });
  }
  return out;
}