# Checker — sign-in live board compare note (10 Dec 2026)

**Subject:** `docs/journal/firesale-2026-12-10/signin-live-board/NOTE.md` at `8fb2d296a031879d9f16ecf35823d87e0a711bb8`.

**References (read-only):**

| Source | Pin |
|--------|-----|
| Sign-in framing | `docs/journal/firesale-2026-12-10/signin-framing/NOTE.md` @ `8fb2d296` (same blob as framing branch tip `b1911e5b`) |
| Live board spike | `scratch/wm-live-board/` @ `firesale/wm-live-board-2026-12-10` commit `d588d3ac7ca5bc97e1ccd19249a36b2f673607e3` |

**Trial only.** Not seated. No PR. Compare note not edited.

---

## Verdict: **FAIL**

Primary failure: the compare note repeats framing **open work / open-pass** wording and treats it as the live-board agreement without flagging that phrasing as **stale** relative to the live board’s settled claims semantics (every **live** pass with a `claim`, including return and review, not only stored tail `open`).

---

## Citation audit (`signin-live-board/NOTE.md` → live board)

| Compare note | Claim | Result |
|--------------|-------|--------|
| 32 | Banner not secured — `index.html` 17–18 | **Pass** — line 18: “Sign-in is not secured… not written to any log.” |
| 33 | Who is looking; separate from claims — `index.html` 19–21 | **Pass** — label line 19; viewer display 21. |
| 34 | Claims from log; Claimed by — `index.html` 42–53 | **Pass** (range); **gap** — line 43’s full settled copy (“including return and review, not only tail `open`”) not quoted or cited; summary on 34 only says “live passes with a `claim`”. |
| 35 | `localStorage` viewer — `board.js` 2, 12–17, 93–103 | **Pass** |
| 36 | `openClaims` fold — `board.js` 23–43; `board-core.mjs` 244–249, 272 | **Pass** — `openClaims = passes.filter((x) => live(x) && x.claim)` (244–249); `live` = not closed/withdrawn (56–57). |
| 37 | Book **Claimed by** + lock — `board.js` 61–67; `board-core.mjs` 258–259 | **Pass** |
| 38 | Live poll — `board.js` 86–90, 108–118; `index.html` 13 | **Pass** — line 13 “Trial only · reads … · no writes”. |
| 45 | **Claimed by** from `holder` — `board.js` 41, 28–29 | **Pass** |

No material line-number errors found for cited live-board paths at `d588d3ac`.

---

## Citation audit → sign-in framing

| Compare note | Framing lines cited | Result |
|--------------|---------------------|--------|
| 17 | 7–8 | **Pass** — goal 3 sign-in; lock the door not Stage 2. |
| 18 | 28–34 | **Pass** — viewer / actor / floor; no secured auth in Stage 2. |
| 19 | 42–46 | **Pass** — cites include line 45 (“open work” / “open passes with `claim`”). |
| 20 | 52–62, 147 | **Pass** — spike table; line 59 still says tail `open` only (stale vs live board; compare does not flag). |
| 21 | 68–76, 147 | **Pass** — secured sign-in / lock-the-door later. |
| 22 | 94–141 | **Pass** — parked Q1–Q4 defaults. |
| 44–47, 55–61, 67–68 | assorted `NOTE.md` / `signin-framing/NOTE.md` | **Pass** — line refs match framing file at `8fb2d296`. |

---

## Agreement checks

| Requirement | Compare note | Evidence | Result |
|-------------|--------------|----------|--------|
| Unsecured local viewer name | 44–45, 67 | Framing 46, 147; live `index.html` 18, `board.js` 12–17 | **Pass** |
| **Who is looking** label | 33, 45, 67 | `index.html` 19 | **Pass** |
| **Claimed by** from log, separate from local name | 34–35, 45, 67 | `index.html` 21 vs 43, 50; `board.js` 41 | **Pass** |
| Claims table = every live pass with `claim` (return/review included) | 36, 46 (live side only) | `index.html` 43; `board-core.mjs` 244–248; `board.js` 23 | **Pass** on implementation description at 46; **fail** on framing alignment (below). |

---

## Settled claims wording vs framing “open pass” language

**Live board (settled):** `index.html` 43 — every *live* pass with a `claim`, **including return and review**, not only tail `open`. Fold: `board-core.mjs` 244–248 (`live(x) && x.claim`).

**Sign-in framing (still says “open”):**

| Framing `NOTE.md` line | Wording |
|------------------------|---------|
| 45 | “holding **open work**” / minimum “**open passes** with `claim` actors” |
| 102 | “**Claim holders on open passes**” (Q1 option A) |
| 147 | “working on **open passes**” |

**Compare note handling:**

| Compare `NOTE.md` line | Issue |
|------------------------|-------|
| 19 | Paraphrases framing target with “**open work**” / open passes (42–46) — no stale note. |
| 22 | “**open-pass claim holders**” (Q1 A) — no stale note. |
| 46 | “Framing’s minimum is **open-pass holders**” (`signin-framing` 45, 102) vs live “every live pass with a `claim`” — equates without saying framing “open pass” is narrower than live board. |
| 67 | Cites framing 147 (“open passes”) in agreement — no stale note. |

**Gap (checker rule):** stale open-pass phrasing repeated without marking stale → **FAIL** at lines **19, 22, 46, 67**.

---

## Scope / process checks

| Check | Compare note lines | Result |
|-------|-------------------|--------|
| Goal 3 is **not** secured login; secured sign-in is later | 7–9, 47, 61, 69 | **Pass** — matches framing 73–76, 147. |
| **Lock the door** = later unnamed stage; writer list / machine account with that stage, **not** Stage 2 | 8–9, 47 | **Pass** — aligns framing 8–9, 72; machine account named on 9 (acceptable with lock-the-door later). |
| Sign-in does **not** wait for lock the door | 9 | **Pass** — matches framing 64, 147. |
| Parked Q1–Q4 defaults stay with **Prima**, not Director / Matthew | 22, 58–59, 69 | **Pass** — framing 94–141 framed as product; compare assigns Prima. |
| **Trial only**, not seated | 3 | **Pass** |
| Builder compare only; no edits to framing or `scratch/wm-live-board/` | 5 | **Pass** (meta) |

---

## Summary

- Live-board citations and the core agreement (unsecured **Who is looking**, log **Claimed by**, separation, no wf write) are **accurate**.
- Stage 2 vs later (no secured login, lock the door deferred, Prima-owned parked defaults, trial-only) are **accurate**.
- **FAIL** because the compare note **reuses open-pass / open-work framing language** (lines 19, 22, 46, 67) **without** marking it **stale** against live-board claims semantics (`index.html` 43; `board-core.mjs` 244–248) and framing lines 45, 102, 147.

---

Model: Cursor (checker).