#!/usr/bin/env python3
"""Emit Redraft Core Design private HTML (Step A)."""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TEMPLATE = ROOT / "docs/design/cores/core-template.html"
OUT = ROOT / "docs/design/cores/redraft/Redraft Core Design.html"

BODY = r"""
<body>
<main class="sheet">
  <header>
    <div class="eyebrow">Amalgamour Workshop · Redraft core · private v1 · 2026-12-15</div>
    <h1>Redraft Core Design</h1>
    <p class="lead"><b>Redraft</b> is the core design for <b>writing by updating</b>: a guided cycle and a small Rust CLI so draft&nbsp;N+1 is always a <b>copy</b> of draft&nbsp;N plus <b>inline review notes</b>—never a rewrite from memory. It seats inside <b>workstation</b> (same commands, answers, and log for the Director on Windows PowerShell and for models on Linux).</p>
    <div class="titleblock">
      <span>Private working copy · Public hand-out planned (S02)</span>
      <span>Checked: core-template @ 88c7c596 · Supplement 01 @ d83c91b1 · Supplement 02 (this branch) · Workstation core @ 28f7ec4 · Prime core @ d83c91b1 · Axioms.md · Clay Draft 02 @ 88c7c596</span>
      <span class="status">Status: design drawing — tool not built (Step B)</span>
    </div>
    <div class="fixnote"><span>Director goal (verbatim)</span>
“A model loves to create from memory. I have read a document and make suggestions and find the next copy is missing pieces I liked but never talked about because they are good. So I started this. Once a first draft is completed, then we review, either I use a colab or just give my thoughts. Then instead of just making a new document and calling v2, we first copy the existing into the new document, add all the notes we need to correct, then integrate the notes striking the notes until it's done. Then reread it and add more notes if needed. Then integrate those.”
<br><br>
“Build this into a tool. It's a core design for writing.” He has had to explain this a dozen times; the design must make it <b>impossible to skip</b>.</div>
  </header>

  <section id="scope">
    <div class="eyebrow">0 · Scope (project-wide ruling · Dec 15, 2026)</div>
    <h2>Every rewrite uses redraft</h2>
    <p class="para"><b>Ruling:</b> This is how we do <b>any</b> rewrite or update of <b>any</b> document or file in the Workshop project. The redraft cycle and tool (or <code>workstation redraft …</code> with identical behavior) is mandatory. <b>No model writes a new version from memory</b>, calls it v2, or “refreshes” prose without a copied predecessor and struck notes.</p>
    <div class="tablewrap narrow">
    <table>
      <thead><tr><th>Artifact kind</th><th>What counts as a “passage”</th><th>How notes attach</th></tr></thead>
      <tbody>
        <tr><td class="mv">Prose (papers, rules, packs)</td><td>Paragraph or list block between <code>&lt;!-- redraft:passage id="pNNN" --&gt;</code> markers</td><td>Inline note blocks immediately under the passage they target</td></tr>
        <tr><td class="mv">Core design HTML</td><td>Each <code>&lt;section&gt;</code>, table row, or <code>&lt;pre class="screen"&gt;</code> block tagged with a passage id</td><td>Notes beside the row/section; diagram text notes reference passage ids on labels</td></tr>
        <tr><td class="mv">Rules / inventory rows</td><td>One rule = one passage (stable rule slug, not PR number alone)</td><td>change/add/remove/question notes per row; struck note required before row text changes</td></tr>
        <tr><td class="mv">Source code</td><td>Function, module, or hunk region with passage id in a leading comment</td><td>Notes in <code>.redraft/notes.toml</code> point at file+passage; integration = git patch linked to note id on strike</td></tr>
        <tr><td class="mv">Code comments &amp; docstrings</td><td>Same as code; comment blocks are passages</td><td>No silent doc polish—notes required when meaning changes</td></tr>
        <tr><td class="mv">Config / structured data</td><td>Key path or stanza with passage id in preceding comment</td><td>change/remove notes; <code>check</code> compares serialized form per passage</td></tr>
      </tbody>
    </table>
    </div>
    <p class="note"><b>Prime hand-off:</b> Briefs name redraft when updating seated docs; builders run <code>redraft check</code> before return; checker refuses returns with FAIL unless open notes are zero (Prime core M3).</p>
  </section>

  <section id="cycle">
    <div class="eyebrow">1 · The cycle</div>
    <h2>Copy first; integrate notes; never from memory</h2>
    <figure class="flow">
      <div class="scroll strip">
        <svg viewBox="0 0 1180 220" role="img" aria-label="Redraft cycle">
          <text class="t-zone" x="590" y="20" text-anchor="middle">REDRAFT CYCLE · AXIOM 6 LINEAGE · NO REWRITE FROM MEMORY</text>
          <rect class="box-clerk" x="30" y="50" width="130" height="44" rx="6"/><text class="t-title" x="95" y="78" text-anchor="middle">Draft N</text>
          <rect class="box-guard" x="180" y="50" width="150" height="44" rx="6"/><text class="t-title" x="255" y="78" text-anchor="middle">Review</text>
          <rect class="box-tmpl" x="350" y="50" width="150" height="44" rx="6"/><text class="t-title t-tmpl" x="425" y="78" text-anchor="middle">start to N+1</text>
          <rect class="box-store" x="520" y="50" width="150" height="44" rx="6"/><text class="t-title" x="595" y="78" text-anchor="middle">Notes inline</text>
          <rect class="box-store" x="690" y="50" width="150" height="44" rx="6"/><text class="t-title" x="765" y="78" text-anchor="middle">Integrate</text>
          <rect class="box-note" x="860" y="50" width="130" height="44" rx="6"/><text class="t-title" x="925" y="78" text-anchor="middle">Reread</text>
          <rect class="box-guard" x="1010" y="50" width="140" height="44" rx="6"/><text class="t-title" x="1080" y="78" text-anchor="middle">check</text>
          <line class="e e-issue" x1="160" y1="72" x2="180" y2="72"/>
          <line class="e e-tmpl" x1="330" y1="72" x2="350" y2="72"/>
          <line class="e e-write" x1="500" y1="72" x2="520" y2="72"/>
          <line class="e e-write" x1="670" y1="72" x2="690" y2="72"/>
          <line class="e e-fix" x1="840" y1="72" x2="860" y2="72"/>
          <line class="e e-ident" x1="990" y1="72" x2="1010" y2="72"/>
          <text class="t-sub" x="590" y="140" text-anchor="middle">Done only when check PASS and zero OPEN notes. Loop reread → new notes → integrate until clean.</text>
        </svg>
      </div>
      <figcaption>Teal = copy step (mandatory). Purple = human/model review. Orange = edit only via struck notes. Green = reread pass.</figcaption>
    </figure>
    <div class="tablewrap narrow">
    <table>
      <thead><tr><th>Step</th><th>What happens</th><th>Forbidden</th></tr></thead>
      <tbody>
        <tr><td class="mv">1</td><td>Draft N is reviewed (Director notes or colab review pack).</td><td>—</td></tr>
        <tr><td class="mv">2</td><td><code>redraft start</code> copies draft N <b>word for word</b> into draft N+1 (all passage markers preserved).</td><td>Paste from memory; empty v2 file</td></tr>
        <tr><td class="mv">3</td><td>Every review comment becomes an inline <b>note</b> at the passage it targets.</td><td>Orphan notes; notes in a side chat only</td></tr>
        <tr><td class="mv">4</td><td>Integrate notes <b>one at a time</b>; strike each note when its change is applied.</td><td>Bulk rewrite; strike before change</td></tr>
        <tr><td class="mv">5</td><td><code>redraft reread</code> — read whole draft N+1; add new notes if needed; integrate those.</td><td>Declare done with open notes</td></tr>
        <tr><td class="mv">6</td><td><code>redraft check</code> — PASS required to call draft N+1 done.</td><td>Director “success” without check</td></tr>
      </tbody>
    </table>
    </div>
  </section>

  <section id="notes">
    <div class="eyebrow">2 · Note format</div>
    <h2>Visible, inline, strikable history</h2>
    <div class="tablewrap narrow">
    <table>
      <thead><tr><th>Field</th><th>Required</th><th>Values</th></tr></thead>
      <tbody>
        <tr><td class="mv">id</td><td>yes</td><td><code>R001</code> … unique in draft folder</td></tr>
        <tr><td class="mv">kind</td><td>yes</td><td><code>change</code> · <code>add</code> · <code>remove</code> · <code>question</code></td></tr>
        <tr><td class="mv">state</td><td>yes</td><td><code>OPEN</code> · <code>STRUCK</code> (timestamp + actor on strike)</td></tr>
        <tr><td class="mv">reviewer_words</td><td>yes</td><td>Verbatim reviewer text (Director or colab)</td></tr>
        <tr><td class="mv">passage</td><td>yes</td><td><code>pNNN</code> matching markers in draft body</td></tr>
      </tbody>
    </table>
    </div>
<pre class="screen">&lt;!-- redraft:passage id="p012" --&gt;
The Clay of Experience treats layered intelligence as a collaboration problem.

&gt;&gt;&gt; NOTE R003 | change | OPEN | reviewer=Director
"I liked this sentence from draft 1 — keep it verbatim unless note says otherwise."
&lt;&lt;&lt; END NOTE R003

&gt;&gt;&gt; NOTE R004 | change | STRUCK 2026-12-15T18:02Z | integrator=model:cursor
"Shorten second clause; keep the opening phrase."
&lt;&lt;&lt; END NOTE R004
&lt;!-- /redraft:passage --&gt;</pre>
    <p class="para">Struck notes <b>stay in the file</b> (state STRUCK, timestamp, who integrated). History is visible; axiom&nbsp;6: add a step, do not rewrite the past.</p>
  </section>

  <section id="screen">
    <div class="eyebrow">3 · On screen (workstation fit)</div>
    <h2>Same commands on Windows and Linux</h2>
    <p class="para">Binary name: <code>redraft</code>. Invoked standalone or as <code>workstation redraft …</code> (Workstation Core Design v2.3 @ 28f7ec4 — guided TUI, shared transcript). Log: <code>.ws/redraft/session.log</code> mirrors stdout.</p>
<pre class="screen"><span class="w">workstation&gt;</span> redraft status
<span class="w">redraft:</span> project: clay-draft-02
<span class="w">redraft:</span> drafts: 01 02 | open_notes: 2 | last_check: FAIL (2 issues)</pre>
    <p class="note">All commands below are identical for <code>redraft</code> and <code>workstation redraft</code>.</p>
  </section>

  <section id="commands">
    <div class="eyebrow">4 · Commands</div>
    <h2>Exact CLI and sample output</h2>
    <div class="tablewrap narrow">
    <table>
      <thead><tr><th>Command</th><th>Purpose</th></tr></thead>
      <tbody>
        <tr><td class="mv"><code>redraft start --from 01 --to 02</code></td><td>Copy draft 01 → 02 byte-for-byte (passages preserved); seed empty note index</td></tr>
        <tr><td class="mv"><code>redraft note --id R005 --passage p012 --kind change --words "…"</code></td><td>Add OPEN note inline + index entry</td></tr>
        <tr><td class="mv"><code>redraft list --open</code></td><td>List OPEN notes (id, passage, kind, first line)</td></tr>
        <tr><td class="mv"><code>redraft strike R005 --by director</code></td><td>Mark note STRUCK after integration recorded</td></tr>
        <tr><td class="mv"><code>redraft reread --draft 02</code></td><td>Start reread pass; optional new notes; logs pass in session</td></tr>
        <tr><td class="mv"><code>redraft check --base 01 --draft 02</code></td><td>Passage-level audit vs notes (report below)</td></tr>
        <tr><td class="mv"><code>redraft status</code></td><td>Summary: drafts present, open notes, last check result</td></tr>
      </tbody>
    </table>
    </div>
<pre class="screen">PS C:\Workshop\clay-02&gt; redraft start --from 01 --to 02
redraft: copied draft-01.md -&gt; draft-02.md (128 passages, 3842 words)
redraft: copy verify OK (hash match)
redraft: ready for notes. Next: redraft note …

$ redraft note --id R005 --passage p012 --kind change --words "Keep opening sentence."
redraft: appended NOTE R005 at passage p012 in draft-02.md
redraft: open_notes=1

$ redraft strike R005 --by model:builder
redraft: R005 STRUCK 2026-12-15T18:40:12Z
redraft: open_notes=0</pre>
<pre class="screen">$ redraft list --open
R007 | p044 | question | "Is level 0 defined here or in Prime core?"
R009 | p102 | add      | "Add worked example for climb path."</pre>
  </section>

  <section id="check">
    <div class="eyebrow">5 · Check</div>
    <h2>Passage audit (not mere word diff)</h2>
    <p class="para">Compare draft <b>N</b> (base) to <b>N+1</b> passage by passage. Each passage in N must be: <b>unchanged</b>, <b>changed only by a STRUCK change/add note</b>, or <b>removed only by a STRUCK remove note</b>. Also flags orphan edits and open notes.</p>
    <div class="tablewrap narrow">
    <table>
      <thead><tr><th>Code</th><th>Meaning</th></tr></thead>
      <tbody>
        <tr><td class="mv">LOST</td><td>Passage text changed or removed with no STRUCK note</td></tr>
        <tr><td class="mv">OPEN</td><td>Note still OPEN</td></tr>
        <tr><td class="mv">ORPHAN_STRIKE</td><td>STRUCK note but no matching passage change</td></tr>
        <tr><td class="mv">UNASKED</td><td>Change in N+1 not covered by any STRUCK note</td></tr>
      </tbody>
    </table>
    </div>
<pre class="screen">$ redraft check --base 01 --draft 02
redraft-check: base=draft-01.md draft=draft-02.md
redraft-check: RESULT FAIL (3 findings)

FINDING LOST p028
  base: "Level 0 holds authority and responsibility for outcomes…"
  draft: (missing)
  notes: (no STRUCK remove)

FINDING OPEN R007 p044 question
  "Is level 0 defined here or in Prime core?"

FINDING UNASKED p031
  draft adds sentence not in any STRUCK add/change note
  hint: add note or revert text

SUMMARY: lost=1 open=1 unasked=1 orphan_strike=0</pre>
  </section>

  <section id="benchmark">
    <div class="eyebrow">6 · Benchmark plan (Clay Draft 02)</div>
    <h2>What the Director sees</h2>
    <p class="para">Source: <code>docs/design/layered-intelligence/sources/CLAY-OF-EXPERIENCE-AND-LAYERED-INTELLIGENCE-draft-02.md</code> @ 88c7c596 (~3,750 words). One fixed review pack (notes) applied two ways; blind compare via <code>check</code>.</p>
    <div class="tablewrap narrow">
    <table>
      <thead><tr><th>Step</th><th>Who</th><th>Director sees</th></tr></thead>
      <tbody>
        <tr><td class="mv">A</td><td>Prima</td><td>Fixed note pack (collab or Director rulings) checked into <code>.redraft/benchmark-notes/</code></td></tr>
        <tr><td class="mv">B1</td><td>Model T (tool)</td><td><code>redraft start</code> + notes + integrate + <code>check</code> PASS transcript</td></tr>
        <tr><td class="mv">B2</td><td>Model M (memory)</td><td>Prompt: “Here are the notes; write v2” — <b>expected FAIL</b> on check when compared to draft-01 base</td></tr>
        <tr><td class="mv">C</td><td>Model C (blind)</td><td>Compare B1 vs B2 without knowing which is which; passage-level diff report</td></tr>
        <tr><td class="mv">D</td><td>Prima</td><td>Summary: lost passages, open notes, which path preserved liked sentences</td></tr>
        <tr><td class="mv">E</td><td>Director</td><td>Playable: both drafts + check reports + Prima summary; go/hold on seating redraft</td></tr>
      </tbody>
    </table>
    </div>
  </section>

  <section id="axioms">
    <div class="eyebrow">7 · Axiom anchors</div>
    <h2>Why redraft is not optional</h2>
    <ul class="plain">
      <li><b>6 Lineage:</b> “The past is not rewritten… add the new step after it.” — <code>start</code> copies; struck notes record steps.</li>
      <li><b>8 Connection:</b> Notes link to passage ids both ways; check refuses lawful-looking text without written links.</li>
      <li><b>9 Trial:</b> Benchmark path B2 is the hostile pass; B1 must survive blind compare.</li>
    </ul>
  </section>

  <section id="opinions">
    <div class="eyebrow">8 · Assumptions &amp; exceptions (Director opinion)</div>
    <h2>Built on assumptions until ruled</h2>
    <div class="qs">
      <div class="q now"><div class="qn">RD-O1</div><h4>Typo-one-letter fixes</h4><p><b>Assumed:</b> still need a note (kind=change) for seated docs; tool allows “micro” notes.</p><p class="pa"><b>Needs Director opinion:</b> allow typo fix without note when check PASS on single-char?</p></div>
      <div class="q now"><div class="qn">RD-O2</div><h4>Generated / lock files</h4><p><b>Assumed:</b> Cargo.lock, compiled assets regenerate via compute script—not hand-redraft.</p><p class="pa"><b>Needs Director opinion:</b> list exact paths exempt from redraft.</p></div>
      <div class="q now"><div class="qn">RD-O3</div><h4>Brand-new empty files</h4><p><b>Assumed:</b> first version (v01) is authored once; redraft starts at first <b>update</b> from an existing draft.</p><p class="pa"><b>Needs Director opinion:</b> confirm v01 authoring rules.</p></div>
      <div class="q warn"><div class="qn">RD-O4</div><h4>Binary media</h4><p><b>Assumed:</b> passage = sidecar <code>.redraft/passages.json</code> with hash; notes reference hash transitions.</p><p class="pa"><b>Needs Director opinion:</b> accept sidecar pattern?</p></div>
      <div class="q warn"><div class="qn">RD-O5</div><h4>Public scrub pass</h4><p><b>Assumed:</b> public copy is a <b>second deliverable</b> generated from private with its own redraft cycle if content changes (Supplement 01 S01).</p><p class="pa"><b>Needs Director opinion:</b> one cycle or two linked cycles?</p></div>
      <div class="q now"><div class="qn">RD-O6</div><h4>Passage granularity</h4><p><b>Assumed:</b> default = paragraph; long tables may use row-level passage ids.</p><p class="pa"><b>Needs Director opinion:</b> minimum passage size.</p></div>
    </div>
  </section>

  <section>
    <div class="eyebrow">9 · Pointers</div>
    <h2>Sources</h2>
    <ul class="plain">
      <li><code>docs/design/cores/core-template.html</code> @ 88c7c596</li>
      <li><code>docs/design/cores/core-template - Supplement 02.md</code> (this branch)</li>
      <li><code>docs/design/cores/core-template - Supplement 01.md</code> @ cursor/prime-core-design-2026-12-15 @ d83c91b1</li>
      <li><code>docs/design/cores/workstation/Workstation Core Design.html</code> @ 28f7ec4</li>
      <li><code>docs/design/cores/prime/Prime Core Design.html</code> @ d83c91b1</li>
      <li><code>docs/spec/Axioms.md</code></li>
    </ul>
  </section>

  <section>
    <div class="eyebrow">Changes by version</div>
    <div class="qs">
      <div class="q"><div class="qn">v1 · 2026-12-15</div><p>Step A design: cycle, notes, CLI, check, benchmark, project-wide scope ruling, Supplement 02.</p></div>
    </div>
  </section>
</main>
</body>
</html>
"""

head = """<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Redraft Core Design</title>
<link rel="preconnect" href="https://fonts.googleapis.com">
<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=IBM+Plex+Mono:wght@400;500&family=IBM+Plex+Sans+Condensed:wght@500;600&family=IBM+Plex+Sans:wght@400;500;600&display=swap">
"""

def main():
    css_only = TEMPLATE.read_text(encoding="utf-8").split("<style>")[1].split("</style>")[0]
    html = head + "<style>\n" + css_only + "\n</style>\n</head>\n" + BODY.lstrip()
    OUT.write_text(html, encoding="utf-8")
    print("wrote", OUT, "tables", html.count("<table"), "svg", html.count("<svg"), "pre", html.count("<pre"))


if __name__ == "__main__":
    main()