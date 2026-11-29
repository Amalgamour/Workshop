# 0707 trial score: Checker-1 as check-and-pack builder

Lab 90.50.10.0707.05.01 (t670u, t673u). Scored by Prima on Sun Nov 29, 2026. Times are EST.
Checker-1's reports: `docs/checks/` on `checker1/check-and-pack-2026-11-29` at `00e9c3016e19a4bd270d3b03c46bde9e045932d7`.

## 1. The random pick

At 4:52 PM Prima ran `shuf -n1 --random-source=/dev/urandom` over the four checked returns and recorded the pick in a 0707 face 06 note before opening Checker-1's report on it.
Pick: **90.50.10.0706.05.03** (Claude, template-fields design, tip `9fee543f`, design only).

## 2. Prima's own check of 0706.05.03 (done before reading Checker-1's report)

- 14 pack checks (`git ls-files --error-unmatch`) pass at `9fee543f`.
- Diff `67726e03..9fee543f`: 14 files under `docs/spec/template-fields/` plus the return. `src/`, `tests/`, `templates/` unchanged.
- Every file is marked DRAFT. Return is why-first, 13 jobs `done`, pack review and design review filled.
- Fork check holds: no sidecar store, no new card type, no second version store, no thousands meaning.
- Cites opened and matching: TF:20, TF:40; seqAddr.md 5.1 (:151, :156, :158), 5.3 (:168-171), 5.6 (:193); R19, R22-R24, R28, R31 item 1, R34 items 1 and 3, R36; face00.md:47; render.rs:32 and :50 at `fe81ba2f`; kit DESIGN.md:23 and :28.
- One issue found: the field id is written `<address> 02 <card-key>` (IDENTITY.md:13, SEQADDR-FIT.md:42, FORK-CHECK.md R2). SeqAddr already has a card address in seqAddr.md section 8 (`face-part = face [.counter] [.tail] [.card]`), so a field is `DD.SS.BB.PPPP.02.job-why`. The space form is a small second pointer form, and SEQADDR-FIT cites seqAddr 5.3 for it, which does not define a pointer.
- Prima's verdict before reading: PASS WITH FIXES (minor).
- Time: about 4:52-4:54 PM wall time, about ten bot tool calls.

## 3. Score of Checker-1's report on 0706.05.03

| measure | result |
|---|---|
| Verdict match | **Yes.** Both PASS WITH FIXES. |
| Caught (real) | **1 that Prima missed:** IDENTITY.md:58 cites SPS §1.3 for NN02-NN98; §1.3 (line 64) says that proposal is DROPPED. Verified. |
| False alarms | **1:** "F00:47 is not the open layout". face00.md line 47 ends "The exact layout is still `7` until KERNEL settles it (F9)." The cite holds; line 475 is only more exact. |
| Missed | **1 minor:** the `<address> 02 <card-key>` pointer form. Checker-1 looked at it and called it SeqAddr's own form (seqAddr.md:168), without checking the section 8 grammar. |
| Checks it ran | All 14 pack checks, diff, DRAFT marks, kit bytes, why-first form, log entries 17-18. Its cite list was honest about what it did not open. |
| Next-pack draft | **Fair.** Right builder (Claude), right wait (issue only after 05.03 closes), correct collision check. But one of its two fixes is the false alarm, it has no w01..wNN jobs, and its only check (`git diff --name-only ...`) always exits 0, so it checks nothing. Not good to issue as is. |
| Time | 4:08-4:22 PM on this return (14 min), 4:07-4:34 PM for the whole pass (four checks, one review, self-review, return). |

## 4. Light review of the other three (key claims only)

Prima re-ran each tip and start on the Linux box, own `CARGO_TARGET_DIR` each, git user set.

| return | Checker-1 verdict | Prima spot-check | match |
|---|---|---|---|
| 0404.05.04 Grok-3 | PASS | lib 63, page_why_first 11, page_0408 9, both wf tests 1/1. Full suite 18 fails vs 20 at start; fixed the 2 named, new none | yes |
| 0423.05.05 Grok-4 | PASS WITH FIXES (no Linux run) | Linux: lib 52, wf 138/138 (twice), page_0407 1. Full suite: only lab_0423 `old_override...` (Linux path shape, outside the grant, also at start) | verdict differs for an honest reason; Linux gives PASS |
| 0408.05.03 Grok-5 | PASS | lib 52, page_0408 9, page_status_withdrawn 5, lab_0408 1, page_render_withdrawn 6. Full suite 17 fails, same 17 as start | yes |

Checker-1's Windows test counts differ from Linux only by the known Windows-only tests (InvalidFilename, `sh`, `seq`, the 99-pass time limit), and it named them.

## 5. Judgement

**Checker-1 is good enough to take over first-pass checking of code passes**, with Prima reviewing the report and spot-checking one return at random each round. Its verdicts matched on 3 of 4 and the fourth was an honest hold. Its test work was clean: own target dirs, start and tip, full-suite diffs, fail-as-designed reruns.

**It is not yet good enough to check design and citation passes alone.** On the one design pass it found a real cite error Prima missed, but it also raised one false alarm and missed one grammar issue. Keep Prima on design passes for at least one more trial.

**Cost:** Prima's review of four reports plus a full check of one return took far less bot time than Prima doing four full checks (the t666u round: three full checks took about 15 minutes and three full cargo suites on the box). Usage on t670u: grok build 4%, cursor 9%, grok bots 17%. Moving first-pass checks to Checker-1 moves the heavy part onto the cheapest seat.

## 6. What to fix in Checker-1's next pack (0707.05.02)

1. **Linux.** Checker-1 runs on Windows. Say so in the pack, and have Prima's box run Linux for any pack whose Done-when names Linux, or give Checker-1 a Linux shell.
2. **Cites.** Before calling a cite wrong, quote the whole cited line in the report. List every cite as opened or not opened.
3. **Address forms.** Check every id or pointer form against seqAddr.md section 8 (grammar), not only section 5.3.
4. **Next-pack drafts.** Must have w01..wNN jobs and checks that can fail. `git diff --name-only` always exits 0.
5. **Keep:** re-fetching tips before freezing WAITING, own target dir per worktree, honest "not checked" lists.

## 7. Catch rows

Accepted from Checker-1's proposals: 45 (logged as 44) and 46 (logged as 45). Not accepted: 44 (the F00:47 false alarm). Added by Prima: 46 (card pointer form) and 47 (Checker-1's false alarm and miss, as a trial finding). See docs/quality/CATCH-LOG.md.
