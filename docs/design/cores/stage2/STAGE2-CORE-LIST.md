# Stage 2 core design list

Status: proposal, not seated.
Branch: `cursor/stage2-cores-2026-12-09`.
Date: 2026-12-09.
Model: Cursor (designer).

Stage 2 goal (Matthew, 2026-12-09, t832u): work toward the **Workshop Manager**, with the board, sign-in, and wf starting to connect into the Workshop Manager.

The old roadmap name was **Lock the door** (`docs/design/ROADMAP-2026-11-18.md` §3). Matthew moved lock the door to a later stage. Which later stage is not named yet.
Page space: **1000–1999** (`docs/spec/STAGE-PAGE-SPACES.md` v2 on `workflow`).

These cores are **design-only** pre-work before Matthew seats pages.
They follow `docs/design/cores/README.md` and copy `core-template.html`.

Decision prefix on these pages: **S2-Dn** (Stage 2 core; never bare `Dn`).

---

## Core pieces (in read order)

| # | Core page | Why Stage 2 needs it | Source cite | Page designs it (proposed) |
|---|-----------|---------------------|-------------|----------------------------|
| 1 | [Stage 2 Overview Core Design.html](Stage%202%20Overview%20Core%20Design.html) | Frames the thousand, N0 / N4 / N7 bands, and the MVP slice builders open first. | `ROADMAP-2026-11-18.md` §3; `STAGE-PAGE-SPACES.md` §2; Matthew t813u (framing first). | `90.50.10.1000`–`1001` (plan band); pointer pages only for other hundreds. |
| 2 | [Lock the Door Core Design.html](Lock%20the%20Door%20Core%20Design.html) | Later stage, not Stage 2 (Matthew, 2026-12-09): only the compute writes books; nothing goes around the gate. | `ROADMAP-2026-11-18.md` §3 (K8 step 1); roadmap D3; `AGENTS.md` compute-only writes. | Kernel / gate pages (not numbered here until seated). |
| 3 | [NN00 Register Core Design.html](NN00%20Register%20Core%20Design.html) | Every band starts at NN00; register is compute-controlled and templated. | `STAGE-PAGE-SPACES-NOTES.md` Note 1–2; `NN00-REGISTER-TEMPLATE.md` (draft, cloud kit). | `…NN00` on each band (e.g. `1400`, `1000`, `1700`). |
| 4 | [NN01 Master Core Design.html](NN01%20Master%20Core%20Design.html) | NN01 is master authority, lead, and frame of the band (Q2). | `STAGE-PAGE-SPACES.md` §1.2; `NN01-MASTER-TEMPLATE.md` (draft). | `…NN01` on each band (e.g. `1401`, `1001`, `1701`). |
| 5 | [Band Open Core Design.html](Band%20Open%20Core%20Design.html) | Prime opens a Stage 2 band from wf templates; links NN00 ↔ NN01. | Notes Follow-up A; wf as compute + templates (C1, wf Core Design). | First open of N0, N4, N7 bands in `90.50.10`. |
| 6 | [Sign-in and Writer Core Design.html](Sign-in%20and%20Writer%20Core%20Design.html) | Stage 2 goal: sign-in, so the Workshop Manager knows who is working (Matthew, 2026-12-09). The writer list and locking the door are a later stage. | `ROADMAP-2026-11-18.md` K8; `WO-MODEL-SIGNIN-2026-11-30.md`; wf Core Design sign-in. | Enforced at gate (not a page face). |
| 7 | [Stage 2 Labs Core Design.html](Stage%202%20Labs%20Core%20Design.html) | Stage 2+ labs live in N7 (`1700–1799`), not shared `0700`. | `STAGE-PAGE-SPACES-NOTES.md` Note 5–6; t432 Q9 replacement (`DIRECTOR-WORDS-t432.md`). | `90.50.10.1700`–`1701` lab band. |

---

## Assumptions used in this list

**(A1)** Matthew now wants Stage 2 **core designs** started while Stage 1 finish is in flight, even though roadmap text still says Stage 2 work is parked until the build is done (`ROADMAP-2026-11-18.md` note v3; `t432`). **Design only** does not unpark execution.

**(A2)** Desk example **`90.50.10`** and Stage 2 bands **1000 / 1400 / 1700** follow the worked examples in the spec kit (`00-REGISTRY-FIELDS-2026-11-29.md`).

**(A3)** Core design is pre-work before page setup (Matthew t824u).

**(A4)** Framing first; enforcement details (fsync, exact refuse paths) are named as later (Matthew t813u).

**(A5)** wf holds templates (C1); pass cycle on `05.NN`: draft → ready → return → review → closed; ready = ready for building; return after work (t828u summary in brief).

**(A6)** Only the Prime closes; Claude / Cursor stays design-only (t724u).

---

## Left out (and why)

| Topic | Why left out of this batch |
|-------|---------------------------|
| SeqAddr amendment text | Draft only (`SEQADDR-AMENDMENT-2026-11-29-DRAFT.md`); seating is a spec change, not a core drawing. Referenced from Overview and NN00. |
| R9 exception for `05.00` | Narrow ruling draft; belongs in a seated amendment pass, not a Stage 2 framing core. |
| Job page range inside N4 (`1402+`) | **UNKNOWN** in `STAGE-PAGE-SPACES.md` until Stage 2 opens; Band Open names the gap. |
| Templates band hundreds (where template pages live) | **TBD** per `TEMPLATE-FIELDS.md` Q9; wf holds template *files* today. |
| Stage 3 map (`2000–2999`) | Same shape as Stage 2 but out of scope for “start Stage 2 cores”. |
| Full `fsync` / crash-test cores | Roadmap names them; t813u: detail later, after framing. |
| Editing seated Stage 1 pages (`0400` band) | Stage 2 map is forward-only; no retrofit in these designs. |
| Rust / kernel implementation | Design-only rule (t724u; cores README §1). |

---

## Open questions

See [QUESTIONS-FOR-PRIMA.md](QUESTIONS-FOR-PRIMA.md) (batches of ≤5).