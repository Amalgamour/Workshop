# Questions for Prima — Stage 5 cores

Status: proposal, not seated.  
Updated: 2026-12-09 (batch 2).

Assumptions: `STAGE5-ASSUMPTIONS.md`.

---

## Batch 1 — answered (coordinator)

| Topic | Answer | Where recorded |
|-------|--------|----------------|
| Unlock on Overview | Yes — S5-D4 verbatim roadmap unlock | Overview, NN01 |
| Pass log vs inbox | Page log authoritative; inbox is projection | S5-A6 |
| Grant shape | TBD for Matthew; logged grant only | S5-A7 |

---

## Batch 2

REVIEW-6 folded: substance depth (v2 cores), Labs v2 (4000/4701, S5-A3, message labs). Checker open items on S5-D2 compression / full unlock paragraph left optional per REVIEW-6 §7.

---

## Open for Prima (optional)

1. Should **message lines** share face 09's file or a sibling `messages` stream on the same page (design TBD until seated)?
2. **Push vs poll** — does builder need long-poll/WebSocket in Stage 5 framing, or is GET /inbox enough for passes?
3. **Stage 6** tools (journal day view) — note dependency on S5-A6 projection rule?