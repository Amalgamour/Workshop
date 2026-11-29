# DRAFT — Worked template: the pack

**DRAFT. Not seated.** Lab 90.50.10.0706.05.03. Cite keys: DESIGN.md §0.
Describes `templates/pack.txt` on `returns` `fe81ba2f`, as printed for this pack (pages/90.50.10.0706/05.03/PACK.md on `packs`).

## Identity (proposed)

- Address: `DD.SS.BB.?NNN` in the templates band, with the hundreds digit open (Q9). Title: `pack`.
- Type: `workflow`, with `is-template: yes` (Q10).
- allowed-faces: `05` (the pack on 05.NN) and `01` (the goal and Done-when it copies from the agents card). page-types: `workflow`.

## The pair

The pack template is itself the **hand-out** of the work template pair. Its **hand-back** is the return template (WORKED-RETURN.md). The pack names that pair with one compute-filled card, `return-template`, so a model always gets both halves together (t662u).

### Hand-out cards (lands on the work page's 05.NN)

| card key | owner | kind | data | when | checks |
|---|---|---|---|---|---|
| `page` | compute | compute-filled | SeqAddr | draft | parses as a work address (src/addr.rs `check_work`) |
| `prime` | compute | compute-filled | text | pack | Prime on face 00 at this entry (KD §5) |
| `predecessor` | person | instruction | link or `none` | draft | |
| `repo` | person | instruction | text | draft | |
| `start` | person picks; compute pins | compute-filled | SHA | pack | the commit exists |
| `branch` | person | instruction | text | draft | the branch name can be pushed. Proposed (see note) |
| `return-file` | compute | compute-filled | file-path | pack | `.workshop/returns/<page>.05.<NN>.md` |
| `grant` | person | person ruling (read from face 00) | list of file-path | grant | |
| `axioms` | person | instruction | text | draft | cite chain only (SEQ §5.3) |
| `outcome`, `overview` | person | instruction | text | draft | filled in |
| `jobs` (repeat: per-job) | person | instruction | text | draft | each has a `wNN` key |
| `may-touch` | person | instruction | list of file-path | draft | inside the grant (KD §5 step 3) |
| `must-not` | person | instruction | text | draft | |
| `checks` | person | instruction | list of text | draft | |
| `done-when` | person | instruction | text | draft | copied from face 01 |
| `stop-if` | person | instruction | text | draft | |
| `pins` | compute | compute-filled | list of SHA | draft | not stale at pack (KD §5 step 3) |
| `pack-hash` | compute | compute-filled | SHA | pack | sha256 of the pack entry |
| `template-seat` | compute | compute-filled | text | pack | which seat of each template printed this pack. Today this is the `templates` field (render.rs:39-52) |
| `return-template` | compute | compute-filled | link | pack | the return template page (address plus title) |

Note on `branch`: this pack's predecessor 05.01 named a branch that could not be pushed (`claude/...`, blocked by the protected branch `claude`). It was withdrawn unclaimed (PACK.md overview). A compute check that the branch can be pushed belongs to the template, not to luck. It is offered as QUESTIONS.md Q15, not as a ruling.
