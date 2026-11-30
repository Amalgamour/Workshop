=== BUILDER PROMPT 90.50.10.0423.05.07 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `grok5/merge-lines-2026-11-30` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b grok5/merge-lines-2026-11-30 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0423/05.07/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0423 07
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0423.05.07 81647203cc2f8339935cc17dc98c1d7da50ca3e0
4. Do the work inside work\ . Touch only: .workshop/returns/90.50.10.0404.05.03.md, .workshop/returns/90.50.10.0404.05.04.md, .workshop/returns/90.50.10.0404.05.05.md, .workshop/returns/90.50.10.0408.05.02.md, .workshop/returns/90.50.10.0408.05.03.md, .workshop/returns/90.50.10.0408.05.04.md, .workshop/returns/90.50.10.0423.05.05.md, reports/cloud/2026-11-29/P2-0423-05.04-DRAFT.txt, reports/cloud/2026-11-29/P2-0423-0504-RETURN.md, src/cmd.rs, src/page.rs, src/render.rs, src/status.rs, src/why_first.rs, templates/v5/agents.txt, templates/v5/prompt.txt, templates/v5/return.txt, tests/common/mod.rs, tests/lab_0408.rs, tests/page_0407.rs, tests/page_0423.rs, tests/page_render_withdrawn.rs, tests/page_status_withdrawn.rs, tests/page_why_first.rs, tests/wf.rs
   Run the checks: git merge-base --is-ancestor 9320ba1e3142df791271ca9c81689614d5536421 HEAD; git merge-base --is-ancestor bed3498393f644eb4f603d5a32d41fe093559ce6 HEAD; git merge-base --is-ancestor 5d37e990f3688a0817837f9473569f45bd9b9c73 HEAD; git cat-file -e HEAD:src/why_first.rs; git cat-file -e HEAD:tests/lab_0408.rs; git grep -q -F -e "face 04:        entry {face04}" -- tests/wf.rs; git grep -q -F -e "done when:   checks pass." -- tests/wf.rs; git grep -q -F -e "Done when (face 01): checks pass." -- tests/wf.rs; git grep -q -F -e "done when:   Done when: checks pass." -- tests/wf.rs && exit 1 || exit 0; git grep -q -F -e "Done when (face 01): Done when: checks pass." -- tests/wf.rs && exit 1 || exit 0; git rev-parse --verify --quiet HEAD^2
5. Copy pages/90.50.10.0423/05.07/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0423.05.07.md and fill every line.
   The "pack:" line is this pack's hash: 9330b6875d4285edbd913b2b2a163996b16e6d6f7f92f996c709c707032ea41e
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0423.05.07.md <each file you changed>
     git -C work commit -m "90.50.10.0423.05.07: <what you did>"
7. Return and push (wf merges your commit into grok5/merge-lines-2026-11-30, records the return, and pushes):
     wf.exe return 90.50.10.0423 07 --branch grok5/merge-lines-2026-11-30 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0423.05.07.md --push
8. Tell Matthew: "returned 90.50.10.0423.05.07" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
