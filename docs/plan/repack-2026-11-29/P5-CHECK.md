# P5 check — Stage 1 repack and ops kit

Checker: independent (did not build P5). Model: Cursor-C (grok-4.5).
Checked tip: `600a30e0d0de5f80e13a202193ec1c2f64a9ee91` on `cloud/stage1-repack-kit-2026-11-29`.
Base: `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`.
Pack text / §6 key / §7 template: `docs/plan/WORK-PAGE-2026-11-29.md` on `prima/build` (local copy same content for §§5–7).
Return: `docs/plan/repack-2026-11-29/P5-RETURN.md`.
Date of check: Sun Nov 29 2026.

Rule: every finding has a file:line or a SHA. UNKNOWN when not confirmed.

---

## Overall verdict

**PASS WITH FIXES**

The twelve kit files exist, stay inside the free lane, and the three drafts parse clean under `wf` field rules. Done-whens for tasks 1–11 are met on the files. Fixes below are real, but they do not sink the kit.

### Fixes required (do not apply from this check branch)

1. **Return header must list every pushed SHA, including the tip.** Tip `600a30e0…` is only hinted as “plus one more commit” (`P5-RETURN.md:17`). Template §7 / pack return Header ask for every commit SHA (`WORK-PAGE-2026-11-29.md:631`, `:743`).
2. **Rewrite `DIRECTOR-COMMANDS.md` for Prima-as-proxy.** Matthew ruled Nov 29 (t642u, t641u) that he never runs commands himself; Prima runs person-only steps as his proxy, marked “under construction”. The file still reads as if Matthew types `wf` (see § Proxy flag below). Propose only; do not edit P5 here.
3. **Stop SHA-chasing the return.** Six commits after the real handback only rewrite the header commit list (`54997ee5` … `600a30e0`). One return commit is enough; at most one list fix.

Optional (not blocking): refresh `docs/MASTER-DIRECTORY.md` after pack branches land, or mark the map as map-time only with the raw `git ls-remote` paste.

---

## 1. Why-first vs §6 (t637u)

§6 pack reasons: `WORK-PAGE-2026-11-29.md:722-737`.
Builder whys: `P5-RETURN.md` tasks 1–12.

| Task | Mark | One line on what differs |
| --- | --- | --- |
| 1 | match | Own branch / recorded start / free lane; axioms 1,5,6 align with §6. |
| 2 | partial | §6 is Trial (9) “read before replacing”; builder cited Lineage (6) and Missing (7), not Trial. |
| 3 | match | M2 / t629u mark-closed-with-why and lineage; axioms 4,6 present (Authority extra, not a miss). |
| 4 | partial | §6 is M1 new Prime + DW4 + Authority/Lineage (1,6); builder Why is Frame/Trial (5,9) and grant reuse, not M1/DW4. |
| 5 | match | M5 board, X6 cannot-run, hold, Missing + Authority. |
| 6 | match | 0408 trial must face `--why` (Trial); draft-after-withdraw is in the task text and belongs. |
| 7 | partial | §6 is Catch 14 + prove the pin (6,9); builder Why uses Connection (8), not Trial (9), and never names Catch 14. |
| 8 | match | Person-only commands exact and tied to rulings (Authority); UNKNOWN marks fit Missing. |
| 9 | partial | §6 cites t631u and Frame+Connection (5,8); builder used Leads (3), not Frame, and did not cite t631u. |
| 10 | partial | §6 is Why+Missing and “Stage 1 closes when 0498 §4 passes”; builder used Frame+Missing, not Why. |
| 11 | partial | §6 is Connection+Missing (pointer must match what exists); builder used Lineage+Connection, not Missing. |
| 12 | partial | §6 is t635u always-return (4,6); builder used Why+Trial+Missing, skipped Lineage and t635u. |

Look-back (`P5-RETURN.md:227-240`) says every why matched. Against §6 that is too kind: six partials above.

---

## 2. Done-when (files, not claims)

Lane check: `git diff --name-only 24a8485..600a30e` = exactly the ten allowed paths. Confirmed.

