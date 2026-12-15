# Sources used for WM research (2026-12-09)

Design-only pass. URLs below were read for external best practices. Workshop internal docs were read on branch `cursor/stage2-cores-2026-12-09` and from `origin/claude-build/template-fields-2026-11-29` without checkout.

## External (shop / work-order management)

| Topic | URL | Used for |
| --- | --- | --- |
| Manufacturing Kanban boards | https://apslo.com/board/blog/kanban-boards-for-manufacturing-a-practical-guide | Board columns, floor updates, WIP visibility, daily huddles |
| Shop floor control software | https://ascsoftware.com/blog/shop-floor-control-guide | Real-time dashboards, mobile capture, configurable workflows |
| Work order lifecycle (job shop) | https://www.flowsense.solutions/blog/work-order-management-job-shop | Create → plan → release → execute → complete; release criteria |
| MES schedule board (display vs dispatch) | https://docs.carbon.ms/guides/floor | Read-only floor board; start/pause events; ERP owns reschedule |
| MES implementation | https://www.seikisystems.co.uk/solutions/manufacturing-execution-system/implementing-a-manufacturing-execution-system/ | Progressive data collection; operator buy-in |
| SAP assign work / operator queue | https://learning.sap.com/courses/s-4hana-peo-foundational-setup-and-basic-processes/assigning-production-operators-and-selecting-work_f942723f-c3e9-474c-90f6-f96b17ee18ea | Supervisor assign; operator queue; statuses Initial / In Process / Paused |
| IFS assign employee to operation | https://docs.ifs.com/ifsclouddocs/26r2/Manufacturing/ActivityAssignEmployeeTeamToOperation.htm | Assignment as suggestion; qualifications |
| Operator task workflow | https://weec.com.tr/en/mes-operator-task-workflow/ | Accept task; blockers routed; shift handover |
| Oracle MES work order statuses | https://docs.oracle.com/cd/E26401_01/doc.122/e48906/T469821T469939.htm | Unreleased, Released, On Hold, Completed, Cancelled; exception tiles |

## External (layered construction)

| Topic | URL | Used for |
| --- | --- | --- |
| Layered architecture | https://oatllo.com/course/software-architecture/what-is-software-architecture/the-layered-architecture | Domain inward; presentation last |
| UI build order (tokens → page) | https://docs.leysys.com/handbook/design-system/layers | Foundation before screens |
| Clean architecture concept map | https://ivanball.github.io/docs/onboarding/CONCEPT-MAPS.html | Dependency rule reference |

## Workshop internal (this repo)

| Source | Path or ref |
| --- | --- |
| Stage 2 overview core | `docs/design/cores/stage2/Stage 2 Overview Core Design.html` |
| Core design README | `docs/design/cores/README.md`, `core-template.html` |
| WM demo design | `docs/design/WM-DEMO-01-DESIGN-2026-12-08.md` |
| Stage page spaces | `docs/spec/STAGE-PAGE-SPACES.md`, `STAGE-PAGE-SPACES-NOTES.md` |
| NN00 / NN01 drafts | `docs/spec/templates/NN00-REGISTER-TEMPLATE.md`, `NN01-MASTER-TEMPLATE.md` |
| Template fields lab | `origin/claude-build/template-fields-2026-11-29:docs/spec/template-fields/*` |
| Sign-in core (Stage 2) | `docs/design/cores/stage2/Sign-in and Writer Core Design.html` |
| Punch clock WO | `docs/plan/workorders/WO-PUNCH-CLOCK-01-2026-12-08.md` |
| Sign-in build WO | `docs/plan/workorders/WO-SIGNIN-LOCAL-BUILD-2026-11-30.md` |
| wf core design | `docs/design/cores/wf Core Design.html` |
| seqAddr | `docs/spec/seqAddr.md` (not edited) |

Model: Cursor (designer)