=== BUILDER PROMPT 90.50.10.0404.05.05 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `grok3/done-when-once-2026-11-29` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b grok3/done-when-once-2026-11-29 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0404/05.05/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0404 05
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0404.05.05 ef3c5d5ce154d183e385ed2d84ae64e8d35ff407
4. Do the work inside work\ . Touch only: src/page.rs, tests/wf.rs
   Run the checks: git grep -q -F -e "Done when (face 01): Done when:" -- tests/wf.rs && exit 1 || exit 0; git grep -q -F -e "done when:   Done when:" -- tests/wf.rs && exit 1 || exit 0; git grep -q -F -e "done when (01): Done when:" -- tests/wf.rs && exit 1 || exit 0; cargo test --lib done_when_lines --offline
5. Copy pages/90.50.10.0404/05.05/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0404.05.05.md and fill every line.
   The "pack:" line is this pack's hash: a4aaa3f23abdb26baf5d4f4b1ef7ca099b3bec9befdf164706dce2dd3ec84f36
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0404.05.05.md <each file you changed>
     git -C work commit -m "90.50.10.0404.05.05: <what you did>"
7. Return and push (wf merges your commit into grok3/done-when-once-2026-11-29, records the return, and pushes):
     wf.exe return 90.50.10.0404 05 --branch grok3/done-when-once-2026-11-29 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0404.05.05.md --push
8. Tell Matthew: "returned 90.50.10.0404.05.05" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
