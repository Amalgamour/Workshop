# Throwaway Workshop and Hemi Wars

The Workshop model built a one-file offline paddle game and then a solo version with Classic, Reverse and Rotated challenges. On GitHub, choose **Download raw file** and double-click the saved HTML in Windows. Pick a challenge and use **Serve** to start the countdown. In Classic, use the physical D/F positions for the left hand and J/K for the right. The on-screen diagram shows the directions for each mode.

Classic is first to seven punches. Timed Rally takes you through seven goals from 5 to 35 seconds. The side that missed serves next. Scored play adds 3% of base speed per hit. Tuning lets you try other rates. Scored history tracks the last ten sessions and keeps personal bests by mode. [Download Hemi Wars Classic](https://github.com/Amalgamour/Workshop/blob/d62a4ecd49e946ee91f98b135306c1f886a940d5/space/game/index.html)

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

The 05.06 challenge candidate closed failed because the mode selection needs a clear start path and the right-hand arrows bypassed Reverse. The 05.07 repair closed passed. [05.06 check](reports/1701-05.06-CHECK.md) · [05.07 check](reports/1701-05.07-CHECK.md)

The 05.08 play-test repair closed passed. Start once in scored or tuning play. Later rallies count down automatically. Hemi Wars Classic first-to-seven scoring is packed in 05.09. The separate animation page is 90.50.10.1703. [05.08 check](reports/1701-05.08-CHECK.md) · [Classic rules pack](pages/90.50.10.1701/05.09/PACK.md) · [Animation pack](pages/90.50.10.1703/05.01/PACK.md)

Both first Classic returns have been checked. The scoring pass and standalone animation pass closed failed. The two focused repairs are open before integration. [Scoring check](reports/1701-05.09-CHECK.md) · [Animation check](reports/1703-05.01-CHECK.md) · [Integration plan](reports/CLASSIC-ANIMATION-MERGE-DRAFT.md)

The two repairs closed passed. The two source builds supplied Classic scoring and the referee animation. The standalone referee demo is ready as an input to 05.11. [Classic check](reports/1701-05.10-CHECK.md) · [Animation check](reports/1703-05.02-CHECK.md) · [Integration pack](pages/90.50.10.1701/05.11/PACK.md)

The 05.11 integration passed the test suite, but an independent browser check found an early winner announcement and two stacked stages. 05.12 is the focused repair. [Integration check](reports/1701-05.11-CHECK.md) · [Repair pack](pages/90.50.10.1701/05.12/PACK.md)

Hemi Wars Classic 05.12 closed passed. The current download includes the skippable opening, one shared ring, punch cues, and the referee decision. [Release check](reports/1701-05.12-CHECK.md)

Player feedback and release polish go to the separate [Hemi Wars Classic polish intake](packs/HEMI-WARS-POLISH-INTAKE.md). [Workshop page 90.50.10.1704](pages/90.50.10.1704/05.md) holds the polish passes.

The [Classic sound cue sheet](reports/classic-sound/CUES.md) is the reference for match audio. [Sound page 90.50.10.1705](pages/90.50.10.1705/05.md) holds the first sealed preview pack.
