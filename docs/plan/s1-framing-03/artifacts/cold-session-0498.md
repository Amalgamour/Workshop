# Cold-session drill — page `90.50.10.0498` only (no chat history)

**Question:** Why does pass **05.03** require an intentional `return-refused` before the successful return?

**Answer:** The MVP acceptance row **§4.2** requires at least one compute refusal with a reason and a fixed retry in the log (`docs/plan/MVP-GOAL-PROPOSAL.md` on `prima/build`, section 4 item 2). The framing run scheduled that proof on **05.03** in the Prime face-06 note and pack job **w01** (`pages/90.50.10.0498/log.jsonl` entry **62**, pack entry **66** fields). The builder’s first return deliberately omitted the mandatory `design review:` block from `RETURN-TEMPLATE.md` so `wf return` would refuse with an explicit reason; the second return included design review and passed the non-vacuous `checks` shell pipeline. That mirrors how wf validates returns before accepting work, without rewriting any prior pass.

**Cites**

- `pages/90.50.10.0498/log.jsonl` entry **62** — face 06 note naming intentional return-refused (`/agent/repos/Workshop-packs/pages/90.50.10.0498/log.jsonl` line 62 after publish).
- `pages/90.50.10.0498/log.jsonl` entry **66** — pack `w01` and `checks` fields (`log.jsonl` line 66).
- `pages/90.50.10.0498/05.03/RETURN-TEMPLATE.md` lines **14–14** — required `design review:` line.
- `docs/plan/s1-framing-02/CHECK.md` (checker branch) — prior pass `checks: true` was vacuous; **05.03** replaces with real `test`/`grep` commands (non-vacuous).