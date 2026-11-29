=== BUILDER PROMPT 90.50.10.0706.05.04 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `claude-build/template-fields-cites-2026-11-29` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b claude-build/template-fields-cites-2026-11-29 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0706/05.04/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0706 04
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0706.05.04 9fee543fcc2a4dbf99c0ee0c359e1b6be6b38d07
4. Do the work inside work\ . Touch only: docs/spec/template-fields/IDENTITY.md, docs/spec/template-fields/SEQADDR-FIT.md, docs/spec/template-fields/FORK-CHECK.md
   Run the checks: git grep -q -F -e " 02 <" -- docs/spec/template-fields/ && exit 1 || exit 0; git grep -q -e "NN02-NN98, SPS" -- docs/spec/template-fields/IDENTITY.md && exit 1 || exit 0; git grep -q -F -e ".02.<card-key>" -- docs/spec/template-fields/IDENTITY.md; git grep -q -F -e ".02.<card-key>" -- docs/spec/template-fields/SEQADDR-FIT.md; git grep -q -F -e ".02.<card-key>" -- docs/spec/template-fields/FORK-CHECK.md; git grep -q -e "§8" -- docs/spec/template-fields/IDENTITY.md; git grep -q -e "§8" -- docs/spec/template-fields/SEQADDR-FIT.md; git grep -q -e "F00:47" -- docs/spec/template-fields/DESIGN.md; git grep -q -e "DRAFT" -- docs/spec/template-fields/IDENTITY.md
5. Copy pages/90.50.10.0706/05.04/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0706.05.04.md and fill every line.
   The "pack:" line is this pack's hash: 5193071895484a4e8af4850c43e6f8e293f08648efa07db455cb661c294e55b4
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0706.05.04.md <each file you changed>
     git -C work commit -m "90.50.10.0706.05.04: <what you did>"
7. Return and push (wf merges your commit into claude-build/template-fields-cites-2026-11-29, records the return, and pushes):
     wf.exe return 90.50.10.0706 04 --branch claude-build/template-fields-cites-2026-11-29 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0706.05.04.md --push
8. Tell Matthew: "returned 90.50.10.0706.05.04" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
