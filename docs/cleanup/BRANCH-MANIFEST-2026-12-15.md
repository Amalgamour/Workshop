# Branch manifest, 2026-12-15

Cleanup of remote branches in Amalgamour/Workshop. Approved by Matthew ("I already approved the clean up just do it").

- Remote branches before: **217**. Kept: **87**. Deleted: **130**. (Default branch: prima/build. There is no remote branch named `main`.)
- Backup bundle (all 217 branches as they were before any delete): `/workspace/backups/workshop-branches-2026-12-15/all-branches.bundle`
  - Copy: `/cursor/stores/store-2833f902-3344-488f-b225-6b17f9765e8b/backups/all-branches.bundle`
  - `git bundle verify` result: "The bundle records a complete history."
  - The bundle holds each branch as `refs/remotes/origin/<branch>`. prima/recovery in the bundle is at bedf852bec2164000b5d240a32be6127aab9bdd4 (before today's mining commits).
- **Restore one branch:** from a clone of the repo run
  `git fetch /workspace/backups/workshop-branches-2026-12-15/all-branches.bundle 'refs/remotes/origin/<branch>:refs/heads/<branch>'`
  then `git push origin <branch>`. (The short form `git fetch <bundle> <branch>:<branch>` does not work with this bundle, because the refs inside are stored under refs/remotes/origin/.) Tested on a scratch repo.
- Keep rules: main, workstation, every prima/* branch, research/reference, claude-design, loading, return, returns; the default branch; the head of every open PR; and the base branch of every open PR (deleting a base branch closes its PRs).
- Mining commits on prima/recovery (plain file copies, no merge): cb89df80e44c0b86824b900710a29fff59d3e157 (docs/tests/seqaddr-2026-12-15/) and bd735b135a628f4ab4360c1abec5ef972b77b3b1 (docs/tests/redraft-2026-12-15/).
- "commit(s) only on this branch" counts commits not reachable from any kept branch at the time of cleanup.

| Branch | Tip SHA | Last commit | Open PR | Decision | Reason |
|---|---|---|---|---|---|
| claude-build/cores-2026-12-09 | e3c4aee35cc7da7fa6fcab050636ac6d9a5f19b3 | 2026-12-09T14:19:34-06:00 | base of 3 PR(s) | KEEP | base branch of open PR(s) #69, #68, #39 (deleting it would close them) |
| claude-design | 97c6309af4b7995376455df3591ea1a86e78a019 | 2026-12-08T19:19:14-06:00 | - | KEEP | named keep list |
| cloud/0424-book-board-candidate-2026-11-29 | 57592276d9408de815e78f4810a0c2501fa63db3 | 2026-11-29T18:53:45Z | #6 | KEEP | head of open PR #6 |
| cloud/check-p4-2026-11-29 | 480123457552b4abd84dadd698390599a3ee63eb | 2026-11-29T18:42:43Z | #5 | KEEP | head of open PR #5 |
| cloud/check-p5-2026-11-29 | 3ccb3cf6b68f96dce23afc34c25b4d02af2fbdc0 | 2026-11-29T18:42:17Z | #4 | KEEP | head of open PR #4 |
| cloud/stage1-repack-kit-2026-11-29 | 13ac53e7e9c471a506740946dccc352e04d70225 | 2026-11-29T18:43:28Z | base of 1 PR(s) | KEEP | base branch of open PR(s) #4 (deleting it would close them) |
| cloud/stage2-spec-kit-2026-11-29 | 34220503f84391ece633b88c33030447e89c5279 | 2026-11-29T18:43:38Z | #3 | KEEP | head of open PR #3 |
| cloud/wf-why-first | 41049da960118b2de3979a59fe4413b0eeb55f8e | 2026-11-29T18:34:58Z | #2 | KEEP | head of open PR #2 |
| cursor/check-s1-crit10-0405-2026-12-09 | 1a9b873a6bfaf1febc6c7903be2497034711ceec | 2026-12-09T18:37:32Z | #36 | KEEP | head of open PR #36 |
| cursor/check-s1-framing-01-2026-12-09 | 8df701d12cba5e6e3679c32b7cdb981d35aa5d4a | 2026-12-09T17:00:12Z | #14 | KEEP | head of open PR #14 |
| cursor/check-s1-framing-02-2026-12-09 | d4bc1eb6bcb4ca93e8e7d76a98c09f9c02116c5e | 2026-12-09T17:19:39Z | #16 | KEEP | head of open PR #16 |
| cursor/check-s1-framing-03-2026-12-09 | 070996d672e39dbbaddf2393d679dbb4e4c117a5 | 2026-12-09T17:28:06Z | #18 | KEEP | head of open PR #18 |
| cursor/check-s1-framing-04-2026-12-09 | 64487fafd396b3cab822a085e9651240416e0d10 | 2026-12-09T17:35:30Z | #21 | KEEP | head of open PR #21 |
| cursor/check-s1-framing-05-2026-12-09 | 2441f02d00543382e8d49d52cd7883a9ac07cc48 | 2026-12-09T17:51:15Z | #23 | KEEP | head of open PR #23 |
| cursor/check-s1-framing-07-2026-12-09 | 307f2f96bca9879d4001fb930ce18362d139d7f4 | 2026-12-09T17:59:25Z | #25 | KEEP | head of open PR #25 |
| cursor/check-s1-framing-08-2026-12-09 | 76291977c2367cf64c6fef509cb7d4dcd737bfb7 | 2026-12-09T18:06:52Z | #27 | KEEP | head of open PR #27 |
| cursor/check-s1-framing-09-2026-12-09 | 85c7074dea1e45105ff79aaf37d393a089b83c18 | 2026-12-09T18:12:54Z | #29 | KEEP | head of open PR #29 |
| cursor/check-s1-framing-10-2026-12-09 | 726545e4803f99249ab930f79cdd0b254bbd6ab0 | 2026-12-09T18:23:36Z | #31 | KEEP | head of open PR #31 |
| cursor/check-s1-framing-11-2026-12-09 | a0bb7b8c8e3fadda3d78eb4c40ce57305fde4e91 | 2026-12-09T18:28:49Z | #33 | KEEP | head of open PR #33 |
| cursor/check-s1-set-02-2026-12-09 | 07a05722588e78a7809fd6d484131b2e28df84b8 | 2026-12-09T17:28:52Z | #19 | KEEP | head of open PR #19 |
| cursor/fenton-lab-plan-2026-12-09 | 65ef8d11263d09d8ad6424439328fd6cd6625c3b | 2026-12-09T18:32:14Z | #34 | KEEP | head of open PR #34 |
| cursor/prime-core-design-2026-12-15 | 3667847d609c7a8227ad916c081ac340a5dc7f58 | 2026-12-15T19:12:08Z | #68 | KEEP | head of open PR #68 |
| cursor/redraft-bench-notes-2026-12-15 | f90b9673d55b6b9cb278ce67292e52dd0921a47f | 2026-12-15T18:06:58Z | #70 | KEEP | head of open PR #70 |
| cursor/redraft-core-2026-12-15 | cb51cfb678ff9ed20a4ce925b1f05ff21fb3f557 | 2026-12-15T19:16:12Z | #69 | KEEP | head of open PR #69 |
| cursor/redraft-race2-base-2026-12-15 | 66d94f3614181c049b6345fedf538294eaa532c2 | 2026-12-15T18:41:45Z | base of 1 PR(s) | KEEP | base branch of open PR(s) #71 (deleting it would close them) |
| cursor/redraft-race2-r1-x | f19d0c994bb4c4967545c515ce8c728c5d3362f7 | 2026-12-15T18:47:29Z | #71 | KEEP | head of open PR #71 |
| cursor/repo-survey-2026-12-11 | c064955e8e0111ec331a87a5c9f496075a5fba8d | 2026-12-11T16:59:53Z | #65 | KEEP | head of open PR #65 |
| cursor/s1-crit10-0405-report-a48d | 3513b80f530b8fa71c52585c1e2c2c1823692784 | 2026-12-09T18:36:24Z | #35 | KEEP | head of open PR #35 |
| cursor/s1-framing-01-1bf8 | 3d7f2c2c459e499a1c86bbeb5546d9f436e4bff6 | 2026-12-09T16:57:56Z | #13 | KEEP | head of open PR #13 |
| cursor/s1-framing-02-report-a48d | 01a881d4f5bf94839809adc6c06e883190c1c133 | 2026-12-09T17:10:26Z | #15 | KEEP | head of open PR #15 |
| cursor/s1-framing-03-report-a48d | f1870a54652819609541137e992aa8341a3bbca1 | 2026-12-09T17:24:50Z | #17 | KEEP | head of open PR #17 |
| cursor/s1-framing-04-report-a48d | b2a5bf9c6553b6aa5ee260388b6876fe05abee2b | 2026-12-09T17:31:30Z | #20 | KEEP | head of open PR #20 |
| cursor/s1-framing-05-report-a48d | f3b8f7c943b81b5e075e93403ff21f0f053069c3 | 2026-12-09T17:47:23Z | #22 | KEEP | head of open PR #22 |
| cursor/s1-framing-06-report-a48d | 4ab2761e1d42c83b53536c694f0ffb44aa73a928 | 2026-12-09T17:55:52Z | #24 | KEEP | head of open PR #24 |
| cursor/s1-framing-08-report-a48d | 51117cea304809e4d4767503db562eafb587aac2 | 2026-12-09T18:03:56Z | #26 | KEEP | head of open PR #26 |
| cursor/s1-framing-09-report-a48d | e2a0f35fa8113706ac5c83ab2e917bf6e91b226f | 2026-12-09T18:09:31Z | #28 | KEEP | head of open PR #28 |
| cursor/s1-framing-10-report-a48d | 287de62bf209ec2450e3ff4602c2577fa0e728d8 | 2026-12-09T18:20:24Z | #30 | KEEP | head of open PR #30 |
| cursor/s1-framing-11-report-a48d | ca218db034634ad0b588486c620708691e312f59 | 2026-12-09T18:26:42Z | #32 | KEEP | head of open PR #32 |
| cursor/s1-set-01-02-report-a5dd | 04bc4357673f03f049c86c8510a0e867752c7b1c | 2026-12-09T16:50:31Z | #12 | KEEP | head of open PR #12 |
| cursor/s1-set03-0424-report-2026-12-09 | a1cf60632b8deb9972d879930a5c52e4d635ceee | 2026-12-09T18:44:32Z | #37 | KEEP | head of open PR #37 |
| cursor/stage2-cores-2026-12-09 | 06a75717687a097686251e6c04cec28207bdae7b | 2026-12-09T20:09:23-06:00 | #39 | KEEP | head of open PR #39 |
| cursor/stage2-cores-review-2026-12-09 | 4bd0ff66eac5d1428ddc47efa3ad1cd6fc56acb5 | 2026-12-10T00:12:20Z | #40 | KEEP | head of open PR #40 |
| cursor/wf-work-session-2026-12-09 | 180d292ad50fed8731697539d3bbaed93e930c5f | 2026-12-10T02:00:24Z | #38 | KEEP | head of open PR #38 |
| cursor/wm-research-2026-12-09 | 8827b915befd1e2031049654bb3082734df2d974 | 2026-12-09T20:05:40-06:00 | #41 | KEEP | head of open PR #41 |
| cursor/ws-tui-core-loop-2026-12-15 | b52617fc94982f14a53dd7b4b858ee5276ecab48 | 2026-12-15T17:26:12Z | #67 | KEEP | head of open PR #67 |
| cursor/ws-tui-step1 | 7c21f6e772d8f0b635a63f601189f9e7396a64c4 | 2026-12-14T16:11:10Z | #66 | KEEP | head of open PR #66 |
| firesale/doc-audit-2026-12-10 | 277737fbf4fe1a4acd38cecb176cb2aa2651ba8a | 2026-12-10T05:28:40Z | #46 | KEEP | head of open PR #46 |
| firesale/live-board-elevate-count-2026-12-10 | bfb88bb7fd8286510c2d4db02a675135265963bb | 2026-12-10T09:45:01Z | #61 | KEEP | head of open PR #61 |
| firesale/live-board-first-pass-holder-2026-12-10 | 65ff09df95573a9a70a2f497c959890fa7f412d9 | 2026-12-10T09:33:13Z | #60 | KEEP | head of open PR #60 |
| firesale/live-board-grant-count-2026-12-10 | e0af6c661e2262f01e5e4f145a6c54acdba9121a | 2026-12-10T09:46:43Z | #62 | KEEP | head of open PR #62 |
| firesale/live-board-latest-pass-holder-2026-12-10 | a845bea019362324723b17f30c753c7dd619dc2e | 2026-12-10T09:22:56Z | #59 | KEEP | head of open PR #59 |
| firesale/live-board-person-count-2026-12-10 | 11f9f2f1e34dde2d70394ba38b9c6d5255b9049c | 2026-12-10T09:56:38Z | #63 | KEEP | head of open PR #63 |
| firesale/live-board-tool-count-2026-12-10 | cab2255fa69dcb90e7a67ba3b5345f6fb3d4a3fd | 2026-12-10T09:58:59Z | #64 | KEEP | head of open PR #64 |
| firesale/morning-reading-2026-12-10 | 0bc0ad20a19c926e83ed4916209c9ba61c809eea | 2026-12-10T05:48:55Z | #56 | KEEP | head of open PR #56 |
| firesale/newcomer-walkthrough-2026-12-10 | 673e7029c95dcfafbe001810c418ac946140f7eb | 2026-12-10T05:40:32Z | #53 | KEEP | head of open PR #53 |
| firesale/page-kinds-2026-12-10 | 3ef645d3bd966a2ae67126ca9dee59c6a1a55a19 | 2026-12-10T05:38:20Z | #51 | KEEP | head of open PR #51 |
| firesale/parked-questions-2026-12-10 | 2b235892b323e722d77302592225eb0f833896a2 | 2026-12-10T05:53:33Z | #57 | KEEP | head of open PR #57 |
| firesale/pong-spike-2026-12-10 | c8602abefaeebf5905e7618cbfb83edaac575893 | 2026-12-10T05:28:38Z | #45 | KEEP | head of open PR #45 |
| firesale/research-wording-2026-12-10 | 6e6649188c8989e57d8af2877d273fd71e7c71fd | 2026-12-10T05:58:18Z | #58 | KEEP | head of open PR #58 |
| firesale/stage1-checklist-2026-12-10 | b6084dcee20c2b53dfc9d6f8e9fa24bb8406ee71 | 2026-12-10T05:40:36Z | #52 | KEEP | head of open PR #52 |
| firesale/stage2-plan-2026-12-10 | d132c9b4ad3c2c83accf3498264e295b40f9cd5e | 2026-12-10T05:20:11Z | #43 | KEEP | head of open PR #43 |
| firesale/stage2-plan-check-2026-12-10 | ea21577a54028fa050ddd20668e20344ac709905 | 2026-12-10T05:31:38Z | #48 | KEEP | head of open PR #48 |
| firesale/stage4-5-framing-2026-12-10 | af646ef189d4f4067d6e23aa9edee8e98bc08b59 | 2026-12-10T05:35:34Z | #49 | KEEP | head of open PR #49 |
| firesale/storage-crash-tests-2026-12-10 | 307c75fd60f25a8d207b885b1616dc33a36b7edf | 2026-12-10T05:44:30Z | #54 | KEEP | head of open PR #54 |
| firesale/storage-research-2026-12-10 | ba2e84af75cc016658a675670aff84d3ea1b02e6 | 2026-12-10T05:19:58Z | #42 | KEEP | head of open PR #42 |
| firesale/wf-hostile-2026-12-10 | 60a3c9422065966b5b02abac617026e5cd1fd618 | 2026-12-10T05:36:04Z | #50 | KEEP | head of open PR #50 |
| firesale/wf-source-map-2026-12-10 | 3d201190e368e4429230669a41dda45ef6e644a1 | 2026-12-10T05:29:10Z | #47 | KEEP | head of open PR #47 |
| firesale/why-collector-2026-12-10 | e154d06d43a13cd7a410e0ffbb589777f35c1bbf | 2026-12-10T05:22:22Z | #44 | KEEP | head of open PR #44 |
| firesale/why-collector-review-2026-12-10 | db038b2e688f304b8f41a405083fcf02f1b9bd4d | 2026-12-10T05:46:02Z | #55 | KEEP | head of open PR #55 |
| gbtest/subprime-plan-2026-12-08 | b31fc930ef076a21d7c7c998c605687d174107ab | 2026-12-08T18:14:56Z | #7 | KEEP | head of open PR #7 |
| gbtest/wf-design-test-2026-12-08 | ed93bd1753edc6afcd3e9616cb5a86bdcff26348 | 2026-12-08T20:14:51Z | #9 | KEEP | head of open PR #9 |
| gbtest/wf-rewrite-2026-12-08 | 2a1e01145434f0348d71e6874f95132dab654b5b | 2026-12-08T20:13:03Z | #8 | KEEP | head of open PR #8 |
| gbtest/wf-sublead-test-2026-12-09 | 042026ee485a63cc7b039471777392bb125ab7d1 | 2026-12-09T16:42:31Z | #11 | KEEP | head of open PR #11 |
| loading | 97c6309af4b7995376455df3591ea1a86e78a019 | 2026-12-08T19:19:14-06:00 | - | KEEP | named keep list |
| pass/90.50.10.0423.05.03 | d8d047d7ec2d4af3e483e97dbfe29a5744bc8d7d | 2026-11-25T14:57:08-06:00 | base of 1 PR(s) | KEEP | base branch of open PR(s) #6 (deleting it would close them) |
| prima/build | 97c6309af4b7995376455df3591ea1a86e78a019 | 2026-12-08T19:19:14-06:00 | base of 9 PR(s) | KEEP | default branch (also prima/*) |
| prima/recovery | bd735b135a628f4ab4360c1abec5ef972b77b3b1 | 2026-12-15T13:52:36-06:00 | base of 1 PR(s) | KEEP | prima/* branch |
| prima/wf-agents-hash | c224329333987bb7fc27ea0037222a5f5a8059e3 | 2026-11-19T10:34:08-06:00 | - | KEEP | prima/* branch |
| prima/wf-board-dev | 193da07cec151ee70e91c60cc3ae41f882728f9d | 2026-11-18T14:58:47-06:00 | - | KEEP | prima/* branch |
| prima/wf-harden-dev | 2b5a7efab70b5c72b89e262fc605d045bee4bd34 | 2026-11-19T09:43:16-06:00 | - | KEEP | prima/* branch |
| prima/wf-merge-rehearsal | 52d35db09280cd530bdd3492f4f1be2eb3e0605b | 2026-11-19T09:30:26-06:00 | - | KEEP | prima/* branch |
| prima/wf-q14-draft | 5b14a7c4a3bcb7cef606be4247963d742d1ddf20 | 2026-11-19T09:40:15-06:00 | - | KEEP | prima/* branch |
| research/reference | 5ae290feb0cd50cd0ea7b2d448fa11a9a24bcd19 | 2026-12-13T00:35:04Z | - | KEEP | named keep list |
| return | 97c6309af4b7995376455df3591ea1a86e78a019 | 2026-12-08T19:19:14-06:00 | - | KEEP | named keep list |
| returns | 85aa65f29f5479565301cbbdd77d8514b3fe8c47 | 2026-11-30T15:58:20-06:00 | - | KEEP | named keep list |
| workflow | f8ae386366dd5f06c3e5e0380594bd5c77d6dccb | 2026-12-08T22:56:18Z | base of 27 PR(s) | KEEP | base branch of open PR(s) #38, #37, #36, #35, #33, #32, #31, #30, #29, #28, #27, #26, #25, #24, #23, #22, #21, #20, #19, #18, #17, #16, #15, #14, #13, #12, #11 (deleting it would close them) |
| workstation | 24751760306928b9ca3c59aafe54c8a0fd0e266d | 2026-12-15T19:31:02Z | base of 2 PR(s) | KEEP | named keep list |
| bench | a95cdd18b2b39553dc5c7cdd07eb49f39bf663e7 | 2026-12-13T23:48:30Z | - | DELETED | 10 commit(s) only on this branch; saved in bundle |
| checker1/check-and-draft-2026-11-29 | 6636ec7243375fabe89d86d5a02b335d61c34d9e | 2026-11-29T19:27:44-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| checker1/check-and-pack-2026-11-29 | 00e9c3016e19a4bd270d3b03c46bde9e045932d7 | 2026-11-29T15:34:01-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| checker1/merge-pack-2026-11-30 | f5d07186e1ce292476f7a2dce3f1ab1f3e39e78c | 2026-11-30T11:36:50-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| checker1/p3-pack-2026-11-30 | f367bf2acfc5eadde58bde3b391f671bcb3665c6 | 2026-11-30T14:26:51-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| claude | bcaaee8c3c1f384dffb96accc47d52433f4da2c8 | 2026-11-11T12:45:18-06:00 | - | DELETED | 53 commit(s) only on this branch; saved in bundle |
| claude-build/core-design-v16-2026-12-01 | ad6ea3ee557d755b39fcd637154f1885d7a928d7 | 2026-12-01T11:25:36-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| claude-build/core-design-v4-2026-11-30 | 285a17a9aa0da11fca5c77f1022c2205346d5835 | 2026-11-30T16:58:54-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| claude-build/face06-handoff-2026-12-02 | 07d0b3988ce724b7377c7d653d70d2fa22b51bf1 | 2026-12-02T15:22:22-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| claude-build/guardian-layer-review-2026-11-30 | 1f98f14f84c5bf3c719c998387e4e3cf86757af3 | 2026-11-30T10:24:31-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| claude-build/project-management-design-2026-11-28 | 2603c19031b2b25bc1eec27d6db9c83bbeaf1b98 | 2026-11-29T14:32:08-06:00 | - | DELETED | 3 commit(s) only on this branch; saved in bundle |
| claude-build/seqql-proposal-2026-12-02 | bfea0cb6b87815739b2979693491f35c238ef932 | 2026-12-02T10:48:34-06:00 | - | DELETED | 3 commit(s) only on this branch; saved in bundle |
| claude-build/signin-core-2026-11-30 | 37e2da7dbdc7bfb896992575be1ea555334c0a9a | 2026-12-01T11:21:28-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| claude-build/template-fields-2026-11-29 | 9fee543fcc2a4dbf99c0ee0c359e1b6be6b38d07 | 2026-11-29T14:40:22-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| claude-build/template-fields-cites-2026-11-29 | 5529c4f48038656407429e2f1e8dd323be070847 | 2026-11-29T16:21:57-06:00 | - | DELETED | 4 commit(s) only on this branch; saved in bundle |
| cleanup/cloud-salvage-2026-11-28 | 9f79891f1ab9a73c68006b76f4da3391659dcdfb | 2026-11-28T17:23:07Z | - | DELETED | 66 commit(s) only on this branch; saved in bundle |
| cloud/0423-0504-candidate-2026-11-29 | 44ffb16396741b452577e014c3c6a0c67f92bcd6 | 2026-11-29T19:42:32Z | - | DELETED | all commits already on kept branches |
| cloud/stage-page-spaces | a9c351a5d799b015d0dafc0d00bdc443580fae49 | 2026-11-29T17:46:33Z | - | DELETED | 4 commit(s) only on this branch; saved in bundle |
| cloud/wf-withdraw-why-2026-11-29 | b382c7c5debf274502d1d1f9371815f37915eb96 | 2026-11-29T18:54:06Z | - | DELETED | all commits already on kept branches |
| codex-2/0424-01 | 39018905ea22ca408c119715d1f1cc0fba7746dc | 2026-12-08T13:01:36-06:00 | - | DELETED | 7 commit(s) only on this branch; saved in bundle |
| codex-2/0427-01 | f4b0c6d47dd6e2d0da290823278555217a81936c | 2026-12-08T13:59:48-06:00 | - | DELETED | 7 commit(s) only on this branch; saved in bundle |
| codex-2/intro-01 | 94c3188192cf059186e41d6a6dd96be1ae5b5519 | 2026-12-07T09:16:54-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| codex/0701-lab-0408/grok-1 | b7ae881f29d567c1a3b250b4a84998c316dbcdc6 | 2026-11-29T12:54:01-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| codex/0701-lab-0408/grok-2 | 6c8de695afaefb2a8cde5bef6ebb7b182c29db63 | 2026-11-28T12:13:27-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| codex/0701-lab-0408/lead | ff35c3bc050bb71dc4399ccc02bbfc82dce217cb | 2026-11-29T13:14:00-06:00 | - | DELETED | 5 commit(s) only on this branch; saved in bundle |
| codex/0701-lab-0408/page | 91370099c9ba8dc245f12aaa885e21787467d223 | 2026-11-29T13:13:13-06:00 | - | DELETED | 71 commit(s) only on this branch; saved in bundle |
| codex/work | 97c6309af4b7995376455df3591ea1a86e78a019 | 2026-12-08T19:19:14-06:00 | - | DELETED | all commits already on kept branches |
| collab/int-levels-2026-12-14 | 6021e6f1811aecf130a6a066277408db94758fde | 2026-12-14T15:30:23Z | - | DELETED | 5 commit(s) only on this branch; saved in bundle |
| collab/int-levels-handout-2026-12-14 | 7da233f1546f3f19bc5879830a4e0a38d52faebb | 2026-12-14T15:35:31Z | - | DELETED | 4 commit(s) only on this branch; saved in bundle |
| collab/workstation-claude-2026-12-10 | e589e38142e7e8a55da563abf3e691c7865e844e | 2026-12-10T16:30:29-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| collab/workstation-inputs-2026-12-10 | 97807afe3fd02e05ddc2c80c3b938034cf218b76 | 2026-12-10T16:35:25-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| cursor/build | 709b9734bc74a4e6ef692e17667e7cac5fba16fd | 2026-11-16T10:11:59-06:00 | - | DELETED | 54 commit(s) only on this branch; saved in bundle |
| cursor/clay-experience-research-2026-12-10 | b45a79e6e0f9cd19d1724dec1629ec55114d04a3 | 2026-12-10T23:36:36Z | - | DELETED | 12 commit(s) only on this branch; saved in bundle |
| cursor/layered-intelligence-combined-2026-12-10 | 7e165e6d6544cdd5e65b2a2c998957fee27bc8a2 | 2026-12-10T23:23:58Z | - | DELETED | 11 commit(s) only on this branch; saved in bundle |
| cursor/layered-intelligence-design-2026-12-10 | 4cdac81c54d00158900746348f25a883d7d27c14 | 2026-12-10T23:20:07Z | - | DELETED | 10 commit(s) only on this branch; saved in bundle |
| cursor/layered-intelligence-inputs-2026-12-10 | 39f620cda8e433b16918ea43aa20ff8a8cb228db | 2026-12-10T17:18:25-06:00 | - | DELETED | 9 commit(s) only on this branch; saved in bundle |
| cursor/layered-intelligence-labs-2026-12-10 | e0aa093fdc95a8c23288c7fdf384ce89be4a3fa1 | 2026-12-10T23:40:43Z | - | DELETED | 13 commit(s) only on this branch; saved in bundle |
| cursor/layered-intelligence-team-2026-12-10 | 998b300bacf7d4b5165b669a7b0357bfbf5aa394 | 2026-12-10T23:18:54Z | - | DELETED | 10 commit(s) only on this branch; saved in bundle |
| cursor/layered-labs-check-2026-12-10 | 395f78d36503c6e2efea773dda16bfdede073668 | 2026-12-10T23:43:54Z | - | DELETED | 14 commit(s) only on this branch; saved in bundle |
| cursor/race3-seqaddr-meta-35c6 | 8faf08e99527556b9b386e08c16762686170fc1c | 2026-12-15T19:31:22Z | - | DELETED | 2 commit(s) only on this branch; saved in bundle; TASK.md and SOURCE-LIST.md mined to docs/tests/seqaddr-2026-12-15/meta/ (cb89df80) |
| cursor/race3-seqaddr-notes | cc92634a3c4f9e0876771af3553a3abbcf58d66b | 2026-12-15T13:37:07-06:00 | - | DELETED | 4 commit(s) only on this branch; saved in bundle; notes mined to docs/tests/seqaddr-2026-12-15/notes/ (cb89df80) |
| cursor/race3-seqaddr-s1 | dc25e8098f464c7cb7521072397b1e6797bcf512 | 2026-12-15T19:38:18Z | - | DELETED | 6 commit(s) only on this branch; saved in bundle; drafts and return mined to docs/tests/seqaddr-2026-12-15/writer-a/ (cb89df80) |
| cursor/race3-seqaddr-s1-35c6 | 09da0393d48c5688db939a6ff513a3500fbf1999 | 2026-12-15T19:33:38Z | - | DELETED | 3 commit(s) only on this branch; saved in bundle; stray session, not mined (as instructed) |
| cursor/race3-seqaddr-s2 | f0e54f91ae482b0a22dde79eaed2ecb1aa30d3b0 | 2026-12-15T19:38:09Z | - | DELETED | 4 commit(s) only on this branch; saved in bundle; drafts mined to docs/tests/seqaddr-2026-12-15/writer-b/ (cb89df80) |
| cursor/race3-seqaddr-s2-35c6 | 8e037a0d33524c847bc92d5140039345314e9865 | 2026-12-15T19:33:12Z | - | DELETED | 3 commit(s) only on this branch; saved in bundle; stray session, not mined (as instructed) |
| cursor/race3-seqaddr-score | 44f9454ec0a8bb77b8a60ae51dc66118b0142506 | 2026-12-15T19:40:05Z | - | DELETED | 4 commit(s) only on this branch; saved in bundle; mined to docs/tests/seqaddr-2026-12-15/ (commit cb89df80e44c0b86824b900710a29fff59d3e157) |
| cursor/redraft-bench-compare-2026-12-15 | d668791c55384977833d3e67e8b6eecdfb4622f8 | 2026-12-15T18:07:11Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle; bench/redraft mined to docs/tests/redraft-2026-12-15/bench-redraft/ (bd735b13) |
| cursor/redraft-race-compare-2026-12-15 | 06434c7c3aaa9cf06453ca00f0bb0fad6731b28c | 2026-12-15T18:27:01Z | - | DELETED | 3 commit(s) only on this branch; saved in bundle; bench/redraft mined to docs/tests/redraft-2026-12-15/bench-redraft/ (bd735b13) |
| cursor/redraft-race-w1-2026-12-15 | 2dcc371765596405e22a4b4702fd0913a88ca865 | 2026-12-15T18:25:02Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle; its Clay draft 03 is identical to bench-redraft/race/draft-03-Y.md (mined); no bench/redraft folder |
| cursor/redraft-race-w2-2026-12-15 | dc865c3684271bd88ca87badafc18237de66c5b8 | 2026-12-15T18:24:54Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle; its Clay draft 03 is identical to bench-redraft/race/draft-03-X.md (mined); no bench/redraft folder |
| cursor/redraft-race2-method-2026-12-15 | 986b4ad8c611eecb945c920a1590cf721ae33960 | 2026-12-15T19:09:21Z | - | DELETED | 5 commit(s) only on this branch; saved in bundle; bench/redraft mined to docs/tests/redraft-2026-12-15/bench-redraft/ (bd735b13) |
| cursor/redraft-race2-plan-2026-12-15 | 4d974d3e272b1d5d4433af3b5c06d7f3f1df57f5 | 2026-12-15T19:02:05Z | - | DELETED | 6 commit(s) only on this branch; saved in bundle; bench/redraft mined to docs/tests/redraft-2026-12-15/bench-redraft/ (bd735b13) |
| cursor/redraft-race2-r1-y | 53d286149bad6501717fae2fc30d57b6b8f59c70 | 2026-12-15T18:46:24Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle; round files mined to docs/tests/redraft-2026-12-15/race2-rounds/r1-y/ (bd735b13) |
| cursor/redraft-race2-r2-blind | 5ec29fa40744792f3ad0077543fa5ee6f600c349 | 2026-12-15T13:07:05-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle; round files mined to docs/tests/redraft-2026-12-15/race2-rounds/r2-blind/ (bd735b13) |
| cursor/redraft-race2-r2-x | 374e3dcc86ca4f286fb0b98bebfd8a8bfd923295 | 2026-12-15T19:06:33Z | - | DELETED | 4 commit(s) only on this branch; saved in bundle; round files mined to docs/tests/redraft-2026-12-15/race2-rounds/r2-x/ (bd735b13) |
| cursor/redraft-race2-r2-y | bba325f709b388e3bb7b2ed5dca33a06f375da9b | 2026-12-15T19:06:16Z | - | DELETED | 4 commit(s) only on this branch; saved in bundle; round files mined to docs/tests/redraft-2026-12-15/race2-rounds/r2-y/ (bd735b13) |
| cursor/redraft-race2-r2base-x | 85c8ab80dd5dca9ebed43283541e040d858bfa95 | 2026-12-15T19:02:20Z | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| cursor/redraft-race2-r2base-y | e06fe8abe7fab21327a31e577dbc3abb023ea8b7 | 2026-12-15T19:02:22Z | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| cursor/redraft-race2-source-2026-12-15 | 1d4f98321eecadc6c162c45ed90ecbed6e0ad72b | 2026-12-15T12:32:50-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle; bench/redraft mined to docs/tests/redraft-2026-12-15/bench-redraft/ (bd735b13) |
| cursor/redraft-tool-2026-12-15 | 367b6b8cac194446a0a5db783c855efe327f741c | 2026-12-15T18:19:07Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle; bench/redraft mined to docs/tests/redraft-2026-12-15/bench-redraft/ (bd735b13) |
| cursor/template-grammar-2026-12-11 | e17d55c7fef8dd2e6cc9c505e5f3986ddcbef04c | 2026-12-11T16:56:05Z | - | DELETED | 14 commit(s) only on this branch; saved in bundle |
| cursor/work-1 | 1351d00aa025c4e162b9ea32a6852081711b0398 | 2026-12-12T22:40:23Z | - | DELETED | 5 commit(s) only on this branch; saved in bundle |
| cursor/work-2 | 24e610472fc77564f7e39449f583c3c7ce0853b8 | 2026-12-13T23:31:40Z | - | DELETED | 5 commit(s) only on this branch; saved in bundle |
| cursor/work-3 | 97c6309af4b7995376455df3591ea1a86e78a019 | 2026-12-08T19:19:14-06:00 | - | DELETED | all commits already on kept branches |
| cursor/workshop-core-layered-2026-12-10 | 1534052cfce2a5b00f1fac57c126fb3fc43ca326 | 2026-12-10T23:42:28Z | - | DELETED | 13 commit(s) only on this branch; saved in bundle |
| cursor/workstation-build-a-2026-12-10 | 778449793379d5345ae68e11811c88f3491fe76d | 2026-12-10T22:43:20Z | - | DELETED | 5 commit(s) only on this branch; saved in bundle |
| cursor/workstation-check-2026-12-10 | ee5ac46db45f0e90fbe04e981f74e714bb3e6132 | 2026-12-10T22:45:20Z | - | DELETED | 6 commit(s) only on this branch; saved in bundle |
| cursor/workstation-core-2026-12-10 | 6df49dcba131c32b98cf6399abe2c66061306a98 | 2026-12-10T22:37:05Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| cursor/workstation-demo-2026-12-10 | 5621a97e45d40ee518dc24eaf2f22aee2f04b9c6 | 2026-12-10T22:40:51Z | - | DELETED | 3 commit(s) only on this branch; saved in bundle |
| cursor/workstation-design-2026-12-10 | 5358bdf35859efa45462439aaf1c182630705980 | 2026-12-10T22:43:00Z | - | DELETED | 5 commit(s) only on this branch; saved in bundle |
| cursor/workstation-research-2026-12-10 | 3a408abb760287ba77d3f98523567f76af226c5e | 2026-12-10T22:43:27Z | - | DELETED | 5 commit(s) only on this branch; saved in bundle |
| cursor/workstation-team-2026-12-10 | 2e18dd4fa0c739427f52d325417098dc6e27880d | 2026-12-10T22:46:15Z | - | DELETED | 7 commit(s) only on this branch; saved in bundle |
| cursor/ws-core-a-board-35c6 | e55e2c1db1f863e3265f3f5f36d3231dbe70c99a | 2026-12-15T17:20:26Z | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| cursor/ws-core-b-loop-35c6 | ae3117fe6824d10d2ddaa0af2d2ce4489c6399a9 | 2026-12-15T17:19:32Z | - | DELETED | 3 commit(s) only on this branch; saved in bundle |
| cursor/ws-core-loop-work-35c6 | 046510a65f2a34b1114740bb99b73a9069ad3680 | 2026-12-15T17:19:09Z | - | DELETED | all commits already on kept branches |
| cursor/wstat-core-2026-12-10 | 3587315aa84bea9f5e3328c6ba57944b61eb8ab3 | 2026-12-10T23:38:55Z | - | DELETED | 8 commit(s) only on this branch; saved in bundle |
| design/int-levels | 369ba33663601f39fd906810668ce64d499a6cef | 2026-12-14T15:35:31Z | - | DELETED | 8 commit(s) only on this branch; saved in bundle |
| docs/master-directory-2026-11-28 | 38826ddea7ef265245fe54f7e2735ce1e7eb7261 | 2026-11-28T17:05:33Z | - | DELETED | all commits already on kept branches |
| gbtest/stage1-planner-2026-12-09 | 562311c29c0ec6f3f2782a8214c876214e320c87 | 2026-12-09T18:46:24Z | - | DELETED | 17 commit(s) only on this branch; saved in bundle |
| gbtest/wf-build-2026-12-08 | f8ae386366dd5f06c3e5e0380594bd5c77d6dccb | 2026-12-08T22:56:18Z | - | DELETED | all commits already on kept branches |
| gbtest/wm-demo-01 | 2335a16b87b11fc05395517864a34f1af1220013 | 2026-12-08T10:46:39-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| grok3/0404-guard-2026-11-30 | 8ad5bcd271304d223c6763e8e444c8343f6507c8 | 2026-12-09T16:49:35Z | - | DELETED | 3 commit(s) only on this branch; saved in bundle |
| grok3/0427-local-clock-2026-12-08 | 614ed8d25061e15150335921fa47a643b9a5a2e2 | 2026-12-08T13:47:57-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| grok3/done-when-once-2026-11-29 | 9320ba1e3142df791271ca9c81689614d5536421 | 2026-11-29T19:10:09-06:00 | - | DELETED | all commits already on kept branches |
| grok3/wf-v5-strict-why-2026-11-29 | ef3c5d5ce154d183e385ed2d84ae64e8d35ff407 | 2026-11-29T15:13:52-06:00 | - | DELETED | all commits already on kept branches |
| grok3/wf-why-first-impl-2026-11-29 | 2d2885325184a2cd8053811e15480f5e001c2354 | 2026-11-29T13:47:26-06:00 | - | DELETED | all commits already on kept branches |
| grok4/0423-old-tests-under-lock-2026-11-29 | 5d37e990f3688a0817837f9473569f45bd9b9c73 | 2026-11-29T15:25:35-06:00 | - | DELETED | all commits already on kept branches |
| grok4/pack-hook-2026-11-29 | 81647203cc2f8339935cc17dc98c1d7da50ca3e0 | 2026-11-29T19:11:03-06:00 | - | DELETED | all commits already on kept branches |
| grok4/wf-pack-only-role-2026-11-29 | 14f8adbda322e1dfbc6a8b6c1fb962d1d526afbf | 2026-11-29T13:50:51-06:00 | - | DELETED | all commits already on kept branches |
| grok5/0408-board-withdrawn-2026-11-30 | ce97a82673716ac34b51595040170b9c95b4339a | 2026-11-30T16:47:32-06:00 | - | DELETED | 4 commit(s) only on this branch; saved in bundle |
| grok5/0424-board-labels-2026-12-08 | 55aec56e6788f719e0663ef4e8eddf74a43854c6 | 2026-12-08T11:11:36-06:00 | - | DELETED | all commits already on kept branches |
| grok5/0424-book-board-2026-11-30 | bc8308b8b398e001b561abf1fc4179d0ca8923a0 | 2026-11-30T14:46:46-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| grok5/merge-lines-2026-11-30 | 3a88c649a3a83b3612286597b095be50fa5fa5c8 | 2026-11-30T12:11:22-06:00 | - | DELETED | all commits already on kept branches |
| grok5/withdrawn-hash-note-2026-11-29 | bed3498393f644eb4f603d5a32d41fe093559ce6 | 2026-11-29T19:09:49-06:00 | - | DELETED | all commits already on kept branches |
| grok5/withdrawn-render-2026-11-29 | 4903a109da3bf1d21fdb8d4e8ae89ffccf4e241f | 2026-11-29T15:16:28-06:00 | - | DELETED | all commits already on kept branches |
| grok5/withdrawn-status-and-lab-why-2026-11-29 | 120ec19436db5127597be2f373bd4ded7a750887 | 2026-11-29T13:43:59-06:00 | - | DELETED | all commits already on kept branches |
| intro | 812b2478c8a0340de2e0e784d2b1c7689adc29bc | 2026-12-07T13:51:45-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| lab/world-game | a43df936a9839daa6fb85f1145b76e71c440806d | 2026-12-13T23:42:39Z | - | DELETED | 10 commit(s) only on this branch; saved in bundle |
| packs | 4da3f2af03771456588964e82ff2762e93f69716 | 2026-12-09T12:45:15-06:00 | - | DELETED | 199 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0405.05.01 | 8292cce2f1749dcad813ccaa3a2273ae9dc7af8e | 2026-12-09T18:32:52Z | - | DELETED | 3 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0413.05.01 | acc175f583e96f68c431424759ed9a5e6f4564bf | 2026-12-09T17:07:39Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0413.05.02 | 16d338eb1530bc7f0528e0a74237769160ad593a | 2026-12-09T17:09:01Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0416.05.01 | e07cf4261a9081aabdb00f3edf4a67d9622187d2 | 2026-11-23T13:54:35-06:00 | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0419.05.02 | b8b1d2da410acfca751948f5ae364a2b83257443 | 2026-11-23T13:38:49-06:00 | - | DELETED | all commits already on kept branches |
| pass/90.50.10.0424.05.04 | c574cdce971a5bc622e1dd8c9969c1f1c91bbc6d | 2026-12-09T18:43:58Z | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.01 | a51abb94730b1f8f3d1343580cc6cd545c3eb883 | 2026-12-09T16:57:23Z | - | DELETED | 143 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.02 | 80cef802910f86128f5f6a5eaa5fb45b3831aeb2 | 2026-12-09T17:09:54Z | - | DELETED | 151 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.03 | 911eba82553a2083f1df0f5349ca53975d7944ca | 2026-12-09T17:24:20Z | - | DELETED | 4 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.04 | 0804ab0c222caacb3d9d930a75cda0270762c0fd | 2026-12-09T17:31:01Z | - | DELETED | 3 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.05 | ee6ebdfada2737f4a5847b3bcc4888210ae5477b | 2026-12-09T17:45:09Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.07 | 9cceca98a547d7ad065a5b77315dc5c6b7aa617b | 2026-12-09T17:55:04Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.08 | 742a69ac16b4274f83b08ea4e5587777783399b3 | 2026-12-09T18:03:10Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.09 | adba000ef9674fb13dd0b08e9e8ef13e984fdbf8 | 2026-12-09T18:08:57Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.10 | 8cf3f6f7ef3f10a8d6dc57cbc059815802279385 | 2026-12-09T18:19:51Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| pass/90.50.10.0498.05.11 | 0f96a80f1cbd44e9a14c65b5ded6e5c9ae6b29fb | 2026-12-09T18:26:10Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| plan/codex-sublead-2026-11-28 | 4a27c17916be4838a25bc1d171cc1b08b3b3a22c | 2026-11-28T17:40:26Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| plan/stage1-status-2026-11-28 | fe85e57e23248f53fc556208b5b24b2aa61f1cbe | 2026-11-28T17:25:44Z | - | DELETED | 2 commit(s) only on this branch; saved in bundle |
| reference/lib-build | cce5d257679cad8a9366cb4090483749d5800e0e | 2026-11-18T14:05:10-06:00 | - | DELETED | 137 commit(s) only on this branch; saved in bundle |
| research/composer-lang-core-2026-11-28 | be9eafeb1d70af7c2c16e5bd318be2d30d4ba202 | 2026-11-28T16:55:21Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| research/grok45-lang-core-2026-11-28 | 395565e0218870a61387489b6f54eb3bf3eed939 | 2026-11-28T16:53:20Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| research/grok47-lang-core-2026-11-28 | 9bb8f0a3332fdf9c2bf995dce1133d80156b5549 | 2026-11-28T17:04:02Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| review/codex-batch1-2026-11-28 | a4ef4fb1d03c016a01200c86b67b10e4b440e26e | 2026-11-28T17:06:53Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| spec/wf-sublead-pyramid-2026-11-28 | e8db946614c8d14b8f55c1adb0bb32b669285849 | 2026-11-28T17:42:45Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| spec/wf-sublead-pyramid-2026-11-28-b | 0eab19d6b5dbf0e1453503233adf60898c46a04b | 2026-11-28T17:54:40Z | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| subprime/trial-2026-11-30 | 265d789114360aa2c6f1f24c222542e9f5a081bb | 2026-11-30T16:36:33-06:00 | - | DELETED | 1 commit(s) only on this branch; saved in bundle |
| throwaway/model-pong/base | 3d47b85f9d3e2a90e2e29868488c6dd51f224971 | 2026-11-30T10:16:06-06:00 | - | DELETED | 3 commit(s) only on this branch; saved in bundle |
| throwaway/model-pong/grok1 | 120dd54e5dd41aac8ac677aded4130e0bfaf421b | 2026-12-02T10:23:16-06:00 | - | DELETED | 14 commit(s) only on this branch; saved in bundle |
| throwaway/model-pong/grok2 | 8d54e455771365dfb2e52dbad060365299ac9421 | 2026-12-03T11:45:47-06:00 | - | DELETED | 29 commit(s) only on this branch; saved in bundle |
| throwaway/model-pong/lead | a7d5122ecc2ffaba2c18ff133e8219bb13e678ec | 2026-12-03T11:10:00-06:00 | - | DELETED | 71 commit(s) only on this branch; saved in bundle |
| wf-functional | 3daaa4861346ebf7829a5f3eace6a99387be4d1c | 2026-11-19T11:42:48-06:00 | - | DELETED | all commits already on kept branches |

RESTORED Dec 15, 2026 ~2:00 PM CST: `bench` at a95cdd18b2b39553dc5c7cdd07eb49f39bf663e7 (the workstation CI checks it out). Now KEEP.
