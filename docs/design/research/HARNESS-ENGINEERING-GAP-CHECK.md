# Harness engineering gap check

**Source:** @0xPontiuz, “Harness Engineering: How to Build AI Agent Teams That Actually Work” — [https://x.com/i/status/2129232013731176610](https://x.com/i/status/2129232013731176610)  
**Compared to:** `workstation` @ `1fed70ee`, template grammar @ `workstation` (`TEMPLATE-GRAMMAR.md` §10), `bench` README + `tests/`, `docs/spec/drafts/GUARDIAN-LAYER.md` (`35697a5a`, G01–G12).  
**Rulings:** D162–D169 settled on `prima/recovery` @ `6dd5ecea` — not overridden. **t813u:** framing first; lock/guard/hardening = **later**.

**Core rule (article):** intelligence in parallel; **actions single-threaded**.

---

## Item table

| Item | Status | Where / gap | One-line proposal |
| --- | --- | --- | --- |
| **Fix 2 — delegation contract** (task, format, tools, do-not-touch, done-when) | **Partly** | **Covered:** tg-0.1 pack: lead “Do X because …”, `output_requirements`, grant in pack meta, `done_when`, request kinds (`TEMPLATE-GRAMMAR.md` §3–5 @ `1fed70ee`; ws core §2b, §0 step list). **Gap:** no single **handoff card** naming tools + boundary in one seat; G02 contract fields not fully seated (`GUARDIAN-LAYER.md` G02, KINDS 7). | **Framing-now:** add one **pack annex** field block `delegation` (tools, must-not, done-when script id) beside each `wNN`. |
| **Fix 4 — clean-context reviewer** (contract + diff + tests; **no writer chat**) | **Partly** | **Covered:** state in **files** — `.ws/outbox/return.tg.json`, `FF.return`, `log.jsonl`, `sessions/` (ws core §0–1 @ `1fed70ee`; bench rule 3). Checker runs `check.py` on return, not transcript (`tests/loop-01/PAGE.md` on `bench`). **Gap:** no written rule that **Prime/checker never sees** builder session chat; collab still assumed relay (LI-LAB-01). | **Framing-now:** checker pack line: inputs = **pack + diff + test log + return.tg.json only**. |
| **Fix 5 — verifier** (done = **script-checked** proof) | **Partly** | **Covered:** `bench` **tests** = pass/fail only (`README.md`); `check.py` OK on tg-0.1 returns; loop-01 = build + walk + checker (`workstation` core §0). **Gap:** pack `done_when` is still **prose**; not every item names a **command**; ws grammar does not run tests inside walk (PUSH-STUB, t400u). | **Framing-now:** each `wNN` adds optional `verify: "<shell command>"` in pack JSON; checker fails if exit ≠ 0. |
| **Fix 6 — team size + token budget per pass** | **Partly** | **Covered:** full-hand default + split only if huge (WS-D5, WS-O5 @ `1fed70ee` — **40 000** tokens, opinion). Parallel intelligence = **models explore**; single-thread = **page log / wf** (axiom 3, article alignment). **Gap:** no **per-pass token meter**; no harness article “cap each swarm pass”. | **Later:** log estimated tokens per walk in `.ws/` after framing loop is stable. |
| **Adj A — reviewer gets why via contract, never chat** | **Partly** | **Covered:** lead **why** on pack item (`lead_why`); worker **(why)** only in `requests[]` / **gap** (D162–D164, D167); **report** body is prose without axiom (`TEMPLATE-GRAMMAR.md` §10 @ `1fed70ee`). **Gap:** reviewer contract does not **forbid** chat attachment today. | **Framing-now:** same as fix 4 — **why** = pack `lead_why` + return `requests[].why` + `report`, never thread export. |
| **Adj B — every rule: owner + review date; dead rules retire** | **Gap** | **Partly:** G01–G12 each have **why/axiom** (`GUARDIAN-LAYER.md` §4); axiom 3 “field has owner” (G02 note). **Gap:** no **review_date**, no **retire** path; draft not seated; **t813u** → guard enforcement **later**. | **Later:** face-02 rule cards: `owner`, `review_by`, `state: live|retired` (when N0 guard is seated). |

---

## Conflicts (record, do not “fix” here)

| ID | Note |
| --- | --- |
| **C-HE1** | Article wants **verifier on every step**; **D163** = no `requests` line when worker answers **yes** / success — aligned if **verify command** is separate from requests. |
| **C-HE2** | Article **hooks in repo** after failures; **t813u** defers guard/hooks; **bench** records tests but does not auto-promote failures to G-rules yet. |
| **C-HE3** | **GUARDIAN** “rules block” vs ws **framing-only** (no lock sprawl) — **C-LI7** / WS-O4 family; hardening **later**. |
| **C-HE4** | Pack **why** rule (lead only) **settles** Dec 11 / D167 — harness “done-when proof” must not reintroduce per-job worker why prompts. |

---

## OPINION / assumptions (Director may settle)

| ID | Assumption used in this check |
| --- | --- |
| **OP-HE1** | X post text taken from Director summary + public mirrors; full thread not fetched (X API billing scope missing). |
| **OP-HE2** | “Reviewer” = **checker** / Prime on return, not guardian model (G12: model does not grade own work). |
| **OP-HE3** | `TEMPLATE-GRAMMAR.md` on **`workstation` @ `1fed70ee`** is the grammar cite; `research/reference` may lag — paths name branch+SHA. |
| **OP-HE4** | Fix **1** (one writer) and **7** (failures→rules) were **not** scored in the table; fix 1 is partly **page claim / branch** law already; fix 7 overlaps **C-HE2**. |

---

## Ranked proposals (max 5)

| Rank | Proposal | When |
| --- | --- | --- |
| 1 | Checker inputs policy: **pack + diff + test output + return file**; **no chat** (fixes 4 + adj A). | **framing-now** |
| 2 | Pack `delegation` block: tools, must-not, done-when, optional `verify` command (fixes 2 + 5). | **framing-now** |
| 3 | Wire **loop-01** pattern into every checker pack: name the **one** `check.py` or `cargo test` line as done-when (fix 5). | **framing-now** |
| 4 | Per-pass **token estimate** in `.ws/` for WS-O5 tuning (fix 6). | **later** |
| 5 | Seated **G-rule** cards with owner, review date, retire (adj B + fix 7); needs guard seat (G11). | **later** |

---

Model: Cursor (researcher)