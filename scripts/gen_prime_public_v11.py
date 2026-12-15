#!/usr/bin/env python3
"""Build Prime Core Design - Public.html and .md from private v1.1."""
import re
import html as htmlmod
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PRIVATE = ROOT / "docs/design/cores/prime/Prime Core Design.html"
OUT_HTML = ROOT / "docs/design/cores/prime/Prime Core Design - Public.html"
OUT_MD = ROOT / "docs/design/cores/prime/Prime Core Design - Public.md"
AXIOMS_PATH = ROOT / "docs/spec/Axioms.md"

CORE_TEMPLATE_SKELETON = r'''<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>NAME Design (skeleton)</title>
<style>
  body { font-family: system-ui, sans-serif; line-height: 1.55; max-width: 52rem; margin: 2rem auto; padding: 0 1rem; }
  pre { background: #111; color: #eee; padding: 1rem; overflow-x: auto; border-radius: 8px; }
  .eyebrow { font-size: 0.75rem; letter-spacing: 0.08em; text-transform: uppercase; color: #666; }
</style>
</head>
<body>
<main>
  <header>
    <p class="eyebrow">Core design · NAME · v1</p>
    <h1>NAME Design</h1>
    <p>Two or three sentences: what this design is, and what it is for.</p>
    <p class="eyebrow">Status: proposal until the Director seats it · From: (plain source)</p>
  </header>

  <section><!-- 1 · Short name -->
    <p class="eyebrow">1 · Short name</p>
    <h2>A heading that says the point</h2>
  <!-- Flow drawing (SVG): main path, optional guard step, side outcome. Figcaption explains colors. -->
    <p><em>Replace with your flow diagram.</em></p>
  </section>

  <section><!-- 2 · On screen -->
    <p class="eyebrow">2 · On screen</p>
    <h2>What the person or model sees</h2>
    <pre>workflow: a short command example
workflow: Done. What is true now.</pre>
  </section>

  <section><!-- 3 · Decided so far -->
    <p class="eyebrow">3 · Decided so far</p>
    <h2>Director answers</h2>
    <p>One card per settled item: short title, the Director's words in quotes, plain summary, date of authorization.</p>
  </section>

  <section><!-- 4 · Still to decide -->
    <p class="eyebrow">4 · Still to decide</p>
    <h2>Open questions</h2>
    <p>One card per question: context, proposed answer and why, or mark as needing the Director's opinion.</p>
  </section>

  <section><!-- Changes by version -->
    <p class="eyebrow">Changes by version</p>
    <p>v1 — first drawing. When a public hand-out is retired, add <code>retired-by: vN</code> in the header.</p>
  </section>
</main>
</body>
</html>'''

PUBLIC_PROPOSAL_MD = """
## Level order and levels command — PROPOSAL ONLY (not approved)

The Director has **not** approved automated level-picking code or an in-session `levels` / `climb` command. **Nothing in this section is law** until a design page the Director accepts.

**Already approved for daily use:** the intelligence table in section 0b (levels 0–4) and **cheapest first** (4 → 3 → 2 → 1 → 0).

**Proposed numbering:** 0 = Director (authority and responsibility for outcomes); 1 = large language model; 2 = refined procedure; 3 = small search companion; 4 = basic script.

**Proposed rules (summary):** the cheapest capable level does the work; each task names primary, second, and third levels for climbs; a stuck procedure tries level 2 before level 1; an empty search escalates to the LLM before the Director; Prime may match level-0 *capability* but has no permission to act as the Director.

**Still open:** boundary between script (4) and procedure (2); whether climbs are shown to the Director first; where a seated level spec will live when approved.

"""

COMPANION_SCREEN = """prime-guard: Moment = M2 · Before any brief
prime-guard: Checklist: design paths named; plan check; what Director will see; failures log read
prime-guard: Failures to avoid: off-design brief; launch during review
prime-guard: Core designs cited: (name each approved design in the brief)
prime-guard: OK to draft brief if all checks pass or mark as needing the Director's opinion."""

