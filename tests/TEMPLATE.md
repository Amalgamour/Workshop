# Test page template

**Kind:** test (pass / fail only). Not a lab.

## Lead

Do **X** because (**why**).

Optional axiom number only if it changes the outcome (D162).

## Pack / steps

- Point at a tg-0.1 pack when the check walks workstation (`pack.tg.json`).
- Commands to run (repeatable).
- Pass when: …
- Fail when: …

## Requests (only on failure or need for authority — D163)

```json
{
  "kind": "need | blocked | gap | face",
  "why": { "reasoning": "…" }
}
```

- `gap`: known gap outside the frame; optional `stage_note` (D164).
- `face`: ask for face 01 (or other); results still return via face 05 tails (D169).

## Result

File under `results/YYYY-MM-DD-<test-id>/` with workstation SHA and CST date. Link the newest one from `master/BENCH.md`.
