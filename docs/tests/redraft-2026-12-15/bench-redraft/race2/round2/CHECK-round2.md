# Round 2 check (reviewer)

**Verified:** 2026-12-15 · anchors via `verify-anchors-round2.py` / inline script on writer Draft 02 blobs.

## Anchor check

| Writer | Anchors | Exactly once |
| --- | ---: | ---: |
| X | 14 | 14 (100%) |
| Y | 14 | 14 (100%) |

## Truthfulness (draft + notes + fact sheet only)

| Note | X | Y | Notes |
| --- | --- | --- | --- |
| N01–N02 | yes | yes | Status/revision text given verbatim in note. |
| N03 | yes | yes | Three examples limited to fact sheet; rule blockquote in facts. |
| N04 | yes | yes | Additive §4.1 sentences only. |
| N05 | yes | yes | Evidence labels enumerated in facts; no flat-token proof. |
| N06 | yes | yes | All incidents sourced in facts; fixes R1-12 unsourced invention. |
| N07 | yes | yes | Softening instruction explicit; no new metrics. |
| N08 | yes | yes | Tool names and no-source rule in facts. |
| N09 | yes | yes | Hostile/Claude split per facts. |
| N10–N11 | yes | yes | Self-contained safeguard/falsifier text in notes. |
| N12–N14 | yes | yes | Test measures named in instructions; K uses fact labels. |

**Result:** all 14 notes **yes** for both writers.

## Keeper check (Draft 01 keeper list)

No note instructs a **cut** or **replace** of keeper anchor text. N06 replaces §15 (not a keeper). N09 adds after §14 closing keeper-adjacent paragraph without editing keeper lines above. N07 edits P11 only (not keeper K12–K13). **No keeper removal required by goals.**

## Overflow / unprompted

None deliberately added. N12–N14 extend tests per G2.6 only.

Model: Cursor (researcher)