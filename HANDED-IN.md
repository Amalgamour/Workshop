# HANDED-IN — every file handed to the model

made: Sun Nov 29, 2026, about 9:00 PM EST, by Prima (t685u: "Mark every file handed to it.").

## The marker

A file is handed in when **both** are true:
1. it sits under `handed-in/`, and
2. it has a row below.

Each file is a **byte-for-byte copy**. Nothing was edited.
To prove it, run `git hash-object <file>` and compare with the blob in its row.
The copy is a pointer, not the source (axiom 8). The source path at its commit governs.

Rules:
- Nobody edits `handed-in/`. To change something, copy it into `space/` and write where it came from and why (axioms 2 and 6).
- Only Prima adds or removes handed-in files. Each change is a new commit and a new row. Old rows are never rewritten.

## Why these files

- **prima-build:** the axioms, the template design (field-based templates, register and master templates), SeqAddr and pages, the pack shape, the workflow loop, the rulings, and manual return. This is the best design we have.
- **wf-a823:** the Workshop management system at the pin builders already run (a823). Source, tests, templates and its own docs. The model uses wf so Matthew can watch work move (t685u).
- **packs-example:** one real closed wf page (0408), so the model can see what a page, its faces, a pack and its log look like.

Left out on purpose: wf's own run logs and returns (.workshop/), labs, reports and examples; every other prima/build doc. Ask Prima if one is needed (7).

## Sources

| Source | Branch | Commit |
|---|---|---|
| prima/build | `prima/build` | `df0ed8b600f017e3b6d7d1ec9974b9d1b99cf240` |
| wf | `returns` (the a823 pin) | `a823ee284574be3d9f6247925b9088137a27a539` |
| example page | `packs` | `b4980927de634edc1e69856f98f73eef75efce00` |

## Files

