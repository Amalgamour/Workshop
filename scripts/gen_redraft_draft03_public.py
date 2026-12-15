#!/usr/bin/env python3
"""Build Draft 03 public HTML + MD from private Draft 03 HTML (hand-first + appendix)."""
import sys
from copy import copy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import gen_redraft_public as gen  # noqa: E402

gen.PRIVATE = ROOT / "docs/design/cores/redraft/Redraft Core Design - Draft 03.html"
gen.OUT_HTML = ROOT / "docs/design/cores/redraft/Redraft Core Design - Draft 03 - Public.html"
gen.OUT_MD = ROOT / "docs/design/cores/redraft/Redraft Core Design - Draft 03 - Public.md"

gen.USE_TEST_MD = """
## Use test (read this first)

**Who:** A fresh model session with **only** this file (no repository, no other context).

**Must be able to:**
1. State the **project-wide scope rule** and that **hand redraft (§1b)** is normative (helper program optional).
2. List **hand-mode** steps on a **two-page sample**: copy forward, notes after whole units (including list blocks), integrate and strike, reread, working + clean files, **RS05 final read** on clean only (including stale cross-ref search).
3. Write a valid **inline note block** (id, kind, state, optional `apply:`, reviewer words; kinds include collision, replace).
4. Describe **writer return**: RS05 pass/fail per row, stale-xref list, scripts disclosed (RS14–RS15).
5. Explain **LOST / OPEN / ORPHAN_STRIKE / UNASKED** and **spine stability (R4)**; name race stop-rule outcomes at a high level.

If you cannot do all five, the public copy is not done.
"""

gen.PUBLIC_POINTERS = [
    "Core template (section structure and styles)",
    "Workstation core design (guided TUI, shared transcript)",
    "Prime core design (brief hand-off, checker gates)",
    "Nine axioms (standing law text)",
    "Redraft hand card (one-page execution)",
]

gen.USE_TEST_HTML = """<section id="use-test">
  <div class="eyebrow">Use test</div>
  <h2>Standalone hand-out · Draft 03</h2>
  <p class="para">A <b>fresh model session</b> with only this page, the Markdown twin, and the <b>Hand Card</b> must pass all five checks—including <b>hand mode on a two-page draft</b> with RS05 on the clean copy; the appendix helper is optional.</p>
</section>"""


def hand_first_html(pub: str) -> str:
    from bs4 import BeautifulSoup

    soup = BeautifulSoup(pub, "html.parser")
    main = soup.find("main", class_="sheet")
    if not main:
        return pub

    for div in main.find_all("div", class_="eyebrow"):
        if "private Draft 03" in div.get_text():
            div.string = "Redraft core · public Draft 03 · 2026-12-15"
    for span in main.find_all("span"):
        st = span.get_text()
        if "Private Draft 03" in st:
            span.string = "Public Draft 03 · seated after race 2 stop rule"
        if "race2 stop rule @" in st or "Checked:" in st:
            span.string = "Checked: core-template · Workstation · Prime · Axioms · Redraft hand card"
    for span in main.find_all("span", class_="status"):
        span.string = "Status: seated design — hand redraft normative"

    lead = main.find(class_="lead")
    if lead:
        lead.clear()
        lead.append(
            BeautifulSoup(
                "<b>Redraft</b> is the core design for <b>writing by updating</b>: an "
                "<b>instruction for how a model behaves</b> so draft&nbsp;N+1 is always a "
                "<b>copy</b> of draft&nbsp;N plus <b>inline review notes</b>—never a rewrite from memory. "
                "The normative path is <b>hand redraft (§1b)</b>. Level 0 (the Director) holds authority "
                "and responsibility for outcomes on go/hold.",
                "html.parser",
            )
        )

    hand = main.find("section", id="hand")
    if hand:
        h2 = hand.find("h2")
        if h2:
            h2.string = "Hand redraft (main process)"
        para = hand.find("p", class_="para")
        if para:
            para.clear()
            para.append(
                BeautifulSoup(
                    "This is the <b>main process</b>. Follow the table below on every update. "
                    "The optional appendix describes a shelved helper program; you do not need it to comply.",
                    "html.parser",
                )
            )

    screen = main.find("section", id="screen")
    commands = main.find("section", id="commands")
    check = main.find("section", id="check")
    appendix_chunks = []
    for sec in (screen, commands):
        if sec:
            appendix_chunks.extend(list(sec.children))
            sec.decompose()

    if check:
        for pre in check.find_all("pre", class_="screen"):
            appendix_chunks.append(copy(pre))
            pre.decompose()

    if appendix_chunks:
        app = soup.new_tag("section", id="appendix")
        eb = soup.new_tag("div", **{"class": "eyebrow"})
        eb.string = "Appendix · Optional helper program (shelved)"
        app.append(eb)
        h2 = soup.new_tag("h2")
        h2.string = "Optional: a helper program"
        app.append(h2)
        intro = soup.new_tag("p", **{"class": "para"})
        intro.append(
            BeautifulSoup(
                "Redraft is model behavior first. A compiled helper was explored and shelved; "
                "it is optional and not needed to follow §1b. Scripts may only <b>strip markers</b> "
                "or <b>run checklist probes</b> on the clean file when the brief allows—integrations stay by hand.",
                "html.parser",
            )
        )
        app.append(intro)
        for ch in appendix_chunks:
            app.append(ch)
        opinions = main.find("section", id="opinions")
        if opinions:
            opinions.insert_before(app)
        else:
            main.append(app)

    # Drop private pointer / version sections from public HTML
    for sec in list(main.find_all("section")):
        ey = sec.find("div", class_="eyebrow")
        if not ey:
            continue
        t = ey.get_text(strip=True)
        if t.startswith("9 · Pointers") or t.startswith("Changes by version"):
            sec.decompose()

    pointers = soup.new_tag("section")
    pe = soup.new_tag("div", **{"class": "eyebrow"})
    pe.string = "Sources (scrubbed)"
    pointers.append(pe)
    h2 = soup.new_tag("h2")
    h2.string = "Further reading"
    pointers.append(h2)
    ul = soup.new_tag("ul", **{"class": "plain"})
    for item in gen.PUBLIC_POINTERS:
        li = soup.new_tag("li")
        li.string = item
        ul.append(li)
    pointers.append(ul)
    main.append(pointers)

    return soup.decode()


