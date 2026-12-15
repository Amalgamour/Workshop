# WALKTHROUGH — three real passes under the new wf

SCAFFOLDING. Not a wf page.
Assumes the redesign in DESIGN.md is built (pin still `1034432b` until Matthew moves it).
Every step names the **command** and the **log kind** appended (or “no log”).
Actors use plain names.

Page-set for these walks (already granted on band door `90.50.10`):
- pages: `90.50.10.0447`, `90.50.10.0448`, `90.50.10.0445`
- blanks: none needed here
- sub-lead on set: Cursor (sub-prime) — may draft/pack/issue/publish-pack inside set (D156)
- page Prime stays Prima; only Prima signoff/close

---

## Walk A — code pass (full check)

**Pack:** `0447-05.01` (close/publish enforce). 
**Builder:** Local Grok. **Checker:** Codex-2. **Prime:** Prima. 
**check-tier:** full.

### A0. Setup (already true)
- Band door has page-set including 0447.
- Page `90.50.10.0447` exists; Prima is prime; grant covers `src/`, `tests/`.

### A1. Issue sequence (one lock — D158)
1. `wf lockout 90.50.10.0447 05 --reason "issue-sequence 05.01" --session issue --as Cursor` 
 - Log: `lockout` (worker=Cursor, face=05, session=issue).
2. `wf face-write 90.50.10.0447 06 --text "…note before draft (catch 64)…" --as Cursor` 
 - Log: `face` (06). Still holding session — no mid release.
3. `wf draft 90.50.10.0447 --file pack.txt --as Cursor` 
 - Log: `draft` (role `delegate` under D156 proxy / set sub-lead). Tail → `draft`.
4. `wf pack 90.50.10.0447 1 --as Cursor` 
 - Log: `pack` (role `delegate`; templates 5; check-tier full; done-when from pack field; wf pin SHA recorded). Tail → `pack` **not issued**.
5. `wf issue 90.50.10.0447 1 --as Cursor` 
 - Log: `issue` (pack_hash, prompt hashes, branch, by=Cursor, set=…). **Does not publish.** Tail still `pack`, now **issued**.
6. `wf publish-pack 90.50.10.0447 1 --as Cursor` 
 - Git: commit `pages/90.50.10.0447` on `packs`, push. **No log kind** (today and new: publish is git, not a log entry). Allowed because set sub-lead + page in set (D156).
7. `wf builder-prompt 90.50.10.0447 1` 
 - **No log.** Prints sealed prompt for the builder.
8. `wf release 90.50.10.0447 --session issue --as Cursor` 
 - Log: `release` (session issue ends).

**Status next after A5:** claim (issued). 
**Board:** Ready / issued (not bare “claim me” before issue).

### A2. Build
9. `wf claim 90.50.10.0447 1 --as LocalGrok` 
 - Log: `claim`. Tail → `open`. 
 - Refuse if: no issue; already claimed; actor is issuing sub-lead (Cursor).
10. Builder works on may-touch; commits on the real branch; writes return file why-first (templates 5).
11. `wf return 90.50.10.0447 1 --branch <B> --commit <SHA> --file .workshop/returns/90.50.10.0447.05.01.md --as LocalGrok` 
 - Log: `return` (or `return-refused` if out of may-touch / bad why). Tail → `return`. 
 - Return file path exempt from may-touch (F1 / cmd.rs:742 spirit).

### A3. Check (full)
12. `wf check 90.50.10.0447 1 --as Codex-2` 
 - Runs pack `checks` suite OS-true. 
 - Log: `check` (verdict pass|fail, report). Tail → `review`. 
 - Refuse if: builder; issuing sub-lead; already passed check. 
 - On fail: tail stays `review`; **claim name remains** (so builder-check refuse still works); second fail → log `elevate`.

### A4. Close
13. `wf signoff 90.50.10.0447 1 --outcome passed --cards … --note … --as Prima` 
 - Log: `signoff`. Only Prima.
14. `wf close 90.50.10.0447 1 --as Prima` 
 - Log: `close` (role **prime**, not tool). Tail → `closed`. 
 - Refuse if non-Prime (C01 / D141).

**End state:** pass closed; board Closed; next work needs a new 06 note + draft.

---

## Walk B — docs-only light-check pass

**Pack:** `0445-05.01` (rollout checklist). 
**Builder:** Cursor (sub-prime). **Checker:** Gemini cold read. **Prime:** Prima. 
**check-tier:** light (may-touch `docs/plan/cursor-wf-rewrite-0445-0449/` only).

### B1. Issue sequence
1. `wf lockout 90.50.10.0445 05 --reason "issue-sequence 05.01" --session issue --as Prima` 
 - Log: `lockout` (Prime may run the sequence herself; or Cursor as set sub-lead). 
 - This walk: **Prima** packs (Prime path).
2. `wf face-write 90.50.10.0445 06 --text "rollout checklist pass" --as Prima` → `face`
3. `wf draft 90.50.10.0445 --file pack.txt --as Prima` → `draft` (role prime)
4. `wf pack 90.50.10.0445 1 --as Prima` → `pack` 
 - Pack fields: `check-tier: light`, why = docs-only small rules (D159); `smoke:` rg line from pack; templates 5.
5. `wf issue 90.50.10.0445 1 --as Prima` → `issue` (no publish bundled)
6. `wf publish-pack 90.50.10.0445 1 --as Prima` → git only
7. `wf builder-prompt 90.50.10.0445 1` → no log
8. `wf release 90.50.10.0445 --session issue --as Prima` → `release`

