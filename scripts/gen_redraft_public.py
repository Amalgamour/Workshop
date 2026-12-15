#!/usr/bin/env python3
"""Build Redraft Core Design public HTML + MD from private (layouts preserved)."""
import re
import html as htmlmod
from copy import copy
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PRIVATE = ROOT / "docs/design/cores/redraft/Redraft Core Design.html"
OUT_HTML = ROOT / "docs/design/cores/redraft/Redraft Core Design - Public.html"
OUT_MD = ROOT / "docs/design/cores/redraft/Redraft Core Design - Public.md"

USE_TEST_MD = """
## Use test (read this first)

**Who:** A fresh model session with **only** this file (no repository, no other context).

**Must be able to:**
1. State the **project-wide scope rule** (every rewrite/update uses redraft; no new version from memory).
2. List the **redraft cycle** steps in order and what is forbidden at each step.
3. Write a valid **inline note block** (id, kind, state, reviewer words, passage).
4. Run the **seven commands** with correct flags and read sample output (`start`, `note`, `list`, `strike`, `reread`, `check`, `status`).
5. Read a **check report** and explain each finding code (LOST, OPEN, ORPHAN_STRIKE, UNASKED).

If you cannot do all five, the public copy is not done.
"""

PUBLIC_POINTERS = [
    "Core template (section structure and styles)",
    "Core template supplement (universal redraft scope lesson)",
    "Core template supplement (public twin and use-test lessons)",
    "Workstation core design (guided TUI, shared transcript)",
    "Prime core design (brief hand-off, checker gates)",
    "Nine axioms (standing law text)",
]

USE_TEST_HTML = """<section id="use-test">
  <div class="eyebrow">Use test</div>
  <h2>Standalone hand-out</h2>
  <p class="para">A <b>fresh model session</b> with only this page (or the Markdown twin) must pass all five checks in the use-test list at the top of the Markdown twin: scope rule, cycle steps, note block, seven commands, check report codes.</p>
</section>"""


def scrub_text(t: str, *, tight: bool = True, public: bool = True) -> str:
    if not t:
        return t
    t = re.sub(r"Matthew's", "The Director's", t)
    t = re.sub(r"\bMatthew\b", "the Director", t)
    t = re.sub(r"\bt\d{3,4}[su]\b", "", t)
    t = re.sub(r"\bPR-\d+\b", "", t)
    t = re.sub(r"\b[0-9a-f]{7,40}\b", "", t)
    t = re.sub(r"https?://github\.com/\S+", "a reachable link on the host", t)
    t = re.sub(r"docs/[^\s<>`\"]+", "", t)
    t = re.sub(r"design/[^\s<>`\"]+", "", t)
    t = re.sub(r"prima/[^\s<>`\"]+", "protected branch", t)
    t = re.sub(r"cursor/[^\s<>`\"]+", "a worker branch", t)
    t = re.sub(r"claude-build/[^\s<>`\"]+", "integration branch", t)
    if public:
        t = re.sub(r"\bPrima\b", "Prime", t)
    if tight:
        t = re.sub(r"\s+", " ", t).strip()
    else:
        t = re.sub(r"[ \t]+", " ", t)
    return t


def fix_public_literals(t: str) -> str:
    """Scrub words inside layouts; strip repo-ish tails from public hand-out only."""
    t = re.sub(r"draft-(\d+)\.md\b", r"draft-\1", t)
    t = re.sub(r"\.md\b", "", t)
    t = re.sub(r"\s+@\s*·", " ·", t)
    t = re.sub(r"\s+@\s+", " ", t)
    t = re.sub(r"@\s*\(~", "(~", t)
    t = re.sub(r"Source:\s*@+", "Source: Clay Draft 02 (benchmark prose)", t)
    t = re.sub(r"Checked:\s*core-template @ ·", "Checked: core-template ·", t)
    t = re.sub(r"\(\s*@\s*—", "(", t)
    t = re.sub(r"v2\.3 @ —", "v2.3 —", t)
    t = re.sub(r"  +", " ", t)
    t = re.sub(r" \n", "\n", t)
    return t


def fix_rendering(text: str) -> str:
    return fix_public_literals(text)


def scrub_pre_screen(text: str) -> str:
    return fix_rendering(scrub_text(text, tight=False))


