# Stale Stage 2 wording — checker report

**Checker run:** 2026-12-10  
**List under review:** branch `firesale/stale-stage2-wording-2026-12-10`, tip `396e309564afc03726397acba7a6ec02ea89af77` (`docs/journal/firesale-2026-12-10/stale-stage2-wording/LIST.md`)  
**Checker output branch:** `firesale/stale-stage2-wording-check-2026-12-10`  
**Survey ref (content):** `cursor/stage2-cores-2026-12-09` (remote `origin/cursor/stage2-cores-2026-12-09`)  
**Ruling applied (not re-litigated):** Matthew 2026-12-09 (t832u) — Stage 2 = Workshop Manager (four goals); lock the door moves to a later unnamed stage; Goal 3 is not secured login. Older roadmap may keep historical wording; no v17 edit recommendations.

---

## Count verification

| Metric | LIST claims | Checker |
|--------|------------:|--------:|
| Section A rows | 23 | 23 |
| Section B rows | 6 | 6 |
| Section C rows | 3 | 3 |
| Section D rows | 6 | 6 |
| Section E rows | 1 | 1 |
| **Total hits** | **39** | **39** |

Method: count data rows matching `` | `branch` `` in `LIST.md` (39); per-section totals match the summary table.

Section E correctly states there is no Goal 3 secured-login hit on `cursor/stage2-cores-2026-12-09` Stage 2 cores; `Stage 2 Overview Core Design.html` Goal 3 card uses unsecured “Add sign-in” wording (verified ~line 231 on survey ref).

---

## Prima spot-checks

| Claim | Result |
|-------|--------|
| Roadmap `ROADMAP-2026-11-18.md` lines 58 and 79 on `cursor/stage2-cores-2026-12-09` still say Stage 2 “Lock the door” | **Confirmed.** Table row 58: `\| 2 Lock the door \|`; heading line 79: `### Stage 2. Lock the door (K8 step 1)`. Kind `older roadmap` is appropriate; historical text, not a firesale edit target per ruling. |
| `firesale/stage3-framing-2026-12-10` … `stage3-framing/FRAMING.md` line 18: Stage 2 “lock the door” first | **Confirmed** (item 3 under “How that proof is supposed to read as a story”). Stale for current Stage 2 framing; trial note classification fits. |
| `firesale/goal2-framing-2026-12-10` … `goal2-framing/NOTE.md` line 36: Goal 3 secured sign-in | **Confirmed** (“**Not in goal 2**” row). Stale; trial note classification fits. |
| `Stage 2 Overview Core Design.html` line 241 — count as Section A stale hit? | **Debatable / weak for Section A title.** Line 241 is SVG `aria-label` legend text: “Red only compute writes after lock.” The same page explicitly states lock the door is not a Stage 2 goal and moves to a later stage (~lines 234, 248–252). The hit does not *name* Stage 2 as lock the door; it couples “after lock” to Stage 2 diagram coloring. Fair as *residual lock-timing wording* in a Stage 2 proposal artifact; **unfair** if Section A is read strictly as “Stage 2 = lock the door” naming. Better fit: Section C–style lock wording, or a separate “diagram legend” note. |
| Roadmap line 473 quoted as `done (t432.md:5; t424.md:12). Nothing above is deleted.` — does that line alone say later work waits for Matthew to unpark? | **No.** That substring is only the tail of note v3 item 1. It does not mention Matthew or unpark. The full bullet (lines 472–474) says Stage 2 “Lock the door” is **parked until the build is done** (historical stage numbering). That is stale **build-park / old Stage 2 identity** content (overlap with Section A), not the “builder passes parked until Matthew unparks” pattern used in rows 70–74. **Misleading quote** for Section D’s Matthew-unpark theme; row still belongs in the survey as roadmap stale text if the column is widened to “build done” waits. |

---

## Line-number accuracy (sample)

Most spot-checked paths and line numbers match content on the survey ref. **Two NIGHT-INDEX rows are off:**

| LIST section | Path | LIST line | Actual line for quoted text |
|--------------|------|----------:|------------------------------:|
| A | `docs/design/cores/NIGHT-INDEX-2026-12-09.md` | 37 | **35** (`**Matthew / roadmap:** Stage 2 goal and K8 step 1…`) |
| D | same | 213 | **211** (`Parked on design pages until Matthew unparks seated passes…`) |

Quoted strings still appear in the file; navigation by line number alone will miss for these two rows.

---

## Verdict (plain words)

The list’s **39 hit total and per-section counts are correct.** Spot-checks support the list’s main claims: historical roadmap still frames Stage 2 as lock the door; Stage 3 and Goal 2 firesale notes still carry stale dependencies; Goal 3 secured-login appears only where Section E says. Treat **`older roadmap`** and **`trial note`** kinds as the list header describes—no need to edit v17 for roadmap history.

**Caveats for triage readers:** (1) Section A row for `Stage 2 Overview` line 241 is a borderline stale hit under the section title. (2) Section D roadmap row at line 473 is categorized partly by the surrounding “parked until build is done” bullet, not by the quoted substring, and does not document Matthew-unpark wording. (3) Fix line numbers for two `NIGHT-INDEX-2026-12-09.md` entries before using the list as a line-precise work order.

**Overall:** Accept the list as an accurate **inventory and count** for the firesale; use kinds and ruling to avoid unnecessary roadmap or v17 churn.

---

*Checker: report only. No edits to LIST, cores, roadmap, spikes, wf source, or v17.*