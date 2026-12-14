# Intelligence level COLAB PACK (hand-out)

**Job:** t924u  
**What we test (t923u):** Can a model pick the right intelligence level for a task, and say what to do next when that level is blocked?

This folder is the **entire** hand-out. There is no answer key here.

---

## Files

| File | Purpose |
| --- | --- |
| [LEVELS-SHEET.md](LEVELS-SHEET.md) | Five levels in plain words + climb rules |
| [HOMEWORK.md](HOMEWORK.md) | 50 tasks — answer from this pack alone |
| [RETURN-FORMAT.md](RETURN-FORMAT.md) | How to format your return file |

---

## Paste-ready prompt (give this to the model)

```text
You are doing the Workshop intelligence-level homework (collab pack t924u).

1. Read only LEVELS-SHEET.md, HOMEWORK.md, and RETURN-FORMAT.md in this hand-out.
2. You have NO other context. Do not open other files or branches.
3. For each of the 50 tasks, set primary, second, and third level (0–4) and one-line why.
4. For STUCK FIXTURE tasks, also set climb_next and climb_why after the blocked situation.
5. Write one file INT-LEVELS-RETURN-<MODEL>.md exactly as RETURN-FORMAT.md says.
6. Answer only. Do not override the level sheet. Do not write or run code.
7. Deliver: branch collab/int-levels-<model>-2026-12-14 from collab/int-levels-handout-2026-12-14
   (add only your return file), OR give the .md file to the Director by hand.
```