**Sub-lead claim (settled by Prime, Matthew may override):** A sub-lead may NOT claim a pass in its own page set. It drafts, packs, issues, writes worker prompts and judges against goals and MVP; workers build. Builder is not judge (C30). **No exception inside the set.** Outside its set it is just any worker by normal assignment — no special rule.

### B2. Build (docs)
9. `wf claim 90.50.10.0445 1 --as LocalGrok` → `claim` 
 - Builder is **Local Grok**, a worker — not the set sub-lead. Cursor (set sub-lead) does **not** claim (Prime settle). Prima issued.
10. Edit only under `docs/plan/cursor-wf-rewrite-0445-0449/`. Write why-first return; `smoke` runs against `ROLLOUT-CHECKLIST.md` (new file this pass writes).
11. `wf return 90.50.10.0445 1 --branch <B> --commit <SHA> --file .workshop/returns/90.50.10.0445.05.01.md --as LocalGrok` → `return` 
 - Claim name **LocalGrok** remains on the pass after return (needed for check refuse).

### B3. Light check (never zero)
12. `wf check 90.50.10.0445 1 --as Gemini` 
 - Light path: other view ≠ builder; read return + diff + done-when; run optional smoke; **write check entry**. 
 - Does **not** require full cargo suite. 
 - Log: `check` (verdict + report noting tier=light). Tail → `review`. 
 - Refuse zero-check / skip. Checker may `--raise-full` only if the pack named a **full-suite** command separate from smoke; raise never re-runs light smoke (T17).

### B4. Close
13. `wf signoff 90.50.10.0445 1 --outcome passed --cards … --note "light check ok" --as Prima` → `signoff`
14. `wf close 90.50.10.0445 1 --as Prima` → `close`

**What this proves:** D159 light tier is real work with a recorded check; docs-only may-touch; Prime still closes.

---

## Walk C — code pass with non-blocking pack typo (D157)

**Pack:** `0448-05.01` (new pack print fields) — builder finds a sealed typo mid-work. 
**Builder:** Local Grok. **Checker:** Codex-2. **Prime:** Prima. 
**check-tier:** full.

### C1. Issue sequence (abbrev.; same shape as Walk A)
1. `lockout … --session issue` → `lockout`
2. `face-write 06` → `face`
3. `draft` → `draft`
4. `pack` → `pack` (includes `pack-mistakes:` D157 guidance; templates 5)
5. `issue` → `issue`
6. `publish-pack` → git
7. `builder-prompt` → no log
8. `release --session issue` → `release`

### C2. Build + typo handling
9. `claim` → `claim` (Local Grok)
10. Builder reads sealed pack; finds a typo in overview (wrong cite line number) that **does not stop** w01–w03.
11. Per `pack-mistakes` / D157: ask “Does this stop work item N?” → **No**.
12. Continue work. In the return file, add:
 ```
 pack-typo: overview | blocking=no | note: cite said cmd.rs:1163; real close ends 1157 (Loop 2 F6). Did not stop jobs.
 ```
 Jobs w01–w03 still `status: done` with why/did/issues.
13. `wf return … --as LocalGrok` → `return` 
 - Parse accepts pack-typo note; jobs remain done because blocking=no. 
 - **No** `wf re-pack`. Sealed pack text unchanged.

### C3. Check reads the typo
14. `wf check … --as Codex-2` → `check` 
 - Checker sees pack-typo in return. 
 - May pass (non-blocking) or fail if they judge the wave unsafe. 
 - This walk: **pass** with note “typo waved; blocking=no”.

### C4. Close
15. `signoff --outcome passed … --as Prima` → `signoff` 
 - Prime can mention the waved typo in note.
16. `close --as Prima` → `close`

### C-alt (blocking typo — not the main walk, for contrast)
If the typo **did** stop w02:
- Return: `pack-typo: w02 | blocking=yes | note: …`; w02 status not `done`.
- Check may fail (or pass with fail note); Prime cannot honest-`passed` that item without cards/note.
- **Stuck steps before a new draft (T18):** draft refuses while this pass is still open at `review`.
 1. `wf signoff … --outcome failed … --as Prima` → `signoff`
 2. `wf close … --as Prima` → `close` (tail → `closed`)
 3. *Or*, if still packed and never claimed: `wf withdraw … --as Prima` → `withdrawn`
 4. Then face 06 note → `wf draft` for the follow-up pass → pack → issue — still **no re-pack**.

---

## Cross-walk invariants (all three)

| Invariant | Where enforced |
|---|---|
| issue ≠ publish | Steps *issue* then *publish-pack* |
| claim only after issue | Step claim after issue |
| One lock for issue sequence | lockout --session issue … release |
| Checker ≠ builder | check --as other view |
| Issuing sub-lead ≠ checker/claimer | Walk A (Cursor issued; Codex-2 checks; LocalGrok claims) |
| Prime closes | signoff + close --as Prima |
| Never zero check | Walk B still writes `check` |
| No re-pack | Walk C |
| Pin not moved | No step touches workflow pin |

---

## Fixes found while writing walks (Loop 4)

| # | Gap | Fix |
|---|---|---|
| W1 | DESIGN §5 listed builder-prompt after publish but did not say publish has **no log entry** | Clarify in DESIGN §5 / §11 (this loop) |
| W2 | DESIGN §8 light check did not name that issuer≠checker still applies when Prime issued and sub-lead builds | Already in §2; Walk B spells the actor split |
| W3 | Walk C needed pack-typo line shape in DESIGN §7 | Already present; walk uses it verbatim |
| W4 | TRACE for lessons→DESIGN not yet a single table | Add TRACE.md this loop so item 6 is readable |

Model: Cursor (sub-prime)
