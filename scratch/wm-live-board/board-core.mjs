/**
 * Read-only fold of wf page logs for the Workshop Manager board spike.
 * Mirrors wf src/page.rs apply() and src/board.rs book() / display_tail / pass_next.
 */

export function str(v, k) {
  return (v && v[k] != null && typeof v[k] === "string") ? v[k] : "";
}

export function parseLogJsonl(text) {
  const lines = text.split(/\r?\n/).filter((l) => l.trim());
  const events = [];
  for (let i = 0; i < lines.length; i++) {
    try {
      const e = JSON.parse(lines[i]);
      e.seq = e.seq ?? i + 1;
      events.push(e);
    } catch {
      return { error: `line ${i + 1} is not valid JSON` };
    }
  }
  return { events };
}

export function displayTail(pass) {
  if (pass.tail === "pack") return pass.issue ? "ready" : "packed";
  return pass.tail;
}

export function passNext(page, pass) {
  const n = pass.nn;
  const addr = page.addr;
  const prime = page.prime || "?";
  switch (pass.tail) {
    case "draft":
      return `Prime releases it: wf pack ${addr} ${n}`;
    case "pack":
      if (pass.issue) return `a builder claims it: wf claim ${addr} ${n} --as <name>`;
      return `Prime issues it: wf issue ${addr} ${n} --as ${prime}`;
    case "open":
      return `${pass.claim || "?"} pushes the work, then wf return ${addr} ${n}`;
    case "return":
      return `a checker (not the builder) runs wf check ${addr} ${n}`;
    case "withdrawn":
      return `the next act is a new 06 note, then wf draft ${addr}`;
    default:
      if (pass.signoff) return `wf close ${addr} ${n}`;
      return `Prime (${prime}) reads the check report, then wf signoff ${addr} ${n}`;
  }
}

function howToResume(page) {
  return `Prime (${page.prime}) or the person (${page.person}) resumes it: wf resume ${page.addr} --note "why (ref)"`;
}

function live(pass) {
  return pass.tail !== "closed" && pass.tail !== "withdrawn";
}

export function foldPage(events) {
  const page = {
    addr: "",
    title: "",
    person: "",
    prime: "",
    passes: new Map(),
    elevs: [],
    halt: null,
    hold: null,
    seenLockout: false,
    events: [],
  };

  if (!events.length) return { error: "the log is empty (no init entry)" };
  if (events[0].kind !== "init") {
    return { error: `log entry 1 is a ${events[0].kind}, not the init entry` };
  }

  for (const e of events) {
    page.events.push(e);
    const d = e.data || {};
    const nn = Number(d.pass || 0);
    try {
      applyEvent(page, e, nn);
    } catch (err) {
      return { error: `log entry ${e.seq} is out of order: ${err.message}` };
    }
  }
  return { page };
}

function applyEvent(page, e, nn) {
  const d = e.data || {};
  switch (e.kind) {
    case "init":
      page.addr = str(d, "address");
      page.title = str(d, "title");
      page.person = str(d, "person");
      page.prime = str(d, "prime");
      break;
    case "prime":
      page.prime = str(d, "name");
      break;
    case "draft": {
      const p = page.passes.get(nn) || emptyPass(nn);
      p.nn = nn;
      p.tail = "draft";
      p.issue = null;
      p.claim = null;
      p.pack = null;
      p.signoff = null;
      page.passes.set(nn, p);
      break;
    }
    case "pack": {
      const p = page.passes.get(nn);
      if (!p) throw new Error(`a pack for 05.${String(nn).padStart(2, "0")}, which was never drafted`);
      p.tail = "pack";
      p.pack = d;
      break;
    }
    case "issue": {
      const p = page.passes.get(nn);
      if (!p) throw new Error(`missing pass ${nn}`);
      p.issue = d;
      break;
    }
    case "claim": {
      const p = page.passes.get(nn);
      if (!p) throw new Error(`missing pass ${nn}`);
      p.tail = "open";
      p.claim = e.actor;
      break;
    }
    case "unclaim": {
      const p = page.passes.get(nn);
      if (!p) throw new Error(`missing pass ${nn}`);
      p.claim = null;
      p.tail = "pack";
      break;
    }
    case "withdraw": {
      const p = page.passes.get(nn);
      if (!p) throw new Error(`missing pass ${nn}`);
      p.tail = "withdrawn";
      break;
    }
    case "return": {
      const p = page.passes.get(nn);
      if (!p) throw new Error(`missing pass ${nn}`);
      p.tail = "return";
      p.ret = d;
      break;
    }
    case "check": {
      const p = page.passes.get(nn);
      if (!p) throw new Error(`missing pass ${nn}`);
      p.tail = "review";
      p.check = [e.actor, d];
      break;
    }
    case "signoff": {
      const p = page.passes.get(nn);
      if (!p) throw new Error(`missing pass ${nn}`);
      p.signoff = [e.actor, e.seq, d];
      break;
    }
    case "close": {
      const p = page.passes.get(nn);
      if (!p) throw new Error(`missing pass ${nn}`);
      p.tail = "closed";
      p.close = d;
      break;
    }
    case "elevate":
      page.elevs.push({
        seq: e.seq,
        pass: nn,
        to: str(d, "to"),
        by: e.actor,
        item: str(d, "item"),
        answer: null,
      });
      break;
    case "answer": {
      const at = Number(d.elevation || 0);
      const el = page.elevs.find((x) => x.seq === at);
      if (el) el.answer = `${str(d, "text")} (by ${e.actor}, entry ${e.seq})`;
      break;
    }
    case "halt":
      page.halt = { who: e.actor, note: str(d, "note"), seq: e.seq };
      break;
    case "resume":
      page.halt = null;
      break;
    case "lockout":
      page.seenLockout = true;
      page.hold = { worker: e.actor, seq: e.seq };
      break;
    case "release":
      page.hold = null;
      break;
    default:
      break;
  }
  if (nn > 0 && page.passes.has(nn)) {
    page.passes.get(nn).lastSeq = e.seq;
  }
}

