# Workshop Core Design v17

**Adopted as the design overview (t767u),** Tue Dec 1, 2026, 2:02 PM EST (1:02 PM CST). Matthew had already said, once reviewed, to apply it as the new Workshop design going forward (t765u).

This is the Workshop design overview going forward. It is **not seated**. It is not today's system: wf on GitHub stays the authority until the clerk takes over claim and return.

- **The drawing (verbatim HTML):** [`WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`](WORKSHOP-CORE-DESIGN-v17-2026-12-01.html)
- **Review:** [`docs/plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md`](../plan/CORE-DESIGN-v17-REVIEW-2026-12-01.md)
- **Earlier v4, kept for lineage:** [`WORKSHOP-CORE-DESIGN-2026-11-30.md`](../../../design/WORKSHOP-CORE-DESIGN-2026-11-30.md) and [`WORKSHOP-CORE-DESIGN-v4-2026-11-30.html`](../../../design/WORKSHOP-CORE-DESIGN-v4-2026-11-30.html)

Where this file's wording differs from a recorded ruling (Matthew's Dec 1 12:03 PM and 12:58 PM CST rulings, `DECISIONS-INDEX.md`, or the R-rulings), **the recorded ruling wins**.

A v18 from Claude is **not needed, per t767u**. In his words: "We are done updating... it's just an overview of our design."

Designer: Claude (design only, never code, t724u).

## Leftover wording in v17

These lines in the v17 file are behind the rulings. They do not change the rulings.

1. CD-D15 still says a new registration waits for Matthew's yes. The ruling is: during construction the lead (Prima) may register (t765s3441 / CD-D52).
2. The drawing and the move table still talk as if keys are in use. The ruling is: the full key store is later; a thin per-builder key comes first (only a hash is kept, never exported); cloud sign-in stays off until that thin key exists (t766s3450). This adjusts "key store later" for the cloud test only.
3. CD-D58 still has Claude's tunnel note in the ruling row. The ruling is: the tunnel is its own proposal (S3); Matthew picks the tool, free only, and no account is made without his yes (t766s3450).
4. The CD-D12 and CD-D21 row examples still use 12NN and "1299 bridges to 1300". The table already uses the dev band 14NN, and a continuation goes to the next free hundred of the same band type.
5. CD-D50 still says "Lead … closes". The ruling is: Prime (the lead) closes, and a sub-lead never closes.
6. N3 is in the conditions list but not in the move table: when a check fails, the writer re-opens the claim for the same worker, unless Prime reassigns.
7. A few review labels such as "(C5)" leaked into the design text, and CD-D57 says "her" for Prima. Say "Prima".
8. The user list lives in open fields on face 00 of the book's page 0000; NN00 stays the band's assignment list (Prima's wording for N-4; Matthew did not ask for a single list).
9. A worker never browses outside its assigned book. Anything it needs from the kernel or the template book arrives as content inside the form, pinned to an exact entry (Prima's wording for N-5).

S1 and S2 (refuse an unregistered or revoked name; where the backup copy goes) are still Prima's proposals, pending Matthew.
