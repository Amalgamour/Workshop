# Workshop build (Prima)

Built from the Director's rework in `docs/spec/` (the spec governs; code follows it).
Stack per Design.md: Rust core + compute, Next.js reader app, books as append-only JSON Lines logs.

- `crates/seqaddr-core` address grammar, book log, replay, tail rules
- `crates/compute` the one process that owns the books; open reads, queued proposals
- `kernel/` seed kernel book `00.00.00.book`
- `app/` Next.js reader
- `docs/BUILD-LOG.md` every choice and its why

Current design overview (**adopted as the design overview (t767u)**, Dec 1 2026, not seated): `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.md` (drawing: `docs/design/WORKSHOP-CORE-DESIGN-v17-2026-12-01.html`). One front door, one guardian, one clerk that writes. It is not today's system: wf on GitHub stays the authority until the clerk takes over claim and return. Where v17 wording differs from a recorded ruling, the recorded ruling wins. The v4 file is kept for lineage.
