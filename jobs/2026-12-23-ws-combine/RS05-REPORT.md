# RS05 final read · clean file only

**File:** `Workstation Core Design - combined v3.2.html`  
**Script:** inline Python probe `combine-rs05-probe.py` (read-only; not used to write HTML)

| Check | Pass | Evidence |
| --- | --- | --- |
| Note-free | **PASS** | No `>>> NOTE` / `<<< END NOTE` in clean file |
| Line starts | **PASS** | Manual reread; no orphan lowercase continuation lines |
| Table rows | **PASS** | §2b, §4b, §2c tables one row per `<tr>` in source |
| Numbered lists | **PASS** | §0 test `<ul>` and diagrams intact |
| Move marks | **PASS** | No cut/paste placeholders |
| Stale cross-refs | **PASS** | §0a ↔ §4b transport chain; M04/M07 on pull row; §0b banner points to §0a/§4b |

**Probes:** no residual `L5`; no product `guided CLI` (historical quotes only); no live why-first gate (only “dropped” appendix prose in §2).

**Stale cross-refs found:** none beyond fixes applied during integrate.