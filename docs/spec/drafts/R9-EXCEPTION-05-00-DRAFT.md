# DRAFT — R9 exception for `05.00` (M5)

**DRAFT.** Not seated. Not law.
Do not edit `docs/spec/DIRECTOR-RULINGS.md` or `docs/spec/seqAddr.md` in this pack.

Pack P4. Branch `cloud/stage2-spec-kit-2026-11-29`.
Base: `origin/prima/build` at `24a8485b7dee15feb5b07c0fe7e5dfbd555a36bc`.
wf source cited from branch `returns` via `git show origin/returns:…`.

---

## 0. Why this draft exists

Matthew ruled the 05 pass board is `05.00`
(recorded in `docs/plan/STAGE-PAGE-SPACES-FRAME.md` line 24;
`docs/spec/STAGE-PAGE-SPACES.md` line 19;
pack Context in `docs/plan/WORK-PAGE-2026-11-29.md` line 463).

**Verbatim Matthew quote for that M5 answer:** UNKNOWN in the repo files searched.
Prima's recording stands as the cite until a DIRECTOR-WORDS file holds his words.

That choice is Monday-list option D
(`docs/review/FIRE-SALE-2026-11-26-MONDAY-LIST.md` lines 105-107;
`docs/review/FIRE-SALE-2026-11-26-SEQADDR-SPEC-FIX-PROPOSAL.md` section H3, line 79).

It clashes with R9
(`docs/spec/DIRECTOR-RULINGS.md` lines 37-38):

> "Faces do not have sentinels. Only pages, books, shelves and desks."

Read: no `FF.00` and no `FF.99`. Counters run 01-98 only.

It also clashes with wf pass numbers 01-98
(`origin/returns:src/cmd.rs` lines 128-134;
`origin/returns:src/page.rs` lines 421-423).

Background: FIRE-SALE proposal H3
(`docs/review/FIRE-SALE-2026-11-26-SEQADDR-SPEC-FIX-PROPOSAL.md` lines 65-81).
seqAddr today still says the board stays `05.00`
(`docs/spec/seqAddr.md` line 202).

---

## 1. Exact exception text (proposed)

Proposed ruling text for a later DIRECTOR-RULINGS entry (see also the rulings draft):

**Exception to R9 for face 05 only.**

1. Face 05 may use counter `00` as the **pass board address**.
2. The lawful address form is `DD.SS.BB.PPPP.05.00`.
3. Plain `DD.SS.BB.PPPP.05` stays the **seat** (t511 / seqAddr.md line 202).
4. Pass counters stay `05.01` through `05.98`.
5. `05.99` stays refused (R9 pointer on faces still does not exist).
6. This exception does **not** grant `FF.00` or `FF.99` on any other face.

Axiom 2: this is a named override of R9, for face 05 only.
Axiom 1: only Matthew seats it.

---

## 2. What it allows

| Allowed | Cite |
| --- | --- |
| Parse of `….05.00` | this exception |
| Resolve of `….05.00` as the pass board (list of 05.01-05.98 and their tails) | H3 option D; seqAddr.md line 202 intent |
| Docs and packs that name the board as `05.00` | STAGE-PAGE-SPACES-FRAME.md line 24; seqAddr.md lines 202, 209 |
| Plain `….05` as the seat | seqAddr.md line 202 |

---

## 3. What it does not allow

| Refused | Why |
| --- | --- |
| `….06.00` | Face 06 stays under plain R9. No board sentinel. |
| `….03.00` | Still the open R16 tension (`DIRECTOR-RULINGS.md` line 66). Not granted here. |
| Any other `….FF.00` | R9 stands. |
| Any `….FF.99` | R9 stands. |
| Pass number `0` as a wf pass / pack / claim | wf still treats pass 0 as refused for pass kinds (`cmd.rs` 128-131). The board address is not a pass. |
| Using `05.00` as a pack, claim, return, or seat body | Board only. Seat is plain `05`. Passes are `05.01`-`05.98`. |

---

## 4. Code that would have to change

### 4.1 seqaddr-core on `prima/build`

