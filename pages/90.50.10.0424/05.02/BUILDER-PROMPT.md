=== BUILDER PROMPT 90.50.10.0424.05.02 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `grok5/0424-book-board-2026-11-30` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b grok5/0424-book-board-2026-11-30 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0424/05.02/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0424 02
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0424.05.02 3a88c649a3a83b3612286597b095be50fa5fa5c8
4. Do the work inside work\ . Touch only: reports/cloud/2026-11-29/P3-0424-05.02-DRAFT.txt, reports/cloud/2026-11-29/P3-0424-BOOK-BOARD-RETURN.md, src/board.rs, tests/page_0424.rs, .workshop/returns/90.50.10.0424.05.02.md
   Run the checks: git merge-base --is-ancestor 57592276d9408de815e78f4810a0c2501fa63db3 HEAD; git cat-file -e HEAD:tests/page_0424.rs; git grep -q -F -e "| holder {} |" -- src/board.rs; git grep -q -F -e "--why" -- tests/page_0424.rs; git diff --quiet 57592276d9408de815e78f4810a0c2501fa63db3 HEAD -- src/board.rs
5. Copy pages/90.50.10.0424/05.02/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0424.05.02.md and fill every line.
   The "pack:" line is this pack's hash: 3dcc9ec279ad63d84573a4449e483416092b9a712f8e1c7b4012bb3b3513427d
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0424.05.02.md <each file you changed>
     git -C work commit -m "90.50.10.0424.05.02: <what you did>"
7. Return and push (wf merges your commit into grok5/0424-book-board-2026-11-30, records the return, and pushes):
     wf.exe return 90.50.10.0424 02 --branch grok5/0424-book-board-2026-11-30 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0424.05.02.md --push
8. Tell Matthew: "returned 90.50.10.0424.05.02" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
