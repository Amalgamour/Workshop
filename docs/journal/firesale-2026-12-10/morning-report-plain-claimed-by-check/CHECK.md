# Morning report plain draft (claimed-by) — checker report

**Verdict: PASS**

| Field | Value |
| --- | --- |
| Draft branch | `firesale/morning-report-plain-claimed-by-2026-12-10` |
| Draft tip (reviewed) | `be91364cc2bb327d7c030c82840c36758af7edb9` |
| Parent draft branch | `firesale/morning-report-plain-claims-next-2026-12-10` |
| Parent draft tip | `9183cab9c7f9d1e6e25395c2a576aebd7f7f9bfd` |
| Draft file | `docs/journal/firesale-2026-12-10/morning-report-plain-claimed-by/DRAFT.md` |
| Parent draft file | `docs/journal/firesale-2026-12-10/morning-report-plain-claims-next/DRAFT.md` |
| Trial branch | `firesale/live-board-claimed-by-2026-12-10` |
| Trial tip | `df0c996286fcbe4fc5c457c92977621ce6accab2` |
| Trial checker branch | `firesale/live-board-claimed-by-check-2026-12-10` |
| Trial checker tip | `5f1179216eaf62c1f738f7069e79226c41f24c89` |
| Checker branch | `firesale/morning-report-plain-claimed-by-check-2026-12-10` |
| Delivered / merged | No — draft input only |

## 1. Parent diff scope (allowed edits only)

Compared parent tip `9183cab9` vs draft tip `be91364c` for `DRAFT.md` paths above. The unified diff has **no hunks outside** these edits:

1. Header **Branch** line: `firesale/morning-report-plain-claimed-by-2026-12-10`.
2. Header **Source input** line: claims next draft on `firesale/morning-report-plain-claims-next-2026-12-10` @ `9183cab9c7f9d1e6e25395c2a576aebd7f7f9bfd`.
3. One inserted section **Later results — live board pages by claimed by (trial)** placed immediately after the **Later results — live board claims next (trial)** closing line `**Trial only.** Not seated. Not merged.` The claims-next section still ends with its own `**Trial only.**` line before the new section.

Everything after the insertion (`---`, **Later results — book setup goals**, through `*Model: Cursor (builder)*`) matches the parent byte-for-byte.

## 2. New section vs checked trial

The inserted section matches trial `df0c9962` and checker `5f117921`:

- **16** fixture pages, **0** unreadable.
- **Pages by claimed by** groups readable book rows by **Claimed by**; **none** is its own group; **Lock held by** is not used for this list.
- **Cursor-1:** `90.50.00.0001`, `90.50.10.0403`.
- **Grok-5:** `90.50.10.0424`.
- **none:** `90.50.10.0404`, `0407`, `0408`, `0415`, `0416`, `0419`, `0423`, `0426`, `0701`, `0702`, `0703`, `0704`, `0705` (13 pages).
- Book columns stay **Page**, **Step**, **Claimed by**, **Lock held by**, **Next**, **Log**.
- Checker counts in the draft match the trial checker: `run-checks` **8 passed, 0 failed**; `check-board` **16 ok**; `check-signin-log-names` **9 ok**; `check-last-event` **24 ok**; `check-step-tally` **9 ok**; `check-next-acts` **10 ok**; `check-claims-next` **8 ok**; `check-claimed-by` **10 ok**.

## 3. Rerun `run-checks` at trial tip (fixture required)

At trial tip `df0c996286fcbe4fc5c457c92977621ce6accab2` with `scratch/wm-board-spike/fixture/pages` present (**16** page dirs):

```
run-checks: 8 passed, 0 failed
check-board: 16 ok, 0 fail, 16 rows
check-signin-log-names: 9 ok, 0 fail
check-last-event: 24 ok, 0 fail
check-step-tally: 9 ok, 0 fail
check-next-acts: 10 ok, 0 fail
check-claims-next: 8 ok, 0 fail
check-claimed-by: 10 ok, 0 fail
```

`check-claimed-by` reported three groups (`Cursor-1`, `Grok-5`, `none` with 13 pages), matching the draft list.

## 4. No false “already described” claim

The new section does **not** open with “Earlier sentences in this draft already described **Pages by claimed by**”. The parent draft contains no **Pages by claimed by** wording.

## 5. Framing (new section and unchanged body)

- Stage 2 is the **Workshop Manager** and the **four approved goals** (stated in the new section).
- **Lock the door** is a **later unnamed stage**; **Secured sign-in** is **later work**, not Stage 2.
- The new section does not introduce a parked-question list, does not say later work waits for Matthew to unpark, and does not add “Matthew owes Stage 1 verification” beyond the unchanged parent copy (“You still need your own **Stage 1 verification**…”).

## 6. Draft status

Header lines state **This is a draft**, **not the delivered morning report**, and **Nothing from the fire sale is merged or seated.** No merge performed by this checker pass.

---

Model: Cursor (checker)