| Task | Done when | Met? | Evidence |
| --- | --- | --- | --- |
| 1 | On new branch from `origin/prima/build`; base SHA recorded | yes | `git merge-base --is-ancestor 24a8485 600a30e` ok; `P5-RETURN.md:7`; first kit commit `19bf8eaa` parents that base. |
| 2 | Return lists each predecessor with lines used | yes | `P5-RETURN.md:62-70`. Line cites checked for packs `c697e035` (0426/0424/0418 PACK.md) and X6 note on `returns`. |
| 3 | Three withdraw commands, each with why, runner, precondition | yes | `WITHDRAW-WHYS.md:16-68` (0426 set-prime precondition `:26-27`). |
| 4 | Every REQUIRED field filled; no blank | yes | See drafts §3. Prima as Prime: `0426-05.02-DRAFT.txt:5`. Same may-touch as 05.01: `tests/page_0426.rs` (`PACK.md` @ `c697e035` L22; draft L12). DW4 in `stop if` L14. |
| 5 | REQUIRED filled; hold in `stop if`; grant adds listed as authority | yes | Hold: `0418-05.02-DRAFT.txt:10`. Adds in return §7 (`P5-RETURN.md:222`) and draft stop-if. May-touch stays on original five paths (`0418-05.02-DRAFT.txt:8` = PACK L18). |
| 6 | REQUIRED filled; no blank | yes | `--why` in w01 (`0701-05.05-DRAFT.txt:6`); draft-after-withdraw in w02 L7; may-touch `tests/lab_0408.rs` L9. Lab break at L46 confirmed: `42304af3…:tests/lab_0408.rs:46`. |
| 7 | Each step has who, proof, cite; today’s SHAs | yes | `PIN-MOVE-CHECKLIST.md:21-47`. Old pin `a823ee28…` L13 (object exists; ancestor of `origin/returns`). Chain start `f1e2481a…` L14 (0423.05.03 return). Week page steps L96–101 match. |
| 8 | Exact text, ruling/proposal, what it unblocks | yes | `DIRECTOR-COMMANDS.md:13-57`. Help syntax matches `pass/90.50.10.0423.05.03` `src/lib.rs:24-25`. |
| 9 | Every Stage 1 status page + 0426 in exactly one column, each with cite | yes | 25 unique pages in `STAGE1-BOARD-2026-11-29.md`; matches status table 0403–0426+0498. Counts L70–71. |
| 10 | 11 rows, each cite + state | yes | `0498-READINESS.md:6-18`; MVP §4 L89–137. |
| 11 | Every remote head listed once; base SHA today’s | yes at map-time claim; drift now | File lists 32 existing heads + protected missing (`MASTER-DIRECTORY.md:42`, tables). Base `24a8485…` L6 matches current `origin/prima/build` tip from `git ls-remote`. **Now** origin has **34** heads — see §4. Raw map-time `ls-remote` paste: UNKNOWN (not in return). |
| 12 | Return on branch with full GitHub links | partly | File present and pushed (`600a30e0` tip). Links `P5-RETURN.md:22-31`. Header commit list incomplete for tip (`:17`). |

MVP Done-whens (`WORK-PAGE-2026-11-29.md:547-550`): kit files exist; drafts parse; Matthew-commands exact with UNKNOWN marks; directory matched at map time (claimed); return pushed. **MVP: met, with header and proxy-doc fixes above.**

---

## 3. Draft texts vs `wf draft --file` fields

Pinned wf: `a823ee284574be3d9f6247925b9088137a27a539`.
Also checked: `origin/workflow:src/cmd.rs` and `origin/returns:src/cmd.rs`.

| Source | REQUIRED | `fields()` parser |
| --- | --- | --- |
| `workflow` `src/cmd.rs` | L16 | L137–150 |
| `a823ee28` `src/cmd.rs` | L16 | L147–160 |
| `returns` tip `src/cmd.rs` | L17 | L148–160 |

REQUIRED keys: `outcome`, `repo`, `start`, `may touch`, `checks`, `stop if`.
Parser: `key: value` lines; keys lowercased; indented lines continue last key.
Pack-time empty check: `a823ee28` / returns `pack()` loops REQUIRED (`returns` `src/cmd.rs:371-373`). Draft itself does not empty-check REQUIRED on a823 (`draft` at L262); pack does. Pack prompt still requires filled drafts.

