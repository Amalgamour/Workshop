# Workstation A vs B — conflicts for Director

Base for merged draft: **A** (`workstation` @ `28f7ec4`, v2.3). **B** (`prima/recovery` @ `ad206772`, v3.0). Merged file keeps **A** body text where rows below apply; **B** text is recorded here.

| ID | Topic | A text (short) | B text (short) | Lean | Why |
| --- | --- | --- | --- | --- | --- |
| C-WS-M01 | WS-D1 product label | Binary and UI say **workstation** (D168). | Tool is **ws**; binary may still read **wf** until rebuild. | **A** | Matches built tree on `workstation` and PLAN step 1 (`workstation` + README). |
| C-WS-M02 | Public CLI name | **workstation** binary / `workstation:` prompt. | Design/demo say **ws**; **wstat** only OP-WS-1. | **Split** | PLAN wants `ws` alias; D168 seats `workstation`—Director picks primary string. |
| C-WS-M03 | §2 first screen | **Grammar walk** tg-0.1 screen; no job-why prompt (D167). | **job-why first**: “Job N — why are you taking this job?” full hand + RETURN-TEMPLATE list. | **A** for MVP grammar | D167 + loop 1 proof on grammar walk; B screen in `MERGE-NOTES.md` appendix. PLAN still wants guided prompts—may need both layers later. |
| C-WS-M04 | §1 step 5 subtitle | **tg-0.1 field lines · lead why per wNN · no job-why prompt** | **hand-out + hand-back + links · default full pack** | **A** | Consistent with D167 and built `grammar.rs`. |
| C-WS-M05 | §1 step 6 title/sub | **Grammar walk · file return**; requests only on fail | **Walk answers · file return**; **why first** for every job | **A** | Same as M03/D167. |
| C-WS-M06 | §1 diagram zone | **INTERACTIVE TUI** | **INTERACTIVE CLI** | **Either** | Director ruling uses “plain-text guided session”; both are plain text—not ratatui board. |
| C-WS-M07 | §1 step 2 subtitle | **grammar_pack in .ws/config.json · pack from ws template (D169)** | **match pack identity to pass log · pin ref for this hand** | **Blend later** | A ties to D169 template; B ties to intake identity—both fit PLAN `pull`. |
| C-WS-M08 | §1 closing paragraph | Loop 1 @ `3a7c43e8` grammar walk on **workstation** binary. | Practice skeleton t847u; gap is guidance (pull, sign-in, job-by-job)—demo **ws.py**. | **A** for “built now” | B describes pre-binary demo era; merged keeps A fact + B §6 demo section. |
| C-WS-M09 | WS-O6 assumption | **SETTLED:** `workstation` binary on branch `workstation` (D168). | Demo **ws.py** beside **wf** until Matthew seats product turn (OP-WS-2). | **A** | Tree has shipped binary; B assumption predates D168 settlement. |

**Not listed:** B-only **C-WS-TURN-1…3** are copied into merged §5b unchanged (workshop-layered v17 label, punch/Stage 2, proof ceiling)—not A vs B disagreements.