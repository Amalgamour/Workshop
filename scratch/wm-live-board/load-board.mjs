import fs from "node:fs";
import { loadPageFromLogText } from "./board-core.mjs";
import { listPageLogPaths, resolvePagesRoot } from "./pages-root.mjs";

/**
 * Read all page logs from the resolved pages/ tree (or fallback).
 * @returns {{ meta: object, rows: object[] }}
 */
export function loadBoardPayload() {
  const { root, label, fallback } = resolvePagesRoot();
  const pages = listPageLogPaths(root);
  const rows = [];
  for (const { addr, logPath } of pages) {
    const text = fs.readFileSync(logPath, "utf8");
    rows.push(loadPageFromLogText(addr, text));
  }
  const meta = {
    pagesRoot: root,
    sourceLabel: label,
    fallback,
    readOnly: true,
    generated: new Date().toISOString(),
    wfPin: "cursor/wf-work-session-2026-12-09 @ 180d292a",
  };
  return { meta, rows };
}