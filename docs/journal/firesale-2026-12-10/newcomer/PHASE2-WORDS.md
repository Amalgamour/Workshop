# Phase 2 — prompt words vs the HOWTO and the designs

Compared on Dec 10. The prompts are the ones `wf` printed in phase 1. The designs are `docs/design` on `origin/cursor/stage2-cores-2026-12-09` at `06a75717`. The decisions index on that branch and on `origin/prima/build` (`97c6309a`) is the same file (blob `faec126b`). Newer rows in that index win over older docs. Pack Design v5 and the sign-in core are marked proposal, not seated. They are still the pictures a newcomer would open under `docs/design`.

`docs/DESIGN.md` in the checkout (the file the practice pass tells you to read) is a different file from `docs/design/DESIGN.md`.

## Clear to type?

A prompt is clear when the line itself says what kind of answer to give (yes/no, a listed word, Enter for the default, or "type words").

| Prompt | Clear? | Same word as the HOWTO? | Same word as the design? |
|---|---|---|---|
| `Name? >` | Yes. Type a name. | HOWTO says "Name". | Sign-in core says `Your name?`. Not the same sentence. |
| `Role? >` | The line does not say which words are allowed. | HOWTO says type `worker` for work and `prime` for build. It also says the build role is not checked. | Sign-in core example types `builder`. Checkout `docs/DESIGN.md` role list is Person, Prime, Builder, Checker, Observer. It does not list `worker`. Pack design says the worker signs in with name and role. |
| `Which page? >` | Yes, if the HOWTO is open. The line does not show an example. | HOWTO says `10.10.10.9091`. | Pack design says "give the page number". Close, not the same sentence. |
| `Take it? (yes / no) >` | Yes. | HOWTO says "Take it?". | Not those words in the pack picture. The picture says the worker runs the pack. |
| `Continue this pack? (yes / no) >` | Yes. | Not in the HOWTO. The HOWTO only says "Resume where you stopped?". | Not in the pack picture. |
| `Resume where you stopped? (yes / no) >` | Yes. | Same words. | Not in the pack picture. |
| `Why does this job exist? >` | Yes. Any words. It does not say this is your why, separate from the pack's Reason line. | In the later sample table, not in the quick-start list. | Pack design: "why in its own words, before it starts". Same idea, not the same sentence. |
| `Type your words...` then `>` | Yes. It says a blank line ends. | HOWTO says type words, then a blank line. | Pack design does not show this prompt. |
| `Add more typed words (blank line ends).` | Yes. It also shows the saved lines. | HOWTO says you can add lines after a mid-typing stop. | Not in the pack picture. |
| `How did it go? done / partly-done / declined / need / blocked >` | Yes. The choices are on the line. A bad word is refused and the choices are repeated. | Same five words. | Pack design v5 uses the same five words. Checkout `docs/DESIGN.md` section 6 lists only `done`, `need`, `blocked` on the return line. |
| `What did you do? >` | Yes. | Same idea ("What did you do?"). | Pack design says "did". |
| `Any issues? >` | Yes. | Sample table says `none`. | Pack design says "issues" and "or none". |
| Note: `What were you doing?` / `What did not work?` / `What did you learn?` / `Where did you stop?` / `What comes next?` | Yes. Any words. | Same five questions in the sample table. | Pack design's note is "what was learned", findings no one asked for, and issues. Only "What did you learn?" matches a design phrase. t823u says that note is saved in the return, not on face 06. The tool does that. |
| `What did you notice? >` | Yes. | Sample says `none`. | Not in pack design v5. Checkout return order has `noticed:`. |
| `What is not done? >` | Yes. | Sample says `none`. | Checkout return order has `not done:`. |
| `Anything unprompted? >` | Yes, if you know "unprompted" means "nobody asked". The line does not define it. | Sample says `none`. | Pack design puts "findings no one asked for" in the note, and uses the word unprompted there. Checkout return order puts `unprompted:` last. |
| `Anything that did not fit? >` | Yes as "type words". The return stores this as `overflow:`. The prompt never says overflow. | HOWTO says "Anything that did not fit?". | Pack design does not use overflow. Checkout return order uses `overflow:`. |
| `Design review (files compared and result)? >` | The line says what to type. It does not say the practice game folder has no design files. | Same words. | Not in pack design v5. The return template cites t416u and names `docs/AXIOMS.md` and `docs/DESIGN.md`. |
| `Pack review (whys and responses)? >` | Vague. "Whys and responses" is not defined on the line. | Same words, and the HOWTO says only the template 5 pack asks it. That matched the run. | Not in pack design v5. |
| `Pack done summary? >` | Yes. Any words. | Same words. | Pack design says "the final report". Not the same words. |
| `Pack-typo (none or wNN \| blocking=yes/no \| note: ...)? >` | `none` is clear. The other form is a pattern with no filled example. | HOWTO says type `none`. | D157 (ruling) says: does this stop work item N? If no, note the item and the typo and continue. If yes, ask for a new pass. No re-pack. The prompt's `blocking=yes/no` is the tool's spelling of that ruling, not Matthew's words. |
| `File it? (yes / no) >` | Yes. `y` is also accepted. The line does not say `y` works. | HOWTO says `yes`. | Pack design says wf "files it". |
| `06 note? >` | It does not say that any short sentence is enough, or that an empty note is refused. | HOWTO names the prompt and says the text is appended to face 06. No sample words. | Pack design and checkout `docs/DESIGN.md`: Prime writes a 06 note before each draft. t823u: face 06 is for leads, not workers. The prompt is in `wf build`, which is the lead session. That matches. |
| `Outcome (do)? >` | Yes. | HOWTO says "Outcome (do)?". | Pack design says "do (one line)". |
| `Stop if? >` | Yes. | Same. | Same words. |
| `May touch? (comma-separated paths, or pick by number) >` | Yes. The grant is numbered just above (`1. src/` `2. docs/`). | Same. Sample says `2`. | Same words. |
| `Checks? >` | The line does not show the `file-exists:` shape. | HOWTO gives `file-exists:docs/new.md` and a tip to use that shape on Windows. | Pack design says "checks". |
| `Done when? >` (pack, then again per item) | Yes, but the same words are asked twice. You must remember which one you are on. | The sample table has both rows. | Pack design has a pack "done when" and an item "done when". |
| `Repo folder (game)? >` | Yes. The default is in parentheses. Enter works. | Same. | Not in the pack picture as this prompt. |
| `Start branch or commit (main)? >` | Enter is clear. It does not say the next pass starts from `main`, so earlier pass files are not on it. | HOWTO says Enter for `main`. | Not this prompt. |
| `Kind? build / write / prove / judge >` | The four words are on the line. | Same four words. | Pack design kinds are `build`, `prove`, `judge`, `note`. There is no kind `write`. `note` is not offered here because wf adds the note itself. |
| `Title?` `Reason?` `How?` `Size?` | Yes. | Same. | Pack design fields: title, reason, how, size. `size` is in the design. The Rust build warned that `WorkItem.size` is never read. You still must answer. |
| `File? (path or number) >` | Yes when the list is on screen. With an empty `docs/`, there is no list, and the line still says "or number". | HOWTO says type `docs/new.md` when there is no list. That worked. | Pack design says "file". |
| `Another item? (yes / no) >` | Yes. | Same. | Pack design says give the task items one at a time. |
| `Seal it? (yes / no) >` | Yes. | Same. | Pack design says "wf seals and issues" and "Confirm: pack ready". `Seal` is in the design. The confirm word in the picture is also "pack ready". |