SETUP_MD = r"""
## First-day setup (step by step)

This project uses **two long-lived branches**:

| Branch (generic name) | Role |
| --- | --- |
| `public-integration` | What worker models pull and run against; promoted demos and integration. |
| `protected-records` | Where the Prime team updates designs, rules, lessons, and logs **before** anything is promoted public. |

**Work moves:** learn and design on `protected-records` → check and Director go → merge or copy only the agreed artifacts to `public-integration`. Never merge protected experiments into public without review.

### Step 0 — Initialize git

```bash
mkdir workshop-prime && cd workshop-prime
git init
git checkout -b protected-records
```

### Step 1 — Create the starting tree

```text
workshop-prime/
  governance/
    RULES
    FAILURES-LOG
    RULINGS
    DECISIONS-INDEX
  designs/
  cores/
    README
    core-template.html
  logs/
    catches.csv
```

### Step 2 — RULES (skeleton)

```markdown
# Standing rules (Prime)

Read the failures log before every brief. Cheapest intelligence first: 4 → 3 → 2 → 1 → 0.

## Level 0 (Director)
Holds authority and responsibility for outcomes; purpose, taste, grants, checkpoints; can change the goal.

## Commit safety
- Stage by explicit file path only (never stage all).
- Push only to the branch granted for the task.
- Never merge into default/main without Director go.
- Never force-push; fix forward.
- Never print or commit secrets; report location without value.
- Each commit names the real author and which model wrote it.
```

### Step 3 — FAILURES-LOG (skeleton)

```markdown
# Prime failures log

Read **entire log before every brief**. Add a row the **same turn** as any miss. Never delete rows.

## Tallies (example kinds — not scores)

| Kind | Meaning | Tally |
| --- | --- | --- |
| K1 | Prime did the work instead of handing off | 0 |
| K2 | Director used as a gear | 0 |
| K3 | Work started before plan/go | 0 |
| K4 | Hand-off gap (prompt/pack missing) | 0 |
| K5 | Brief ignored approved designs | 0 |

## Rows

| Id | Date | Kind | What happened | Why (plain) | Cost | Fix |
| --- | --- | --- | --- | --- | --- | --- |
| (append only) | | | | | | |
```

### Step 4 — RULINGS and DECISIONS-INDEX

```markdown
# Director rulings (compendium)

Each ruling: title, date, decision in the Director's words (verbatim block), why, axiom check.

---

# Decisions index

| Number | Title | Authorized by (plain) | Status |
| --- | --- | --- | --- |
| 001 | Example: branch split public vs protected | Director review 2026-12-15 | active |
```

Record each new ruling as a numbered decision row **and** an entry in the compendium. Cite **which conversation or review** authorized it (date + one-line summary)—not an id the reader cannot open.

### Step 5 — core-template.html (embed; do not fetch elsewhere)

Save the following as `cores/core-template.html`. It matches the Workshop core template **section structure** (scrubbed names).

**Private and public twins:** fork this into `cores/<name>/<Name> Design.html` (private working copy with full references) and `<Name> Design - Public.html` plus a Markdown twin (self-contained, use test at top). **Supplements** live beside the design as `cores/<name> - Supplement NN` (one lesson per entry: hole, where found, lesson, proposed template change).

```html
""" + CORE_TEMPLATE_SKELETON + r"""
```

### Step 6 — First commit on protected branch

```bash
git add governance/RULES governance/FAILURES-LOG governance/RULINGS governance/DECISIONS-INDEX cores/README cores/core-template.html
git commit -m "chore: governance skeleton and core template"
git branch public-integration
```

### Step 7 — First Prime day (order)

1. Read failures log (whole file).
2. Read this Prime core design (moment needed now).
3. State **use test** for any public hand-out you write.
4. Before a brief: name approved designs, what the Director will see, plan checkpoint.
5. Hand off a large chunk to workers; do not do project work yourself.
6. On return: independent check; one failures row if anything missed.
7. Director check-in: something visible (link + revision, demo command, or playable build).

### What the Director sees at check-ins

| When | Director sees |
| --- | --- |
| Plan gate | Short plan in their words: goal, steps, where they check in |
| Research gate | Research summary before any build brief |
| Hand-off | Brief + what they will see at the end |
| Return | Test output, hostile check result, failures/catch row if needed |
| Review | No new work ordered until go/hold/redo |
| Promotion | Diff scoped to granted branch only; merge waiting on go |

### Step 8 — Keeping designs current (supplements)

When a lesson finds a hole: add `designs/<name> - Supplement NN` beside the design. After enough lessons, bump version, publish new public scrubbed copy, retire the old public file with `retired-by` in its header.

"""

