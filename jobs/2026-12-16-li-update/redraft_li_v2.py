#!/usr/bin/env python3
"""ARCHIVAL ONLY — first-pass integrator (e070bf264). Director rule: redraft is by-hand; do not run this again."""
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parent
V1 = ROOT / "Layered Intelligence Core Design v1-copy.html"
V2 = ROOT / "Layered Intelligence Core Design v2.html"
TRAIL = ROOT / "redraft-trail" / "INTEGRATION-LOG.md"

NOTES = [
    "LI-S01", "LI-S02", "LI-S03", "LI-S04", "LI-S05", "LI-S06", "LI-S07",
    "LI-S08", "LI-S09", "LI-S10", "LI-S11", "LI-S12", "LI-S13", "LI-S14",
    "LI-S15", "LI-S16", "LI-S17", "LI-S18", "LI-S19", "LI-S20",
]


def main():
    html = V1.read_text(encoding="utf-8")
    log = ["# Redraft integration log\n", f"Source: v1.2 @ prima/recovery 384e28ee\n", f"Output: {V2.name}\n\n"]

    def strike(note_id: str, summary: str):
        log.append(f"- ~~{note_id}~~ — {summary}\n")

    # LI-S04: SVG labels (unique strings first)
    html = html.replace("L5 Person", "L0 Person · Director")
    html = html.replace("L4 Larger AI", "L1 LLM")
    html = html.replace("L3 Refined compute", "L2 Refined compute")
    html = html.replace("L2 SeqAddr search", "L3 SLM")
    html = html.replace("L1 Basic compute", "L4 Basic compute")
    strike("LI-S04", "Diagram row labels renumbered L0–L4 (LLM / ws / SLM / basic).")

    # Twin loop sidebar
    html = html.replace("L2 search", "L3 search")
    html = html.replace("then L1/3", "then L3")
    html = html.replace(
        "guardian\n          <text",
        "guardian (SLM)\n          <text",
    )
    strike("LI-S04", "Twin-loop sidebar text to L3 search + L3 guardian.")

    # LI-S11 scope + version
    html = html.replace(
        "Amalgamour Workshop · Layered intelligence · ws component · v1",
        "Amalgamour Workshop · Layered intelligence · Workshop-wide · v2 (private)",
    )
    html = html.replace(
        "This drawing seats that idea <b>inside the workstation</b> (t860u): five levels acting on the same pass without blurring grants. <b>v1.1</b> folds researcher clay v2 (Matthew’s center) into the search packet and LI-O7. It extends the <a href=\"../workstation/Workstation%20Core%20Design.html\">Workstation Core Design</a> v2.2 loop",
        "This drawing is the Workshop-wide levels design (t858u, t913u): five intelligence levels (L0–L4) acting on the same pass without blurring grants. The workstation is the primary L2 seat (t860u). It extends the current <a href=\"../workstation/Workstation%20Core%20Design.html\">Workstation Core Design</a> loop",
    )
    html = html.replace('<span>v1 · 2026-12-10</span>', '<span>v2 private · 2026-12-16</span>')
    strike("LI-S11", "Eyebrow Workshop-wide; ws core pointer de-versioned; metadata v2 private.")

    # Section eyebrow
    html = html.replace("1 · Five levels in ws", "1 · Five levels (L0–L4)")
    html = html.replace(
        "Rows are intelligence levels (Draft 01). Orange blocks are ws (L3). Purple is SeqAddr search (L2). Grey is basic compute (L1).",
        "Rows are intelligence levels L0–L4 (Draft 01, renumbered 2026-12-16). Orange blocks are ws (L2). Purple is SLM search/guardian (L3). Grey is basic compute (L4).",
    )

    # LI-S01 LI-P1 rewrite + LI-S02 LI-S03 insertion
    old_p1 = """<div class="q warn"><div class="qn">LI-P1 · LEVELS</div><h4>Five levels (summary)</h4><p class="pa"><b>L1</b> Basic compute — hashes, compares, records events.<br><b>L2</b> Small SeqAddr search model — neighborhoods, links, ambiguity flags; read-only.<br><b>L3</b> Refined compute — ws: scan, guide, template walk, session, outbox.<br><b>L4</b> Larger AI — builder: exploration, whys, tradeoffs, evidence in grant.<br><b>L5</b> Person — purpose, grant, override, promotion judgment, goal change.</p></div>"""

    new_p1 = """<div class="q warn"><div class="qn">LI-P1 · LEVELS</div><h4>Five levels (summary)</h4><p class="pa"><b>Level 0 (the Director) holds authority and responsibility (accountability) for outcomes.</b> L0 — Person · Director — purpose, grant, override, promotion judgment, goal change; like zero in math, the person is source and start (human life's reactions cannot be fully copied or predicted).<br><b>L1</b> LLM — larger language model: exploration, tradeoffs, interpretation, evidence in grant.<br><b>L2</b> Refined compute — Workstation procedures: scan, guide, template walk, session, outbox.<br><b>L3</b> SLM — specialized language model: SeqAddr search, <b>guardian</b> shape checks, or assistant to L2; read-only for search.<br><b>L4</b> Basic compute — hashes, compares, records events, deterministic validation.</p></div>
    <div class="tablewrap narrow"><table><thead><tr><th>Director L0–L4</th><th>Paper (Draft 01) L1–L5</th></tr></thead><tbody>
    <tr><td>L0 Person</td><td>L5 Person</td></tr><tr><td>L1 LLM</td><td>L4 Larger AI</td></tr>
    <tr><td>L2 Refined compute (ws)</td><td>L3 Refined compute</td></tr>
    <tr><td>L3 SLM (search · guardian · assistant)</td><td>L2 SeqAddr search</td></tr>
    <tr><td>L4 Basic compute</td><td>L1 Basic compute</td></tr></tbody></table></div>
    <motion class="q warn"><div class="qn">LI-P0 · AUTHORITY</div><h4>Grants and accountability</h4><p class="pa">The Director grants authority downward. Prime, sub-primes, builders, checkers, and researchers act inside their grants. <b>Capability is not permission</b> (PR-61). Intelligence level names the kind of operation; <b>role</b> names responsibility; <b>grant</b> names authority — accountability for outcomes stays at L0.</p></motion>
    <motion class="q warn"><div class="qn">LI-P3 · ROUTING</div><h4>Cheapest level first · climb to 0</h4><p class="pa">Default: try <b>L4 → L3 → L2 → L1 → L0</b> for the work at hand; primary, secondary, and third tiers when a task spans layers. When stuck, work <b>climbs toward L0</b> for judgment — analogy: keyboard before phone before face-to-face.</p></motion>"""

    if old_p1 not in html:
        raise SystemExit("LI-P1 block not found")
    html = html.replace(old_p1, new_p1.replace("<motion", "<div").replace("</motion>", "</div>"))
    strike("LI-S01", "Authority sentence verbatim in LI-P1.")
    strike("LI-S02", "Person-as-zero line in LI-P1.")
    strike("LI-S03", "LI-P0 grants/accountability.")
    strike("LI-S04", "Migration table + LI-P1 level definitions.")
    strike("LI-S05", "LI-P3 cheapest-first / climb-to-0.")

    # LI-S06 roles table after LI-P3
    roles = """
    <div class="q warn"><div class="qn">LI-P6 · ROLES</div><h4>Level ≠ role</h4>
    <div class="tablewrap narrow"><table><thead><tr><th>Role (examples)</th><th>Typical level</th><th>Notes</th></tr></thead><tbody>
    <tr><td>Director (person)</td><td>L0</td><td>Accountability for outcomes</td></tr>
    <tr><td>Prime / sub-prime / builder / checker / researcher</td><td>L1 LLM</td><td>Many L1 agents in different roles share L2–L4</td></tr>
    <tr><td>Workstation host</td><td>L2</td><td>Procedures, not “the intelligence”</td></tr>
    <tr><td>Search or guardian twin</td><td>L3 SLM</td><td>Guardian twin seated at L3 (Director ruling R6)</td></tr>
    <tr><td>Deterministic scripts</td><td>L4</td><td>Exact ops</td></tr></tbody></table></div></div>"""
    html = html.replace(
        "</p></div></div>\n    </div>\n  </section>\n\n  <section>\n    <div class=\"eyebrow\">2 · Search",
        "</p></div>" + roles + "\n    </div>\n  </section>\n\n  <section>\n    <div class=\"eyebrow\">2 · Search",
        1,
    )
    strike("LI-S06", "LI-P6 roles table.")

    # §2 screen + clay
    html = html.replace("(L2 — read-only)", "(L3 — read-only)")
    html = html.replace(
        "(L1 + L3 rules — not meaning)",
        "(L3 guardian SLM — shape only, not meaning)",
    )
    html = html.replace("(L3 first screen — then L4 questions)", "(L2 first screen — then L1 questions)")
    html = html.replace(
        "<b>Clay → packet (folded from researcher v2):</b> L5 recognition is a <b>candidate address</b>, not a verified SeqAddr. L2 may list neighborhoods and set <b>AMBIGUOUS</b> / <b>MISSING</b>; L3/L1 guardian checks shape and law only.",
        "<b>Clay → packet (folded from researcher v2):</b> <b>L0 recognition</b> is a <b>candidate address</b>, not a verified SeqAddr. <b>L3</b> may list neighborhoods and set <b>AMBIGUOUS</b> / <b>MISSING</b>; <b>L3 guardian</b> checks shape and law only. <b>L1</b> may interpret; model-proposed relationships stay distinct from human recognition (Codex advisory).",
    )
    strike("LI-S07", "§2 screen + clay path L0–L4; guardian at L3.")
    strike("LI-S04", "§2 level labels.")

    # §4
    html = html.replace(
        "In ws, <b>record</b> is local return + whys + session; <b>promote</b> stays in wf/page log (protected promotion), not inside the interactive ws loop (LI-O5). The short why at each job is the inheritance hook for the next worker (t637u).",
        "In ws, <b>record</b> is local return + session; <b>promote</b> stays on the Workstation gate / official record (protected promotion), not inside the interactive ws loop (LI-O5) — deliberate promotion under L0 authority. <b>Lead why</b> lives on the pack item; worker <b>why</b> only in a request or gap card (template grammar C-TG-5).",
    )
    html = html.replace(
        "Synthetic intuition (L4→L5), context starvation/noise (L2→L4), guardian overreach (L2→L4)",
        "Synthetic intuition (L1→L0), context starvation/noise (L3→L1), guardian overreach (L3→L1)",
    )
    html = html.replace("not seated gates tonight", "not seated gates in current builds")
    p4_extra = """
    <div class="q warn"><div class="qn">LI-P4 · MUTUAL</div><h4>Shared intelligence · helpmeet · apprenticeship (proposed)</h4><p class="pa">Levels share toward L0 so each tier improves together. AI is helpmeet, not replacement — apprenticeship is mutual learning, not automation only (Dec 14–15 workshop memory).</p></div>"""
    html = html.replace(
        '<div class="q warn"><div class="qn">LI-P2 · FAILURE MODES</div>',
        p4_extra + '\n      <div class="q warn"><div class="qn">LI-P2 · FAILURE MODES</div>',
    )
    strike("LI-S08", "§4 promotion + lead why.")
    strike("LI-S09", "Lead why vs worker why.")
    strike("LI-S12", "LI-P4 shared intelligence card.")
    strike("LI-S11", "Remove tonight wording in failure modes.")

    # §5 build assumptions
    html = html.replace(
        "<h2>OPINION NEEDED — layered intelligence (LI-O1 onward)</h2>\n    <p class=\"para\">Assumed answers for design and future ws builds. Do not wait on Matthew. Workstation WS-O1…WS-O8 unchanged on their page.</p>",
        "<h2>OPINION NEEDED — layered intelligence (LI-O1 onward)</h2>\n    <p class=\"para\">Assumed answers for design and future ws builds until the Director rules. Workstation WS-O1…WS-O8 unchanged on their page.</p>",
    )
    html = html.replace("degraded L2", "degraded L3")
    html = html.replace("L2 search model", "L3 search model")
    html = html.replace(
        "Guardian is <b>L3 ws rules + L1 checks</b> in-process",
        "Guardian twin is <b>L3 SLM</b> (shape checks) plus <b>L2 ws rules</b> and <b>L4 hash</b> checks in-process",
    )
    html = html.replace(
        "Default order Search → Guardian → ws hand → L4 walk, but L5 may redirect before hand; L4 may trigger re-search",
        "Default order Search (L3) → Guardian (L3) → ws hand (L2) → L1 walk, but L0 may redirect before hand; L1 may trigger re-search",
    )
    html = html.replace("Keeps tonight’s ws loop minimal", "Keeps current ws loop minimal")
    html = html.replace(
        "Protected promotion and signoff stay on page log / wf compute after return delivery",
        "Protected promotion and signoff stay on Workstation record / gate after return delivery",
    )
    html = html.replace(
        "for L4/person to resolve; L2 stays read-only",
        "for L1/person to resolve; L3 search stays read-only",
    )
    html = html.replace("allow L4 to propose addr commits", "allow L1 to propose addr commits")
    strike("LI-S11", "§5 stale wording; LI-O renumber + guardian R6.")
    strike("LI-S04", "LI-O level refs.")

    # C-LI1
    html = html.replace(
        "Five <b>intelligence</b> levels (L1–L5) vs five <b>SeqAddr</b> levels",
        "Five <b>intelligence</b> levels (L0–L4; historical logs may still say L1–L5) vs five <b>SeqAddr</b> levels",
    )
    strike("LI-S11", "C-LI1 migration note.")

    # §7
    html = html.replace(
        "<h2>Testable against Matthew’s Draft 02 paper</h2>\n    <p class=\"para\">Paper on",
        "<h2>Demonstrated behavior (Dec 10 labs; not re-run on pass-19)</h2>\n    <p class=\"para\"><b>Demonstrated:</b> rows marked PASS/PROXY below (Dec 10 demo ws). <b>Proposed:</b> Supplement 02 backlog. <b>Future research:</b> Prime metrics, rejection lab extension. Paper on",
    )
    html = html.replace("keeps job answers (L3)", "keeps job answers (L2)")
    html = html.replace("close needs outcome (L1)", "close needs outcome (L4)")
    html = html.replace("guardian/L1 shape)", "guardian/L3 shape + L4 hash)")
    html = html.replace(
        "<div class=\"q warn\"><div class=\"qn\">LI-LAB-03 · FAIL</div><h4>Partial field accept</h4><p class=\"pa\">Min ws is job-level only; Draft 02 §3 three-card scenario not built.</p></div>",
        "<div class=\"q warn\"><div class=\"qn\">LI-LAB-03 · PARTIAL</div><h4>Partial field accept</h4><p class=\"pa\">Field-level flags wired in return template grammar (C-TG-4); pass-19 template-grammar ws not replayed for this card — three-card UX still open.</p></div>",
    )
    html = html.replace(
        "\n    <p class=\"para\">Workshop Core map on branch <code>cursor/workshop-core-layered-2026-12-10</code> (@ <code>a52b9b42</code>) still carries <b>FOLD (researcher)</b> for candidate-address → packet — not edited on labs branch; v17 title collides with Dec 1 overview (recorded in sub-prime return).</p>\n  </section>",
        "\n    <p class=\"para\"><b>Advisory backlog (Supplement 02):</b> LI-R1 Prime bottleneck · LI-R2 knowledge lifecycle · LI-R3 worker startup · LI-R4 exception supervision · LI-R5 disposition vs outcome · LI-R6 metrics · rejection lab extension (LI-LAB-05+). Not Director decisions.</p>\n  </section>",
    )
    strike("LI-S10", "§7 labels + LAB-03 partial + strip stale FOLD.")
    strike("LI-S04", "§7 level refs.")
    strike("LI-S15-LI-S20", "§7 advisory backlog paragraph.")

    # Open questions + change record
    open_q = """
  <section>
    <div class="eyebrow">8 · Open questions</div>
    <h2>Not settled here</h2>
    <p class="para">Both options preserved per Director instruction — do not resolve without ruling.</p>
    <div class="qs">
      <div class="q now"><div class="qn">LI-Q1 · L2 WORDING</div><h4>What “L2” names</h4>
      <p class="pa"><b>Option A (Director t956u / levels sheet):</b> L2 = small fast models — data collection, organization, answers — background services.<br><b>Option B (this core v1.2 / Workstation):</b> L2 = refined compute — ws procedures, coordination, template walk.<br>Current v2 text uses Option B for L2 and seats SLM at L3 (RULINGS R3, R6).</p></div>
      <div class="q now"><div class="qn">LI-Q2 · PACK-06</div><p class="pa">Competency test (Prime folder) vs Workstation LI pack naming — see update list R8 defer.</p></div>
      <div class="q now"><div class="qn">LI-Q3 · PUBLIC TWIN</div><p class="pa">Deferred: private v2 only (RULINGS R4).</p></div>
    </div>
  </section>
  <section>
    <div class="eyebrow">9 · Change record (v2 private)</div>
    <h2>Adopted · adapted · deferred · rejected</h2>
    <div class="tablewrap"><table><thead><tr><th>Item</th><th>Verdict</th><th>Why</th></tr></thead><tbody>
    <tr><td>L0–L4 renumber + migration table</td><td>Adopted</td><td>RULINGS R3, LI-S04</td></tr>
    <tr><td>L1=LLM, L3=SLM, guardian at L3</td><td>Adopted</td><td>RULINGS R3, R6</td></tr>
    <tr><td>Workshop-wide scope</td><td>Adopted</td><td>R2</td></tr>
    <tr><td>Supplement 01 process + redraft trail</td><td>Adopted</td><td>R1</td></tr>
    <tr><td>Prime bottleneck, lifecycle, metrics</td><td>Adapted (advisory)</td><td>Codex C2/C4/C11/C12 → Supp 02, not seated</td></tr>
    <tr><td>Level/role/authority separation</td><td>Adopted</td><td>Codex C3 adapted + LI-P0/P6</td></tr>
    <tr><td>Clay + model proposal distinction</td><td>Adopted</td><td>C10 + LI-S07</td></tr>
    <tr><td>Rejection lab extension</td><td>Deferred</td><td>C5 — backlog LI-R/LI-LAB-05+</td></tr>
    <tr><td>Edit Workshop/Workstation cores now</td><td>Rejected (defer)</td><td>R8 — their next versions</td></tr>
    <tr><td>Public twin HTML</td><td>Deferred</td><td>R4</td></tr>
    <tr><td>Renumber WS-P3 find-ladder</td><td>Rejected</td><td>Not intelligence levels (update list)</td></tr>
    </tbody></table></div>
  </section>"""

    html = html.replace(
        '  <section>\n    <div class="eyebrow">Changes by version</div>',
        open_q + '\n  <section>\n    <div class="eyebrow">Changes by version</div>',
    )
    changes_v2 = """      <div class="q"><div class="qn">v2 private · 2026-12-16</div><p>Director redraft on work/cursor: Supplement 01 integrated (LI-S01–S14); Supplement 02 advisory backlog (LI-S15–S20); L0–L4 throughout; authority sentence; roles/routing; guardian at L3 SLM; Workshop-wide scope. Job folder copy — prima/recovery HTML untouched until Prime merge.</p></div>\n"""
    html = html.replace(
        '<div class="q"><div class="qn">v1 · 2026-12-10</div>',
        changes_v2 + '      <div class="q"><div class="qn">v1 · 2026-12-10</div>',
    )
    strike("LI-S13", "Open questions + change record + v2 changelog.")
    strike("LI-S14", "Rulings reflected in change record.")

    html = html.replace(
        "Sits beside Workstation Core v2.2; does not reopen",
        "Sits beside the current Workstation core; does not reopen",
    )

    # Clay card authority line
    html = html.replace(
        "clay stays with the person.</p></div>",
        "clay stays with the person. <b>Level 0 (the Director) holds authority and responsibility (accountability) for outcomes.</b></p></div>",
    )
    strike("LI-S01", "Authority sentence on clay card.")

    TRAIL.parent.mkdir(parents=True, exist_ok=True)
    log.append(f"\n**Notes integrated:** {len([l for l in log if l.startswith('- ~~')])} strike lines ({len(NOTES)} supplement IDs).\n")
    TRAIL.write_text("".join(log), encoding="utf-8")
    V2.write_text(html, encoding="utf-8")
    print(f"Wrote {V2} ({len(html)} bytes)")
    print(f"Trail: {TRAIL}")


if __name__ == "__main__":
    main()