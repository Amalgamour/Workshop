#!/usr/bin/env python3
"""Build Draft 02 public HTML + MD from private Draft 02 HTML."""
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

import gen_redraft_public as gen  # noqa: E402

gen.PRIVATE = ROOT / "docs/design/cores/redraft/Redraft Core Design - Draft 02.html"
gen.OUT_HTML = ROOT / "docs/design/cores/redraft/Redraft Core Design - Draft 02 - Public.html"
gen.OUT_MD = ROOT / "docs/design/cores/redraft/Redraft Core Design - Draft 02 - Public.md"

gen.USE_TEST_MD = """
## Use test (read this first)

**Who:** A fresh model session with **only** this file (no repository, no other context).

**Must be able to:**
1. State the **project-wide scope rule** and when **hand mode** applies vs the CLI.
2. List **hand-mode** steps (§1b) on a **two-page sample draft**: copy forward, notes after whole units, integrate and strike, reread, working + clean files, **RS05 final read** on clean only.
3. Write a valid **inline note block** (id, kind, state, reviewer words; kinds include move, renumber, replace).
4. Name **refinement round goals** (structure → evidence → wording) and **R8** metric rule.
5. Run the **seven CLI commands** when the tool exists; explain **LOST / OPEN / ORPHAN_STRIKE / UNASKED** and **spine stability (R4)**.

If you cannot do all five, the public copy is not done.
"""

gen.PUBLIC_POINTERS = gen.PUBLIC_POINTERS + [
    "Redraft Supplement 01 (hand-mode lessons RS01–RS06)",
    "Refinement lessons from benchmark paper passes (round sizing)",
]

gen.USE_TEST_HTML = """<section id="use-test">
  <div class="eyebrow">Use test</div>
  <h2>Standalone hand-out · Draft 02</h2>
  <p class="para">A <b>fresh model session</b> with only this page or the Markdown twin must pass all five checks in the use-test list—including <b>hand mode on a two-page draft</b> with RS05 on the clean copy.</p>
</section>"""

if __name__ == "__main__":
    gen.main()