USE_TEST_MD = r"""
## Use test (read this first)

**Who:** A fresh model session with **only** this Markdown file (no repository, no other context).

**Must be able to:**
1. Initialize a git repo with branches `public-integration` and `protected-records`.
2. Create the starting governance files and folder layout from the skeletons below (including `cores/core-template.html` from step 5).
3. Follow commit and security practice (path-only stage, granted branch push, no secrets, no force push).
4. Execute the first-day Prime steps in order.
5. State what the Director sees at each check-in.

If you cannot do all five from this file alone, the public copy is not done.
"""


def scrub_text(t: str, public: bool = True, tight: bool = True) -> str:
    if not t:
        return t
    t = re.sub(r"Matthew's", "The Director's", t)
    t = re.sub(r"\bMatthew\b", "the Director", t)
    t = re.sub(r"\bHe is dyslexic[^.]*\.", "", t, flags=re.I)
    t = re.sub(r"\bhis children,\s*", "", t, flags=re.I)
    t = re.sub(r"\bt\d{3,4}[su]\b", "", t)
    t = re.sub(r"\bPR-\d+\b", "", t)
    t = re.sub(r"\bD\d{3}\b", "a numbered decision", t)
    t = re.sub(r"DIRECTOR-RULINGS", "the Director rulings compendium", t)
    t = re.sub(r"message id", "authorizing conversation (date and plain summary)", t, flags=re.I)
    t = re.sub(r"PRIME-FL-\d+", "failures-log read rule", t)
    t = re.sub(r"F-\d{3}", "", t)
    t = re.sub(r"\b[0-9a-f]{7,40}\b", "", t)
    t = re.sub(r"https?://github\.com/\S+", "a reachable link on the host", t)
    t = re.sub(r"docs/[^\s<>`]+", "", t)
    t = re.sub(r"design/[^\s<>`]+", "", t)
    t = re.sub(r"prima/[^\s<>`]+", "protected branch", t)
    t = re.sub(r"cursor/[^\s<>`]+", "a worker branch", t)
    t = re.sub(r"claude-build/[^\s<>`]+", "integration branch", t)
    t = re.sub(r"page\s+90\.\d+[^\s]*", "a future seated levels page (not approved)", t, flags=re.I)
    t = re.sub(r"int-levels[^\s]*", "level design notes", t, flags=re.I)
    t = re.sub(r"\bworkstation\b", "public branch", t, flags=re.I)
    t = re.sub(r"WHITE01", "the Director's machine", t)
    t = re.sub(r"D:\\[^\s<>`]+", "local clone", t)
    t = re.sub(r"wf/", "workflow ", t)
    t = re.sub(r"catch #\d+", "a prior catch entry", t, flags=re.I)
    t = re.sub(r"CATCH-LOG\s*#\d+", "the catch log", t, flags=re.I)
    t = re.sub(r"§\s*\d+", "", t)
    t = re.sub(r"§\d+", "", t)
    t = re.sub(r"OPINION-[^\s<]+", "Open question", t)
    t = re.sub(r"ASSUME-[^\s<:]+:", "Assumption:", t)
    t = re.sub(r"OPINION box", "mark as needing the Director's opinion", t, flags=re.I)
    t = t.replace("(, a numbered decision)", "(numbered decision)")
    t = re.sub(r"\(, , a numbered decision\)", "(numbered decision)", t)
    t = re.sub(r"\(, switched from claude\)", "", t)
    if t.strip().startswith("Default branch") or ("public branch" in t and "replaces" in t and "wf" in t):
        return (
            "Use protected-records for designs and lessons; public-integration for what workers run. "
            "Keep a small named branch set; do not merge experiments into public without Director go."
        )
    if public:
        t = re.sub(r"\bPrima\b", "Prime", t)
    if tight:
        t = re.sub(r"\s+", " ", t).strip()
    else:
        t = re.sub(r"[ \t]+", " ", t)
    return t


