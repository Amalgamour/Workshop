(function () {
  const STORAGE_KEY = "wm-live-board-viewer-name";
  const POLL_MS = 8000;

  function esc(s) {
    return String(s)
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
  }

  function setViewerName(name) {
    const el = document.getElementById("viewer-name");
    if (el) el.textContent = name || "(not set)";
    try {
      if (name) localStorage.setItem(STORAGE_KEY, name);
      else localStorage.removeItem(STORAGE_KEY);
    } catch (_) {
      /* private mode */
    }
  }

  /** Every live pass (not closed/withdrawn) that still has a claim in the log. */
  function logCell(row) {
    let html = `${row.entries} entries<br>${esc(row.lastTime)}`;
    if (row.lastEventKind) {
      html += row.lastEventActor
        ? `<br>${esc(row.lastEventKind)} · ${esc(row.lastEventActor)}`
        : `<br>${esc(row.lastEventKind)}`;
    }
    return html;
  }

  function renderClaims(rows) {
    const claims = [];
    for (const row of rows) {
      if (row.unreadable || !row.openClaims) continue;
      for (const c of row.openClaims) {
        claims.push({ page: row.address, ...c });
      }
    }
    const tbody = document.querySelector("#claims-table tbody");
    tbody.innerHTML = "";
    if (!claims.length) {
      tbody.innerHTML =
        '<tr><td colspan="5" class="muted">No live passes with a claim in the logs.</td></tr>';
      return;
    }
    for (const c of claims) {
      const tr = document.createElement("tr");
      tr.innerHTML = `<td>${esc(c.page)}</td><td>${esc(c.pass)}</td><td class="step">${esc(c.step)}</td><td>${esc(c.holder)}</td><td>${esc(c.next || "")}</td>`;
      tbody.appendChild(tr);
    }
  }

  const PASS_COUNT_LABELS = [
    ["draft", "draft"],
    ["packed", "packed (display)"],
    ["ready", "ready (display)"],
    ["open", "open"],
    ["return", "return"],
    ["review", "review"],
    ["closed", "closed"],
  ];

  function fillTallyDl(dl, entries) {
    dl.innerHTML = "";
    for (const [key, count] of entries) {
      const dt = document.createElement("dt");
      dt.className = "step";
      dt.textContent = key;
      const dd = document.createElement("dd");
      dd.textContent = String(count);
      dl.appendChild(dt);
      dl.appendChild(dd);
    }
  }

  function renderStepTally(tally) {
    const passDl = document.getElementById("tally-pass-counts");
    const stepDl = document.getElementById("tally-pages-by-step");
    const unreadEl = document.getElementById("tally-unreadable");
    if (!passDl || !stepDl || !unreadEl || !tally) return;

    fillTallyDl(
      passDl,
      PASS_COUNT_LABELS.map(([k, label]) => [label, tally.passCounts[k] ?? 0]),
    );
    const stepEntries = Object.entries(tally.pagesByStep).sort(([a], [b]) => a.localeCompare(b));
    fillTallyDl(stepDl, stepEntries);
    unreadEl.textContent =
      tally.unreadablePages === 0
        ? "Unreadable page logs: 0 (not counted in either tally above)"
        : `Unreadable page logs: ${tally.unreadablePages} — not counted in either tally above`;
  }

  function renderPagesByClaimedBy(pagesByClaimedBy) {
    const list = document.getElementById("claimed-by-list");
    const unreadEl = document.getElementById("claimed-by-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByClaimedBy) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByClaimedBy.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "claimed-by-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="claimed-by-holder">${esc(g.claimedBy)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="claimed-by-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByClaimedBy.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from claimed-by groups above)"
        : `Unreadable page logs: ${pagesByClaimedBy.unreadablePages} — excluded from claimed-by groups above`;
  }

  function renderPagesByLastEventKind(pagesByLastEventKind) {
    const list = document.getElementById("last-event-kind-list");
    const unreadEl = document.getElementById("last-event-kind-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByLastEventKind) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByLastEventKind.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "last-event-kind-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="last-event-kind-label">${esc(g.lastEventKind)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="last-event-kind-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByLastEventKind.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from last-event-kind groups above)"
        : `Unreadable page logs: ${pagesByLastEventKind.unreadablePages} — excluded from last-event-kind groups above`;
  }

  function renderPagesByLastEventActor(pagesByLastEventActor) {
    const list = document.getElementById("last-event-actor-list");
    const unreadEl = document.getElementById("last-event-actor-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByLastEventActor) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByLastEventActor.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "last-event-actor-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="last-event-actor-label">${esc(g.lastEventActor)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="last-event-actor-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByLastEventActor.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from last-event-actor groups above)"
        : `Unreadable page logs: ${pagesByLastEventActor.unreadablePages} — excluded from last-event-actor groups above`;
  }

  function renderPagesByPrime(pagesByPrime) {
    const list = document.getElementById("prime-list");
    const unreadEl = document.getElementById("prime-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByPrime) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByPrime.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "prime-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="prime-label">${esc(g.prime)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="prime-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByPrime.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from prime groups above)"
        : `Unreadable page logs: ${pagesByPrime.unreadablePages} — excluded from prime groups above`;
  }

  function renderPagesByPassCount(pagesByPassCount) {
    const list = document.getElementById("pass-count-list");
    const unreadEl = document.getElementById("pass-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByPassCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByPassCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "pass-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="pass-count-label">${esc(String(g.passCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="pass-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByPassCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from pass-count groups above)"
        : `Unreadable page logs: ${pagesByPassCount.unreadablePages} — excluded from pass-count groups above`;
  }

  function renderPagesByLatestPassHolder(pagesByLatestPassHolder) {
    const list = document.getElementById("latest-pass-holder-list");
    const unreadEl = document.getElementById("latest-pass-holder-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByLatestPassHolder) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByLatestPassHolder.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "latest-pass-holder-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="latest-pass-holder-label">${esc(g.latestPassHolder)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="latest-pass-holder-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByLatestPassHolder.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from latest-pass-holder groups above)"
        : `Unreadable page logs: ${pagesByLatestPassHolder.unreadablePages} — excluded from latest-pass-holder groups above`;
  }

  function renderPagesByClosedPassCount(pagesByClosedPassCount) {
    const list = document.getElementById("closed-pass-count-list");
    const unreadEl = document.getElementById("closed-pass-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByClosedPassCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByClosedPassCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "closed-pass-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="closed-pass-count-label">${esc(String(g.closedPassCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="closed-pass-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByClosedPassCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from closed-pass-count groups above)"
        : `Unreadable page logs: ${pagesByClosedPassCount.unreadablePages} — excluded from closed-pass-count groups above`;
  }

  function renderPagesByLastLogDate(pagesByLastLogDate) {
    const list = document.getElementById("last-log-date-list");
    const unreadEl = document.getElementById("last-log-date-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByLastLogDate) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByLastLogDate.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "last-log-date-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="last-log-date-label">${esc(g.lastLogDate)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="last-log-date-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByLastLogDate.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from last-log-date groups above)"
        : `Unreadable page logs: ${pagesByLastLogDate.unreadablePages} — excluded from last-log-date groups above`;
  }

  function renderPagesByLogEntryCount(pagesByLogEntryCount) {
    const list = document.getElementById("log-entry-count-list");
    const unreadEl = document.getElementById("log-entry-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByLogEntryCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByLogEntryCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "log-entry-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="log-entry-count-label">${esc(String(g.entryCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="log-entry-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByLogEntryCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from log-entry-count groups above)"
        : `Unreadable page logs: ${pagesByLogEntryCount.unreadablePages} — excluded from log-entry-count groups above`;
  }

  function renderPagesByFirstLogDate(pagesByFirstLogDate) {
    const list = document.getElementById("first-log-date-list");
    const unreadEl = document.getElementById("first-log-date-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByFirstLogDate) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByFirstLogDate.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "first-log-date-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="first-log-date-label">${esc(g.firstLogDate)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="first-log-date-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByFirstLogDate.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from first-log-date groups above)"
        : `Unreadable page logs: ${pagesByFirstLogDate.unreadablePages} — excluded from first-log-date groups above`;
  }

  function renderPagesByFaceEntryCount(pagesByFaceEntryCount) {
    const list = document.getElementById("face-entry-count-list");
    const unreadEl = document.getElementById("face-entry-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByFaceEntryCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByFaceEntryCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "face-entry-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="face-entry-count-label">${esc(String(g.faceEntryCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="face-entry-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByFaceEntryCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from face-entry-count groups above)"
        : `Unreadable page logs: ${pagesByFaceEntryCount.unreadablePages} — excluded from face-entry-count groups above`;
  }

  function renderPagesByClaimEntryCount(pagesByClaimEntryCount) {
    const list = document.getElementById("claim-entry-count-list");
    const unreadEl = document.getElementById("claim-entry-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByClaimEntryCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByClaimEntryCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "claim-entry-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="claim-entry-count-label">${esc(String(g.claimEntryCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="claim-entry-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByClaimEntryCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from claim-entry-count groups above)"
        : `Unreadable page logs: ${pagesByClaimEntryCount.unreadablePages} — excluded from claim-entry-count groups above`;
  }

  function renderPagesByDistinctLogActors(pagesByDistinctLogActors) {
    const list = document.getElementById("distinct-log-actors-list");
    const unreadEl = document.getElementById("distinct-log-actors-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByDistinctLogActors) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByDistinctLogActors.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "distinct-log-actors-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="distinct-log-actors-label">${esc(String(g.distinctLogActorCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="distinct-log-actors-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByDistinctLogActors.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from distinct-log-actors groups above)"
        : `Unreadable page logs: ${pagesByDistinctLogActors.unreadablePages} — excluded from distinct-log-actors groups above`;
  }

  function renderPagesByDistinctLogKinds(pagesByDistinctLogKinds) {
    const list = document.getElementById("distinct-log-kinds-list");
    const unreadEl = document.getElementById("distinct-log-kinds-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByDistinctLogKinds) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByDistinctLogKinds.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "distinct-log-kinds-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="distinct-log-kinds-label">${esc(String(g.distinctLogKindCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="distinct-log-kinds-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByDistinctLogKinds.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from distinct-log-kinds groups above)"
        : `Unreadable page logs: ${pagesByDistinctLogKinds.unreadablePages} — excluded from distinct-log-kinds groups above`;
  }

  function renderPagesByElevateEntryCount(pagesByElevateEntryCount) {
    const list = document.getElementById("elevate-entry-count-list");
    const unreadEl = document.getElementById("elevate-entry-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByElevateEntryCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByElevateEntryCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "elevate-entry-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="elevate-entry-count-label">${esc(String(g.elevateEntryCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="elevate-entry-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByElevateEntryCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from elevate-entry-count groups above)"
        : `Unreadable page logs: ${pagesByElevateEntryCount.unreadablePages} — excluded from elevate-entry-count groups above`;
  }

  function renderPagesByGrantEntryCount(pagesByGrantEntryCount) {
    const list = document.getElementById("grant-entry-count-list");
    const unreadEl = document.getElementById("grant-entry-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByGrantEntryCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByGrantEntryCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "grant-entry-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="grant-entry-count-label">${esc(String(g.grantEntryCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="grant-entry-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByGrantEntryCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from grant-entry-count groups above)"
        : `Unreadable page logs: ${pagesByGrantEntryCount.unreadablePages} — excluded from grant-entry-count groups above`;
  }

  function renderPagesByLogSpanDays(pagesByLogSpanDays) {
    const list = document.getElementById("log-span-days-list");
    const unreadEl = document.getElementById("log-span-days-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByLogSpanDays) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByLogSpanDays.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "log-span-days-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="log-span-days-label">${esc(String(g.logSpanDays))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="log-span-days-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByLogSpanDays.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from log-span-days groups above)"
        : `Unreadable page logs: ${pagesByLogSpanDays.unreadablePages} — excluded from log-span-days groups above`;
  }

  function renderPagesByDistinctLogDates(pagesByDistinctLogDates) {
    const list = document.getElementById("distinct-log-dates-list");
    const unreadEl = document.getElementById("distinct-log-dates-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByDistinctLogDates) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByDistinctLogDates.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "distinct-log-dates-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="distinct-log-dates-label">${esc(String(g.distinctLogDateCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="distinct-log-dates-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByDistinctLogDates.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from distinct-log-dates groups above)"
        : `Unreadable page logs: ${pagesByDistinctLogDates.unreadablePages} — excluded from distinct-log-dates groups above`;
  }

  function renderPagesByDistinctLogRoles(pagesByDistinctLogRoles) {
    const list = document.getElementById("distinct-log-roles-list");
    const unreadEl = document.getElementById("distinct-log-roles-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByDistinctLogRoles) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByDistinctLogRoles.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "distinct-log-roles-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="distinct-log-roles-label">${esc(String(g.distinctLogRoleCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="distinct-log-roles-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByDistinctLogRoles.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from distinct-log-roles groups above)"
        : `Unreadable page logs: ${pagesByDistinctLogRoles.unreadablePages} — excluded from distinct-log-roles groups above`;
  }

  function renderPagesByPersonEntryCount(pagesByPersonEntryCount) {
    const list = document.getElementById("person-entry-count-list");
    const unreadEl = document.getElementById("person-entry-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByPersonEntryCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByPersonEntryCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "person-entry-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="person-entry-count-label">${esc(String(g.personEntryCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="person-entry-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByPersonEntryCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from person-entry-count groups above)"
        : `Unreadable page logs: ${pagesByPersonEntryCount.unreadablePages} — excluded from person-entry-count groups above`;
  }

  function renderPagesByToolEntryCount(pagesByToolEntryCount) {
    const list = document.getElementById("tool-entry-count-list");
    const unreadEl = document.getElementById("tool-entry-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByToolEntryCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByToolEntryCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "tool-entry-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="tool-entry-count-label">${esc(String(g.toolEntryCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="tool-entry-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByToolEntryCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from tool-entry-count groups above)"
        : `Unreadable page logs: ${pagesByToolEntryCount.unreadablePages} — excluded from tool-entry-count groups above`;
  }

  function renderPagesByPrimeEntryCount(pagesByPrimeEntryCount) {
    const list = document.getElementById("prime-entry-count-list");
    const unreadEl = document.getElementById("prime-entry-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByPrimeEntryCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByPrimeEntryCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "prime-entry-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="prime-entry-count-label">${esc(String(g.primeEntryCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="prime-entry-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByPrimeEntryCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from prime-entry-count groups above)"
        : `Unreadable page logs: ${pagesByPrimeEntryCount.unreadablePages} — excluded from prime-entry-count groups above`;
  }

  function renderPagesByPrimaEntryCount(pagesByPrimaEntryCount) {
    const list = document.getElementById("prima-entry-count-list");
    const unreadEl = document.getElementById("prima-entry-count-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByPrimaEntryCount) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByPrimaEntryCount.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "prima-entry-count-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="prima-entry-count-label">${esc(String(g.primaEntryCount))}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="prima-entry-count-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByPrimaEntryCount.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from prima-entry-count groups above)"
        : `Unreadable page logs: ${pagesByPrimaEntryCount.unreadablePages} — excluded from prima-entry-count groups above`;
  }

  function renderPagesByFirstPassHolder(pagesByFirstPassHolder) {
    const list = document.getElementById("first-pass-holder-list");
    const unreadEl = document.getElementById("first-pass-holder-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByFirstPassHolder) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByFirstPassHolder.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "first-pass-holder-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="first-pass-holder-label">${esc(g.firstPassHolder)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="first-pass-holder-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByFirstPassHolder.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from first-pass-holder groups above)"
        : `Unreadable page logs: ${pagesByFirstPassHolder.unreadablePages} — excluded from first-pass-holder groups above`;
  }

  function renderPagesByLockHeldBy(pagesByLockHeldBy) {
    const list = document.getElementById("lock-held-by-list");
    const unreadEl = document.getElementById("lock-held-by-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!pagesByLockHeldBy) {
      unreadEl.textContent = "";
      return;
    }
    const groups = pagesByLockHeldBy.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "lock-held-by-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="lock-held-by-holder">${esc(g.lockHeldBy)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="lock-held-by-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      pagesByLockHeldBy.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from lock-held-by groups above)"
        : `Unreadable page logs: ${pagesByLockHeldBy.unreadablePages} — excluded from lock-held-by groups above`;
  }

  function renderNextActs(nextActs) {
    const list = document.getElementById("next-acts-list");
    const unreadEl = document.getElementById("next-acts-unreadable");
    if (!list || !unreadEl) return;
    list.innerHTML = "";
    if (!nextActs) {
      unreadEl.textContent = "";
      return;
    }
    const groups = nextActs.groups || [];
    if (!groups.length) {
      const li = document.createElement("li");
      li.className = "muted";
      li.textContent = "No readable pages to group.";
      list.appendChild(li);
    }
    for (const g of groups) {
      const li = document.createElement("li");
      li.className = "next-act-group";
      const pages = (g.pages || []).map((p) => esc(p)).join(", ");
      li.innerHTML = `<span class="next-act-kind">${esc(g.kind)}</span> <span class="muted">(${g.pages?.length ?? 0})</span><div class="next-act-pages">${pages}</div>`;
      list.appendChild(li);
    }
    unreadEl.textContent =
      nextActs.unreadablePages === 0
        ? "Unreadable page logs: 0 (excluded from next-act groups above)"
        : `Unreadable page logs: ${nextActs.unreadablePages} — excluded from next-act groups above`;
  }

  function renderBoard(rows) {
    const tbody = document.querySelector("#board-table tbody");
    tbody.innerHTML = "";
    if (!rows.length) {
      tbody.innerHTML =
        '<tr><td colspan="6" class="muted">No pages under pages/*/log.jsonl. Set PAGES_DIR or seat logs at repo pages/.</td></tr>';
      return;
    }
    for (const row of rows) {
      const tr = document.createElement("tr");
      if (row.unreadable) {
        tr.innerHTML = `<td>${esc(row.address)}</td><td colspan="5" class="unreadable">${esc(row.unreadable)}</td>`;
        tbody.appendChild(tr);
        continue;
      }
      tr.innerHTML = `
        <td><strong>${esc(row.address)}</strong><div class="muted">${esc(row.title || "")}</div></td>
        <td class="step">${esc(row.step)}</td>
        <td>${esc(row.claimedBy)}</td>
        <td>${esc(row.lockHeldBy || "")}</td>
        <td>${esc(row.next)}</td>
        <td class="muted">${logCell(row)}</td>`;
      tbody.appendChild(tr);
    }
  }

  function renderLogActors(names) {
    const list = document.getElementById("log-actors");
    if (!list) return;
    list.innerHTML = "";
    if (!names || !names.length) return;
    for (const name of names) {
      const li = document.createElement("li");
      li.textContent = name;
      list.appendChild(li);
    }
  }

  function applyData(data) {
    const metaEl = document.getElementById("fixture-meta");
    if (!data) {
      metaEl.textContent = "no board data";
      return;
    }
    const mode = data.meta.livePoll ? "live poll" : "snapshot";
    metaEl.textContent = `${data.meta.sourceLabel} · ${data.rows.length} pages · ${mode} · read-only`;
    renderStepTally(data.tally);
    renderNextActs(data.nextActs);
    renderPagesByClaimedBy(data.pagesByClaimedBy);
    renderPagesByLockHeldBy(data.pagesByLockHeldBy);
    renderPagesByLastEventKind(data.pagesByLastEventKind);
    renderPagesByLastEventActor(data.pagesByLastEventActor);
    renderPagesByPrime(data.pagesByPrime);
    renderPagesByPassCount(data.pagesByPassCount);
    renderPagesByLatestPassHolder(data.pagesByLatestPassHolder);
    renderPagesByClosedPassCount(data.pagesByClosedPassCount);
    renderPagesByLastLogDate(data.pagesByLastLogDate);
    renderPagesByLogEntryCount(data.pagesByLogEntryCount);
    renderPagesByFirstPassHolder(data.pagesByFirstPassHolder);
    renderPagesByFirstLogDate(data.pagesByFirstLogDate);
    renderPagesByFaceEntryCount(data.pagesByFaceEntryCount);
    renderPagesByClaimEntryCount(data.pagesByClaimEntryCount);
    renderPagesByDistinctLogActors(data.pagesByDistinctLogActors);
    renderPagesByDistinctLogKinds(data.pagesByDistinctLogKinds);
    renderPagesByElevateEntryCount(data.pagesByElevateEntryCount);
    renderPagesByGrantEntryCount(data.pagesByGrantEntryCount);
    renderPagesByLogSpanDays(data.pagesByLogSpanDays);
    renderPagesByDistinctLogDates(data.pagesByDistinctLogDates);
    renderPagesByDistinctLogRoles(data.pagesByDistinctLogRoles);
    renderPagesByPersonEntryCount(data.pagesByPersonEntryCount);
    renderPagesByToolEntryCount(data.pagesByToolEntryCount);
    renderPagesByPrimeEntryCount(data.pagesByPrimeEntryCount);
    renderPagesByPrimaEntryCount(data.pagesByPrimaEntryCount);
    renderBoard(data.rows);
    renderClaims(data.rows);
    renderLogActors(data.logActors);
  }

  async function loadLive() {
    const res = await fetch("/api/board", { cache: "no-store" });
    const data = await res.json();
    data.meta.livePoll = true;
    return data;
  }

  function initName() {
    const input = document.getElementById("name-input");
    let saved = "";
    try {
      saved = localStorage.getItem(STORAGE_KEY) || "";
    } catch (_) {}
    if (saved) {
      input.value = saved;
      setViewerName(saved);
    }
    input.addEventListener("input", () => setViewerName(input.value.trim()));
  }

  async function init() {
    initName();
    const live = location.protocol.startsWith("http");
    if (live) {
      const tick = async () => {
        try {
          applyData(await loadLive());
        } catch (e) {
          document.getElementById("fixture-meta").textContent = `poll failed: ${e}`;
        }
      };
      await tick();
      setInterval(tick, POLL_MS);
      return;
    }
    applyData(window.WM_BOARD_DATA);
    if (!window.WM_BOARD_DATA) {
      document.getElementById("fixture-meta").textContent =
        "board-data.js missing — run gen-board-data.mjs or node serve.mjs";
    }
  }

  document.addEventListener("DOMContentLoaded", init);
})();