function emptyPass(nn) {
  return { nn, tail: "", claim: null, issue: null, pack: null, signoff: null, lastSeq: 0 };
}

function isoTime(ev) {
  if (ev.time) return ev.time;
  if (ev.time_s) return new Date(ev.time_s * 1000).toISOString().replace(/\.\d{3}Z$/, "Z");
  return "unknown (no time in the log)";
}

export function bookRowFromPage(name, folded) {
  if (folded.error) {
    return { address: name, unreadable: folded.error, title: null };
  }
  const p = folded.page;
  const passes = [...p.passes.values()];
  const countTail = (tail) => passes.filter((x) => x.tail === tail).length;
  const packed = passes.filter((x) => x.tail === "pack" && !x.issue).length;
  const ready = passes.filter((x) => x.tail === "pack" && x.issue).length;
  const cur = passes.filter((x) => x.tail !== "closed" && x.tail !== "withdrawn").sort((a, b) => b.nn - a.nn)[0];
  let claim = "none";
  let step = "none";
  let next;
  if (pageHalted(p)) {
    next = `halted. ${howToResume(p)}`;
  } else if (!cur) {
    next = `Prime writes a 06 note, then wf draft ${p.addr}`;
  } else {
    claim = cur.claim || "none";
    step = displayTail(cur);
    next = passNext(p, cur);
  }
  const openClaims = passes.filter((x) => live(x) && x.claim).map((x) => ({
    pass: `05.${String(x.nn).padStart(2, "0")}`,
    holder: x.claim,
    step: displayTail(x),
    next: passNext(p, x),
  }));
  const first = p.events[0];
  const last = p.events[p.events.length - 1];
  const lastActor =
    last && typeof last.actor === "string" && last.actor.trim() ? last.actor.trim() : null;
  let faceEntries = 0;
  let claimEntries = 0;
  let elevateEntries = 0;
  let grantEntries = 0;
  let personEntries = 0;
  let toolEntries = 0;
  let primeEntries = 0;
  let primaEntries = 0;
  for (const e of p.events) {
    if (e.kind === "face") faceEntries++;
    if (e.kind === "claim") claimEntries++;
    if (e.kind === "elevate") elevateEntries++;
    if (e.kind === "grant") grantEntries++;
    if (e.role === "person") personEntries++;
    if (e.role === "tool") toolEntries++;
    if (e.role === "prime") primeEntries++;
    if (e.actor === "prima") primaEntries++;
  }
  const distinctLogActorCount = logActorsFromEvents(p.events).length;
  const distinctLogKindCount = logKindsFromEvents(p.events).length;
  const distinctLogDateCount = distinctLogDatesFromEvents(p.events).length;
  const distinctLogRoleCount = logRolesFromEvents(p.events).length;
  return {
    address: name,
    title: p.title,
    person: p.person,
    prime: p.prime,
    entries: p.events.length,
    faceEntries,
    claimEntries,
    elevateEntries,
    grantEntries,
    personEntries,
    toolEntries,
    primeEntries,
    primaEntries,
    distinctLogActorCount,
    distinctLogKindCount,
    distinctLogDateCount,
    distinctLogRoleCount,
    firstTime: isoTime(first),
    lastTime: isoTime(last),
    lastEventKind: last.kind || "unknown",
    lastEventActor: lastActor,
    claimedBy: claim,
    lockHeldBy: p.hold ? p.hold.worker : null,
    step,
    next,
    counts: {
      draft: countTail("draft"),
      packed,
      ready,
      open: countTail("open"),
      return: countTail("return"),
      review: countTail("review"),
      closed: countTail("closed"),
    },
    halted: !!p.halt,
    openClaims,
    passes: passes.map((x) => ({
      nn: x.nn,
      label: `05.${String(x.nn).padStart(2, "0")}`,
      step: displayTail(x),
      holder: x.claim || "—",
      next: passNext(p, x),
      tailStored: x.tail,
    })).sort((a, b) => a.nn - b.nn),
  };
}