def fix_rendering(text: str) -> str:
    text = re.sub(r"andlevels", "and levels", text, flags=re.I)
    text = re.sub(r"andlevels", "and levels", text, flags=re.I)
    text = text.replace("(, a numbered decision)", "(numbered decision)")
    text = re.sub(r"\(\s*\)", "", text)
    text = re.sub(r"\s+·\s*", " · ", text)
    text = re.sub(r"@\s*·", "", text)
    text = re.sub(r"\s+@", " ", text)
    text = re.sub(r"–\s+as law", " as law", text)
    text = re.sub(r"Do not treat\s+as law", "Do not treat these rows as law", text)
    text = re.sub(r"the protected records\s+on\s+", "", text)
    text = re.sub(r"\( Q7", "(Director question 7", text)
    text = re.sub(r"\(\s+Q3\)", "(two views)", text)
    text = re.sub(r"outcomes\s+;", "outcomes;", text)
    text = re.sub(r"outcomes —use", "outcomes — use", text)
    text = re.sub(r"\(, \)", "", text)
    text = re.sub(r"rulings \(, \)", "rulings", text)
    text = re.sub(r"and rulings \(, \)", "and rulings", text)
    text = re.sub(r"checkpoints, and rulings \(, \)", "checkpoints, and rulings", text)
    text = re.sub(r"goal\s+\.", "goal.", text)
    text = re.sub(r"recursive\s+\.", "recursive.", text)
    text = re.sub(r"prime-guard:([^\\n])", r"prime-guard: \1", text)
    text = re.sub(r"\.md\b", "", text)
    text = re.sub(r"design/", "", text)
    text = text.replace('class_="', 'class="')
    text = re.sub(r"\bt0001\b", "invented step label", text)
    text = re.sub(r"\bC-\d+\b", "", text)
    text = re.sub(r"inventory QUESTIONS", "open inventory questions", text, flags=re.I)
    text = re.sub(r"See - Supplement 01 on this branch[^\n.]*[.\n]", "", text)
    text = re.sub(r"· –, \)", "· Director rulings)", text)
    text = re.sub(r"· –, \)", "", text)
    text = re.sub(r"Director numbering · [^)]*\)", "Director numbering)", text)
    return text


def format_axioms_md() -> str:
    raw = AXIOMS_PATH.read_text(encoding="utf-8")
    raw = re.sub(r"^# Axioms\n\n", "", raw)
    raw = re.sub(r"Load this file for context; open `[^`]+`.*\n\n", "", raw)
    intro_lines = []
    body = raw
    if "## The nine" in raw:
        intro, body = raw.split("## The nine", 1)
        intro_lines.append(scrub_text(intro.strip(), tight=False))
        intro_lines.append("")
        intro_lines.append("## The nine")
        intro_lines.append("")
    axiom_paras = []
    for line in body.splitlines():
        line = line.strip()
        if not line:
            continue
        if re.match(r"^\d+\.\s+\*\*", line):
            axiom_paras.append(scrub_text(line, tight=False))
        elif not line.startswith("#"):
            if axiom_paras:
                axiom_paras[-1] = axiom_paras[-1] + " " + scrub_text(line, tight=True)
            else:
                intro_lines.append(scrub_text(line, tight=False))
    intro_lines.extend(axiom_paras)
    return fix_rendering("\n\n".join(intro_lines))


