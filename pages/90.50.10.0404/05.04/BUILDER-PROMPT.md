=== BUILDER PROMPT 90.50.10.0404.05.04 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `grok3/wf-v5-strict-why-2026-11-29` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b grok3/wf-v5-strict-why-2026-11-29 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0404/05.04/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0404 04
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0404.05.04 2d2885325184a2cd8053811e15480f5e001c2354
4. Do the work inside work\ . Touch only: src/cmd.rs, src/why_first.rs, tests/page_why_first.rs
   Run the checks: cargo test --lib; cargo test --test page_why_first; cargo test --test page_0408; cargo test --test wf new_pack_records_template_version_4; cargo test --test wf return_with_missing_parts_is_refused
5. Copy pages/90.50.10.0404/05.04/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0404.05.04.md and fill every line.
   The "pack:" line is this pack's hash: fb3dfda1f1e5f3c978e2cc6a3a32153675223b6765b59ca6bc8868c2e48bfc0c
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0404.05.04.md <each file you changed>
     git -C work commit -m "90.50.10.0404.05.04: <what you did>"
7. Return and push (wf merges your commit into grok3/wf-v5-strict-why-2026-11-29, records the return, and pushes):
     wf.exe return 90.50.10.0404 04 --branch grok3/wf-v5-strict-why-2026-11-29 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0404.05.04.md --push
8. Tell Matthew: "returned 90.50.10.0404.05.04" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