Python replay of `fields()` on the three DRAFT.txt files: no missing REQUIRED, no blank values, no chars outside a823 `ALLOWED` in `src/chars.rs`. Jobs present (`w01+`).

### May-touch vs page grants (packs `c697e035`)

| Draft | may touch | Grant / prior may-touch | Inside? |
| --- | --- | --- | --- |
| 0426 | `tests/page_0426.rs` (`0426-05.02-DRAFT.txt:12`) | PACK may-touch L22 same; grant also lists src paths (L11) | yes |
| 0418 | five seqaddr-core paths (`0418-05.02-DRAFT.txt:8`) | PACK may-touch L18 same | yes |
| 0418 X6 adds | `tails.rs`, `resolve_validate.rs`, `addr.rs` (± grammar) | Named in stop-if / authority only; **not** in may-touch | correct (stay outside until Matthew grants) |
| 0701 | `tests/lab_0408.rs` (`0701-05.05-DRAFT.txt:9`) | Page grant on prior 0701 packs is `tests/` (t432u), e.g. 05.04 PACK L11 | yes (narrower than grant) |

---

## 4. MASTER-DIRECTORY vs `git ls-remote --heads origin` now

Check command run during this review. **34** heads on origin now.

Listed as present in `MASTER-DIRECTORY.md` §2 (32):  
`bench`, `claude`, `cleanup/cloud-salvage-2026-11-28`, `cloud/stage-page-spaces`, `cloud/wf-why-first`, `codex/0701-lab-0408/{grok-1,grok-2,lead}`, `cursor/build`, `docs/master-directory-2026-11-28`, `packs`, `pass/90.50.10.0416.05.01`, `pass/90.50.10.0419.05.02`, `pass/90.50.10.0423.05.03`, `plan/codex-sublead-2026-11-28`, `plan/stage1-status-2026-11-28`, `prima/build`, `prima/wf-{agents-hash,board-dev,harden-dev,merge-rehearsal,q14-draft}`, `reference/lib-build`, `research/{composer,grok45,grok47}-lang-core-2026-11-28`, `returns`, `review/codex-batch1-2026-11-28`, `spec/wf-sublead-pyramid-2026-11-28{,-b}`, `wf-functional`, `workflow`.

### Drift now

| Head on origin now | In MASTER-DIRECTORY §2? |
| --- | --- |
| `cloud/stage1-repack-kit-2026-11-29` @ `600a30e0` | **missing** (this pack’s own branch; expected after push) |
| `cloud/stage2-spec-kit-2026-11-29` @ `3643bf69` | **missing** (P4 lane; landed after map) |

No head listed as on-origin in the directory is absent from today’s `ls-remote`.
Protected names still missing on origin: `main`, `workshop`, `Observer`, `prima/assignments`, `sof/gm-kit` — directory already says so (`MASTER-DIRECTORY.md:258`).

`prima/build` tip on origin now: `24a8485b…` — matches directory base SHA. (Local stale remote-tracking at `33f26ef4` before fetch was a checker VM artifact, not a directory error.)

Map-time claim “32 matched, 0 missing” (`P5-RETURN.md:40`): plausible before the two cloud kit branches existed; **raw command output not shown** → treat proof strength as weak.

---

## 5. Process smells

1. **Six SHA-chase commits** after the real return `03c2f102`:  
   `54997ee5`, `fefdca61`, `767f8421`, `9bde65eb`, `d8e73e04`, `600a30e0`.  
   Each only edits `P5-RETURN.md` header list. Tip still does not name itself (`P5-RETURN.md:17`). Classic self-SHA loop.
2. **Claimed, not shown:** MVP line for `git ls-remote` (`P5-RETURN.md:40`) gives counts only, no paste.
3. **Look-back over-grade:** all twelves called “matched” (`P5-RETURN.md:229-239`) while §6 marks six partials.
4. **Builder correctly avoided §6 before return** (`P5-RETURN.md:73`) — good for t637u.
5. Pack prompt line numbers for wf (`WORK-PAGE-2026-11-29.md:577` “cmd.rs:17 and :148-161” on `pass/90.50.10.0423.05.03`) are slightly off for that tip (REQUIRED is L16 there); not a P5 builder fault.