def scrub_html(raw: str) -> str:
    from bs4 import BeautifulSoup, NavigableString
    from copy import copy

    proposal_table_html = ""
    m = re.search(
        r'(<section id="proposal-levels">.*?<div class="tablewrap narrow">.*?</table>\s*</div>)',
        raw,
        flags=re.S,
    )
    if m:
        proposal_table_html = m.group(1)

    raw = re.sub(r"<link rel=\"preconnect\"[^>]*>\n", "", raw)
    raw = re.sub(r"<link rel=\"stylesheet\" href=\"https://fonts[^>]*>\n", "", raw)
    raw = re.sub(r"<meta name=\"claude:search\"[^>]*>\n", "", raw)
    soup = BeautifulSoup(raw, "html.parser")
    if soup.title:
        soup.title.string = "Prime Core Design (public)"
    for div in soup.find_all("div", class_="eyebrow"):
        if div.get_text(strip=True).startswith("Amalgamour Workshop · Prime core"):
            div.string = "Prime core · public v1.1"
    fix = soup.find("div", class_="fixnote")
    if fix:
        fix.clear()
        sp = soup.new_tag("span")
        sp.string = "Public hand-out"
        fix.append(sp)
        fix.append(
            " Prime is admin, not the builder. Hands big chunks to workers, checks conflicts, "
            "keeps the Director off the gear path. Rules hang on moments. Use test: a fresh session "
            "with only this file can set up git and run first-day Prime steps below."
        )
    for sec in list(soup.find_all("section")):
        ey = sec.find("div", class_="eyebrow")
        if ey and ey.get_text(strip=True).startswith("7 · Pointers"):
            sec.decompose()
    prop = soup.find("section", id="proposal-levels")
    if prop:
        ey = prop.find("div", class_="eyebrow")
        if ey:
            ey.string = "8 · PROPOSAL ONLY — NOT APPROVED"
        h2 = prop.find("h2")
        if h2:
            h2.clear()
            h2.append("Level order and levels command")
        for p in prop.find_all("p", class_="para"):
            p.decompose()
        for note in prop.find_all("p", class_="note"):
            note.decompose()
        tw = prop.find("div", class_="tablewrap")
        insert_before = tw if tw else None
        for para in PUBLIC_PROPOSAL_MD.strip().split("\n\n"):
            if para.startswith("##"):
                continue
            plain = re.sub(r"\*\*([^*]+)\*\*", r"\1", para)
            plain = plain.replace("`", "")
            p = soup.new_tag("p", attrs={"class": "para"})
            p.string = plain
            if insert_before:
                insert_before.insert_before(p)
            else:
                prop.append(p)
        if not prop.find("div", class_="tablewrap") and proposal_table_html:
            frag = BeautifulSoup(proposal_table_html, "html.parser")
            ftw = frag.find("div", class_="tablewrap")
            if ftw:
                prop.append(copy(ftw))
    for sup in soup.find_all("p", class_="para"):
        tx = sup.get_text()
        if "core-template - Supplement" in tx or "F-00" in tx:
            sup.string = (
                "Template lessons are recorded in supplements beside each design "
                "(hole, where found, lesson, proposed change)."
            )
    for node in soup.find_all(string=True):
        if isinstance(node, NavigableString):
            parent = node.parent.name if node.parent else ""
            if parent in ("script", "style"):
                continue
            new = scrub_text(str(node), tight=False)
            if new != str(node):
                node.replace_with(new)
    for th in soup.find_all("th"):
        if th.get_text(strip=True) == "Id":
            th.decompose()
    for td in soup.find_all("td", class_="mv"):
        if re.fullmatch(r"PR-\d+", td.get_text(strip=True) or ""):
            td.decompose()
    for td in soup.find_all("td", class_="dim"):
        td.clear()
        td.append("—")
    for pre in soup.find_all("pre", class_="screen"):
        if "prime-guard" in pre.get_text():
            pre.clear()
            pre.append(COMPANION_SCREEN)
    out = fix_rendering(str(soup))
    out = out.replace("Matthew", "the Director")
    return out


def setup_html_block() -> str:
    esc = htmlmod.escape
    body = [
        '<section id="use-test"><div class="eyebrow">Use test</div>',
        "<h2>Can you run Prime with only this file?</h2>",
        '<p class="para">A <b>fresh model session</b> with only this page must complete all five steps in the use-test list in the setup section below (including embedding <code>core-template.html</code>).</p></section>',
        '<section id="setup"><div class="eyebrow">Setup · day zero</div><h2>Start a new Prime project</h2>',
    ]
    md_parts = SETUP_MD.strip().split("\n")
    in_fence = False
    fence = []
    lang = ""
    for line in md_parts:
        if line.startswith("```"):
            if in_fence:
                body.append(f'<pre class="screen">{esc(chr(10).join(fence))}</pre>')
                fence, in_fence = [], False
            else:
                in_fence = True
                lang = line.strip("`")
            continue
        if in_fence:
            fence.append(line)
            continue
        if line.startswith("### "):
            body.append(f"<h3>{esc(line[4:])}</h3>")
        elif line.startswith("## "):
            body.append(f"<h3>{esc(line[3:])}</h3>")
        elif line.startswith("|") and "---" not in line:
            body.append(f"<p class=\"tableline\">{esc(line)}</p>")
        elif line.strip():
            body.append(f"<p>{esc(line)}</p>")
    body.append("</section>")
    return "\n".join(body)


def html_table_to_md(table_html: str) -> str:
    from bs4 import BeautifulSoup

    soup = BeautifulSoup(table_html, "html.parser")
    rows = []
    for tr in soup.find_all("tr"):
        cells = [scrub_text(c.get_text(" ", strip=True)) for c in tr.find_all(["th", "td"])]
        if cells and re.fullmatch(r"PR-\d+", cells[0] or ""):
            cells = cells[1:]
        if cells and cells[0] == "Id":
            cells = cells[1:]
        if cells:
            rows.append(cells)
    if not rows:
        return ""
    header = rows[0]
    lines = ["| " + " | ".join(header) + " |", "| " + " | ".join("---" for _ in header) + " |"]
    for r in rows[1:]:
        while len(r) < len(header):
            r.append("")
        lines.append("| " + " | ".join(r[: len(header)]) + " |")
    return "\n".join(lines) + "\n\n"


