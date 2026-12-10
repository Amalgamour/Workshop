import fs from "node:fs";
import {
  loadPageFromLogText,
  logActorsFromEvents,
  parseLogJsonl,
  nextActsFromRows,
  pagesByClaimedByFromRows,
  pagesByLastEventActorFromRows,
  pagesByLastEventKindFromRows,
  pagesByPrimeFromRows,
  pagesByPassCountFromRows,
  pagesByLatestPassHolderFromRows,
  pagesByClosedPassCountFromRows,
  pagesByLastLogDateFromRows,
  pagesByLogEntryCountFromRows,
  pagesByFirstPassHolderFromRows,
  pagesByFirstLogDateFromRows,
  pagesByFaceEntryCountFromRows,
  pagesByClaimEntryCountFromRows,
  pagesByDistinctLogActorsFromRows,
  pagesByDistinctLogKindsFromRows,
  pagesByElevateEntryCountFromRows,
  pagesByGrantEntryCountFromRows,
  pagesByLogSpanDaysFromRows,
  pagesByDistinctLogDatesFromRows,
  pagesByDistinctLogRolesFromRows,
  pagesByPersonEntryCountFromRows,
  pagesByToolEntryCountFromRows,
  pagesByPrimeEntryCountFromRows,
  pagesByPrimaEntryCountFromRows,
  pagesByLockHeldByFromRows,
  stepTallyFromRows,
} from "./board-core.mjs";
import { listPageLogPaths, resolvePagesRoot } from "./pages-root.mjs";

/**
 * Read all page logs from the resolved pages/ tree (or fallback).
 * @returns {{ meta: object, rows: object[] }}
 */
function collectLogActors(pages) {
  const names = new Set();
  for (const { logPath } of pages) {
    const parsed = parseLogJsonl(fs.readFileSync(logPath, "utf8"));
    if (parsed.error) continue;
    for (const name of logActorsFromEvents(parsed.events)) names.add(name);
  }
  return [...names].sort((a, b) => a.localeCompare(b));
}

export function loadBoardPayload() {
  const { root, label, fallback } = resolvePagesRoot();
  const pages = listPageLogPaths(root);
  const rows = [];
  for (const { addr, logPath } of pages) {
    const text = fs.readFileSync(logPath, "utf8");
    rows.push(loadPageFromLogText(addr, text));
  }
  const logActors = collectLogActors(pages);
  const meta = {
    pagesRoot: root,
    sourceLabel: label,
    fallback,
    readOnly: true,
    generated: new Date().toISOString(),
    wfPin: "cursor/wf-work-session-2026-12-09 @ 180d292a",
  };
  const tally = stepTallyFromRows(rows);
  const nextActs = nextActsFromRows(rows);
  const pagesByClaimedBy = pagesByClaimedByFromRows(rows);
  const pagesByLockHeldBy = pagesByLockHeldByFromRows(rows);
  const pagesByLastEventKind = pagesByLastEventKindFromRows(rows);
  const pagesByLastEventActor = pagesByLastEventActorFromRows(rows);
  const pagesByPrime = pagesByPrimeFromRows(rows);
  const pagesByPassCount = pagesByPassCountFromRows(rows);
  const pagesByLatestPassHolder = pagesByLatestPassHolderFromRows(rows);
  const pagesByClosedPassCount = pagesByClosedPassCountFromRows(rows);
  const pagesByLastLogDate = pagesByLastLogDateFromRows(rows);
  const pagesByLogEntryCount = pagesByLogEntryCountFromRows(rows);
  const pagesByFirstPassHolder = pagesByFirstPassHolderFromRows(rows);
  const pagesByFirstLogDate = pagesByFirstLogDateFromRows(rows);
  const pagesByFaceEntryCount = pagesByFaceEntryCountFromRows(rows);
  const pagesByClaimEntryCount = pagesByClaimEntryCountFromRows(rows);
  const pagesByDistinctLogActors = pagesByDistinctLogActorsFromRows(rows);
  const pagesByDistinctLogKinds = pagesByDistinctLogKindsFromRows(rows);
  const pagesByElevateEntryCount = pagesByElevateEntryCountFromRows(rows);
  const pagesByGrantEntryCount = pagesByGrantEntryCountFromRows(rows);
  const pagesByLogSpanDays = pagesByLogSpanDaysFromRows(rows);
  const pagesByDistinctLogDates = pagesByDistinctLogDatesFromRows(rows);
  const pagesByDistinctLogRoles = pagesByDistinctLogRolesFromRows(rows);
  const pagesByPersonEntryCount = pagesByPersonEntryCountFromRows(rows);
  const pagesByToolEntryCount = pagesByToolEntryCountFromRows(rows);
  const pagesByPrimeEntryCount = pagesByPrimeEntryCountFromRows(rows);
  const pagesByPrimaEntryCount = pagesByPrimaEntryCountFromRows(rows);
  return {
    meta,
    rows,
    logActors,
    tally,
    nextActs,
    pagesByClaimedBy,
    pagesByLockHeldBy,
    pagesByLastEventKind,
    pagesByLastEventActor,
    pagesByPrime,
    pagesByPassCount,
    pagesByLatestPassHolder,
    pagesByClosedPassCount,
    pagesByLastLogDate,
    pagesByLogEntryCount,
    pagesByFirstPassHolder,
    pagesByFirstLogDate,
    pagesByFaceEntryCount,
    pagesByClaimEntryCount,
    pagesByDistinctLogActors,
    pagesByDistinctLogKinds,
    pagesByElevateEntryCount,
    pagesByGrantEntryCount,
    pagesByLogSpanDays,
    pagesByDistinctLogDates,
    pagesByDistinctLogRoles,
    pagesByPersonEntryCount,
    pagesByToolEntryCount,
    pagesByPrimeEntryCount,
    pagesByPrimaEntryCount,
  };
}