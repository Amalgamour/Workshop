# MVP evidence — 90.50.10.0498 pass 05.11 (CURSOR-S1-FRAMING-11)

**Criterion 9:** One worker per page — duplicate claim refused by wf; durable record is face **06** on **packs** (wf does **not** log claim refusals; `claim` returns `Err` before `add`).

## Verbatim refusal (wf stderr/stdout)

`wf: refused: 05.11 is already claimed by Cursor-Builder-1 (first claim wins)`

**Refusing actor:** Cursor-Parallel-1 (attempted `wf claim 90.50.10.0498 11` while Cursor-Builder-1 held claim).

## Log seq anchors (checker verifies on `packs`)

| Page | Seq | Kind |
| --- | ---: | --- |
| 90.50.10.0498 | **258** | claim (Cursor-Builder-1, pass 11) |
| 90.50.10.0498 | **263** | face **06** refusal record (Prima scaffolding) |
| 90.50.10.0413 | **71** | face **06** parallel step (once, claim open) |

**Pack hash:** `6417a779ebd579702c9eccb0196ac194c2acc8afa5ca9a0fe23d2348b99834b4`

No `artifacts/` on this pass branch.
