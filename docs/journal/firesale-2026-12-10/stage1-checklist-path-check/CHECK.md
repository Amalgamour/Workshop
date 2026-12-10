# Stage 1 checklist path draft — checker report

**Reviewed:** `docs/journal/firesale-2026-12-10/stage1-checklist-path/CHECKLIST.md` on `firesale/stage1-checklist-path-2026-12-10` at `4312c5851904757f1bbb2a510d6dee352f33a8ab`.

**Compared to:** `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md` on `firesale/stage1-checklist-2026-12-10` at `b6084dcee20c2b53dfc9d6f8e9fa24bb8406ee71`.

**Canonical return path (expected):** `practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md`

Checker did not run Matthew Stage 1 verification on Windows. Report only.

---

## Verdict

**Accept the path draft with one documented inconsistency.** The §8 disk path includes `game` as required. The “Stage 1 done when” last checkbox still names `.workshop\returns\` without `game`, matching the original checklist wording and leaving the prima catch **confirmed**, not rejected.

---

## Checks

| Check | Result |
|-------|--------|
| §8 disk return path includes `game` | **Pass** |
| Prima catch (disk path vs done-when) | **Confirmed** — see quotes below |
| Banner states live `wf work` asks why first | **Pass** |
| §5 not rewritten (vs original at `b6084dc`) | **Pass** — body identical |
| No four pass-tail teaching lines added | **Pass** — no packed / ready / open / return tail ladder added |
| Original checklist branch tip unchanged | **Pass** — `origin/firesale/stage1-checklist-2026-12-10` still `b6084dce` |

---

## Path fix (correct)

```180:180:docs/journal/firesale-2026-12-10/stage1-checklist-path/CHECKLIST.md
practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md
```

Original (wrong — missing `game`) at `b6084dc`:

```
practice-wf-work\.workshop\returns\10.10.10.9091.05.01.md
```

---

## Prima catch — confirmed

Disk path names `game`; done-when still does not.

```202:202:docs/journal/firesale-2026-12-10/stage1-checklist-path/CHECKLIST.md
- [ ] `wf show 10.10.10.9091 05.01 --full` shows your return (and the file under `.workshop\returns\` exists).
```

Same fragment existed on the original at line 198 (`b6084dc`). The path edit fixed §8 only; the checkbox was copied unchanged.

---

## Banner (why first)

```6:6:docs/journal/firesale-2026-12-10/stage1-checklist-path/CHECKLIST.md
> **Job 1 prompt order:** §5 below walks typing test words before `Why does this job exist?`. Live `wf work` asks **why first**, then typing (aligned with `docs/journal/firesale-2026-12-10/stage1-aid-path/AID.md` on `firesale/stage1-aid-path-2026-12-10`). Follow the screen, not §5’s narrative order.
```

---

## Diff summary (path vs original checklist)

- Added draft banner (lines 3–6) citing source branch/tip `b6084dc`.
- §8 return file path: inserted `\game` before `.workshop`.
- Added “Parked questions (team — not for Matthew)” (four team questions, not four pass/fail verifier lines).
- All procedural sections §1–§8 body text including §5 unchanged aside from the path line above.

---

## Parked questions (checker — team)

1. Align done-when line 202 with `game\.workshop\returns\` (path draft question 3 already asks this).
2. Whether this path draft, not the `b6084dc` checklist, becomes canonical Stage 1 doc after merge.
3. Whether §5 should ever be rewritten to match live prompt order, or banner + aid remain the source of truth.
4. Whether optional `wf verify` stays in Stage 1 checklist scope.

---

## Scope notes

- Did not edit checklist, aid, wf source, cores, or v17 files.
- Did not merge, open a PR, or force-push the reviewed branches.