---

## 6. Proxy flag — DIRECTOR-COMMANDS vs t642u / t641u

Matthew ruled Nov 29 (t642u, t641u): he never runs commands himself; Prima runs his person-only steps as proxy, marked **under construction**.

Where the kit still assumes Matthew types:

| Location | What it assumes |
| --- | --- |
| `DIRECTOR-COMMANDS.md:1-3` | Title “person only” / “Exact commands for Matthew” |
| `DIRECTOR-COMMANDS.md:19-21` | Matthew runs `wf grant … --as matthew` |
| `DIRECTOR-COMMANDS.md:34-38` | Matthew fills ref and runs `wf set-prime …` |
| `DIRECTOR-COMMANDS.md:53-55` | Matthew runs the proposed grant |
| `P5-RETURN.md:218-220` | Authority table “Who = Matthew” for running those wf lines |
| `WITHDRAW-WHYS.md` | Withdraw runner is Prima (Prime) — **OK**, not person-only |
| `0498-READINESS.md:18` | “Matthew runs 0498” — copies MVP L135–137; flag for later, not this pack’s invent |

### Proposed fix (do not apply)

Rewrite `DIRECTOR-COMMANDS.md` as:

- Title: person-authority commands Prima runs **as Matthew’s proxy**.
- Each block: (1) Matthew’s ruling / yes-word needed, (2) exact `wf … --as matthew` text, (3) **Runner: Prima (proxy; under construction)**, (4) what it unblocks.
- Keep UNKNOWN refs. Do not invent t-numbers.
- Add one line: Matthew’s job is the ruling and the yes; Prima types the command after that.

Same voice change in return §7 “Who” column for those three rows when the return is amended.

---

## 7. Proposed CATCH-LOG rows

Append-only proposals. Checker does not edit `docs/quality/CATCH-LOG.md` here.

| What | Who made it | Caught by | How | Axiom | Outcome | Evidence |
| --- | --- | --- | --- | --- | --- | --- |
| Six commits after P5 handback only rewrote the return’s own SHA list; tip still omitted its SHA | P5 builder (Cursor-C / grok-4.5) | Checker (grok-4.5) | `git log 24a8485..600a30e`; read `P5-RETURN.md:8-17` | 6 Lineage (honest record without busywork loops) | Open: one header fix listing all eight SHAs; no more chase commits | `54997ee5`, `fefdca61`, `767f8421`, `9bde65eb`, `d8e73e04`, `600a30e0`; `P5-RETURN.md:17` |
| `DIRECTOR-COMMANDS.md` still tells Matthew to type person-only `wf` after t642u/t641u (Prima proxy, under construction) | P5 builder followed pack wording; pack also said “commands for Matthew” (`WORK-PAGE-2026-11-29.md:603`) | Checker (grok-4.5) | File read vs Director ruling t642u/t641u (Nov 29) | 1 Authority (who actually acts) | Open: rewrite as Prima-proxy under construction (proposed in this check; not applied) | `DIRECTOR-COMMANDS.md:1-3,19-21,34-38,53-55`; pack L603 |
| Why-first look-back claimed all 12 whys matched §6; six are partial | P5 builder | Checker (grok-4.5) | Compared `P5-RETURN.md` whys to `WORK-PAGE-2026-11-29.md:724-737` | 9 Trial (t637u why-first) | Record only; no kit rewrite required | this file §1; `P5-RETURN.md:227-240` |

---

## 8. Checker line (from return)

Done: compared each task Why to §6; marked match / partial / miss with one line on what differs.

---

## 9. UNKNOWN

- Exact wall-clock of the builder’s original `git ls-remote` (no paste in return).
- Whether t642u/t641u text is already on a GitHub branch (not found under `docs/plan/` by `rg`; treated as Director chat rulings named in the check brief).
- Whether `cloud/stage2-spec-kit-2026-11-29` content is in scope for P5 (out of lane; drift note only).
