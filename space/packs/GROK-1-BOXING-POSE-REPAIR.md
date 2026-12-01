# Boxing pose continuity repair

Repair the standalone animation preview before starting sound. Start at the 1703.05.03 worker commit 1b14cd96976d86a33ea9abdb3f2d29463cc25a89. Read the [check](../reports/1703-05.03-CHECK.md), [uppercut failure frame](../reports/1703-05.03-UPPERCUT-BLUE.png) and [victory failure frame](../reports/1703-05.03-VICTORY-BLUE.png) before editing.

## Work

- Separate the moving arm and inside glove from the guard art on every frame where they move. Replace that glove with the moving one. Keep the other glove at guard. Draw or pose a continuous sleeve, forearm and glove from the shoulder through both strikes and the victory hold. Check the jab as well as the two failed moves.
- Keep the quick straight jab and the dip and rising uppercut distinct. At the uppercut peak, the moving glove and arm must read clearly against the face. At victory, put the inside glove visibly above the top of the brain silhouette, below any separate UI. Keep the body and feet planted and retain the smile. Put the referee's contact anchor on the painted glove.
- Use the same pose geometry and timings for both corners. Mirror the poses and recolor the corner gear. Preserve the existing grimace, recoil, offline preview, reduced motion, reset and independent game event interface. Stay in the animation preview lane. The referee sprite and game merge stay for later.
- Write your own why before editing. Name any art technique you used and report the geometry and playback interface in the return.

## Proof

Run the packed Node suite. Add regression coverage against the actual rendered layers or pixels for a leftover guard glove, a disconnected arm, and a victory glove that never clears the head or whose contact anchor leaves the glove. Prove the new checks fail when the relevant faults are present. Attribute values and design coordinates alone do not prove that the painted frame is clean.

Open the exact returned HTML from disk in Windows Edge at 480 px and 900 px. Inspect guard, travel and peak or hold frames for both corners. Record capture paths or frame evidence for independent review. Clearly show jab contact, uppercut dip and peak, and the winning arm above the head. Verify feet, contact anchor, reduced motion, keyboard operation, interruption and stable stage. Do not start sound while this repair is in progress.
