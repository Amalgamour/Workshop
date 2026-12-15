# How we design core pieces

**Catalog:** See [`INDEX.md`](INDEX.md) for every core design folder, current version, archive, and OPEN items.

This folder holds finished core designs, the ones Matthew has approved.
Follow this README every time you make or change one, so they all look and work the same.

Examples to copy: `Pack Design.html` and `wf Core Design.html`. Both are approved.
To start a new page, copy `core-template.html`.

---

## 1. The rules that come first

- **Design only.** No code (t724u). Workshop code is written by the builders, not by the designer.
- **Never change a decision that's already made.** If your design conflicts with one, show the conflict and let Matthew decide.
- **Plain words.** Matthew is dyslexic, so:
  - use short lines and one idea per line
  - use simple words
  - no walls of text
- **Diagrams first.** If something can be drawn, draw it. Words only label and explain the drawing.
- **Always dark.** Matthew doesn't like black text on white. Every page uses the dark look in `core-template.html`, whatever the viewer's theme.

---

## 2. Where files go

| Stage | Where | Rule |
|---|---|---|
| Draft | `D:\Git\Workshop\Documentation\` | local only. Don't publish it as a link, and don't push it to git |
| Approved | `D:\Git\claude\cores\` (this folder) | copy it here when Matthew says it's right ("Yes, it aligns") |
| Shared | git | only when Matthew says to push |

File names: `<Name> Design.html` or `<Name> Core Design.html`.
One page per design. Keep the same file name across versions.

---

## 3. How a design gets made

1. **Read first:**
   - the existing core pages in this folder
   - the rulings (`DIRECTOR-RULINGS.md`, `DECISIONS-INDEX.md`)
   - anything Matthew attaches
2. **Explain it back.** Before you redesign something, say in short lines what you understood, and wait for "Yes that is correct".
3. **Draw a first version.**
4. **Ask questions in batches of 5 or fewer.** If Matthew asks for "one at a time", ask one at a time.
   Each question gets:
   - the question, in one line
   - a proposed answer
   - why, in one or two lines
5. **Record each answer as a decision** (section 6), then publish the next version.
6. **Get approval.** When Matthew says it aligns, copy the page here and mark it approved.

---

## 4. What every page has, in this order

1. **Header**
   - eyebrow: `Amalgamour Workshop · <name> design · vN`
   - title (h1)
   - a lead: two or three short sentences saying what this is
   - title block: the source, `vN · date`, and the status line
2. **Numbered sections.** Each one has:
   - an eyebrow: `N · short name`
   - a heading (h2) that says the point
   - the diagram first, then a short caption
3. **A screen example** for anything a person or model types into. It's a dark terminal block, with wf's words in teal and the typed answers after `>`.
4. **Decided:** green cards. Each one quotes Matthew's words.
5. **Open questions:** cards. The next question gets the purple border.
6. **Changes by version:** one card per version.

**Status line:**
- `Status: proposal, not seated` until approved.
- Then: `Approved by Matthew, <date>: "<his words>"`

---

## 5. How to draw

### Colours: each one always means the same thing

| Colour | Token | Means |
|---|---|---|
| Purple | `--guard` | the Prime · a point where wf waits for a decision |
| Blue | `--issue` | the worker · the worker's session · build steps |
| Teal | `--tmpl` | templates · face 01 · what the Prime or packer gives |
| Green | `--ident` | notes · done · decided |
| Orange | `--submit` | prove steps |
| Yellow, dashed | `--fix` | the "no" turns · go back |
| Grey | `--read`, `--line` | wf, the compute, doing it · read-only links |
| Red | `--write` | writing to the record · stores |

**Kinds of step:**
- build is blue
- prove is orange
- judge is purple
- note is green

### Shapes

- **Box:** one step or one thing. It has a title and a sub-line of five words or fewer.
- **Dashed box:** something that comes later, or happens outside this flow.
- **Dashed frame with an uppercase label:** a group or a loop, such as "FOR EACH JOB".
- **Chip (filled, no border):** a side note to the right of the flow, such as "wf does this for you".
- **Arrows:**
  - every arrow points one way
  - if its meaning isn't obvious, it gets a short label
  - loops go back up on the right side
  - "no" turns go back on the left side

### Drawing rules

- Use an SVG `viewBox` 1180 wide, inside `<div class="scroll">`. On narrow screens it scrolls; the page never does.
- Main flows run top to bottom, down the middle column (x 360 to 820).
- Side notes go on the right (x 870 to 1150). Short reasons go on the left, right-aligned at x 340.
- No text smaller than 12.5px. Titles are 16px.
- No line may cross a box or a label. Leave clear space around every word.
- Every `<svg>` gets `role="img"` and an `aria-label` that says the whole flow in words.
- Use the CSS classes from the template. Don't hand-pick colours.

---

## 6. Recording decisions

- **Number them,** with a prefix for each design:
  - `CD-Dn` for the Workshop Core Design
  - `C`, `P` and `W` numbers for the wf and pack pieces
  - never a bare `Dn`, because `DECISIONS-INDEX.md` already uses D1 and up
- **Quote Matthew's words,** then say plainly what was decided.
- **Give the source:** a message id and the time if you have them, or "unconfirmed" if you don't.
- **A newer ruling wins.** The older card stays, with a note saying which ruling changed it. Nothing is deleted (axiom 6).
- **Cite rulings exactly,** for example `R28`, `DECISIONS-INDEX D24` or `seqAddr §5.7`.

---

## 7. Before you hand a page over

- [ ] The page is dark, starts with `<!DOCTYPE html>`, and has a `<title>`.
- [ ] Every section has a diagram or cards, not paragraphs.
- [ ] Every box's text fits inside its box. No arrow crosses a box or a label.
- [ ] Colours follow the table in section 5.
- [ ] Every decision quotes Matthew and gives its source.
- [ ] Open questions are numbered and each has a proposed answer.
- [ ] The status line is right.
- [ ] It's saved in the right folder (section 2), and not published or pushed.
- [ ] It's shown to Matthew as a rendered file, with a short message of short lines.
