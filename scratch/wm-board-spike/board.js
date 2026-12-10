(function () {
  const STORAGE_KEY = "wm-board-spike-viewer-name";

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
      tbody.innerHTML = '<tr><td colspan="4" class="muted">No open passes with a claim in the fixture.</td></tr>';
      return;
    }
    for (const c of claims) {
      const tr = document.createElement("tr");
      tr.innerHTML = `<td>${esc(c.page)}</td><td>${esc(c.pass)}</td><td class="step">${esc(c.step)}</td><td>${esc(c.holder)}</td>`;
      tbody.appendChild(tr);
    }
  }

  function renderBoard(rows) {
    const tbody = document.querySelector("#board-table tbody");
    tbody.innerHTML = "";
    if (!rows.length) {
      tbody.innerHTML = '<tr><td colspan="5" class="muted">No fixture data. Run export-fixture.sh and open again.</td></tr>';
      return;
    }
    for (const row of rows) {
      const tr = document.createElement("tr");
      if (row.unreadable) {
        tr.innerHTML = `<td>${esc(row.address)}</td><td colspan="4" class="unreadable">${esc(row.unreadable)}</td>`;
        tbody.appendChild(tr);
        continue;
      }
      const lock = row.lockHeldBy
        ? `<div class="muted">lock: ${esc(row.lockHeldBy)}</div>`
        : "";
      tr.innerHTML = `
        <td><strong>${esc(row.address)}</strong><div class="muted">${esc(row.title || "")}</div></td>
        <td class="step">${esc(row.step)}</td>
        <td>${esc(row.claimedBy)}${lock}</td>
        <td>${esc(row.next)}</td>
        <td class="muted">${row.entries} entries<br>${esc(row.lastTime)}</td>`;
      tbody.appendChild(tr);
    }
  }

  function init() {
    const data = window.WM_BOARD_DATA;
    const metaEl = document.getElementById("fixture-meta");
    if (!data) {
      metaEl.textContent = "board-data.js missing — run gen-board-data.mjs";
      return;
    }
    metaEl.textContent = `${data.meta.source} · ${data.rows.length} pages · read-only`;
    renderBoard(data.rows);
    renderClaims(data.rows);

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

  document.addEventListener("DOMContentLoaded", init);
})();