## Words that change under you

1. You type kind `write`. The draft stores `kind: write`. The job screen says `JOB 1 of 2 build`. The code maps both `write` and `build` to one kind, then prints `build`. The pack design's kind list has `build`, not `write`. The HOWTO teaches `write`.

2. You type role `worker`. The session file stores `worker`. The log and the status feed record the claim as `builder`. Checkout `docs/DESIGN.md` calls that person a Builder. The HOWTO says type `worker`. The sign-in core's example types `builder`. Both typed words are accepted. The tool does not say that.

3. You answer "Anything that did not fit?". The return line is `overflow:`.

4. Job screen kind `build` vs the word you typed is the sharp one. The others are labels.

## Tail words (three lists)

| Source | Words for a pass |
|---|---|
| D41 in the decisions index (spec) | `draft`, `pack`, `open`, `return`, `review`. No tail word means closed. |
| Checkout `docs/DESIGN.md` section 5 | draft, pack, open, return, review, closed |
| Pack design v5 (not seated) and t828u (not in the index) | draft, ready, return, review, closed. t828u: ready means ready for building. Return means the work is done. |
| HOWTO | Display `packed` (sealed, not issued) and `ready` (issued, not claimed). The log still stores `pack` for both. |
| What the run printed | After file: `05.01 is now "return"`. After close: `tail closed`. After issue: "Pack ready" in a sentence. The existing-packs list showed `tail closed`. This happy path never printed the display tails `packed` or `ready`. |