def html_table_to_md(table_html: str) -> str:
    from bs4 import BeautifulSoup

    rows = []
    for tr in BeautifulSoup(table_html, "html.parser").find_all("tr"):
        cells = [scrub_text(c.get_text(" ", strip=True)) for c in tr.find_all(["th", "td"])]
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
    return fix_rendering("\n".join(lines) + "\n\n")


def section_skip_md(eyebrow: str) -> bool:
    return False


def emit_section_body_md(sec, parts: list) -> None:
    """Walk section children in document order (skip eyebrow/h2 handled by caller)."""
    from bs4 import BeautifulSoup, Tag

    skip = set()
    if sec.find(class_="eyebrow"):
        skip.add(sec.find(class_="eyebrow"))
    h2 = sec.find("h2")
    if h2:
        skip.add(h2)

    def walk(node):
        if not isinstance(node, Tag):
            return
        if node in skip or (node.name == "h2" and node in skip):
            return
        if node.name == "p" and ("para" in (node.get("class") or []) or "note" in (node.get("class") or []) or "lead" in (node.get("class") or [])):
            parts.append(fix_rendering(scrub_text(node.get_text(" ", strip=True))) + "\n\n")
            return
        if node.name == "div" and node.get("class") == ["fixnote"]:
            parts.append("**Director goal (verbatim):** " + fix_rendering(scrub_text(node.get_text(" ", strip=True))) + "\n\n")
            return
        if node.name == "div" and "tablewrap" in (node.get("class") or []):
            table = node.find("table")
            if table:
                parts.append(html_table_to_md(str(table)))
            return
        if node.name == "pre" and "screen" in (node.get("class") or []):
            parts.append("```\n" + scrub_pre_screen(node.get_text()).rstrip() + "\n```\n\n")
            return
        if node.name == "figure":
            for figc in node.find_all("figcaption"):
                parts.append(fix_rendering(scrub_text(figc.get_text(" ", strip=True))) + "\n\n")
            if node.find("svg"):
                parts.append(
                    "```mermaid\nflowchart LR\n"
                    "  N[Draft N] --> R[Review] --> S[start N+1] --> Nte[Notes] --> I[Integrate] --> Re[Reread] --> C[check]\n"
                    "```\n\n"
                )
            return
        if node.name == "ul" and "plain" in (node.get("class") or []):
            for li in node.find_all("li", recursive=False):
                parts.append("- " + fix_rendering(scrub_text(li.get_text(" ", strip=True))) + "\n")
            parts.append("\n")
            return
        if node.name == "div" and "qs" in (node.get("class") or []):
            for card in node.find_all("div", class_="q", recursive=False):
                h4 = card.find("h4")
                qn = card.find(class_="qn")
                title = scrub_text(h4.get_text(strip=True) if h4 else "Item")
                label = scrub_text(qn.get_text(strip=True) if qn else "")
                body = fix_rendering(scrub_text(card.get_text(" ", strip=True)))
                parts.append(f"- **{label} {title}:** {body}\n\n")
            return
        if node.name in ("div", "header") and node is not sec:
            for child in node.children:
                walk(child)
            return
        if node.parent == sec:
            for child in node.children:
                walk(child)

    for child in sec.children:
        walk(child)


def build_md(private_html: str) -> str:
    from bs4 import BeautifulSoup

    soup = BeautifulSoup(private_html, "html.parser")
    parts = [
        "# Redraft Core Design (public)\n",
        "**Version:** public v1 · 2026-12-15\n",
        USE_TEST_MD.strip(),
        "\n",
    ]
    main = soup.find("main", class_="sheet")
    if not main:
        raise SystemExit("no main.sheet in private HTML")

    header = main.find("header")
    if header:
        parts.append("## Redraft Core Design\n\n")
        lead = header.find(class_="lead")
        if lead:
            parts.append(fix_rendering(scrub_text(lead.get_text(" ", strip=True))) + "\n\n")
        for span in header.find_all("span"):
            txt = scrub_text(span.get_text(" ", strip=True))
            if txt and "Checked:" in txt:
                parts.append("*" + fix_rendering(txt) + "*\n\n")
            elif txt and "Status:" in txt:
                parts.append("*" + fix_rendering(txt) + "*\n\n")
        fix = header.find(class_="fixnote")
        if fix:
            parts.append("**Director goal (verbatim):** " + fix_rendering(scrub_text(fix.get_text(" ", strip=True))) + "\n\n")

    for sec in main.find_all("section"):
        eyebrow = sec.find(class_="eyebrow")
        h2 = sec.find("h2")
        ey_txt = eyebrow.get_text(strip=True) if eyebrow else ""
        if section_skip_md(ey_txt):
            continue
        if h2:
            parts.append(f"\n## {fix_rendering(scrub_text(h2.get_text(' ', strip=True)))}\n\n")
            if eyebrow:
                parts.append(f"*{fix_rendering(scrub_text(ey_txt))}*\n\n")
        emit_section_body_md(sec, parts)

    parts.append("\n## Sources (scrubbed)\n\n")
    for item in PUBLIC_POINTERS:
        parts.append(f"- {item}\n")
    parts.append("\n")
    return fix_rendering("\n".join(parts))


