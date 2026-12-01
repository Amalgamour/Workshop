=== BUILDER PROMPT 90.50.10.1701.05.12 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `throwaway/model-pong/grok2` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b throwaway/model-pong/grok2 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.1701/05.12/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.1701 12
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.1701.05.12 54c45790b707dac98adcb9903f30a368297b263e
4. Do the work inside work\ . Touch only: space/game/index.html,space/tests/paddle-rally.test.cjs
   Run the checks: node --test space/tests/paddle-rally.test.cjs
5. Copy pages/90.50.10.1701/05.12/RETURN-TEMPLATE.md to work\space/.workshop/returns/90.50.10.1701.05.12.md and fill every line.
   The "pack:" line is this pack's hash: 9b8885fa1814d6f7990803bda33d0462a2fb351efdfddd13e048d41d8689b182
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- space/.workshop/returns/90.50.10.1701.05.12.md <each file you changed>
     git -C work commit -m "90.50.10.1701.05.12: <what you did>"
7. Return and push (wf merges your commit into throwaway/model-pong/grok2, records the return, and pushes):
     wf.exe return 90.50.10.1701 12 --branch throwaway/model-pong/grok2 --commit (git -C work rev-parse HEAD) --file space/.workshop/returns/90.50.10.1701.05.12.md --push
8. Tell Matthew: "returned 90.50.10.1701.05.12" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