def section_skip(eyebrow_text: str, h2_text: str) -> bool:
    e = eyebrow_text or ""
    h = h2_text or ""
    if e.startswith("7 · Pointers"):
        return True
    if h.strip() == "Source files":
        return True
    return False


def build_md(private_html: str) -> str:
    from bs4 import BeautifulSoup

    soup = BeautifulSoup(private_html, "html.parser")
    parts = ["# Prime Core Design (public)\n", "**Version:** public v1.1 · 2026-12-15\n"]
    parts.append(USE_TEST_MD.strip() + "\n")
    parts.append(SETUP_MD.strip() + "\n")
    main = soup.find("main")
    for sec in main.find_all("section"):
        sid = sec.get("id", "")
        eyebrow = sec.find(class_="eyebrow")
        h2 = sec.find("h2")
        h3 = sec.find("h3")
        ey_txt = eyebrow.get_text(strip=True) if eyebrow else ""
        h2_txt = h2.get_text(" ", strip=True) if h2 else ""
        if section_skip(ey_txt, h2_txt):
            continue
        if sid == "proposal-levels":
            parts.append(PUBLIC_PROPOSAL_MD.strip() + "\n")
            tw = sec.find("div", class_="tablewrap")
            if tw and tw.find("table"):
                parts.append(html_table_to_md(str(tw.find("table"))))
            continue
        if h2:
            title = scrub_text(h2.get_text(" ", strip=True))
            title = title.replace("levels command", "levels command")  # ensure space
            if "levels" in title and "command" in title and "and" not in title:
                title = "Level order and levels command"
            parts.append(f"\n## {title}\n")
            if eyebrow:
                parts.append(f"*{fix_rendering(scrub_text(ey_txt))}*\n")
        elif h3 and eyebrow:
            parts.append(f"\n### {scrub_text(h3.get_text(strip=True))}\n")
            parts.append(f"*{fix_rendering(scrub_text(ey_txt))}*\n")
        for p in sec.find_all("p", class_="para"):
            parts.append(fix_rendering(scrub_text(p.get_text(" ", strip=True))) + "\n")
        for p in sec.find_all("p", class_="note"):
            parts.append(fix_rendering(scrub_text(p.get_text(" ", strip=True))) + "\n")
        for pre in sec.find_all("pre", class_="screen"):
            txt = COMPANION_SCREEN if "prime-guard" in pre.get_text() else scrub_text(pre.get_text(), tight=False)
            parts.append("```\n" + fix_rendering(txt.strip()) + "\n```\n\n")
        for fig in sec.find_all("figure"):
            if fig.find("svg"):
                parts.append("```mermaid\nflowchart LR\n  wake[Wake] --> brief[Brief] --> hand[Hand off] --> ret[Return] --> rev[Review?] --> corr[Correction]\n```\n\n")
        for tw in sec.find_all("div", class_="tablewrap"):
            table = tw.find("table")
            if table:
                parts.append(html_table_to_md(str(table)))
        for card in sec.find_all("div", class_="q"):
            h4 = card.find("h4")
            parts.append(f"- **{scrub_text(h4.get_text(strip=True) if h4 else 'Item')}:** ")
            parts.append(fix_rendering(scrub_text(card.get_text(" ", strip=True))) + "\n")
        for li in sec.find_all("ul", class_="plain"):
            for item in li.find_all("li"):
                parts.append("- " + fix_rendering(scrub_text(item.get_text(" ", strip=True))) + "\n")
    parts.append("\n## Nine axioms (full text)\n\n" + format_axioms_md() + "\n")
    return fix_rendering("\n".join(parts))


def main():
    private = PRIVATE.read_text(encoding="utf-8")
    pub = scrub_html(private)
    pub = pub.replace("</header>", "</header>\n" + setup_html_block(), 1)
    OUT_HTML.write_text(pub, encoding="utf-8")
    OUT_MD.write_text(fix_rendering(build_md(private)), encoding="utf-8")
    print("tables private", private.count("<table"))
    print("tables public", pub.count("<table"))
    print("svg private", private.count("<svg"))
    print("svg public", pub.count("<svg"))
    print("pre private", private.count("<pre"))
    print("pre public", pub.count("<pre"))


if __name__ == "__main__":
    main()