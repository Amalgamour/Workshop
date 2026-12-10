# Morning report plain claims-next draft — checker pass

**Checker:** Cursor (checker)  
**Draft under review:** `docs/journal/firesale-2026-12-10/morning-report-plain-claims-next/DRAFT.md`  
**Draft branch:** `firesale/morning-report-plain-claims-next-2026-12-10`  
**Draft tip:** `9183cab9c7f9d1e6e25395c2a576aebd7f7f9bfd`  
**Parent draft:** `docs/journal/firesale-2026-12-10/morning-report-plain-next-acts/DRAFT.md` on `firesale/morning-report-plain-next-acts-2026-12-10` @ `a94723bd1ddc21e5861833c92fe43af1d939bd40`  
**Checker branch:** `firesale/morning-report-plain-claims-next-check-2026-12-10`  
**Trial branch cited in new section:** `firesale/live-board-claims-next-2026-12-10` @ `e6574f58be043f86a8e04717aae5b739a0650624`  
**Trial checker cite in draft:** `firesale/live-board-claims-next-check-2026-12-10` @ `1ec763185c3c2f3067725ab46e1fef6d15ba5395` (pushed tip; not parent commit `cbd2a3b6`)

## Verdict: **pass**

---

## 1. Diff vs parent draft (allowed edits only)

Normalized header **Branch** (line 5) and **Source input** (line 6), then compared the rest to the parent `DRAFT.md`.

Result: the only diff is one inserted block **immediately after** the **Later results — live board next acts (trial)** closing line `**Trial only.** Not seated. Not merged.` (parent line 474). The next-acts section still ends with its own **Trial only.** line. Tail from **Later results — book setup goals (note)** through `*Model: Cursor (builder)*` matches the parent byte-for-byte.

Inserted section title: **Later results — live board claims next (trial)**.

---

## 2. New section vs checked trial

Prima re-ran on trial tip `e6574f58` with fixture pages present:

```text
node scratch/wm-live-board/run-checks.mjs
```

- **Fixture:** `scratch/wm-board-spike/fixture/pages` — **16** page directories with `log.jsonl` (not 0-page fallback).
- **Claims table headers:** Page, Pass, Step, Claimed by, Next — confirmed by `check-claims-next.mjs`.
- **Empty claims row:** `colspan` **5** — confirmed in `check-claims-next` (`board.js renders claim next and empty-row colspan 5`).
- **Three claimed passes** (page, pass, step, claimed by, next sentence):

  | Page | Pass | Step | Claimed by | Next (full sentence) |
  | --- | --- | --- | --- | --- |
  | 90.50.00.0001 | 05.01 | return | Cursor-1 | a checker (not the builder) runs wf check 90.50.00.0001 1 |
  | 90.50.10.0403 | 05.01 | return | Cursor-1 | a checker (not the builder) runs wf check 90.50.10.0403 1 |
  | 90.50.10.0424 | 05.03 | return | Grok-5 | a checker (not the builder) runs wf check 90.50.10.0424 3 |

- **Book columns** unchanged: Page, Step, Claimed by, Lock held by, Next, Log; Claimed by and Lock held by separate (`check-board`, `check-claims-next`).
- **Step tally** and **Pages by next act** still present and passing (`check-step-tally`, `check-next-acts`).
- **Sign-in** local and unsecured (`check-signin-log-names`).

| Check | Draft claims | Rerun result |
| --- | --- | --- |
| `run-checks.mjs` | 7 passed, 0 failed | **7 passed, 0 failed** |
| `check-board.mjs` | 16 ok | **16 ok, 0 fail, 16 rows** |
| `check-signin-log-names.mjs` | 9 ok | **9 ok, 0 fail** |
| `check-last-event.mjs` | 24 ok | **24 ok, 0 fail** |
| `check-step-tally.mjs` | 9 ok | **9 ok, 0 fail** |
| `check-next-acts.mjs` | 10 ok | **10 ok, 0 fail** |
| `check-claims-next.mjs` | 8 ok | **8 ok, 0 fail** |

Exit code: **0**.

---

## 3. Retroactive claims-Next wording (rule 4)

The new section does **not** say earlier sentences in this draft already described a **Next** column on the claims table. The parent draft has no such prior sentence; the insertion does not claim one.

---

## 4. Framing

| Requirement | Result |
| --- | --- |
| Stage 2 is the Workshop Manager and the four approved goals | OK in new section (lines 504–506 of draft) and unchanged in parent body |
| Lock the door is a later unnamed stage, not Stage 2 | OK |
| Secured sign-in is later work, not Stage 2 | OK |
| No new parked-question list | OK (no added list) |
| Do not say later work waits for Matthew to unpark | OK (no such sentence added) |
| Do not say Matthew owes Stage 1 verification | OK (parent Stage 1 wording unchanged: “You still need your own **Stage 1 verification**”; no “owes” wording) |

---

## Mismatches

None.

---

*Model: Cursor (checker)*