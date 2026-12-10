# wf words a newcomer meets

Plain meanings for the Dec 10 practice. One line each. The source is the file that uses the word in this sense. `HOWTO` is `docs/plan/wf-work/HOWTO.md`. `DESIGN` is `docs/DESIGN.md` in the checkout (the file the pass tells you to read). `PACK` is `docs/design/cores/Pack Design.html` on `cursor/stage2-cores-2026-12-09`. `INDEX` is `docs/design/DECISIONS-INDEX.md`.

| Word | Plain meaning | Source |
|---|---|---|
| wf | The program. It writes the page. You do not edit page files by hand. | DESIGN |
| page | One piece of work. This practice uses `10.10.10.9091`. | DESIGN |
| face | One side of a page. Numbers 00 through 08. | DESIGN |
| 00 stamp | Address, title, person, Prime, grant. | DESIGN |
| 01 agents card | The goal and when it counts as done. | DESIGN |
| 04 dev space | Goals and decisions before a pack. | DESIGN |
| 05 work | The passes. `05.01` is the first pass. | DESIGN |
| 06 prime notes | Prime's notes, written before the next draft. Not the worker's note. | DESIGN, PACK (t823u) |
| pass | One pack of jobs. `1` and `01` are the same pass. | HOWTO |
| pack | The plan for a pass: what to do, what you may touch, how to check. | PACK |
| tail | The pass's state word. The log uses `pack`, `open`, `return`, `review`, or none (closed). The HOWTO also says display words `packed` and `ready`. | INDEX D41, HOWTO |
| draft | Prime's pack is written but not sealed. | DESIGN |
| seal | Prime accepts the draft. `wf build` then issues it. | HOWTO, PACK |
| issue | The pass is handed out. A builder may claim it. | HOWTO |
| ready | Issued, and waiting for a claim. Matthew, Dec 9: ready means ready for building. Not an index row. | HOWTO, PACK (t828u) |
| packed | HOWTO's display word for sealed but not issued. The log still says `pack`. | HOWTO |
| claim | You take the pass. First claim wins. The tool calls this person the builder. | DESIGN |
| Take it? | Yes or no: claim the pass that is ready. | HOWTO |
| open | The tail after a claim, before the return is filed. | DESIGN |
| return | The filed record of what you did. Also the tail after `File it?`. | DESIGN |
| File it? | Yes or no: commit the return. | HOWTO |
| check | Someone who is not the builder runs the checks and writes a note. | DESIGN |
| review | The check step's tail in the design. The practice commands say `check`. | DESIGN |
| signoff | Prime records passed, failed, blocked, or needs-authority. | HOWTO, DESIGN |
| close | Prime writes the close record. The tail becomes closed (no tail word). | DESIGN |
| lockout | One person holds the page so two writes cannot run at once. | HOWTO |
| release | The holder lets go. | HOWTO |
| holder | The tool's word for who holds the lock. Index D152 wants "claimed by" and "lock held by" on the board, not a bare "holder" label. | tool message, INDEX D152 |
| try-out | Read-only: is the lockout still held? Needs `--as`. Not the next practice step. | `wf` help |
| stop | End `wf work` and save the answers. | HOWTO |
| Resume where you stopped? | Shown when a saved session exists. | HOWTO |
| Continue this pack? | Shown when the claim exists but the window died before `stop`. | tool message |
| WF_ROOT | Folder of the practice kit (`practice-wf-work` or `practice-wf-build`). Without it, wf looks in the wrong place. | HOWTO |
| kit | In the job text: the folder with `src/` and `AGENTS.md`. For this practice that is the Workshop checkout, not `game/`. | pass AGENTS.md |
| grant | The folders the pass may change. Here `src/` and `docs/`. | DESIGN |
| may touch | The part of the grant this pack uses. | PACK |
| stop if | When to end a job as `need` or `blocked`. | PACK |
| done when | The pack's finish line, and again each job's finish line. | PACK |
| checks | Commands or `file-exists:path` tests. | HOWTO |
| Prime | The lead. On this page the name is `pri`. Only that name may `wf build`, sign off, and close. | DESIGN, HOWTO |
| person | The human who owns the page. The practice page's person is `mat`. | DESIGN |
| worker | The word the HOWTO tells you to type at `Role?` for `wf work`. | HOWTO |
| builder | The design's name for the one who claims and does the pass. The log stores this even if you typed `worker`. | DESIGN |
| checker | Reads the return. Must not be the builder who claimed. Practice name: `chk`. | DESIGN, HOWTO |
| role | What you type at sign-in. For `wf build` it is not checked. The name is checked. | HOWTO |
| kind | The step type. The prompt offers `build`, `write`, `prove`, `judge`. The design list is `build`, `prove`, `judge`, `note`. | HOWTO, PACK |
| write | A kind the prompt accepts. The job screen then says `build`. | HOWTO, `src/work_item.rs` |
| note | The last job. What you learned. Saved in the return, not on face 06. | PACK |
| why | Your reason, asked before the job. Separate from the pack's Reason line. | PACK |
| status | `done`, `partly-done`, `declined`, `need`, or `blocked`. | PACK |
| did | What you did. The prompt says `What did you do?`. | PACK |
| issues | What went wrong, or `none`. | PACK |
| unprompted | Something you did that nobody asked. The prompt says "Anything unprompted?". | DESIGN |
| overflow | Something that did not fit. The prompt says "Anything that did not fit?". The return label is `overflow`. | DESIGN |
| design review | Which design files you compared, and what matched. | return template (t416u) |
| pack review | Your whys and how they sit with the pack. Asked on a `wf build` pack, not on the first old-shape kit. | HOWTO |
| pack-typo | A mistake in the sealed pack. `none`, or the item, whether it blocks, and a note. No re-pack. | INDEX D157 |
| 06 note | The sentence Prime types before the next draft. | HOWTO, DESIGN |
| show | Read a pass. `05.01` is the pass. `06` is not face 06. | `wf` help |
| verify | Check that the log chain and the printed page files match. | HOWTO |
| status | The board: who claimed, the tail, what is next. | HOWTO |
| publish-pack | Push the page to the `packs` branch. Practice skips this. | `wf` help |
| sub-lead | A person Prime grants a set of pages. This practice page has none. The build error mentions it. | INDEX D153 |

`wf` with no arguments also names commands the practice never asks for: `init-page`, `set-prime`, `set-pack-delegate`, `grant`, `face-write`, `withdraw`, `unclaim`, `elevate`, `answer`, `halt`, `resume` (the command, not the prompt), `observe`, `board`, `intake`, `builder-prompt`. Their one-line descriptions are that help text.
