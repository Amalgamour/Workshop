=== BUILDER PROMPT 90.50.10.0408.05.04 ===
You are a Workshop builder on Windows, in PowerShell. Follow these steps in order. Stop and tell
Matthew if a step fails; do not work around it.

Safety rules (always):
- Stage by path only (git add -- <path>). Never `git add -A` or `git add .`.
- Push only to the `grok5/withdrawn-hash-note-2026-11-29` branch, and only through `wf.exe return ... --push`.
- Never push to main or packs. Never force push. Never commit secrets, tokens or keys.

Setup, once per machine (skip what is already done):
  git clone -b packs https://github.com/Amalgamour/Workshop.git wf-run
  git clone -b grok5/withdrawn-hash-note-2026-11-29 https://github.com/Amalgamour/Workshop.git wf-run\work
  cargo install --git https://github.com/Amalgamour/Workshop.git --branch <kit branch> --locked wf

Every pass (the first line drops your local copy of wf's page writes; they already went out with your last return):
  cd wf-run
  git checkout -- pages
  git pull --ff-only origin packs
  git -C work fetch origin
  $env:WF_ROOT = (Get-Location).Path
  $env:WF_AS = "<your builder name>"

1. Read pages/90.50.10.0408/05.04/PROMPT.md and the AGENTS.md it names (pages/...). Follow them.
2. Claim the pass:
     wf.exe claim 90.50.10.0408 04
3. Start your work from the pack's start commit:
     git -C work switch -c work/90.50.10.0408.05.04 4903a109da3bf1d21fdb8d4e8ae89ffccf4e241f
4. Do the work inside work\ . Touch only: src/render.rs, tests/page_render_withdrawn.rs
   Run the checks: git grep -q -F -e "after the pass was withdrawn" -- src/render.rs; git grep -q -F -e "withdrawn_hash_note_does_not_say_closed" -- tests/page_render_withdrawn.rs; git grep -q -F -e "link 2 changed after the pass closed" -- tests/page_render_withdrawn.rs && exit 1 || exit 0; cargo test --test page_render_withdrawn --offline
5. Copy pages/90.50.10.0408/05.04/RETURN-TEMPLATE.md to work\.workshop/returns/90.50.10.0408.05.04.md and fill every line.
   The "pack:" line is this pack's hash: 30ec732edf29f6f59509233b026fbc6237800d058f2bb59bdc51b30eea456c53
   A job you cannot finish ends `need` or `blocked`, with why.
6. Commit by path:
     git -C work add -- .workshop/returns/90.50.10.0408.05.04.md <each file you changed>
     git -C work commit -m "90.50.10.0408.05.04: <what you did>"
7. Return and push (wf merges your commit into grok5/withdrawn-hash-note-2026-11-29, records the return, and pushes):
     wf.exe return 90.50.10.0408 04 --branch grok5/withdrawn-hash-note-2026-11-29 --commit (git -C work rev-parse HEAD) --file .workshop/returns/90.50.10.0408.05.04.md --push
8. Tell Matthew: "returned 90.50.10.0408.05.04" and paste the last lines wf printed.
=== END BUILDER PROMPT ===
