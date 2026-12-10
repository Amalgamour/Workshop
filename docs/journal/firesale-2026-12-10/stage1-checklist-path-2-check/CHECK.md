# Stage 1 checklist path-2 — checker report

**Checker:** Cursor (trial branch checker)  
**Subject:** `docs/journal/firesale-2026-12-10/stage1-checklist-path-2/CHECKLIST.md` on `firesale/stage1-checklist-path-2-2026-12-10` at `13430a5e45349a38f5e8c113d0732fc369c48431`  
**Compared to:** `docs/journal/firesale-2026-12-10/stage1-checklist-path/CHECKLIST.md` on `firesale/stage1-checklist-path-2026-12-10` at `4312c5851904757f1bbb2a510d6dee352f33a8ab`  
**Original checklist reference:** `docs/journal/firesale-2026-12-10/stage1-checklist/CHECKLIST.md` on `firesale/stage1-checklist-2026-12-10` at `b6084dcee20c2b53dfc9d6f8e9fa24bb8406ee71`

---

## Verdict: path fix — **pass**

The second path draft aligns the Stage 1 **done-when** last checkbox with the on-disk return path that includes the **`game`** segment. The known return file is `practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md`.

### Quotes (subject checklist, current line numbers)

**Line 182** (disk path block):

```
practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md
```

**Line 204** (last done-when checkbox):

```
- [ ] `wf show 10.10.10.9091 05.01 --full` shows your return (and the file `practice-wf-work\game\.workshop\returns\10.10.10.9091.05.01.md` exists).
```

### What changed vs first path draft

| Item | First path draft (`4312c58`) | Second path draft (`13430a5`) |
|------|------------------------------|-------------------------------|
| Disk path (§8) | Included `game` (line 180 in that revision) | Unchanged intent; line **182** includes `game` |
| Done-when last checkbox | Generic “file under `.workshop\returns\` exists” — **omitted `game`** | Names full path including `game` — line **204** |
| Banner / notes | No second-path banner | Adds banner: follow **live `wf` screen** (why first); documents §5 vs live order |

**Matthew Stage 1 verification:** Not performed in this checker run; not claimed done here.

---

## Upstream branches unchanged at cited tips

- **`firesale/stage1-checklist-path-2026-12-10`:** Remote tip is `4312c5851904757f1bbb2a510d6dee352f33a8ab`; `CHECKLIST.md` matches that commit (no drift).
- **`firesale/stage1-checklist-2026-12-10`:** Remote tip is `b6084dcee20c2b53dfc9d6f8e9fa24bb8406ee71`; original `stage1-checklist/CHECKLIST.md` matches that commit (no drift). Subject draft states the original checklist branch was not edited.

---

## Stale parked question

**Parked question 3** (“Done-when checkbox — should the last checkbox name `game\.workshop\returns\` explicitly like the corrected disk path?”) is **stale**: line **204** now names the full path including `game`. Resolve or drop question 3 on a future edit (this checker did not edit the checklist).

---

## Other notes (not path-fix scope)

- **§5 narrative** still describes typing test words before `Why does this job exist?`; live `wf work` asks **why first**. The subject banner directs readers to follow the live screen; question 2 in parked questions remains open.
- **Original checklist** (`b6084dc`) still omits `game` in both disk path and done-when; only path drafts corrected that segment.

---

## Parked questions for Prima

1. **Promote path-2?** Second path draft fixes done-when vs disk path and adds the live-`wf` banner. Should this become the canonical seated doc, or merge the path fix back into `firesale/stage1-checklist-2026-12-10` without the trial banner?
2. **§5 rewrite** — On promotion, rewrite §5 to why-then-typing to match live `wf`, or keep narrative + banner + `stage1-aid-path/AID.md` only?
3. **Parked Q3 cleanup** — Remove or strike question 3 now that line 204 names `game`?
4. **Original checklist** — Leave `firesale/stage1-checklist-2026-12-10` frozen at `b6084dc`, or open a separate path-fix branch on the source checklist (still without Matthew-facing edits until seated)?
5. **Seating** — What is the merge/promotion gate after Matthew verifies Stage 1 on Windows (who signs off, which branch target)?

---

## Checker branch

**Branch:** `firesale/stage1-checklist-path-2-check-2026-12-10`  
**This file only;** checklist not edited.