D41 does not use `packed` or `ready`. t828u is newer talk and it is not a row in the decisions index, so it does not replace D41. The HOWTO teaches `packed` and `ready` anyway. A newcomer who opens the index and the HOWTO sees different words.

## Face names (three lists)

| Face | D24 (index, spec) | Checkout `docs/DESIGN.md` (what the pass file uses) | Pack design v5 (not seated) |
|---|---|---|---|
| 01 | law | agents card | goal and frame |
| 02 | schema | pseudo code | (not in the short picture) |
| 03 | operate | menu | (not in the short picture) |
| 04 | user why | dev space | why |
| 05 | tasks | work | packs |
| 06 | notes | prime notes | leads' notes |
| 07 | reserved | labs | (not in the short picture) |
| 08 | map | connections | (links) |

The running tool prints the middle column ("01 agents card", "06 prime notes"). D24 has not been replaced in the index. This is a Director-level word choice if someone must pick one list. See the question below.

## "Holder"

D152 (ruling): on a returned row the board says "claimed by" and, if a lock exists, "lock held by". No bare "holder" label. The ruling also says the code still said "holder" and that a relabel was a later pass.

What the run printed: "The page has no holder.", "I hold the page until you finish.", "You already hold 05.01". The status board itself said `claim Matthew`, not "holder". So the board row is closer to D152. The sentences around lockout still say holder.

## What matched well

- Status words on the prompt match pack design v5.
- `Stop if`, `may touch`, `checks`, `done when`, `file`, `size`, `reason`, `how` match the pack picture.
- The automatic last note job matches "every pack ends with a note" and t823u (saved in the return, not written onto face 06 by the worker).
- `06 note?` during `wf build` matches "Prime writes a note before each draft" and "face 06 is for leads".
- D157 matches the pack-typo idea (note it, or stop that item; no re-pack).
- `File it?` matches "wf files it".
- A wrong build name is refused with the prime's name (`pri`). That matches "only the prime may build".
- "The builder may not check its own work" matches checkout `docs/DESIGN.md` (checker is never the builder).

## Question for Matthew

Question: Which face-name list should a newcomer HOWTO use?

Why it matters: D24, the checkout design, and pack design v5 each name the faces differently. The tool prints the checkout list. Teaching all three in the quick start will stall a newcomer. Teaching one list that the index still contradicts will stall the next person who opens the index.

Options:

1. Teach the words the tool prints today (agents card, dev space, work, prime notes). Add one sentence that older index rows use other names.
2. Teach the D24 words and change the tool to match. That is a code change and a ruling.
3. Teach the pack design v5 words (goal and frame, why, packs, leads' notes). That design is marked not seated.

Suggested default: option 1. Do not change the tool in this fire sale. The newcomer is following the tool.

## Question for Matthew

Question: Should the kind prompt keep offering `write`?

Why it matters: The HOWTO and the prompt say `build / write / prove / judge`. Pack design v5 says `build`, `prove`, `judge`, `note`. After you type `write`, the job screen says `build`. A newcomer thinks the tool changed their answer.

Options:

1. Leave the prompt. Tell the HOWTO that `write` is stored, then shown as `build`.
2. Change the prompt to `build / prove / judge` and keep accepting `write` as another spelling of `build`.
3. Make `write` its own kind on the job screen, different from `build`.

Suggested default: option 2, as a later small pass. This fire sale only records it. No code change here.

## Framing (t813u)

Ideas only. No new lock and no new guard in this branch.

- The missing-`WF_ROOT` error says the page does not exist. A clearer sentence would name `WF_ROOT`. That is a message, not a lock.
- The crash lock already tells you to remove `.wf-lock` if nothing is running. The HOWTO should say the same sentence. No extra guard.
- The pass file says stop if the kit docs cannot be opened. The practice game folder does not contain them. The hashes match the Workshop checkout. Say that in the HOWTO. Do not refuse the session.
