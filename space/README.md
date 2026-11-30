# Throwaway Workshop and Paddle Rally

The Workshop model built a one-file offline paddle game and then a solo version for both hands. On GitHub, choose **Download raw file** and double-click the saved HTML in Windows. Use W/S for the left paddle, Up/Down for the right, and Space to serve. Each hit adds 0.5% of base speed. Seven completed rallies show your hits, longest active rally, and saves by side. Keep the file at the same location for local history, or use offline history export/import. [Download solo Paddle Rally](https://github.com/Amalgamour/Workshop/blob/c526873d16b42f6771d7d919e1d5389495c7fe9e/space/game/index.html)

| Open | What it shows |
| --- | --- |
| [Design](DESIGN.md) | The model and answers to brief §4 |
| [Work template](templates/1701-work.md) | What wf fills and what each worker hands back |
| [Grok-1 pack](pages/90.50.10.1701/05.01/PACK.md) and [hand-off draft](packs/GROK-1.md) | Fit the wf return path to this space |
| [Grok-2 pack](pages/90.50.10.1701/05.02/PACK.md) and [game brief](packs/GROK-2.md) | Build and test the playable HTML file |
| [Game check](reports/1701-05.02-CHECK.md) | Independent tests, expected failures, browser evidence, and the pending two-person play-test |
| [Hand steps](HAND-STEPS.md) | What the compute left to people or models |
| [Lessons](LESSONS.md) and [break log](BREAK-LOG.md) | What worked and how the model refused bad operations |

The live lab page is 90.50.10.1701. Each published pass carries a PACK.md, PROMPT.md, and RETURN-TEMPLATE.md. [Pass view](pages/90.50.10.1701/05.md) · [Page log](pages/90.50.10.1701/log.jsonl)

The Workshop MVP gate passed before the game was released. Both passes closed passed. [Workshop close at entry 45](pages/90.50.10.1701/log.jsonl#L45) · [Game close at entry 57](pages/90.50.10.1701/log.jsonl#L57)

The first solo candidate (05.03) closed failed after independent checks found history import and miss-cue defects. The 05.04 repair closed passed. Its 20 tests include three regressions for those defects. [Solo design](reports/1701-05.03-DESIGN.md) · [Repair check](reports/1701-05.04-CHECK.md) · [Original two-player download](https://github.com/Amalgamour/Workshop/blob/d9df6e4fe94c8cc48c9efbe4e3aa299ad5fc5d5e/space/game/index.html)

The 05.05 arcade candidate closed failed after Edge and a timing probe exposed two acceptance defects. Pass 05.06 carries both repairs plus physical home-row controls, challenge modes, and personal bests by mode. [05.05 check](reports/1701-05.05-CHECK.md) · [05.06 pack](pages/90.50.10.1701/05.06/PACK.md)

The 05.06 challenge candidate closed failed because the mode selection needs a clear start path and the right-hand arrows bypassed Reverse. The 05.07 repair covers both. The 05.04 download remains the latest accepted build. [05.06 check](reports/1701-05.06-CHECK.md) · [05.07 pack](pages/90.50.10.1701/05.07/PACK.md)
