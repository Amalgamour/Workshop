# Core designs index

**Home:** `docs/design/cores/` on branch **`prima/recovery`**.  
**Stages:** Stage-scoped cores remain under `stage2/` … `stage9/` (see `NIGHT-INDEX-2026-12-09.md`).  
**Model:** Cursor (core designer) · gathered 2026-12-15.

---

## Current designs (one folder per core)

| Design | Folder | Current version (file) | Source commit | Private / public | Public on workstation | Status | Supplements & notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **Prime** | `prime/` | `Prime Core Design.html` (v1.3 working) | `3667847d` | Both (`Prime Core Design - Public.html` / `.md`, `Public - v1.3-WORKING.md`) | No | **Under review** (v1.3) | `Prime Core Design - Supplement 02` (+ Public); `FIXES-v1.3.md`; `v1.3-WORKING.md` |
| **Redraft** | `redraft/` | `Redraft Core Design - Draft 03.html` (seated) | `cb51cfb6` private; public twins same ref | Both (`… Draft 03 - Public.html` / `.md`) | No | **Seated** (race 2 stop rule) | Legacy pack: `Redraft Core Design - Supplement 01.md` / `02.md` (+ Public); race 3 beside: `Redraft Core Design - Draft 03 - Supplement 01.md`; `FIXES-DRAFT03.md`; `… Draft 03 - working.md`; Hand Card (+ Public) |
| **Workshop** | `workshop/` | `Workshop Core Design.html` | `prima/recovery` HEAD (matches `claude-build/cores-2026-12-09` tree) | Private HTML only in repo | No | **Draft / proposal** (layered workshop core) | — |
| **Workstation** | `workstation/` | `Workstation Core Design.html` (**v3.1**, seated 2026-12-23) | Cleanup draft `41b1d5f7` (`collab/int-levels-handout-2026-12-14`, `drafts/2026-12-21-cleanup/`) | Private HTML only | No | **Seated** 2026-12-23 (Matthew approved Dec 23) | Team notes under `workstation/team/`. Previous v3.0 in `archive/workstation/` |
| **Layered intelligence** | `layered-intelligence/` | `Layered Intelligence Core Design.html` (**v1.3**, seated 2026-12-23) | Cleanup draft `41b1d5f7` (`collab/int-levels-handout-2026-12-14`, `drafts/2026-12-21-cleanup/`) | Private HTML only | No | **Seated** 2026-12-23 (Matthew approved Dec 23) | Previous v1.2 in `archive/layered-intelligence/` |
| **Pack** | `pack/` | `Pack Design.html` | Seated on recovery | Private HTML | No | **Approved** (per `README.md` examples) | — |
| **Core template** | `core-template/` | `core-template.html` | Seated on recovery | Private HTML | No | **Template** (not a seated core) | `core-template - Supplement 01.md` (prime branch); `core-template - Supplement 02.md` (redraft branch) |

**Retired (not current row):** **wf** → `archive/wf/wf Core Design.html`. Copies also remain inside `docs/review/` packs (unchanged).

**Loose spec (historical):** `archive/spec-reference/CORE-AND-TOOLS-SPEC.md`.

---

## Archive (older generations & branch candidates)

| Design | Archive path | What is stored |
| --- | --- | --- |
| **Workshop** | `archive/workshop/` | `WORKSHOP-CORE-DESIGN` v4, v16, v17, 2026-11-30 `.md` / `.html` (from `docs/design/`, byte-preserved) |
| **wf** | `archive/wf/` | `wf Core Design.html` |
| **Prime** | `archive/prime/` | v1.1 / v1.2 private & public HTML/MD, `USE-TEST-v1.1` / `v1.2` |
| **Redraft** | `archive/redraft/` | v1 `Redraft Core Design.html` (+ Public); **Draft 02** full set (private, public, working) |
| **Workstation** | `archive/workstation/` | Alternate `Workstation Core Design.html` from `workstation-core-2026-12-10`, `ws-tui-core-loop-2026-12-15`, `layered-intelligence-design-2026-12-10`, `workshop-core-layered-2026-12-10` (candidates only). **Replaced on seating:** `Workstation Core Design - v3.0.html` (the `prima/build` @ `4909b3ee` copy, md5 `2a717615…`, byte-preserved) |
| **Layered intelligence** | `archive/layered-intelligence/` | **Replaced on seating:** `Layered Intelligence Core Design - v1.2.html` (the `prima/build` @ `4909b3ee` copy, byte-preserved) |
| **Spec** | `archive/spec-reference/` | `CORE-AND-TOOLS-SPEC.md` |

---

## OPEN — which is current?

| Topic | Candidates | Notes |
| --- | --- | --- |
| **Workstation** | **A:** `workstation/Workstation Core Design.html` on `prima/recovery` (md5 `2a717615…`) · **B:** `archive/workstation/… ws-tui-2026-12-15.html` (md5 `67fc4742…`) · **C:** `… workstation-core-2026-12-10.html` (md5 `9e080be3…`) · **D:** layered / workshop-layered branch copies (md5 `34cac79a…`) | Gather kept **A** as the recovery tip; **B–D** archived as branch candidates only. Director ruling needed before seating or workstation publish. **Update 2026-12-23:** v3.1 (cleanup of **A**, Checker-approved) is now seated on `prima/build`; **A** (v3.0) kept as `archive/workstation/Workstation Core Design - v3.0.html`. |
| **Workshop** | Recovery `Workshop Core Design.html` vs `workshop-core-layered-2026-12-10` branch | **Same md5** on compare — no conflict. |
| **Prime v1.3 seat** | `Prime Core Design.html` + `v1.3-WORKING.md` vs archived v1.2 | v1.3 **under review** per Director; not merged from PR branch. |

---

## Related indexes (unchanged)

- **Stage cores:** `NIGHT-INDEX-2026-12-09.md`
- **How to author cores:** `README.md` (process); **this file** is the catalog of seated/home copies.