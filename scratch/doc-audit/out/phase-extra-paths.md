# Extra pass: backtick paths, not markdown links

The link checker only sees `[text](path)`. A lot of this repo cites a file as `` `docs/foo.md` `` with no link. This pass checked those.

Scope: 1,483 cites that start with `docs/`, `kernel/`, `crates/`, `app/`, `books/`, or `scripts/` and end in `.md` or `.html`. Placeholders with `NN` or a space were skipped. The combined Gemini file was skipped.

48 of those paths are not files on this branch. 90 mentions.

The ones that can send a builder to the wrong tree:

- `docs/DESIGN.md` is named 14 times. It is not on `prima/build`. It is a file on `origin/workflow` (`docs/DESIGN.md` there). This branch has `docs/spec/Design.md` and `docs/design/DESIGN.md`, which are different paths. `docs/spec/WF-90.30.md` lines 58-60 already says the kit uses `docs/DESIGN.md` and `docs/AXIOMS.md` from a run folder. `docs/review/PENDING-RULES.md` line 24 tells you to apply a note to the wf kit `docs/DESIGN.md`. On this branch that path does not open.
- `docs/AXIOMS.md` is named 9 times. Same split. It exists on `origin/workflow`. On this branch the spec file is `docs/spec/Axioms.md`.
- `docs/REPORTS.md` is named 4 times (`docs/plan/CLAUDE-LEAD-0422.md` lines 31 and 48, `docs/review/PENDING-RULES.md` line 93). It is not on this branch and not on `origin/workflow`. `docs/plan/REPORTS.md` does exist here. That may be the intended file. It was not rewritten, because the cite does not say so.
- `docs/spec/PROJECT-MANAGEMENT-DESIGN.md` and `docs/spec/PROJECT-MANAGEMENT-DESIGN-RETURN.md` are named from `docs/plan/PROJECT-MANAGEMENT-DESIGN-FRAME.md`. They are not on this branch. They are on `claude-build/project-management-design-2026-11-28`.
- `docs/spec/WF-WHY-FIRST.md` is named 3 times from `docs/spec/drafts/TEMPLATE-FIELDS.md`. No such file here.
- `docs/plan/repack-2026-11-29/DIRECTOR-COMMANDS.md` is named twice. No such file. `docs/plan/DIRECTOR-COMMANDS.md` was not assumed.

Trial notes also use fake paths on purpose (`docs/x/f00.md`, `docs/trial/forged.md`). Those are not missing docs.

No path was edited in this pass. A backtick cite is not a relative link, and several of the real misses are true on `workflow` and false on `prima/build`.
