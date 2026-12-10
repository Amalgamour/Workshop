# Layered intelligence core (ws component)

Design only. Matthew t858u–t861u. Extends [Workstation Core v2.2](../workstation/Workstation%20Core%20Design.html) without settling **WS-O1…WS-O8**.

Main drawing: [Layered Intelligence Core Design.html](./Layered%20Intelligence%20Core%20Design.html)

Sources: `docs/design/layered-intelligence/sources/` on inputs branch.

## Five levels in ws

| Level | Role in ws loop |
| --- | --- |
| L1 Basic compute | Hashes, JSON scan, log lines, field fill |
| L2 SeqAddr search | Find pack, links, rulings; read-only packet |
| L3 Refined compute | ws guide: view, sign-in shell, hand, session, file |
| L4 Larger AI | Builder: whys, work, evidence in grant |
| L5 Person | Config, confirm, grant, override, goal change |

## Search + guardian twins

| Twin | Question | In ws |
| --- | --- | --- |
| Search (L2) | Where does this belong? | Before hand; `.ws/search-packet.json` when seated |
| Guardian (L1/L3) | Does shape/law pass? | Before hand; not creative grading |

## OPINION NEEDED (LI-O)

| ID | Assumption |
| --- | --- |
| LI-O1 | Degraded L2: folder-view until search model |
| LI-O2 | Guardian in-process with ws rules |
| LI-O3 | Flexible level order; default Search→Guardian→hand |
| LI-O4 | Classical Study Desk out of builder ws |
| LI-O5 | Promotion off interactive ws loop |
| LI-O6 | HALT_* naming fork vs t813u |
| LI-O7 | Clay→address via packet flags; **FOLD** researcher |

## Workstation OPINION marks

Unchanged. See workstation README (WS-O1–WS-O8).

## Conflicts recorded

| ID | Note |
| --- | --- |
| C-LI1 | HALT vs framing-first (WS-O4) |
| C-LI2 | WS-O2 / Stage 2 (no page edits) |

No demo. No wf rename.