def drop_md_sections(md: str, drop_titles: set[str]) -> str:
    lines = md.splitlines()
    out = []
    skip = False
    for line in lines:
        if line.startswith("## "):
            title = line[3:].strip()
            skip = title in drop_titles
        if skip:
            continue
        out.append(line)
    return "\n".join(out)


def polish_public_md(md: str) -> str:
    md = drop_md_sections(
        md,
        {
            "Same commands on Windows and Linux",
            "Exact CLI and sample output",
            "Pointers",
            "Sources",
        },
    )
    import re

    md = re.sub(
        r"(?s)## Redraft Core Design\n\n\n.*?\n\n\*Checked:",
        "## Redraft Core Design\n\n\n"
        + "Redraft is the core design for **writing by updating**: an **instruction for how a model behaves** "
        "so draft N+1 is always a **copy** of draft N plus **inline review notes**—never a rewrite from memory. "
        "The normative path is **hand redraft (§1b)**.\n\n\n*Checked:",
        md,
        count=1,
    )
    md = md.replace(
        "*Checked: core-template · race2 stop rule · Workstation · Prime · Axioms · Clay Draft 02 · Redraft Hand Card*",
        "*Checked: core-template · Workstation · Prime · Axioms · Redraft hand card*",
    )
    md = md.replace(
        "*Status: seated design — hand redraft · race 2 complete*",
        "*Status: seated design — hand redraft normative*",
    )
    # Remove large check sample pre block (appendix-only in HTML)
    parts = md.split("## Passage audit (not mere word diff)")
    if len(parts) == 2:
        head, tail = parts
        if "```" in tail:
            before, _, after = tail.partition("SUMMARY: lost=")
            if _:
                tail = before.rsplit("```", 1)[0] + after.split("```", 1)[-1] if "```" in after else before
            else:
                idx = tail.find("```\nredraft-check:")
                if idx != -1:
                    end = tail.find("```", idx + 4)
                    if end != -1:
                        tail = tail[:idx] + tail[end + 3 :]
        md = head + "## Passage audit (not mere word diff)" + tail
    if "## Optional: a helper program" not in md:
        md += (
            "\n\n## Optional: a helper program\n\n"
            "Redraft is model behavior first. A shelved helper is optional. "
            "When a brief allows, scripts may strip markers or run checklist probes on the **clean** file only.\n"
        )
    return md


def main():
    priv = gen.PRIVATE.read_text(encoding="utf-8")
    pub = gen.scrub_html(priv)
    pub = hand_first_html(pub)
    pub = pub.replace("</header>", f"</header>\n{gen.USE_TEST_HTML}", 1)
    gen.OUT_HTML.write_text(pub, encoding="utf-8")
    md = gen.build_md(priv)
    md = md.replace("**Version:** public v1 · 2026-12-15", "**Version:** public Draft 03 · 2026-12-15")
    md = polish_public_md(md)
    gen.OUT_MD.write_text(md, encoding="utf-8")

    pc = gen.count_layouts(priv)
    pu = gen.count_layouts(pub)
    md_counts = gen.count_md_layouts(gen.OUT_MD.read_text(encoding="utf-8"))
    print("private HTML", pc)
    print("public HTML", pu)
    print("public MD", md_counts)
    # Public has fewer sections (appendix merge) but tables/svg/pre should match private minus moved
    if pu["table"] < pc["table"] - 2:
        raise SystemExit(f"table count dropped too much: {pu} vs {pc}")


if __name__ == "__main__":
    main()