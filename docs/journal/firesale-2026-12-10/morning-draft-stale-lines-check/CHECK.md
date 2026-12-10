# Morning draft stale-lines inventory — checker pass

**Checker:** Cursor (checker)  
**Note under review:** `docs/journal/firesale-2026-12-10/morning-draft-stale-lines/NOTE.md` (not edited)  
**Note branch:** `firesale/morning-draft-stale-lines-2026-12-10`  
**Checker branch:** `firesale/morning-draft-stale-lines-check-2026-12-10`  
**Note branch tip at review start:** `615b5cb4d7cf1d47f5bbb24fa95669b6ec6334d6`  
**Note inventory commit cited in report table:** `4c926898d18357f26cc0cf2ef373c3b23c443ed6` (tip-recording follow-up at `615b5cb4` only fills the report table; stale inventory body unchanged since `4c926898`)  
**Reader pin (draft):** `firesale/morning-report-plain-live-columns-2026-12-10` @ `b5f68da61f33c7aa934a26552df48270d3ebab60` → `docs/journal/firesale-2026-12-10/morning-report-plain-live-columns/DRAFT.md`

## Verdict: **pass**

Quoted draft line numbers and clauses match the reader pin. The note’s “true now” column and pin/apply-branch story align with the draft’s later results sections and with `origin` tips spot-checked below. Matthew touchpoints are listed in a separate inventory section, not mislabeled as stale-draft failures.

---

## `firesale/*` head count (checker recount)

| When | Command | Count |
|------|---------|------:|
| Note snapshot | **2026-12-10 02:47:55 EST** (stated in `NOTE.md` line 11, report table line 74) | **179** |
| Checker run | **2026-12-10 02:49:57 EST** — `git ls-remote --heads origin 'firesale/*' \| wc -l` | **181** |

Rise after the note timestamp is consistent with draft § Scale on origin (“count keeps rising”). Not treated as a note error.

---

## Draft quotes vs reader pin (stale table lines)

All **15** stale rows use draft line numbers that exist on pin `b5f68da`. Tight quotes were checked against those lines.

| Draft line(s) | Quote check | `NOTE.md` “true now” / meta |
|---------------|-------------|-----------------------------|
| 90–91, 98 | **140** @ **02:16:01 EST**; “for this draft” | **179** @ **02:47:55 EST** on origin; partial/yes earlier-pin flags — OK (lines 21–22, 11) |
| 122 | Seventh label one-column slash; not two columns | Settled two columns per draft 328–329; apply trial named — OK (line 23) |
| 134, 136, 138, 140 | Spike @ `f1a70ad`; proposals **not applied**; unchanged on proposal branches | Apply branches on separate lines; pins unchanged — OK (lines 24–27) |
| 146, 148, 156 | Live board one column; proposed only; nothing applied | Live apply branch draft 334–339; meta 318–319, 336–337 — OK (lines 28–30) |
| 250 | Fixture claims still **open passes** @ `f1a70ad` | Claims follow-on draft 324–325; closing 366 over-broad — OK (line 31) |
| 268 | Live board book header one column | Pin @ `d588d3ac` vs apply branch; retroactive scope at 336–337 — OK (line 32) |
| 326 (clause 1) | One column **unless** later live trial | **Yes** — draft 334–338 is that later trial — OK (line 33, first row) |
| 326 (clause 2) | “Does **not** claim the live board was split” | Draft **does** report split on `firesale/live-board-two-column-apply-2026-12-10` (draft 334–339); note marks **No** / contradicted — OK (line 33, second row) |
| 366 | Spike UI **open passes**; book header **one column** | Over-broad after apply/claims trials; original pins still match — OK (line 35) |

**In-draft staleness callouts not double-counted:** draft 286–287 flagged in note lines 41–42 — verified on pin.

---

## Named trial branches (`git fetch origin` then `origin/<branch>`)

| Branch | Draft pin | `origin` tip | Status |
|--------|-----------|--------------|--------|
| `firesale/wm-board-spike-2026-12-10` | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` | `f1a70ad969c9a7c1f9a684422a7401d1dc723a28` | confirmed |
| `firesale/wm-live-board-2026-12-10` | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` | `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` | confirmed |
| `firesale/board-spike-two-column-apply-2026-12-10` | `6b40eecc39901e1616ff2ddab99475e9d573fffd` | `6b40eecc39901e1616ff2ddab99475e9d573fffd` | confirmed |
| `firesale/board-spike-two-column-claims-2026-12-10` | `25f16377f3058fb94388a46e1e2aa5c9282935b7` | `25f16377f3058fb94388a46e1e2aa5c9282935b7` | confirmed |
| `firesale/live-board-two-column-apply-2026-12-10` | `58d754883881a63550959ce9fa6a16823afde29a` | `58d754883881a63550959ce9fa6a16823afde29a` | confirmed |

---

## Matthew parked list (allowed touchpoints)

Section **Matthew — parked work** (`NOTE.md` lines 49–63) quotes draft Stage 1 verification and **go / hold / redo** sentences (draft 46, 56–60, 78–82, 181, 374–378). It inventories what the draft still says Matthew may do; it does not fold that list into the stale table or add new obligations. Per checker rules: **pass** (not a failure mode).

---

## Report table in `NOTE.md`

| Field | Note value | Checker |
|-------|------------|---------|
| Stale entries | **15** | Matches table row count (`NOTE.md` lines 21–35) |
| Branch | `firesale/morning-draft-stale-lines-2026-12-10` | OK |
| Tip (after commit) | `4c926898…` | OK — content commit; branch tip later is metadata-only (`615b5cb4`) |

---

*Model: Cursor (checker)*