function pageHalted(p) {
  return !!p.halt;
}

/** Distinct non-empty actor strings from one page log (wf-recorded names only). */
export function logActorsFromEvents(events) {
  const names = new Set();
  for (const e of events) {
    if (e && typeof e.actor === "string" && e.actor.trim()) names.add(e.actor.trim());
  }
  return [...names].sort((a, b) => a.localeCompare(b));
}

/** Distinct non-empty kind strings from one page log. */
export function logKindsFromEvents(events) {
  const kinds = new Set();
  for (const e of events) {
    if (e && typeof e.kind === "string" && e.kind.trim()) kinds.add(e.kind.trim());
  }
  return [...kinds].sort((a, b) => a.localeCompare(b));
}

/** Distinct non-empty role strings from one page log. Entries with no role are skipped. */
export function logRolesFromEvents(events) {
  const roles = new Set();
  for (const e of events) {
    if (e && typeof e.role === "string" && e.role.trim()) roles.add(e.role.trim());
  }
  return [...roles].sort((a, b) => a.localeCompare(b));
}

/** UTC calendar date (`YYYY-MM-DD`) from one log event's time; missing/unparseable → skip (returns `null`). */
export function utcCalendarDateFromEvent(ev) {
  const iso = isoTime(ev);
  if (iso === "unknown (no time in the log)") return null;
  if (typeof iso === "string") {
    const i = iso.indexOf("T");
    if (i > 0) return iso.slice(0, i);
  }
  return null;
}

/** Sorted distinct UTC calendar dates among log entry times on one page. */
export function distinctLogDatesFromEvents(events) {
  const dates = new Set();
  for (const e of events) {
    const d = utcCalendarDateFromEvent(e);
    if (d) dates.add(d);
  }
  return [...dates].sort((a, b) => a.localeCompare(b));
}

export function loadPageFromLogText(name, text) {
  const parsed = parseLogJsonl(text);
  if (parsed.error) return { address: name, unreadable: parsed.error };
  const folded = foldPage(parsed.events);
  if (folded.error) return { address: name, unreadable: folded.error };
  return bookRowFromPage(name, folded);
}

/** Keys in each readable row's `counts` — packed/ready are display groups over tail `pack`. */
export const PASS_COUNT_KEYS = [
  "draft",
  "packed",
  "ready",
  "open",
  "return",
  "review",
  "closed",
];

/**
 * Read-only rollup of book rows: sum per-page pass counts; count readable pages by display step.
 * Unreadable rows are excluded from both rollups; reported separately.
 */
export function stepTallyFromRows(rows) {
  const passCounts = Object.fromEntries(PASS_COUNT_KEYS.map((k) => [k, 0]));
  const pagesByStep = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const step = row.step ?? "none";
    pagesByStep.set(step, (pagesByStep.get(step) || 0) + 1);
    if (row.counts) {
      for (const k of PASS_COUNT_KEYS) {
        passCounts[k] += row.counts[k] || 0;
      }
    }
  }

  const pagesByStepObj = Object.fromEntries(
    [...pagesByStep.entries()].sort(([a], [b]) => a.localeCompare(b)),
  );

  return { passCounts, pagesByStep: pagesByStepObj, readablePages, unreadablePages };
}

/** Page address tokens as they appear in wf next sentences. */
const PAGE_ADDR_RE = /\d{2}\.\d{2}\.\d{2}\.\d{4}/g;