| File | Line | What it does today |
| --- | --- | --- |
| `crates/seqaddr-core/src/addr.rs` | 835-837 | R9 check: if counter `nn == 0 \|\| nn == 99`, refuse with rule `R9`. |
| `crates/seqaddr-core/src/addr.rs` | 897-905 | `counter_role`: 00/99 → `NotACounter`. Comment names older "00 the board". |
| `crates/seqaddr-core/src/resolve.rs` | 61 | Comment: derived listing read by plain `FF` (no `FF.00`). |
| `crates/seqaddr-core/src/resolve.rs` | 182-188 | Plain counted `FF` returns `Found::Board`. |
| `crates/seqaddr-core/src/state.rs` | 296-300 | `board()` derived listing; comment says no `FF.00`. |

Proposed change shape (not implemented in this pack):

- In `addr.rs` parse: allow `nn == 0` **only when the face is 05**.
- Still refuse `nn == 0` for every other face.
- Still refuse `nn == 99` for every face.
- Resolve: `….05.00` returns the same board listing plain `….05` returns today for counters, without replacing the seat meaning of plain `05`.
- Exact resolve priority (board vs seat vs empty) — **UNKNOWN** until a later pass designs it; raise to Prima.

### 4.2 wf on branch `returns`

| File | Line | What it does today |
| --- | --- | --- |
| `src/page.rs` | 202-203 | Pass kinds belong to data.pass 01-98. |
| `src/page.rs` | 421-423 | Pass number must be `1..=98` or error "outside 01-98 (R9)". |
| `src/cmd.rs` | 119-121 | `pass_label`: 01-98 → `05.NN`. |
| `src/cmd.rs` | 128-134 | `pass_number_ok`: `n == 0` → "pass 0 is not allowed (R9)"; `n > 98` → QD16. |

Proposed change shape (not implemented here):

- Keep pass kinds on 01-98 only.
- Do **not** treat `05.00` as a packable pass.
- If wf grows a board address helper, it may accept `05.00` as a **board** label only.
- `pass_number_ok(0)` stays refused for draft/pack/claim.

---

## 5. Tests a later pass needs

Do not run these against real pages in this pack.
A later granted pass must add or flip tests like:

| # | Test | File today | Expected after exception |
| --- | --- | --- | --- |
| T1 | `Address::parse("….05.00")` | `crates/seqaddr-core/tests/resolve_validate.rs` line 147 (today expects R9) | Ok; face 05, counter 00 |
| T2 | `Address::parse("….06.00")` | `crates/seqaddr-core/tests/grammar.rs` lines 285-286 (today R9) | Still R9 |
| T3 | `Address::parse("….05.99")` | same grammar test | Still R9 |
| T4 | `Address::parse("….05.01")` and `….05.98` | grammar.rs line 287 | Still Ok |
| T5 | put/tail at `….05.00` as if it were a pass body | `crates/seqaddr-core/tests/tails.rs` lines 215, 247 (today R9) | Board semantics only — **UNKNOWN** exact API; must not create a pass slot |
| T6 | wf `pass_number_ok(0)` / draft pass 0 | `src/cmd.rs` 128-131 | Still refused |
| T7 | Resolve plain `….05` still returns seat after t511, not only board | resolve path today at `resolve.rs` 182-188 | Seat and board must not collide — **UNKNOWN** design; test must lock the chosen read |
| T8 | Round-trip: print of counter 0 for face 05 reads back as `05.00` | related risk in FIRE-SALE PROTOTYPES H8 | Parse accepts the printed form |

---

## 6. Open / UNKNOWN

1. Verbatim Matthew M5 quote — UNKNOWN in repo.
2. Whether `05.00` is stored or only an addressable derived view — UNKNOWN.
3. How resolve ranks plain `05` (seat) vs `05.00` (board) — UNKNOWN.
4. Whether R16 / `03.00` is touched — no; out of frame.
5. PROJECT-MANAGEMENT-DESIGN-FRAME.md line 51 still says M5 "Not resolved", while STAGE-PAGE-SPACES-FRAME.md line 24 records the board as `05.00`. Raise to Prima.

End of draft.
