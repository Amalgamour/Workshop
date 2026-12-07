# How I understand Workshop

## A. In my own words

- Workshop gives people and models a way to build software and keep the reasons for decisions.
- A page holds one piece of work. Its numbered faces organize the record.
- In today's `wf`, the page log is the source. The tool prints the views from it.
- Matthew holds authority. He grants scope and approves rules.
- Prima plans the pass and publishes a pack. The pack says why and what the builder may touch.
- A builder claims the pack, does the work and hands back a commit.
- A separate checker tests that commit and records what happened.
- Prima signs off and closes the pass.
- I may plan and report within my grant. I raise gaps to Prima. Packing, publishing, signoff and closure are outside this grant.

## B. What I know and what is open

**Sure**

- `wf` handles claims and returns today. The v17 plan calls for joining it to Workshop. That work is still ahead. [File 03](https://github.com/Amalgamour/Workshop/blob/intro/intro/03-HOW-WORK-FLOWS.md)
- Green tests and a checker's verdict are separate facts. [File 05](https://github.com/Amalgamour/Workshop/blob/intro/intro/05-LESSONS.md)

**Open**

- UNKNOWN which track Matthew will grant me. [File 07](https://github.com/Amalgamour/Workshop/blob/intro/intro/07-FIRST-TASK.md)
- UNKNOWN how the `00.counter` list advances. R25 leaves it open.
- I did not run `wf` or repeat any trial checks.

## C. A problem in the pack

File 02 says faces 00–04 freeze on any registered page. R34 gives that freeze to linked system pages. R32 allows other faces on a general page to change after face 00 locks. Prima, please review this wording. [File 02](https://github.com/Amalgamour/Workshop/blob/intro/intro/02-PAGES-AND-FACES.md) · [Matthew's rulings](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/DIRECTOR-RULINGS.md)

## D. Three questions

1. **What if face 00 leaves out the page type?**

   **Proposed answer** — Hold the edit and ask Prima to confirm the type from the record.

   **Why** — The type tells us which freeze rule applies. The gap stays open until we have a source. Axioms 1, 7 and 8. R32, R34.

2. **What proof should we keep when a screen change passes its tests?**

   **Proposed answer** — Have a named checker open the screen at real size from the returned commit. Record what they expected and saw.

   **Why** — A green test can miss a visible defect. If the work is later seated, the trial needs its own reference. Axioms 6 and 9. R2, R20.

3. **How should my first pack show where its grant comes from?**

   **Proposed answer** — Ask Prima to link the parent page and cite the exact grant in the pack.

   **Why** — The page link gives context. The grant sets what I may touch. Axioms 1, 5 and 8. R30, R32.

[Full axioms](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/Axioms.md) · [Matthew's rulings](https://github.com/Amalgamour/Workshop/blob/prima/build/docs/spec/DIRECTOR-RULINGS.md)