/** Pass number immediately after a wf subcommand (not the "06" in "06 note"). */
const WF_CMD_PASS_RE =
  /\bwf (check|close|pack|issue|return|signoff|claim|resume)\s+\d+\b/gi;

/**
 * Stable next-act kind from a row's `next` string: strip page address and pass number only.
 * Does not invent acts; unreadable rows must not be passed in.
 */
export function normalizeNextActKind(next) {
  if (typeof next !== "string" || !next.trim()) return "";
  let s = next.replace(PAGE_ADDR_RE, "");
  s = s.replace(WF_CMD_PASS_RE, (_, cmd) => `wf ${cmd.toLowerCase()}`);
  s = s.replace(/\s+/g, " ").trim();
  return s;
}

/**
 * Group readable book rows by normalized next-act kind. Unreadable rows are excluded;
 * their count is reported separately.
 */
export function nextActsFromRows(rows) {
  const byKind = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const kind = normalizeNextActKind(row.next ?? "");
    const label = kind || "(empty next)";
    let g = byKind.get(label);
    if (!g) {
      g = { kind: label, pages: [] };
      byKind.set(label, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byKind.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byKind.values()].sort((a, b) => a.kind.localeCompare(b.kind));

  return { groups, readablePages, unreadablePages };
}

/**
 * Group readable book rows by each row's `claimedBy` (current live pass claim, or `none`).
 * Unreadable rows are excluded; their count is reported separately. Does not use lock held by.
 */
export function pagesByClaimedByFromRows(rows) {
  const byClaimed = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const label =
      typeof row.claimedBy === "string" && row.claimedBy.trim() ? row.claimedBy.trim() : "none";
    let g = byClaimed.get(label);
    if (!g) {
      g = { claimedBy: label, pages: [] };
      byClaimed.set(label, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byClaimed.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byClaimed.values()].sort((a, b) => a.claimedBy.localeCompare(b.claimedBy));

  return { groups, readablePages, unreadablePages };
}

/**
 * Group readable book rows by each row's `lockHeldBy` (live hold on the pass, or `none`).
 * Unreadable rows are excluded; their count is reported separately. Does not use claimed by.
 */
export function pagesByLockHeldByFromRows(rows) {
  const byLock = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const label =
      typeof row.lockHeldBy === "string" && row.lockHeldBy.trim() ? row.lockHeldBy.trim() : "none";
    let g = byLock.get(label);
    if (!g) {
      g = { lockHeldBy: label, pages: [] };
      byLock.set(label, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byLock.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byLock.values()].sort((a, b) => a.lockHeldBy.localeCompare(b.lockHeldBy));

  return { groups, readablePages, unreadablePages };
}

/**
 * Group readable book rows by each row's `lastEventKind` (final log entry kind on the page).
 * Unreadable rows are excluded; their count is reported separately. Does not use last event actor.
 */
export function pagesByLastEventKindFromRows(rows) {
  const byKind = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const label =
      typeof row.lastEventKind === "string" && row.lastEventKind.trim()
        ? row.lastEventKind.trim()
        : "unknown";
    let g = byKind.get(label);
    if (!g) {
      g = { lastEventKind: label, pages: [] };
      byKind.set(label, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byKind.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byKind.values()].sort((a, b) => a.lastEventKind.localeCompare(b.lastEventKind));

  return { groups, readablePages, unreadablePages };
}

/**
 * Group readable book rows by each row's `lastEventActor` (final log entry actor on the page).
 * Missing actor is grouped as `none`. Unreadable rows are excluded; their count is reported separately.
 * Does not use claimed by or lock held by.
 */
export function pagesByLastEventActorFromRows(rows) {
  const byActor = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const label =
      typeof row.lastEventActor === "string" && row.lastEventActor.trim()
        ? row.lastEventActor.trim()
        : "none";
    let g = byActor.get(label);
    if (!g) {
      g = { lastEventActor: label, pages: [] };
      byActor.set(label, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byActor.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byActor.values()].sort((a, b) => a.lastEventActor.localeCompare(b.lastEventActor));

  return { groups, readablePages, unreadablePages };
}

/**
 * Group readable book rows by each row's `prime` (from the page log).
 * Missing prime is grouped as `none`. Unreadable rows are excluded; their count is reported separately.
 * Does not use claimed by, lock held by, or last event actor.
 */
export function pagesByPrimeFromRows(rows) {
  const byPrime = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const label =
      typeof row.prime === "string" && row.prime.trim() ? row.prime.trim() : "none";
    let g = byPrime.get(label);
    if (!g) {
      g = { prime: label, pages: [] };
      byPrime.set(label, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byPrime.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byPrime.values()].sort((a, b) => a.prime.localeCompare(b.prime));

  return { groups, readablePages, unreadablePages };
}

/**
 * Group readable book rows by how many passes the row lists in its `passes` array.
 * Unreadable rows are excluded; their count is reported separately.
 * Does not use step, claimed by, lock held by, or prime.
 */
export function pagesByPassCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const count = Array.isArray(row.passes) ? row.passes.length : 0;
    let g = byCount.get(count);
    if (!g) {
      g = { passCount: count, pages: [] };
      byCount.set(count, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.passCount - b.passCount);

  return { groups, readablePages, unreadablePages };
}

/** Holder on the last entry in a readable row's `passes` array (highest nn), or `none`. */
export function latestPassHolderLabelFromRow(row) {
  const passes = row.passes;
  if (!Array.isArray(passes) || !passes.length) return "none";
  const last = passes[passes.length - 1];
  const holder = last?.holder;
  if (typeof holder !== "string") return "none";
  const trimmed = holder.trim();
  if (!trimmed || trimmed === "—") return "none";
  return trimmed;
}

/**
 * Group readable book rows by the holder of the last pass in each row's `passes` array.
 * Unreadable rows are excluded; their count is reported separately.
 * Does not use step, claimed by, lock held by, prime, or last event actor.
 */
export function pagesByLatestPassHolderFromRows(rows) {
  const byHolder = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const label = latestPassHolderLabelFromRow(row);
    let g = byHolder.get(label);
    if (!g) {
      g = { latestPassHolder: label, pages: [] };
      byHolder.set(label, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byHolder.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byHolder.values()].sort((a, b) =>
    a.latestPassHolder.localeCompare(b.latestPassHolder),
  );

  return { groups, readablePages, unreadablePages };
}

/** Closed-pass tally on a readable row from existing `counts.closed` (withdrawn passes are not closed). */
export function closedPassCountFromRow(row) {
  const n = row.counts?.closed;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by `counts.closed` on each row.
 * Unreadable rows are excluded; their count is reported separately.
 * Does not use step, total pass count, claimed by, lock held by, or prime.
 */
export function pagesByClosedPassCountFromRows(rows) {
  const byClosed = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const closedCount = closedPassCountFromRow(row);
    let g = byClosed.get(closedCount);
    if (!g) {
      g = { closedPassCount: closedCount, pages: [] };
      byClosed.set(closedCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byClosed.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byClosed.values()].sort((a, b) => a.closedPassCount - b.closedPassCount);

  return { groups, readablePages, unreadablePages };
}

/** UTC calendar date from a readable row's existing `lastTime` (portion before `T`); missing/empty → `none`. */
export function lastLogDateFromRow(row) {
  const t = row.lastTime;
  if (t == null || (typeof t === "string" && !t.trim())) return "none";
  if (typeof t === "string") {
    const i = t.indexOf("T");
    if (i > 0) return t.slice(0, i);
  }
  return "none";
}

/**
 * Group readable book rows by the UTC calendar date of each row's existing `lastTime`.
 * Unreadable rows are excluded; their count is reported separately.
 * Does not use step, last event kind, or pass count.
 */
export function pagesByLastLogDateFromRows(rows) {
  const byDate = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const lastLogDate = lastLogDateFromRow(row);
    let g = byDate.get(lastLogDate);
    if (!g) {
      g = { lastLogDate, pages: [] };
      byDate.set(lastLogDate, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byDate.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byDate.values()].sort((a, b) => {
    if (a.lastLogDate === "none") return 1;
    if (b.lastLogDate === "none") return -1;
    return a.lastLogDate.localeCompare(b.lastLogDate);
  });

  return { groups, readablePages, unreadablePages };
}

/** Log entry count on a readable row (`entries` from the page log), or 0 when not a finite number. */
export function logEntryCountFromRow(row) {
  const n = row.entries;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by each row's existing `entries` value (log event count).
 * Unreadable rows are excluded; their count is reported separately.
 * Not pass count, closed pass count, or page step.
 */
export function pagesByLogEntryCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const entryCount = logEntryCountFromRow(row);
    let g = byCount.get(entryCount);
    if (!g) {
      g = { entryCount, pages: [] };
      byCount.set(entryCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.entryCount - b.entryCount);

  return { groups, readablePages, unreadablePages };
}

/** First pass in a readable row's `passes` list (lowest `nn`, else first item), or `null`. */
export function firstPassInRow(row) {
  const passes = row.passes;
  if (!Array.isArray(passes) || !passes.length) return null;
  const withNn = passes.filter((p) => typeof p.nn === "number" && Number.isFinite(p.nn));
  if (withNn.length) {
    return withNn.reduce((a, b) => (a.nn <= b.nn ? a : b));
  }
  return passes[0];
}

/** Holder on the first pass in a readable row's `passes` array, or `none` when missing/empty. */
export function firstPassHolderLabelFromRow(row) {
  const pass = firstPassInRow(row);
  if (!pass) return "none";
  const holder = pass?.holder;
  if (typeof holder !== "string") return "none";
  const trimmed = holder.trim();
  if (!trimmed || trimmed === "—") return "none";
  return trimmed;
}

/**
 * Group readable book rows by the holder of the first pass in each row's `passes` array.
 * Unreadable rows are excluded; their count is reported separately.
 * Does not use step, claimed by, lock held by, latest pass holder, or last event actor.
 */
export function pagesByFirstPassHolderFromRows(rows) {
  const byHolder = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const label = firstPassHolderLabelFromRow(row);
    let g = byHolder.get(label);
    if (!g) {
      g = { firstPassHolder: label, pages: [] };
      byHolder.set(label, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byHolder.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byHolder.values()].sort((a, b) =>
    a.firstPassHolder.localeCompare(b.firstPassHolder),
  );

  return { groups, readablePages, unreadablePages };
}

/** UTC calendar date from a readable row's existing `firstTime` (init entry; portion before `T`); missing/empty → `none`. */
export function firstLogDateFromRow(row) {
  const t = row.firstTime;
  if (t == null || (typeof t === "string" && !t.trim())) return "none";
  if (typeof t === "string") {
    const i = t.indexOf("T");
    if (i > 0) return t.slice(0, i);
  }
  return "none";
}

/**
 * Group readable book rows by the UTC calendar date of each row's `firstTime` (init entry).
 * Unreadable rows are excluded; their count is reported separately.
 * Not last log date, page step, or log entry count.
 */
export function pagesByFirstLogDateFromRows(rows) {
  const byDate = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const firstLogDate = firstLogDateFromRow(row);
    let g = byDate.get(firstLogDate);
    if (!g) {
      g = { firstLogDate, pages: [] };
      byDate.set(firstLogDate, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byDate.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byDate.values()].sort((a, b) => {
    if (a.firstLogDate === "none") return 1;
    if (b.firstLogDate === "none") return -1;
    return a.firstLogDate.localeCompare(b.firstLogDate);
  });

  return { groups, readablePages, unreadablePages };
}

/** Face entry count on a readable row (log events with kind `face`), or 0 when not a finite number. */
export function faceEntryCountFromRow(row) {
  const n = row.faceEntries;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many log entries on that page have kind `face`.
 * Unreadable rows are excluded; their count is reported separately.
 * Not log entry count, pass count, or page step.
 */
export function pagesByFaceEntryCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const faceEntryCount = faceEntryCountFromRow(row);
    let g = byCount.get(faceEntryCount);
    if (!g) {
      g = { faceEntryCount, pages: [] };
      byCount.set(faceEntryCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.faceEntryCount - b.faceEntryCount);

  return { groups, readablePages, unreadablePages };
}

/** Claim entry count on a readable row (log events with kind `claim`), or 0 when not a finite number. */
export function claimEntryCountFromRow(row) {
  const n = row.claimEntries;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many log entries on that page have kind `claim`.
 * Unreadable rows are excluded; their count is reported separately.
 * Not pass count, claimed by, or page step.
 */
export function pagesByClaimEntryCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const claimEntryCount = claimEntryCountFromRow(row);
    let g = byCount.get(claimEntryCount);
    if (!g) {
      g = { claimEntryCount, pages: [] };
      byCount.set(claimEntryCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.claimEntryCount - b.claimEntryCount);

  return { groups, readablePages, unreadablePages };
}

/** Distinct log actor count on a readable row (from page log events), or 0 when not a finite number. */
export function distinctLogActorCountFromRow(row) {
  const n = row.distinctLogActorCount;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many different actor names appear in that page's log.
 * Unreadable rows are excluded; their count is reported separately.
 * Not claimed by, lock held by, last event actor, or prime.
 */
export function pagesByDistinctLogActorsFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const distinctLogActorCount = distinctLogActorCountFromRow(row);
    let g = byCount.get(distinctLogActorCount);
    if (!g) {
      g = { distinctLogActorCount, pages: [] };
      byCount.set(distinctLogActorCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort(
    (a, b) => a.distinctLogActorCount - b.distinctLogActorCount,
  );

  return { groups, readablePages, unreadablePages };
}

/** Distinct log kind count on a readable row (from page log events), or 0 when not a finite number. */
export function distinctLogKindCountFromRow(row) {
  const n = row.distinctLogKindCount;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many different kind values appear in that page's log.
 * Unreadable rows are excluded; their count is reported separately.
 * Not log entry count, last event kind, or page step.
 */
export function pagesByDistinctLogKindsFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const distinctLogKindCount = distinctLogKindCountFromRow(row);
    let g = byCount.get(distinctLogKindCount);
    if (!g) {
      g = { distinctLogKindCount, pages: [] };
      byCount.set(distinctLogKindCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort(
    (a, b) => a.distinctLogKindCount - b.distinctLogKindCount,
  );

  return { groups, readablePages, unreadablePages };
}

/** Elevate entry count on a readable row (log events with kind `elevate`), or 0 when not a finite number. */
export function elevateEntryCountFromRow(row) {
  const n = row.elevateEntries;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many log entries on that page have kind `elevate`.
 * Unreadable rows are excluded; their count is reported separately.
 * Not page step, last event kind, or pass count.
 */
export function pagesByElevateEntryCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const elevateEntryCount = elevateEntryCountFromRow(row);
    let g = byCount.get(elevateEntryCount);
    if (!g) {
      g = { elevateEntryCount, pages: [] };
      byCount.set(elevateEntryCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.elevateEntryCount - b.elevateEntryCount);

  return { groups, readablePages, unreadablePages };
}

/** Grant entry count on a readable row (log events with kind `grant`), or 0 when not a finite number. */
export function grantEntryCountFromRow(row) {
  const n = row.grantEntries;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many log entries on that page have kind `grant`.
 * Unreadable rows are excluded; their count is reported separately.
 * Not page step, last event kind, or lock held by.
 */
export function pagesByGrantEntryCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const grantEntryCount = grantEntryCountFromRow(row);
    let g = byCount.get(grantEntryCount);
    if (!g) {
      g = { grantEntryCount, pages: [] };
      byCount.set(grantEntryCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.grantEntryCount - b.grantEntryCount);

  return { groups, readablePages, unreadablePages };
}

/** Whole UTC calendar days from `firstDate` to `lastDate` (same date → 0); invalid inputs → 0. */
function utcCalendarDaySpan(firstDate, lastDate) {
  if (firstDate === "none" || lastDate === "none") return 0;
  const partsA = firstDate.split("-").map(Number);
  const partsB = lastDate.split("-").map(Number);
  if (partsA.length !== 3 || partsB.length !== 3) return 0;
  const [y1, m1, d1] = partsA;
  const [y2, m2, d2] = partsB;
  const dayMs = 86_400_000;
  return (Date.UTC(y2, m2 - 1, d2) - Date.UTC(y1, m1 - 1, d1)) / dayMs;
}

/** UTC calendar-day span from first to last log entry on a readable row; same calendar day → 0. */
export function logSpanDaysFromRow(row) {
  const firstLogDate = firstLogDateFromRow(row);
  const lastLogDate = lastLogDateFromRow(row);
  const span = utcCalendarDaySpan(firstLogDate, lastLogDate);
  return typeof span === "number" && Number.isFinite(span) ? span : 0;
}

/**
 * Group readable book rows by UTC calendar-day span from first to last log entry.
 * Unreadable rows are excluded; their count is reported separately.
 * Not first log date, last log date, or log entry count.
 */
export function pagesByLogSpanDaysFromRows(rows) {
  const bySpan = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const logSpanDays = logSpanDaysFromRow(row);
    let g = bySpan.get(logSpanDays);
    if (!g) {
      g = { logSpanDays, pages: [] };
      bySpan.set(logSpanDays, g);
    }
    g.pages.push(row.address);
  }

  for (const g of bySpan.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...bySpan.values()].sort((a, b) => a.logSpanDays - b.logSpanDays);

  return { groups, readablePages, unreadablePages };
}

/** How many distinct UTC calendar dates appear in a readable row's log entry times, or 0 when not a finite number. */
export function distinctLogDateCountFromRow(row) {
  const n = row.distinctLogDateCount;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many distinct UTC calendar dates appear in that page's log entry times.
 * Unreadable rows are excluded; their count is reported separately.
 * Not log span days, first log date, or last log date.
 */
export function pagesByDistinctLogDatesFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const distinctLogDateCount = distinctLogDateCountFromRow(row);
    let g = byCount.get(distinctLogDateCount);
    if (!g) {
      g = { distinctLogDateCount, pages: [] };
      byCount.set(distinctLogDateCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort(
    (a, b) => a.distinctLogDateCount - b.distinctLogDateCount,
  );

  return { groups, readablePages, unreadablePages };
}

/** Distinct log role count on a readable row (from page log events), or 0 when not a finite number. */
export function distinctLogRoleCountFromRow(row) {
  const n = row.distinctLogRoleCount;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many different role values appear in that page's log.
 * Unreadable rows are excluded; their count is reported separately.
 * Not distinct log actors, distinct log kinds, or distinct log dates.
 */
export function pagesByDistinctLogRolesFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const distinctLogRoleCount = distinctLogRoleCountFromRow(row);
    let g = byCount.get(distinctLogRoleCount);
    if (!g) {
      g = { distinctLogRoleCount, pages: [] };
      byCount.set(distinctLogRoleCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort(
    (a, b) => a.distinctLogRoleCount - b.distinctLogRoleCount,
  );

  return { groups, readablePages, unreadablePages };
}

/** Person entry count on a readable row (log events with role exactly `person`), or 0 when not a finite number. */
export function personEntryCountFromRow(row) {
  const n = row.personEntries;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many log entries on that page have role `person`.
 * Unreadable rows are excluded; their count is reported separately.
 * Not distinct log roles, grant entry count, or the page's person field.
 */
export function pagesByPersonEntryCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const personEntryCount = personEntryCountFromRow(row);
    let g = byCount.get(personEntryCount);
    if (!g) {
      g = { personEntryCount, pages: [] };
      byCount.set(personEntryCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.personEntryCount - b.personEntryCount);

  return { groups, readablePages, unreadablePages };
}

/** Tool entry count on a readable row (log events with role exactly `tool`), or 0 when not a finite number. */
export function toolEntryCountFromRow(row) {
  const n = row.toolEntries;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many log entries on that page have role `tool`.
 * Unreadable rows are excluded; their count is reported separately.
 * Not person entry count, distinct log roles, or log entry count.
 */
export function pagesByToolEntryCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const toolEntryCount = toolEntryCountFromRow(row);
    let g = byCount.get(toolEntryCount);
    if (!g) {
      g = { toolEntryCount, pages: [] };
      byCount.set(toolEntryCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.toolEntryCount - b.toolEntryCount);

  return { groups, readablePages, unreadablePages };
}

/** Prime entry count on a readable row (log events with role exactly `prime`), or 0 when not a finite number. */
export function primeEntryCountFromRow(row) {
  const n = row.primeEntries;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many log entries on that page have role `prime`.
 * Unreadable rows are excluded; their count is reported separately.
 * Not the page prime field, tool entry count, or log entry count.
 */
export function pagesByPrimeEntryCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const primeEntryCount = primeEntryCountFromRow(row);
    let g = byCount.get(primeEntryCount);
    if (!g) {
      g = { primeEntryCount, pages: [] };
      byCount.set(primeEntryCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.primeEntryCount - b.primeEntryCount);

  return { groups, readablePages, unreadablePages };
}

/** Prima entry count on a readable row (log events with actor exactly `prima`), or 0 when not a finite number. */
export function primaEntryCountFromRow(row) {
  const n = row.primaEntries;
  return typeof n === "number" && Number.isFinite(n) ? n : 0;
}

/**
 * Group readable book rows by how many log entries on that page have actor `prima`.
 * Unreadable rows are excluded; their count is reported separately.
 * Not prime entry count, the page prime field, actor prima-check, or log entry count.
 */
export function pagesByPrimaEntryCountFromRows(rows) {
  const byCount = new Map();
  let readablePages = 0;
  let unreadablePages = 0;

  for (const row of rows) {
    if (row.unreadable) {
      unreadablePages++;
      continue;
    }
    readablePages++;
    const primaEntryCount = primaEntryCountFromRow(row);
    let g = byCount.get(primaEntryCount);
    if (!g) {
      g = { primaEntryCount, pages: [] };
      byCount.set(primaEntryCount, g);
    }
    g.pages.push(row.address);
  }

  for (const g of byCount.values()) {
    g.pages.sort((a, b) => a.localeCompare(b));
  }

  const groups = [...byCount.values()].sort((a, b) => a.primaEntryCount - b.primaEntryCount);

  return { groups, readablePages, unreadablePages };
}