| Handed-in path | From branch | Commit | Source path | Blob |
|---|---|---|---|---|
| `handed-in/prima-build/docs/spec/Axioms.md` | prima/build | `df0ed8b600f0` | `docs/spec/Axioms.md` | `b3d891b202b2` |
| `handed-in/prima-build/docs/spec/drafts/TEMPLATE-FIELDS.md` | prima/build | `df0ed8b600f0` | `docs/spec/drafts/TEMPLATE-FIELDS.md` | `3b59068cf89a` |
| `handed-in/prima-build/docs/spec/templates/NN00-REGISTER-TEMPLATE.md` | prima/build | `df0ed8b600f0` | `docs/spec/templates/NN00-REGISTER-TEMPLATE.md` | `b52acf303c22` |
| `handed-in/prima-build/docs/spec/templates/NN01-MASTER-TEMPLATE.md` | prima/build | `df0ed8b600f0` | `docs/spec/templates/NN01-MASTER-TEMPLATE.md` | `c86aa5c89992` |
| `handed-in/prima-build/docs/spec/workflow-loop.003.md` | prima/build | `df0ed8b600f0` | `docs/spec/workflow-loop.003.md` | `a1c2b4b29f5c` |
| `handed-in/prima-build/docs/spec/seqAddr.md` | prima/build | `df0ed8b600f0` | `docs/spec/seqAddr.md` | `f3e8f54e8d1b` |
| `handed-in/prima-build/docs/spec/seqpage.md` | prima/build | `df0ed8b600f0` | `docs/spec/seqpage.md` | `da5c06508564` |
| `handed-in/prima-build/docs/spec/face00.md` | prima/build | `df0ed8b600f0` | `docs/spec/face00.md` | `c228757dc9a7` |
| `handed-in/prima-build/docs/spec/DIRECTOR-RULINGS.md` | prima/build | `df0ed8b600f0` | `docs/spec/DIRECTOR-RULINGS.md` | `9e0ae767a17c` |
| `handed-in/prima-build/docs/spec/STAGE-PAGE-SPACES.md` | prima/build | `df0ed8b600f0` | `docs/spec/STAGE-PAGE-SPACES.md` | `12f181d31316` |
| `handed-in/prima-build/docs/design/PACK-TEMPLATE.md` | prima/build | `df0ed8b600f0` | `docs/design/PACK-TEMPLATE.md` | `5390b92a49ef` |
| `handed-in/prima-build/docs/design/DESIGN.md` | prima/build | `df0ed8b600f0` | `docs/design/DESIGN.md` | `eaa399d5df07` |
| `handed-in/prima-build/docs/plan/MANUAL-RETURN.md` | prima/build | `df0ed8b600f0` | `docs/plan/MANUAL-RETURN.md` | `2ce5315f0957` |
| `handed-in/prima-build/docs/plan/GROK-BUILDER-QUEUE.md` | prima/build | `df0ed8b600f0` | `docs/plan/GROK-BUILDER-QUEUE.md` | `04d87a074558` |
| `handed-in/wf-a823/AGENTS.md` | returns | `a823ee284574` | `AGENTS.md` | `44a140dc5775` |
| `handed-in/wf-a823/Cargo.lock` | returns | `a823ee284574` | `Cargo.lock` | `b285da60a139` |
| `handed-in/wf-a823/Cargo.toml` | returns | `a823ee284574` | `Cargo.toml` | `cf4149a4c15d` |
| `handed-in/wf-a823/README.md` | returns | `a823ee284574` | `README.md` | `cd3f98999f49` |
| `handed-in/wf-a823/docs/AXIOMS.md` | returns | `a823ee284574` | `docs/AXIOMS.md` | `a3692c11bbbc` |
| `handed-in/wf-a823/docs/DESIGN.md` | returns | `a823ee284574` | `docs/DESIGN.md` | `ef92d8f84502` |
| `handed-in/wf-a823/docs/spec/AGENTS-HASH.md` | returns | `a823ee284574` | `docs/spec/AGENTS-HASH.md` | `173bb09af8f9` |
| `handed-in/wf-a823/docs/spec/WF-GITHUB-LOOP.md` | returns | `a823ee284574` | `docs/spec/WF-GITHUB-LOOP.md` | `16d03e57455d` |
| `handed-in/wf-a823/src/addr.rs` | returns | `a823ee284574` | `src/addr.rs` | `8c45070e4f21` |
| `handed-in/wf-a823/src/board.rs` | returns | `a823ee284574` | `src/board.rs` | `147f054e7d3a` |
| `handed-in/wf-a823/src/chars.rs` | returns | `a823ee284574` | `src/chars.rs` | `9d9e900d023a` |
| `handed-in/wf-a823/src/cmd.rs` | returns | `a823ee284574` | `src/cmd.rs` | `ad758815760f` |
| `handed-in/wf-a823/src/git.rs` | returns | `a823ee284574` | `src/git.rs` | `44fe8573e357` |
| `handed-in/wf-a823/src/lib.rs` | returns | `a823ee284574` | `src/lib.rs` | `c9213d09f377` |
| `handed-in/wf-a823/src/log.rs` | returns | `a823ee284574` | `src/log.rs` | `3962d4ef9da9` |
| `handed-in/wf-a823/src/main.rs` | returns | `a823ee284574` | `src/main.rs` | `35cc5eea307a` |
| `handed-in/wf-a823/src/page.rs` | returns | `a823ee284574` | `src/page.rs` | `5ca46490170b` |
| `handed-in/wf-a823/src/render.rs` | returns | `a823ee284574` | `src/render.rs` | `cf4dade2b36b` |
| `handed-in/wf-a823/src/status.rs` | returns | `a823ee284574` | `src/status.rs` | `c01204bc7544` |
| `handed-in/wf-a823/templates/agents.txt` | returns | `a823ee284574` | `templates/agents.txt` | `ed6f340b6602` |
| `handed-in/wf-a823/templates/close.txt` | returns | `a823ee284574` | `templates/close.txt` | `9b6dc29a8193` |
| `handed-in/wf-a823/templates/pack.txt` | returns | `a823ee284574` | `templates/pack.txt` | `17d746fed11c` |
| `handed-in/wf-a823/templates/prompt.txt` | returns | `a823ee284574` | `templates/prompt.txt` | `a745913ab078` |
| `handed-in/wf-a823/templates/return.txt` | returns | `a823ee284574` | `templates/return.txt` | `4e42a4144fa0` |
| `handed-in/wf-a823/templates/v1/agents.txt` | returns | `a823ee284574` | `templates/v1/agents.txt` | `b5924d6f4b4b` |
| `handed-in/wf-a823/templates/v1/prompt.txt` | returns | `a823ee284574` | `templates/v1/prompt.txt` | `bd761c0d9f5e` |
| `handed-in/wf-a823/templates/v1/return.txt` | returns | `a823ee284574` | `templates/v1/return.txt` | `4e42a4144fa0` |
| `handed-in/wf-a823/templates/v3/agents.txt` | returns | `a823ee284574` | `templates/v3/agents.txt` | `afd68484a95a` |
| `handed-in/wf-a823/templates/v3/builder.txt` | returns | `a823ee284574` | `templates/v3/builder.txt` | `a39b82b6a1f4` |
| `handed-in/wf-a823/templates/v3/prompt.txt` | returns | `a823ee284574` | `templates/v3/prompt.txt` | `10a9952875ae` |
| `handed-in/wf-a823/templates/v4/return.txt` | returns | `a823ee284574` | `templates/v4/return.txt` | `991aa0b0aabf` |
| `handed-in/wf-a823/tests/common/mod.rs` | returns | `a823ee284574` | `tests/common/mod.rs` | `5528d63d8051` |
| `handed-in/wf-a823/tests/wf.rs` | returns | `a823ee284574` | `tests/wf.rs` | `779470031d00` |
| `handed-in/packs-example/pages/90.50.10.0408/00.md` | packs | `b4980927de63` | `pages/90.50.10.0408/00.md` | `c4737b033689` |
| `handed-in/packs-example/pages/90.50.10.0408/01.md` | packs | `b4980927de63` | `pages/90.50.10.0408/01.md` | `628c7614a515` |
| `handed-in/packs-example/pages/90.50.10.0408/02.md` | packs | `b4980927de63` | `pages/90.50.10.0408/02.md` | `cf66dfdc91f7` |
| `handed-in/packs-example/pages/90.50.10.0408/03.md` | packs | `b4980927de63` | `pages/90.50.10.0408/03.md` | `07467c66b04c` |
| `handed-in/packs-example/pages/90.50.10.0408/04.md` | packs | `b4980927de63` | `pages/90.50.10.0408/04.md` | `fb37f06f1d94` |
| `handed-in/packs-example/pages/90.50.10.0408/05.01/AGENTS.md` | packs | `b4980927de63` | `pages/90.50.10.0408/05.01/AGENTS.md` | `a024101f710f` |
| `handed-in/packs-example/pages/90.50.10.0408/05.01/BUILDER-PROMPT.md` | packs | `b4980927de63` | `pages/90.50.10.0408/05.01/BUILDER-PROMPT.md` | `a645f3eecd07` |
| `handed-in/packs-example/pages/90.50.10.0408/05.01/PACK.md` | packs | `b4980927de63` | `pages/90.50.10.0408/05.01/PACK.md` | `e0c8fc7e481f` |
| `handed-in/packs-example/pages/90.50.10.0408/05.01/PROMPT.md` | packs | `b4980927de63` | `pages/90.50.10.0408/05.01/PROMPT.md` | `1b772a5fe63b` |
| `handed-in/packs-example/pages/90.50.10.0408/05.01/RETURN-TEMPLATE.md` | packs | `b4980927de63` | `pages/90.50.10.0408/05.01/RETURN-TEMPLATE.md` | `c5cd40f881d6` |
| `handed-in/packs-example/pages/90.50.10.0408/05.md` | packs | `b4980927de63` | `pages/90.50.10.0408/05.md` | `5dd09764eb88` |
| `handed-in/packs-example/pages/90.50.10.0408/06.md` | packs | `b4980927de63` | `pages/90.50.10.0408/06.md` | `6732649b968c` |
| `handed-in/packs-example/pages/90.50.10.0408/07.md` | packs | `b4980927de63` | `pages/90.50.10.0408/07.md` | `c91c8da2d5f2` |
| `handed-in/packs-example/pages/90.50.10.0408/08.md` | packs | `b4980927de63` | `pages/90.50.10.0408/08.md` | `8d62a07fdafe` |
| `handed-in/packs-example/pages/90.50.10.0408/log.jsonl` | packs | `b4980927de63` | `pages/90.50.10.0408/log.jsonl` | `4fe431ebfdaf` |
