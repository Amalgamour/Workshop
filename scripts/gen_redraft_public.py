#!/usr/bin/env python3
"""Build Redraft Core Design public HTML + MD from private."""
import re
import html as htmlmod
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PRIVATE = ROOT / "docs/design/cores/redraft/Redraft Core Design.html"
OUT_HTML = ROOT / "docs/design/cores/redraft/Redraft Core Design - Public.html"
OUT_MD = ROOT / "docs/design/cores/redraft/Redraft Core Design - Public.md"

USE_TEST = """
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


def scrub(t: str) -> str:
    if not t:
        return t
    t = re.sub(r"Matthew's", "The Director's", t)
    t = re.sub(r"\bMatthew\b", "the Director", t)
    t = re.sub(r"\bt\d{3,4}[su]\b", "", t)
    t = re.sub(r"\bPR-\d+\b", "", t)
    t = re.sub(r"\b[0-9a-f]{7,40}\b", "", t)
    t = re.sub(r"docs/[^\s<>`\"]+", "", t)
    t = re.sub(r"cursor/[^\s<>`\"]+", "", t)
    t = re.sub(r"prima/[^\s<>`\"]+", "protected branch", t)
    t = re.sub(r"88c7c596[^\s]*", "", t)
    t = re.sub(r"d83c91b1[^\s]*", "", t)
    t = re.sub(r"28f7ec4[^\s]*", "", t)
    t = re.sub(r"\.md\b", "", t)
    t = re.sub(r"design/", "", t)
    return re.sub(r"[ \t]+", " ", t).strip()


def scrub_html(raw: str) -> str:
    from bs4 import BeautifulSoup, NavigableString

    raw = raw.replace("Matthew prefers", "Director prefers")
    raw = re.sub(r"<link rel=\"preconnect\"[^>]*>\n", "", raw)
    raw = re.sub(r"<link rel=\"stylesheet\" href=\"https://fonts[^>]*>\n", "", raw)
    soup = BeautifulSoup(raw, "html.parser")
    soup.title.string = "Redraft Core Design (public)"
    for sec in list(soup.find_all("section")):
        ey = sec.find("div", class_="eyebrow")
        if ey and ey.get_text(strip=True).startswith("9 · Pointers"):
            sec.decompose()
    for node in soup.find_all(string=True):
        if isinstance(node, NavigableString) and node.parent.name not in ("script", "style"):
            s = scrub(str(node))
            if s != str(node):
                node.replace_with(s)
    out = str(soup)
    out = out.replace("Private working copy", "Public hand-out")
    return out


def table_to_md(tbl_html: str) -> str:
    from bs4 import BeautifulSoup

    rows = []
    for tr in BeautifulSoup(tbl_html, "html.parser").find_all("tr"):
        cells = [scrub(c.get_text(" ", strip=True)) for c in tr.find_all(["th", "td"])]
        if cells:
            rows.append(cells)
    if not rows:
        return ""
    h = rows[0]
    lines = ["| " + " | ".join(h) + " |", "| " + " | ".join(["---"] * len(h)) + " |"]
    for r in rows[1:]:
        lines.append("| " + " | ".join(r[: len(h)]) + " |")
    return "\n".join(lines) + "\n\n"


def build_md(private: str) -> str:
    from bs4 import BeautifulSoup

    soup = BeautifulSoup(private, "html.parser")
    parts = ["# Redraft Core Design (public)\n", "**Version:** public v1 · 2026-12-15\n", USE_TEST.strip(), "\n"]
    root = soup.find("main", class_="sheet") or soup.body
    if root is None:
        raise SystemExit("no main.sheet in private HTML")
    for sec in root.find_all("section"):
        ey = sec.find(class_="eyebrow")
        h2 = sec.find("h2")
        if ey and ey.get_text(strip=True).startswith("9 · Pointers"):
            continue
        if h2:
            parts.append(f"\n## {scrub(h2.get_text(strip=True))}\n\n*{scrub(ey.get_text(strip=True) if ey else '')}*\n")
        for p in sec.find_all(["p"], class_=True):
            if p.get("class") and "para" in p.get("class") or p.get("class") == ["note"]:
                parts.append(scrub(p.get_text(" ", strip=True)) + "\n")
        for ul in sec.find_all("ul", class_="plain"):
            for li in ul.find_all("li"):
                parts.append("- " + scrub(li.get_text(" ", strip=True)) + "\n")
        for pre in sec.find_all("pre", class_="screen"):
            parts.append("```\n" + pre.get_text() + "\n```\n\n")
        for fig in sec.find_all("figure"):
            if fig.find("svg"):
                parts.append("```mermaid\nflowchart LR\n  N[Draft N] --> R[Review] --> S[start N+1] --> Nte[Notes] --> I[Integrate] --> Re[Reread] --> C[check]\n```\n\n")
        for tw in sec.find_all("div", class_="tablewrap"):
            t = tw.find("table")
            if t:
                parts.append(table_to_md(str(t)))
        for card in sec.find_all("div", class_="q"):
            h4 = card.find("h4")
            parts.append(f"\n- **{scrub(h4.get_text() if h4 else 'Item')}:** {scrub(card.get_text(' ', strip=True))}\n")
    return "\n".join(parts)


def main():
    priv = PRIVATE.read_text(encoding="utf-8")
    if not priv.strip().endswith("</html>"):
        raise SystemExit("run build_redraft_design.py first")
    pub = scrub_html(priv)
    insert = (
        '<section id="use-test"><div class="eyebrow">Use test</div><h2>Standalone hand-out</h2>'
        "<p class=\"para\">A fresh session with only this file must pass the five checks listed in the public Markdown twin (scope, cycle, note, commands, check report).</p></section>"
    )
    pub = pub.replace("</header>", "</header>\n" + insert, 1)
    OUT_HTML.write_text(pub, encoding="utf-8")
    OUT_MD.write_text(build_md(priv), encoding="utf-8")
    print("tables", priv.count("<table"), pub.count("<table"))
    print("svg", priv.count("<svg"), pub.count("<svg"))
    print("pre", priv.count("<pre"), pub.count("<pre"))


if __name__ == "__main__":
    main()