def scrub_html(raw: str) -> str:
    from bs4 import BeautifulSoup, NavigableString

    raw = raw.replace("Matthew prefers", "Director prefers")
    raw = re.sub(r"<link rel=\"preconnect\"[^>]*>\n", "", raw)
    raw = re.sub(r"<link rel=\"stylesheet\" href=\"https://fonts[^>]*>\n", "", raw)
    soup = BeautifulSoup(raw, "html.parser")
    if soup.title:
        soup.title.string = "Redraft Core Design (public)"
    for div in soup.find_all("div", class_="eyebrow"):
        if "Redraft core · private" in div.get_text():
            div.string = "Redraft core · public v1 · 2026-12-15"
    for span in soup.find_all("span"):
        st = span.get_text()
        if "Private working copy" in st:
            span.string = "Public hand-out · standalone use test required"
    pointers = None
    for sec in soup.find_all("section"):
        ey = sec.find("div", class_="eyebrow")
        if ey and ey.get_text(strip=True).startswith("9 · Pointers"):
            pointers = sec
            break
    if pointers:
        ul = pointers.find("ul", class_="plain")
        if ul:
            ul.clear()
            for item in PUBLIC_POINTERS:
                li = soup.new_tag("li")
                li.string = item
                ul.append(li)

    for pre in soup.find_all("pre", class_="screen"):
        txt = scrub_pre_screen(pre.get_text())
        pre.clear()
        pre.append(txt)

    for node in soup.find_all(string=True):
        if not isinstance(node, NavigableString):
            continue
        if node.parent and node.parent.name in ("script", "style", "pre"):
            continue
        new = scrub_text(str(node), tight=False)
        if new != str(node):
            node.replace_with(new)

    out = soup.decode()
    out = fix_rendering(out)
    return out


def count_layouts(html: str) -> dict:
    return {
        "table": html.count("<table"),
        "svg": html.count("<svg"),
        "pre_screen": html.count('<pre class="screen"'),
    }


def count_md_layouts(md: str) -> dict:
    tables = 0
    in_table = False
    for line in md.splitlines():
        if line.startswith("|") and "---" not in line:
            if not in_table:
                tables += 1
                in_table = True
        elif not line.startswith("|"):
            in_table = False
    fence_pairs = md.count("```") // 2
    mermaid = md.count("```mermaid")
    return {"md_tables": tables, "md_pre_blocks": fence_pairs - mermaid, "md_mermaid": mermaid}


def main():
    priv = PRIVATE.read_text(encoding="utf-8")
    pub = scrub_html(priv)
    pub = pub.replace("</header>", f"</header>\n{USE_TEST_HTML}", 1)
    OUT_HTML.write_text(pub, encoding="utf-8")
    OUT_MD.write_text(build_md(priv), encoding="utf-8")

    pc, pu = count_layouts(priv), count_layouts(pub)
    md_counts = count_md_layouts(OUT_MD.read_text(encoding="utf-8"))
    print("private HTML", pc)
    print("public HTML", pu)
    print("public MD", md_counts)
    if pc != pu:
        raise SystemExit(f"layout mismatch private {pc} vs public {pu}")
    if md_counts["md_tables"] != pc["table"]:
        raise SystemExit(f"MD table count {md_counts['md_tables']} != HTML {pc['table']}")
    if md_counts["md_pre_blocks"] != pc["pre_screen"]:
        raise SystemExit(f"MD pre blocks {md_counts['md_pre_blocks']} != HTML pre {pc['pre_screen']}")
    if md_counts["md_mermaid"] != pc["svg"]:
        raise SystemExit(f"MD mermaid {md_counts['md_mermaid']} != HTML svg {pc['svg']}")


if __name__ == "__main__":
    main()