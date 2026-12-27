---
title: "梦夏（MengXia）实施计划"
project: "梦夏 / MengXia"
document_role: "Living Implementation Plan"
status: "PLAN_FOUNDATION_DONE"
version: "0.3.90"
date: "2026-12-27"
language: "zh-CN"
source_of_truth: "IMPLEMENTATION_SPEC.md v1.1.67"
review: "IMPLEMENTATION_REVIEW.md v1.1.89"
---

# 梦夏（MengXia）实施计划

本文档记录实施顺序、task gate 和验收证据。架构/语义以 `IMPLEMENTATION_SPEC.md` 为准，开放决策与例外以 `DECISIONS.md`/ADR 为准，当前可实现性与阻塞项以 `IMPLEMENTATION_REVIEW.md` 为准。

## 1. Status semantics

- `PENDING`: 依赖已知但尚未开始。
- `IN_PROGRESS`: 已满足 gate，正在实施；同一 edition/scope 最多一个状态 owner，共享合同变更协调单一 owner。当前只推进 macOS，Ubuntu 延后启动。
- `BLOCKED`: 存在明确未解决依赖/决策/Review finding；不得写依赖该项的实现。
- `DONE`: 实现、正向/负向/故障测试及证据均已完成。

Task 不得仅因文件存在或 happy-path 通过而标记 `DONE`。每个 task 完成记录必须列出 commit/worktree state、运行命令、结果、未执行测试及原因；security/recovery test 不得静默跳过。

## 2. Current State versus Target State

<a id="current-action"></a>

### 当前行动

CURRENT_PROJECT_NEXT_ACTION: DRAFT_REVIEWED_EXECUTION_PROFILE_GATE

**纯规划验收完成（2026-12-27）。** [PR #28](https://github.com/XiaTian-X/MengXia/pull/28)
和[合并后 main](https://github.com/XiaTian-X/MengXia/actions/runs/52109233537) 的独立证据已核对。
[验收记录](../proposals/TASK-015-PLAN-FOUNDATION.md#plan-foundation-acceptance)只覆盖 AC-112 至 AC-114。
[台账](task-lifecycle-records.toml)中 PLAN_FOUNDATION 已完成，实施权限收回为 NONE。
完整 TASK-015 仍为 PENDING，严格 TASK-012 仍为 BLOCKED，产品权限 NONE。
后续仅起草并审查受控执行范围的准入合同。不得从纯规划验收推导执行或产品权限。

**纯规划启动记录（历史）。** 表中权限仅适用于当时的启动阶段。

| 启动项 | 约束 |
|---|---|
| 作用域与前置 | macOS，PLAN_FOUNDATION，TASK-015，TASK-009 DONE，PLAN_FOUNDATION_ONLY，产品权限 NONE |
| 追踪 | FUNC-005、REQ-006、SEC-017、CFG-003，AC-112、AC-113、AC-114 |
| 必验 | TEST-PLAN-INPUT-001、TEST-PLAN-GRAPH-001、TEST-PLAN-ACCOUNTING-001。逐名运行，核完整目标、Doc-tests、架构、docs、developer、独立复核和源码回退。保留受审 PR 和合并后 main 的独立证据 |
| 约束 | 仅合同 §6 文件。同步只读输入，有界计算，无 IO、持久化或授权。越界及回归时停在本阶段并保留首因 |

阶段改变时先核对专项决策和验收证据，按原合同更新生命周期字段。
下一步仅在此处维护，其他入口引用本节。[执行历史](../proposals/REVIEWED-EXECUTION-HISTORY.md)保留已完成范围及当时的限制。

### 历史范围与依赖

Historical local implementation checkpoint (superseded by Broker proposal §17, 2026-09-21): full Developer validation passed for
the pure Broker scope. Evidence and exclusions: Broker proposal §15. The remaining
completion work is reviewed PR/main validation; scope stays IN_PROGRESS and product
authority stays NONE. No execution-profile implementation starts from local PASS.

Historical pre-acceptance draft (2026-09-21): `docs/proposals/BROKER-FOUNDATION-GATE-PROPOSAL.md`
v0.1.1 defines the non-executing Run-input read decision and audit candidates,
exact proposed implementation files, finite bounds, acceptance/test candidates and
scoped accounting. Draft/review remains the current step; no active implementation
record is created. Accept the version and publish canonical IDs before starting.
No migration, new dependency, product Run/lease or production Broker is included.
The review corrections retain existing Resource ID + member ordinal selection and
add an explicit plugin-trust fact independent of ProjectTrust/review/runtime.
Related precedence, audit and negative-test obligations belong to the same scope;
no member-identity mapping or rewrite of completed asset functionality is needed.

Historical pre-Broker step: the pure foundation has verified PR/main evidence and is scoped DONE
with authority NONE. Draft the BROKER_FOUNDATION gate next; define its pure typed
inputs/outputs, finite budgets, scope and tests before any implementation start.
BROKER_FOUNDATION remains required before execution-profile implementation.


ADR-0021 accepts reviewed-only native admission with explicit residual
host-memory/DoS risk and retained OS filesystem/network/IPC, custody, Broker and
lifecycle boundaries. It is not all-ENFORCED SANDBOX_ONLY or blanket TRUSTED_NATIVE.
The pure admission foundation in REVIEWED-NATIVE-PLUGIN-DEVELOPMENT-PLAN.md §5
and the [Broker foundation](../proposals/BROKER-FOUNDATION-GATE-PROPOSAL.md) §17
are complete within their own scopes. Both authorities are revoked. Product authority remains
NONE, no candidate runtime is qualified, and unknown/unreviewed packages stay
disabled. Necessary scoped refactoring is permitted with regression/compatibility
evidence. Existing DONE, protocol bytes and applied migrations remain unchanged.
The earlier R0-B/VM-candidate routing below is historical and superseded; research
results remain evidence, not a reason to repeat the same memory probes. Ubuntu
remains deferred. Hard-memory feasibility blocks the strict profile, not the new
pure admission contract; real reviewed execution still requires its retained
properties and finite-budget gate.

Reviewed-profile stages: pure admission foundation (TASK-012 scoped) → retained
execution profile qualification after BROKER_FOUNDATION → reviewed release/admission
and BROKER_PERSISTENCE (TASK-013) → controlled media and real Run integration
(TASK-014/TASK-015) → protected Providers and applicable TASK-023 release.
The full strict-task table is retained below; it cannot veto the accepted scoped
foundation or claim that it qualifies strict TASK-012. Scope records/validator are
implemented together at the first start and must pass before scoped DONE.
AC-104/AC-105 belong to TASK-013 admission composed with TASK-015 real Run
integration, not the earlier persistent contract alone; AC-106 needs its revocation
plus TASK-015 Run integration; AC-107 belongs to the TASK-012 reviewed runtime
profile; AC-108 to TASK-023. TEST-REVIEWED-CONTRACT-001 is the first slice's only
owned new test; it contributes to, but cannot terminally pass, product acceptance.

### Historical built-in/R0-B scheduling (superseded routing)

The execution-boundary comparison is now complete; follow
MACOS-NATIVE-EXECUTION-BOUNDARY-COMPARISON.md section 6. Resolve the compatibility
choice before authorizing one bounded candidate experiment. No VM/guest image,
extension registration, runtime dependency or relaxed resource guarantee is
accepted. Pure product foundations remain backlog, not this research's next action.

Immediate native work: R0-B batches 001 and 002 are recorded in their experiment
reports. Alternative memorystatus and DATA checks did not close the memory gap.
Their follow-up comparison is recorded in the document above;
do not expand the current ordinary-process combination or repeat identical probes.
Both batches' finite research authority has ended. No VM, privileged helper,
managed-extension registration or security change is accepted. The product
dependency sequence remains valid but does not divert this work to TASK-015.

The user accepted ADR-0020. Specification §0.7 is the authoritative scoped
dependency map; this supersedes the earlier “resolve Native sandbox first” schedule.
Third-party Native installation/activation/execution and Ubuntu are DEFERRED and
disabled, not successfully implemented. Existing task DONE records are unchanged.

Order: PLAN_FOUNDATION → BROKER_FOUNDATION → BUILTIN_EXECUTION → BROKER_PERSISTENCE
→ FFMPEG_INTEGRATION → RUN_INTEGRATION → protected PROVIDER_INTEGRATION → applicable RELEASE.
These are bounded work scopes, not new stable task IDs or current implementation
starts. The full-feature table below remains the parent-task backlog, not an
instruction to wait for all deferred Native features before starting a foundation.

The earlier R0-B scheduling is historical. The accepted pure planning gate selects
a non-runnable PlanCandidate under Specification §0.7. Its type, catalog, input and
work limits are defined in the [planning contract](../proposals/TASK-015-PLAN-FOUNDATION.md).
The parent task retains its integration prerequisites. Scoped accounting follows these stages:

- Before the first scoped start, define the accounting contract, file scope and negative-test obligations; the accounting implementation need not exist.
- Implement and test the accounting during the first scoped implementation.
- Pass the accounting checks before recording or consuming any scoped completion.

Do not mark TASK-015 DONE from this foundation; real Run integration still requires
qualified adapters and recovery. Existing checks remain required during bootstrap.

BROKER_FOUNDATION is pure: no IO, migrations, persisted leases/audit or product
authority. BUILTIN_EXECUTION qualifies custody/enforcement through restricted
non-admitting fixtures without later production DB state. BROKER_PERSISTENCE then
owns reviewed 0003/0004 schema, durable policy/audit and recovery; its gate must
also define the additive binding to 0005, not defer that compatibility decision
until after applying 0003. FFmpeg adapter contract tests may precede a live Run,
but real Run-bound issuance and integrated authorization/audit wait for 0005 and
RUN_INTEGRATION. No no-op migrations or fake product identities may bridge stages.

Built-in native
execution requires a separately verified profile and resource decision; it cannot
inherit the blocked candidate's claimed enforcement. Provider work retains its own
secret-store, rights, authorization, SSRF and budget gates. Retention/Purge remains
disabled until its original policy and Admin requirements pass. Full release scope
must enumerate exclusions rather than silently dropping any other feature.

Current product implementation authority remains NONE. This checkpoint completes
the scope/dependency decision, not an implementation or release acceptance. Native
backend research has been explicitly reopened by the user as the immediate action;
its bounded research authority does not reopen product implementation.

### Native support completion planning — 2026-09-20

The user requested comprehensive planning for self-owned completion of missing
native support. `docs/proposals/MACOS-NATIVE-SUPPORT-DEVELOPMENT-PLAN.md` defines
bounded mechanism research, one-backend selection, execution qualification and
later product integration. This is a separate planning workstream based on new
evidence, not a product start. The initial PLAN_FOUNDATION priority was subsequently
replaced by explicit R0-B priority. Built-in-first delivery, deferred third-party activation and Ubuntu, scoped
dependencies and authority NONE remain unchanged. Native execution feasibility is
still unproven; research cannot satisfy BUILTIN_EXECUTION or full TASK-012 completion.

The user paused TASK-012 and authorized the bounded R0 research only. R0-A is
initially recorded: the seven-file harness reported 11 negative verifier cases and
36/36 finite real observations on macOS 27/Xcode 27/SDK 27 with confirmed cleanup.
R0-B was limited to read-only preflight; no signing identity was available and no
extension registration, Seatbelt profile, external executable or system mutation
was attempted. R0 therefore completed as `INCONCLUSIVE`. It neither starts R1 nor
changes TASK-012's `BLOCKED`/NONE state. A future reopen requires one separately
approved candidate experiment with the platform conditions needed to test complete
resource coverage, running-image identity, exclusive lifecycle and termination.

The research-only correction supersedes that initial harness acceptance: three
initial negative fixtures did not test their intended semantic branches. Use the
R0 design section 9.4 for corrected fault tests and schema-2 observations, not the
old 11-test/36-observation record as proof of corrected behavior. Product task
status, dependencies and authority NONE remain unchanged.

### Current dual-edition direction — 2026-09-20

ADR-0019 and Specification §0.6 accept separate macOS/Ubuntu editions with a shared
core. Detailed work packages: `docs/proposals/DUAL-EDITION-DEVELOPMENT-PLAN.md`.
Implementation authority remains NONE. These lane labels are not new stable TASK
IDs or task-start records; the aggregate task/phase tables below retain their IDs.
User sequencing update: macOS first; Ubuntu is DEFERRED until the accepted macOS
feature scope and applicable TASK-023 gate complete. No Ubuntu intake is requested now.

| Lane | Current state | Next prerequisite / action |
|---|---|---|
| Common core/contracts | Historical completed contracts retained | Preserve platform boundaries during macOS work; defer multi-platform evidence tooling and speculative Linux refactoring |
| Ubuntu foundation | DEFERRED by user; host tuple UNKNOWN | After macOS completion, native intake then its own foundation gate; no Ubuntu version choice now |
| TASK-012 macOS Native candidate | DEFERRED / still BLOCKED on feasibility | Preserve evidence; not a prerequisite to non-executing built-in foundations; built-in execution needs its own profile |
| TASK-012 Ubuntu | DEFERRED by user | After Ubuntu activation: foundation, package target compatibility and independent backend/hostile evidence gate |
| TASK-013 and later | Built-in scoped sequencing accepted | Follow §0.7; applicable Admin/secret/egress and execution gates remain mandatory; Ubuntu is not an additional prerequisite |

Historical DONE is not Ubuntu PASS. Dependency and phase completion for future
scoped work is evaluated under §0.6, not by deleting DAG edges or editing an old
completion record. Current task-table DONE means the accepted macOS scope and may
satisfy macOS successors and TASK-023; it never claims Ubuntu/dual-edition completion.
The earlier PLAN_FOUNDATION scheduling was superseded by R0-B research and now ADR-0021.
Ubuntu starts after macOS completion through its own gate, not automatically.

### TASK-012 draft correction checkpoint — 2026-09-20

Proposal v0.2.2 corrected the session/group, guest-identity and same-image-exec
contracts and separates the upgraded local host from historical evidence. This is
a documentation checkpoint only: TASK-012 is BLOCKED and implementation authority
is NONE. No TASK-012 start record or accepted sandbox ADR is created. Existing
TASK-001 through TASK-011 completion evidence and contracts remain intact.
Current v0.2.6 marks this Native candidate deferred, retains macOS-first/Ubuntu-deferred scope and separates pre-start
feasibility, test-only qualification and final production validation. It does not
resolve or weaken the hard-memory/backend gate.

Deferred Native lane resumption condition: resolve the hard-memory backend feasibility and the open platform/
resource decisions and accept candidate tuples plus a bounded implementation/start
gate. Implement and qualify the real path through the test-only runner; require
complete exact-tuple/final-head hostile evidence before production eligibility/DONE,
not before that implementation can start. Local build
compatibility alone neither adds an allowed sandbox tuple nor changes formal CI.
The details and remaining evidence obligations are in the proposal and review;
do not start TASK-013 or production launch from this checkpoint.

Feasibility analysis: `docs/proposals/TASK-012-MACOS-FEASIBILITY.md`. The current
candidate is still unproven. Its built-in-first recommendation is now accepted by
ADR-0020; alternative VM/Wasm/backend choices remain unaccepted. No production
implementation authority follows from either report or scope acceptance.

### Build-host ACL correction completion — 2026-09-13

Status: DONE. Current implementation/product authority: NONE.
BUILD_ACL_CORRECTION_ONLY is revoked. The following start/local checkpoint is
historical and does not grant current authority or describe pending acceptance.

Implementation head 9da5125449a9cbeb77bae446cb2ab08b40fe7880 was merged by PR #10
as 632a2aac725001332fb8541806abe9cdcfcc65ee. Reviewed PR run 34739311995 tested
merge-ref aaeacc7f798d5da732b10a8022210ff595243ad3. Implementation, tested merge-ref
and merged-main trees all equal 672cfbb859f8ca385235499a4ba8eb3bc5f7ed3e.
Exact merged-main run 34739722410 passed. Each aggregate emits exactly 155 expected
IDs (150 retained plus five MAINT-003), with no omissions, extras or duplicates;
actual logs confirm real second UID and ATTESTATION_MATCH: YES. Native jobs took
7m3s / 8m3s respectively; no latency SLO or unmeasured performance claim is made.
Hosted logs confirm all 12 toolchain tests, including real ACL regressions.
CodeQL runs 34739311120 / 34739721926 passed all three analyses. PR-time open
CodeQL/Dependabot alert queries returned zero, not complete tool-security coverage.

No tool/version/lock/native-source/ABI/runtime/protocol/migration/attestation or
CI-topology change. Full Xcode 26.6 stays selected; standalone CLT 27 is neither
selected nor newly certified. Applicable security fixes remain mandatory.
This completion change synchronizes documentation only; logs and build outputs
remain ignored. Product tasks and historical maintenance evidence are unchanged.

### Build-host ACL correction historical start — 2026-09-13

Status: IN_PROGRESS. Authority: BUILD_ACL_CORRECTION_ONLY by user request.
Product authority: NONE. Baseline: c2a1f50337488250cc3433ea3d9b925ca728554a.
Classification: REPO_STALE; decision recorded in DECISIONS.md. Existing SEC-020,
AC-054, TEST-MAINT3-ENV-001, TEST-MAINT3-INSTALL-001 and
TEST-MAINT3-INTEGRATION-001 apply; no task is reopened or dependency added.
Scope: scripts/build-acl.sh, scripts/build-acl-policy.awk, existing tool helpers,
macOS preflight, platform build.rs, toolchain_maintenance.rs, and synchronized
canonical/developer documentation/version records. No tool/version/lock/runtime/
native source/ABI/attestation/CI-topology change. Require real ACL file/ancestor/
inheritance positives and negatives, shared parser negatives, actual Rust consumer,
cold candidate, full developer/docs/Fast and reviewed PR/main before formal closure.

Local correction checkpoint (tested before commit, not formal acceptance):
full developer PASS in 1320.94 s, exactly 154 expected FAST_PASS IDs with no
missing, extra or duplicate IDs; real second UID remains a CI obligation.
The toolchain maintenance suite passes all 12 tests, including four new ACL
regression tests. Clean native candidate PASS in 38.06 s; hot Fast PASS in
18.82 s without recompilation. Environment fingerprint:
3cbf8f33602363e79739dd230b09a6eb9ff8d67cc4aa6ffc35a111e421a7d40f.
ATTESTATION_MATCH remains NO; selected Xcode 26.6 / SDK 26.5 is unchanged,
so this does not certify the separately installed CLT 27 as an active toolchain.
Ignored local evidence: target/build-acl-developer.log, target/build-acl-fast.log,
target/build-acl-candidate.log and target/toolchain-evidence/candidate.f0CjQn7W.
Documentation gate passed all 22 tests; reviewed PR/main evidence is still pending.

### MAINT-003 historical start record — 2026-09-13

Status: IN_PROGRESS. Decision: ADR-0016. Proposal v0.2.0 supersedes the historical
v0.1.0 planning-only record below. Authority: MAINT_003_TOOLCHAIN_ONLY.
Product authority: NONE. Scope: ADR-0016 closed file list; no version upgrades.
Requirement: SEC-020; existing foundation acceptance AC-054 is preserved, not
redefined. New obligations: TEST-MAINT3-ENV-001, TEST-MAINT3-INSTALL-001,
TEST-MAINT3-CACHE-001, TEST-MAINT3-SECURITY-001, TEST-MAINT3-INTEGRATION-001.
Baseline b2fa8d52580a58f014da97e9473e647681911389 plus the preceding planning diff.
Execute reviewed P1..P5; continuous repair NOT_ENABLED. DONE requires reviewed
PR and exact merged-main evidence. All earlier NONE/product-task statements retain
their original scope; MAINT-002 remains DONE / NONE and TASK-011 gains no dependency.

Historical MAINT-003 local implementation checkpoint: complete developer PASS (468.19 seconds;
149 retained local IDs plus five new FAST_PASS IDs), docs 22 tests PASS, toolchain
suite eight tests PASS and clean native candidate PASS / ATTESTATION_MATCH NO.
No test was waived. The retained real-second-UID obligation, reviewed PR/main and
second real Xcode environment are not yet evidenced for this change. Status remains
IN_PROGRESS; product authority NONE; no tool version or product input was changed.
Evidence and deliberately unimplemented continuous-agent coverage: proposal §13.

### MAINT-003 completion record — 2026-09-13

Status: DONE. Decision: ADR-0016. Current maintenance/product authority: NONE.
The preceding start authority is revoked; its local-only checkpoint is historical.
The bounded implementation and verification are complete, not a deployment of a
continuous repair agent. No later product-task prerequisite or permission changes.

- Implementation head: `229ca19be28f1f618d42b45f4807d31270a9af74`.
- Reviewed PR #8 run `34731852394`; actual checkout
  `36cef451a8403b3b509ea9d8565c6811bd6eefcf`.
- Merged-main head `7b6fa4f17373ab94aa86057d8ddc9b4d23c23b8c`; run
  `34732388943`. PR/main trees are identical; native/supply/second-UID checkouts
  match their exact event SHA; both aggregates contain all 155 expected IDs.
- PR/main CodeQL runs `34731851724` / `34732388829` passed all three analyses.
- Local full developer, docs/Fast, cold candidate and eight new toolchain tests
  passed. Hosted Xcode gives a second real same-version/different-byte environment.
- Ordinary Cargo PR #3 closed automatically; security updates and protection remain
  enabled. Tool versions, Cargo lock, product/protocol/migration inputs are unchanged.
- Detailed results, timings and unimplemented PARTIAL/UNKNOWN/NOT_ENABLED coverage:
  `docs/proposals/MAINT-003-TOOLCHAIN-MAINTENANCE-PLAN.md` §14.

### MAINT-002 start record — 2026-09-12

Status: IN_PROGRESS. Decision: ADR-0015. Authority: MAINT_002_CI_ONLY.
Product authority: NONE. User request: review the plan and implement after review.
Scope: docs/proposals/MAINT-002-CI-SIMPLIFICATION-PLAN.md §5 plus ADR-0015's
explicit support files. Baseline: 8792e6901adfef2ba5cf26d4d5bbb21b5dd5be7a.
Execute S1..S5; S6 is NOT_ENABLED. The maintenance registry in Specification
defines all seven IDs; the first six require evidence and the Draft ID is disabled.
No later product-task dependency or authority is added. General NONE statements
below retain the completed-task/product meaning; this record grants CI scope only.
Completion requires reviewed PR and merged-main evidence, not local PASS alone.

### MAINT-002 completion record — 2026-09-12

Status: DONE. Current maintenance authority: NONE. The preceding start record is
historical and its temporary authority is now revoked. Product authority remains NONE.
S1..S5 are complete; S6 is NOT_ENABLED. Decision: ADR-0015.

- Final implementation head: `9291075a30325d86acf4943b7ef0ab76e0b91cad`.
- Reviewed PR `#5` run: `34676854969`; actual checkout:
  `e55c3e0fd04680c3679047b0983aacfe222af7b6`.
- Merged-main head: `19e2e613728c2a2c11f6c3dfc185b04e3a625316`; reviewed run:
  `34677363307`. Both complete required evidence sets passed; CodeQL PR/main runs
  `34676853432` / `34677363327` passed all three analyses.
- Local full developer aggregation, fast feedback, docs gate, workspace
  build/check/Clippy/tests and mapping/failure/lifecycle regressions passed.
- All 150 pre-existing stable IDs were matched exactly in both aggregate logs.
  Product sources and frozen inputs are unchanged; no permission/protection was relaxed.
- The first six MAINT-002 acceptance IDs are PASS, with evidence and performance
  details in `docs/proposals/MAINT-002-CI-SIMPLIFICATION-PLAN.md` §12.
  TEST-MAINT2-DRAFT-001 is NOT_ENABLED, not PASS.
- Completion updates only documentation and declarative records; no Rust/script
  change is needed. Existing task evidence remains historical. TASK-011 remains
  subject only to its original prerequisites and independent implementation authority.

### MAINT-003 historical planning record — 2026-09-12

Proposal: `docs/proposals/MAINT-003-TOOLCHAIN-MAINTENANCE-PLAN.md` v0.1.0.
Proposal status: DRAFT_REVIEW_REQUIRED; not an implementation start record.
Implementation authority: NONE. Product authority: NONE.
Reviewed repository baseline: `b2fa8d52580a58f014da97e9473e647681911389`.

用户授权规划正常环境更新适配、项目工具隔离与必要安全维护；差异见
`DECISIONS.md` 的 MAINT-003 规划记录。候选 P0..P5 包含缓存风险复现、准确诊断、
可信准备、环境变化后重验证及安全更新处置，须在新 ADR 复审接受后另行启动。
当前没有工具升级、产品修改或自动维护部署；没有候选验收 PASS 声明。
MAINT-002 的 DONE / NONE 记录、ADR-0015 执行图和所有产品 task 的既有 gate 保持
不变。本规划不是 TASK-011 的新增依赖，不要求决定 NAS、存储后端或跨平台支持。

| Item | Current State | Target State | Classification |
|---|---|---|---|
| Git | initialized, branch `main` | retained | `FACT` |
| Source/workspace | TASK-001 Cargo workspace and TASK-002 foundation value/error baseline are implemented and verified | domain/runtime behavior implemented by owning tasks | `FACT / PARTIAL TARGET` |
| Schema/migrations | TASK-004 bootstrap migration `0000_store_bootstrap` and TASK-006 immutable `0001_library_assets` with exact current-prefix validation are implemented and verified | reviewed forward-only migrations | `FACT / VERIFIED PREFIX` |
| Tests/CI | TASK-001 repository verification tests/scripts and arm64 macOS CI present | layered functional/security/recovery suites added by owning tasks | `FACT / PARTIAL TARGET` |
| Review | TASK-001, TASK-002, TASK-004, TASK-003, TASK-005, TASK-006, TASK-007, TASK-008 and TASK-009 are implemented with retained local/formal evidence | retain reproducible evidence; activate any later task only through its explicit independent start record | `FACT / VERIFIED / DECISION` |
| Phase 0 decisions | OQ-003, early OQ-006 and foundation Client/Admin boundary accepted | retained until superseded | `DECISION / ACCEPTED` |

Current plan state: see [the active scope](#current-action) and [lifecycle records](task-lifecycle-records.toml). TASK-001, TASK-002,
TASK-004, TASK-003, TASK-005, TASK-006, TASK-007, TASK-008, TASK-009, TASK-010 foundation, TASK-011 and MAINT-001 are verified complete.
Specification v1.1.67, ADR-0008 and
accepted TASK-006 proposal v0.2.2 retain the Asset domain, durable command/event
persistence and immutable migration 0001 contract plus reviewed formal run
`33257331689`. ADR-0009 and accepted TASK-007 proposal v0.1.4 retain the completed
copy-ingest boundary and reviewed formal run `33401785647`. Accepted proposal v0.2.5
and ADR-0011 retain the completed TASK-008 boundary and reviewed formal run
`34188886713`. Accepted TASK-009 proposal v0.1.5 and ADR-0012 retain the completed
creative-ledger boundary and reviewed formal run `34552988098`; current
completed-task and maintenance implementation authority are `NONE`; ADR-0013's
temporary repository/toolchain authority is revoked after verified completion.
Completed TASK-010/TASK-011 implementation authority is `NONE`. ADR-0017 and proposal v0.1.2 remain
the completed TASK-011 contract. Admin, root-rebind, TCP/HTTP, Provider integration,
Plugin installation/activation, production process execution/sandbox/Broker and
other effectful TASK-012+ behavior remain unauthorized. Only the bounded pure
TASK-015 scope has implementation authority. The pure reviewed-native scope is
DONE with authority NONE, recorded separately in task-lifecycle-records.toml;
its completion does not complete TASK-012 or grant product execution authority.

### CI orchestration maintenance — 2026-09-01

Status: `DONE / VERIFIED` under the user's explicit request to plan and
implement the CI efficiency correction. This is independent repository maintenance,
not TASK-008; its temporary authority is revoked to `NONE`.

- Decision: ADR-0010; finding: `REVIEW-CONFLICT-023`.
- Authorized files: `.github/workflows/ci.yml`, `scripts/verify-*` and one exact
  classifier/driver, `crates/mengxia-testkit/tests/**`, canonical documents,
  `docs/spec/adr/ADR-0010-layered-ci-orchestration.md`, and `AGENTS.md`.
- Original behavior (path list amended by ADR-0024): only `AGENTS.md`, `docs/spec/**` and `docs/proposals/**` are
  eligible for docs-only validation; machine-consumed `docs/provenance/**`, every
  other path and mixed changes fail closed to code. Code pull requests run developer
  validation; main code pushes/manual dispatch run formal validation;
  feature-branch pushes do not create a second push run; PR feedback may cancel an
  older run for the same PR, while each main push commit retains its own run.
- Required retained evidence: one common workspace baseline; every owned stable
  mapping from TASK-001 through TASK-007 once; formal-only
  fault/stress/scaling/supply checks; separate
  real second-UID job; fail-closed invalid/empty comparison behavior.
- Forbidden: product/runtime changes, stable-ID deletion, migration/dependency/API
  changes, weakening attested toolchain checks, marking local formal as reviewed CI,
  or granting TASK-008+ authority.
- Rollback: any missing owned mapping, docs false-positive or omitted second-UID
  formal job restores the previous workflow/standalone commands until corrected.
- Completion evidence: orchestration regressions plus local docs, developer and
  formal driver runs, followed by reviewed `macos-26` CI run `33482363576`.

Completion evidence: `scripts/verify-repository.sh docs`,
`scripts/verify-repository.sh developer` and `scripts/verify-repository.sh formal`
all pass. The warm local formal candidate completed in 170.96 seconds, including
formal TASK-005 1/10/100 GiB generation, TASK-006 SIGKILL and TASK-007 stress
matrices. Workflow YAML parsing and shell syntax checks pass. The real second-UID
component is statically retained and must execute only in the reviewed formal
`macos-26` job. Run `33482363576` selected the code path, passed the non-recursive
formal aggregate in 10m47s and passed the separate second-UID component in 1m26s.

### MAINT-001 toolchain evolution and public-repository governance — 2026-09-11

Status: `DONE / VERIFIED / AUTHORITY_NONE`. This maintenance is governed by ADR-0013
and does not activate TASK-010.

Findings: `REVIEW-CONFLICT-037`, `REVIEW-CONFLICT-038`,
`REVIEW-CONFLICT-039`, `REVIEW-CONFLICT-040`, `REVIEW-GAP-041`,
`REVIEW-GAP-042`, `REVIEW-CONFLICT-043`, `REVIEW-GAP-044`,
`REVIEW-CONFLICT-045`.

Stable evidence: `TEST-MAINT-CI-001`, `TEST-MAINT-TOOLCHAIN-001`,
`TEST-MAINT-PROTO-001`, `TEST-MAINT-SUPPLY-001`, `TEST-MAINT-DOC-001`.

Execution order:

1. Record ADR-0013, exact authority and maintenance test registry; docs gate passes.
2. Add regression tests for the PR/push/schedule aggregate, developer-versus-
   attested path policy, single-source manifest and formal protoc comparison.
3. Implement monotonic developer path checks and strict manifest consumption without
   changing the active v1 attestation values or Cargo dependencies.
4. Add isolated protoc regeneration, weekly supply/hosted-image evidence,
   Dependabot/CODEOWNERS/security policy and the unconditional PR merge aggregate.
5. Run local docs/developer gates and require local formal to pass only on a host
   matching the active attestation; an otherwise compatible developer host must
   produce a fail-closed mismatch rather than a false formal PASS. Push a maintenance
   branch, review the code PR's developer/formal/second-UID/dependency/aggregate
   results on the attested runner, then merge.
6. Enable and read back public-repository security features and protected-main rules;
   run exact post-merge formal evidence.
7. Synchronize completion evidence and revoke MAINT-001 authority to `NONE`.

Authorized files: `.github/**`, `SECURITY.md`, repository verification and new
toolchain/proto scripts, `crates/mengxia-platform-fs/build.rs`, the narrow testkit
CI/TASK-003/TASK-004/document tests, ADR-0013 and current canonical status documents.

Forbidden: Cargo/lock/tool-version changes, `third_party/**`, `proto/**`, migrations,
runtime product behavior, historic accepted proposals and the untracked TASK-010
draft. Any need to cross this boundary stops MAINT-001 and requires a separately
classified decision.

Completion requires all five maintenance IDs to pass in developer mode locally,
the exact active-attestation formal evidence to pass on its matching runner,
successful code-PR and exact post-merge GitHub evidence, CodeQL/Dependabot/
secret-scanning first-result review, protected-main read-back and a clean tracked
worktree. A scanner finding is remediated/rotated before branch lockdown; it is
never suppressed merely to finish this maintenance.

Completion evidence: local `scripts/verify-repository.sh developer`, maintenance
self-tests, YAML/shell/diff checks and isolated protoc 35.1 regeneration pass. The
local Xcode 26.6/SDK 26.5 developer candidate is compatible but correctly rejected
as formal because its clang/libtool bytes differ from the active runner-XIP
attestation. PR `#1` final head `eb603e83d0be733640a2b1c4b6b1d58145397d25`
passed CodeQL run `34565501863` and code-PR run `34565503807`, including developer,
formal, real-second-UID, dependency-review and unconditional `Merge gate`. Protected
`main` then admitted squash commit `2dd5bcb76a8eb6b804ef55b10d78dd715bdaebe4`;
merged-main run `34566194911` and CodeQL run `34566195268` passed. Read-back confirms
strict `Merge gate`, required PR with zero mandatory external approvals, admin
enforcement, linear history, conversation resolution, no force-push/deletion,
read-only workflow tokens, full-SHA action enforcement, CodeQL Actions/C++/Rust,
Dependabot security updates, secret scanning/push protection and private
vulnerability reporting. Open Dependabot, secret and code-scanning alerts are zero;
the one initial CodeQL alert was reviewed and dismissed only after proving it is a
`#[cfg(test)]` deterministic-UUID assertion. Required unexecuted tests are `NONE`.
The completion docs gate also exposed and corrected `REVIEW-CONFLICT-045`: its
current-state regression now requires the final `NONE` authority instead of the
temporary in-progress sentence. MAINT-001 authority is revoked to `NONE`.

TASK003_CANONICAL_GATE: ACCEPTED
TASK003_SPECIFICATION_VERSION: 1.1.17
TASK003_LIFECYCLE: DONE
TASK003_PROPOSAL: docs/proposals/TASK-003-GATE-PROPOSAL.md

TASK005_CANONICAL_GATE: ACCEPTED
TASK005_SPECIFICATION_VERSION: 1.1.18
TASK005_LIFECYCLE: DONE
TASK005_IMPLEMENTATION_AUTHORITY: NONE
TASK005_PROPOSAL: docs/proposals/TASK-005-GATE-PROPOSAL.md

TASK006_CANONICAL_GATE: ACCEPTED
TASK006_SPECIFICATION_VERSION: 1.1.22
TASK006_LIFECYCLE: DONE
TASK006_IMPLEMENTATION_AUTHORITY: NONE
TASK006_PROPOSAL: docs/proposals/TASK-006-GATE-PROPOSAL.md

TASK007_CANONICAL_GATE: ACCEPTED
TASK007_SPECIFICATION_VERSION: 1.1.25
TASK007_LIFECYCLE: DONE
TASK007_IMPLEMENTATION_AUTHORITY: NONE
TASK007_PROPOSAL: docs/proposals/TASK-007-GATE-PROPOSAL.md

TASK008_CANONICAL_GATE: ACCEPTED
TASK008_SPECIFICATION_VERSION: 1.1.30
TASK008_LIFECYCLE: DONE
TASK008_IMPLEMENTATION_AUTHORITY: NONE
TASK008_PROPOSAL: docs/proposals/TASK-008-GATE-PROPOSAL.md

TASK003_AC_OWNERSHIP_CONFLICT: ACCEPTED
TASK003_AC_028_CONTRIBUTORS: TASK-003; TASK-007
TASK003_AC_028_TERMINAL_OWNER: TASK-013
TASK003_AC_029_CONTRIBUTORS: TASK-003; TASK-013; TASK-016; TASK-022
TASK003_AC_029_TASK013_BRANCHES: PLUGIN_GRANT; AUDIT_EXPORT; MANUAL_MIGRATION_ADMIN
TASK003_AC_029_TASK016_BRANCHES: CREDENTIAL
TASK003_AC_029_TASK022_BRANCHES: PURGE
TASK003_AC_029_TERMINAL_OWNER: TASK-023

## 3. Phase 0 — intake, evidence and decision gate

Status: `DONE` for the foundation scope required by TASK-001..TASK-005.

Required outputs:

1. `PROJECT_INTAKE_REPORT.md` with repository/toolchain/host filesystem facts and discrepancy classifications: `DONE` and refreshed after the foundation toolchain/platform decisions; refresh again when those facts change.
2. Accepted `OQ-003` decision: `DONE` in ADR-0003—Rust/MSRV 1.98.0 and bundled SQLite 3.53.4 with source/options/checksum.
3. Accepted incremental `OQ-006` caps: `DONE` for TASK-002..TASK-005 in ADR-0005; later caps close before their consuming tasks.
4. Accepted target platform and ordinary Client peer-auth contract: `DONE` in ADR-0004; Admin features explicitly remain disabled until a later OQ-010 ADR.
5. A doc traceability check covering the normative namespaces and canonical-definition/range rules in Specification §0.5. Current documentation correction defines TASK-001 IDs; `TEST-DOC-001` makes the check reproducible during TASK-001 and requires PASS before that task is `DONE`.
6. `IMPLEMENTATION_REVIEW.md` updated so the foundation decisions needed to assess TASK-001..TASK-005 are recorded: `DONE`; TASK-004's accepted contract closes its gate findings, while each later task still requires its own start-gate audit.

Completion condition: the first task's full dependency set is accepted and there are no unrecorded conflicts. Phase 0 does not choose Provider, secret store or sandbox prematurely unless evidence is available.

## 4. Task start and completion contract

Apply [ADR-0024](adr/ADR-0024-development-workflow.md) and the [repository entry](../../AGENTS.md).
Classify by impact before sizing the plan. Check indirect writes and reassess when the scope changes.

| Work | Record and minimum checks |
| --- | --- |
| Discussion or lookup | Answer from the relevant sources. No implementation, state transition or new report is required. |
| Small, reversible edit with no behavior or contract change | Record the scope, verification and result in the task or reply. Use the applicable repository checks. |
| Ordinary change | Map the goal, boundaries, invariants and required checks to an existing issue, proposal or equivalent brief. Fill gaps once. |
| High impact, including authority, compatibility, migrations or release | Add step-specific authorization, independent review, tested recovery and stop conditions before the affected step. Preserve every applicable gate. |

For implementation, answer the following from the relevant documents before starting.
Small edits and read-only work cannot be used to waive a task gate.

```text
Feature/Requirement/AC/TEST IDs; exact files and dependency direction;
trusted and untrusted inputs; authenticated principal and authorization;
persisted state/transaction/effect boundaries; timeout/retry/idempotency;
positive, negative, concurrency, abuse and failure tests; completion evidence.
```

If any answer affects correctness/security/data integrity and is absent, classify and record it; do not infer it. Every external/process/file side effect requires a durable intent/recovery answer before implementation.

For a gated task, define stable AC/TEST obligations before start and identify them in the start record.
Reference the accepted source for details. Keep any exact records required by the gate.
The task may create its own commands. At completion, every referenced TEST ID must map to a
deterministic repository command, target or check with recorded PASS evidence.

At handoff, retain the baseline, ownership, authorized scope, results, missing evidence and next step.
Reuse only records covering the actual candidate, environment and conditions when the gate permits it.
Separate required results from suggestions and distinguish not tested from not applicable.
An implementation approval does not authorize publication. Verify the final delivery at its destination.

## 5. Task traceability and order

Detailed full-feature task bodies are normative in Specification §18. This table adds the required living status, traceability, file scope, security implications and do-not-change constraints. The accepted built-in scope exceptions are defined only in Specification §0.7 and ADR-0020; no foundation completion changes a parent row to DONE. Native-only blocked work is deferred from current sequencing, not falsely resolved.

| Task | Status | Feature / Requirements | Dependencies / decision gates | Likely files | Acceptance and tests | Security implications / Do not change |
|---|---|---|---|---|---|---|
| `TASK-001` Repository bootstrap | `DONE` | FUNC-001; SEC-020, DATA-006 | Phase 0 and OQ-003 accepted | root Cargo/toolchain/deny config, crate skeletons | AC-050, AC-051, AC-052, AC-053, AC-054; TEST-BOOT-001, TEST-BOOT-002, TEST-ARCH-001, TEST-NAME-001, TEST-SUPPLY-001, TEST-DOC-001 | Pin fixed SQLite path; no historical names or relaxed dependency edges |
| `TASK-002` Core values/error baseline | `DONE` | FUNC-001; REQ-001, API-010, DATA-012; SEC-017, SEC-020 | TASK-001; BASE-011, BASE-013, BASE-014; ADR-0003, ADR-0005; accepted REVIEW-GAP-003 | workspace deps/lock, `mengxia-types`, domain/errors, TASK-002 tests/docs | AC-055, AC-056, AC-057, AC-058, AC-059; TEST-TYPE-001, TEST-PARSE-001, TEST-TIME-001, TEST-ERROR-001, TEST-ARCH-002, TEST-SUPPLY-002, TEST-DOC-002 | Exact accepted codecs/fallible generator/errors/deps only; no Provider/Plugin/proto/Serde/DB/storage behavior or raw input/secret retention |
| `TASK-003` IPC, framing, Client identity | `DONE` | FUNC-001; API-001, API-002, API-003, API-008, API-009, API-010; SEC-005, SEC-013, SEC-014, SEC-017, SEC-020, SEC-021; REL-001, REL-006; CFG-001, CFG-003 | accepted supplement/start record; TASK-002; TASK-004; ADR-0004; ADR-0005 | exact supplement §4 scope | AC-060, AC-061, AC-062, AC-063, AC-064; eleven stable TASK-003 tests | Actor server-derived; Admin/product operations/TCP disabled; bounded IPC consumes opaque opened Library authority only |
| `TASK-004` SQLite/migration engine | `DONE` | FUNC-001; DATA-001, DATA-005, DATA-006, DATA-007, DATA-011; REL-001; SEC-017, SEC-020, SEC-021; CFG-001, CFG-003 | TASK-002; BASE-011, BASE-013, BASE-014, BASE-015, BASE-017; DEC-017, DEC-020, DEC-021, DEC-022; ADR-0001, ADR-0003, ADR-0004, ADR-0005, ADR-0006; accepted implementation supplement | exact supplement §8 scope | AC-065, AC-066, AC-067, AC-068, AC-069, AC-070, AC-071, AC-072, AC-073; fourteen stable tests | Bootstrap lifecycle only; exact bounded scope; no TASK-003/Admin/later schema/capability |
| `TASK-005` BlobStorage/CAS primitives | `DONE` | FUNC-002 storage precondition; DATA-002, DATA-003, DATA-004, DATA-013; PERF-001; REL-001, REL-004, REL-006; SEC-017, SEC-020, SEC-021; CFG-001, CFG-003 | TASK-002, TASK-004; BASE-009, BASE-011, BASE-013..BASE-018; ADR-0002..ADR-0007; accepted supplement and start/completion records | exact supplement §3.1 narrow files/symbols | AC-074..AC-081; seventeen stable TASK-005 TEST IDs; local and reviewed formal gates PASS | Opaque source/root authority, atomic capacity, exact-case durable CAS and joined cleanup; no source deletion, DB/domain registration, product API or GC; TASK-006+ remain unauthorized |
| `TASK-006` Asset domain/persistence | `DONE` | FUNC-002, FUNC-003; REQ-001, REQ-002, REQ-004, REQ-005, REQ-008, REQ-011, REQ-012; DATA-001, DATA-007, DATA-009, DATA-010, DATA-011, DATA-013; SEC-017, SEC-020, SEC-021; REL-001, REL-004, REL-005, REL-006 | TASK-004, TASK-005; ADR-0008; accepted supplement/start/completion records | proposal §3 exact domain/app/ports/events/store/migration scope and immutable `0001_library_assets` | AC-082, AC-083, AC-084, AC-085, AC-086, AC-087, AC-088, AC-089, AC-090; fourteen TASK-006 TEST IDs; reviewed run `33257331689` PASS | No migration rewrite after apply; Blob dedup never merges Asset; no TASK-007 transport/CAS orchestration |
| `TASK-007` copy-only ingest slice | `DONE` | FUNC-002; REQ-001, REQ-002, REQ-008, REQ-010, REQ-011, REQ-013; DATA-002, DATA-003, DATA-004, DATA-009, DATA-013; API-001, API-002, API-003, API-008, API-010; SEC-005, SEC-013, SEC-017, SEC-020, SEC-021; REL-001, REL-004, REL-005, REL-006; PERF-001; CFG-001, CFG-003 | TASK-003, TASK-005, TASK-006; ADR-0002, ADR-0004, ADR-0005, ADR-0007, ADR-0008, ADR-0009; accepted supplement/start/completion records | proposal §3 exact app/proto/CLI/daemon/config/platform/store/test/docs scope | AC-001..AC-009; nineteen stable TASK-007 TEST IDs; reviewed run `33401785647` PASS | Copy only; fatal store gate preserved; reject adopt/reference; physical durability before registration; changed backend fails closed without rebind; no migration/TASK-008+ |
| `TASK-008` verify/recovery + Asset read/materialize + Core observability | `DONE` | accepted proposal v0.2.5 §16 exact Feature/Requirement set | TASK-003, TASK-004, TASK-005, TASK-006, TASK-007 DONE; ADR-0011; REVIEW-CONFLICT-024..REVIEW-CONFLICT-031 | proposal §3 exact files only | AC-017, AC-018, AC-019; proposal §15 exact twenty-one TEST IDs; reviewed run `34188886713` PASS; AC-015 prerequisite seam only | Deep verify explicit; materialize never exposes CAS root; migration 0000/0001 and TASK-007 semantics immutable; no orphan deletion/root rebind/Admin/TASK-009+ |
| `TASK-009` Asset revision/lifecycle + Project/Subject/Work/Take | `DONE` | proposal v0.1.5 §17 exact FUNC-003/FUNC-004 and Requirement set | TASK-006 DONE; TASK-008 DONE; REVIEW-GAP-005 CLOSED; ADR-0012 | proposal §3 exact files; immutable accepted `0002_projects_work` candidate only | AC-011, AC-091, AC-092, AC-093, AC-094, AC-095, AC-096, AC-097; §20.0.8 exact twenty-seven tests; reviewed run `34552988098` PASS | 0000/0001 immutable; durable snapshot/manifest before rewrite; Project not tenant/Asset owner; no generic CRUD/direct state assignment/Admin/TASK-010+ |
| `TASK-010` Plugin package foundation | `DONE` | FUNC-006 contributor; API-001 Manifest JSON Schema sub-scope; SEC-003/SEC-010/SEC-016 contributors; SEC-017/SEC-020 task-boundary sub-scopes | TASK-001, TASK-002; ADR-0014 accepted; start/completion records; OQ-010 not required | accepted proposal v0.2.3 exact package/security/schema/final-manifest supply scope; no migration/filesystem/product surface | AC-098..AC-100; §20.0.9 nine stable TEST-*-010 IDs; reviewed run `34667611801` PASS | Pure canonical bytes/declarations/typed diff only; one MANIFEST_INVALID instance result; runtime-offline schema validation; no path, grant, lifecycle or execution; authority NONE |
| `TASK-011` Plugin protocol/hostile fixture | `DONE` | FUNC-006, FUNC-007; API-001 Plugin transport proto3 sub-scope; API-002, API-004; SEC-005, SEC-017, SEC-020, SEC-021; REL-001, REL-006; CFG-001, CFG-003 | TASK-003 DONE; TASK-010 foundation DONE; ADR-0017; proposal v0.1.2 and start/completion records | proposal §10 exact plugin proto/host/testkit/CI/docs scope | AC-101..AC-103; §20.0.10 exact twelve tests; PR/main runs `34761111053`/`34761648787` PASS | Caller-supplied private streams only; no production spawn/kill/sandbox/Core/Admin/Broker handle |
| `TASK-012` managed Plugin executable/sandbox | `BLOCKED` | FUNC-006, FUNC-007; SEC-001, SEC-002, SEC-005, SEC-009, SEC-021 | TASK-011; OQ-001, OQ-002; resource caps | platform-fs/sandbox/host/security tests | terminal AC-021/AC-022; contributes no-launch evidence to AC-020 and direct-socket denial to AC-023; managed-object launch binding and mandatory real hostile suite | No product install endpoint; no terminal AC-020/AC-023 claim; no third-party Native support without exact custody plus ENFORCED evidence |
| `TASK-013` install/grant/revoke/Lease/Broker/audit | `BLOCKED` | FUNC-006, FUNC-007, FUNC-010; SEC-003, SEC-004, SEC-005, SEC-006, SEC-008, SEC-010, SEC-016, SEC-019; DATA-011; terminal enforcement for TASK-010's SEC-003/010/016 contributions; Plugin/Broker/audit contribution to OPS-001..OPS-003 | TASK-007, TASK-008, TASK-009, TASK-010, TASK-012; OQ-010 | package/security/host/brokers/store, `0003_plugin_packages` and `0004_plugin_security`; authenticated install and narrow privileged dispatch | terminal AC-020, AC-024, AC-026, AC-027, AC-028; contributes Asset Broker/Lease evidence to AC-023; migration/import/update/caller/race/revoke/audit/log-redaction tests | Every new digest gets a distinct decision; managed object only; ordinary Client cannot install or grant |
| `TASK-014` controlled FFmpeg Plugin | `PENDING` | FUNC-005, FUNC-007; API-001 Capability JSON Schema sub-scope; SEC-009, SEC-017, SEC-020; REL-006 | TASK-013; accepted executable digest/resource caps | plugin/tool + contracts | timeout/cancel/malformed media/digest/output verify | argv only, no shell/PATH/DB/CAS; output untrusted until verified |
| `TASK-015` Recipe/Run runtime | `PENDING` | FUNC-005; REQ-006, REQ-009; API-001 Recipe JSON Schema sub-scope; API-005, API-006, API-007; DATA-010; REL-002, REL-003, REL-004, REL-005, REL-006, REL-007, REL-008 | TASK-009, TASK-014; job/queue/deadline caps | runtime/domain/app/store, `0005_runtime` | AC-012..AC-016, AC-031; DAG/attempt/crash/partial-success tests | Persist intent before effect; UNKNOWN no blind retry; retry creates Attempt |
| `TASK-016` Secret/Network Brokers | `BLOCKED` | FUNC-007, FUNC-008; SEC-006, SEC-007, SEC-011, SEC-012, SEC-015, SEC-017, SEC-021; CFG-002 | TASK-013, TASK-015; OQ-004, OQ-010; egress/cost/size caps | brokers/security/config | terminal AC-023/AC-025/AC-044; complete EgressAuthorization + Network/Asset Broker composition; SSRF/rebinding/redirect/canary rotation tests | No generic proxy/raw static secret to sandbox; no real egress before pass |
| `TASK-017` Provider selection gate | `BLOCKED` | FUNC-008, FUNC-012; API-005, API-006, API-007 | TASK-016; closes OQ-005 through its accepted Provider-selection ADRs | ADRs, adapter README/contracts | current official source/auth/state/idempotency/webhook evidence | No implementation from memory; no generic webhook listener; current blocker is TASK-016, not the decision output owned here; OQ-005 remains closed-before-implementation evidence for TASK-018..TASK-020 |
| `TASK-018` CLI Provider | `PENDING` | FUNC-008, FUNC-012; API-005, API-006, API-007; REL-002, REL-003, REL-006, REL-007 | TASK-017 | selected plugin/adapter | fake CLI + opt-in real contract, kill/timeout/env tests | verified executable/env; durable external ID; no shell |
| `TASK-019` HTTP Provider | `PENDING` | FUNC-008, FUNC-012; SEC-011, SEC-015, SEC-017; REL-002, REL-003, REL-006, REL-007 | TASK-017 | selected adapter/brokers | mock server + optional real; retry/rate/redirect/webhook-if-enabled | Broker-only egress; bounded streaming; adapter-specific callback contract |
| `TASK-020` Local/Hybrid/interoperability | `PENDING` | FUNC-012; G-001, G-003, G-008; API-001 namespaced extension JSON Schema sub-scope; DATA-008 | TASK-017, TASK-019 | adapter/integration/export | AC-030; reopen without plugin; relationship/resolve/register contracts | No Core schema change or provider type leakage |
| `TASK-021` Rights/classification/clearance | `BLOCKED` | FUNC-009; G-009, REQ-015, DATA-012; SEC-014, SEC-017, SEC-019 | TASK-009, TASK-013; OQ-009 | rights/domain/app/proto/store, `0006_rights_classification` | AC-040; correction/conflict/egress/cross-Project/audit E2E | UNKNOWN/CONFLICTED never implicit ALLOW; Provenance != Rights |
| `TASK-022` retention/GC/Purge | `BLOCKED` | FUNC-011; REQ-015; DATA-010, DATA-011; SEC-018, SEC-019 | TASK-008, TASK-013, TASK-021; OQ-008 | admin/app/storage/store/CLI | AC-041..AC-043; preview/hold/last-copy/concurrency/crash tests | Purge disabled until policy; exact target set; no retirement→delete inference |
| `TASK-023` release gate | `BLOCKED` | all enabled FUNC and P0 requirements, including aggregate whole-API-001 transport/schema evidence; PERF-002 | enabled tasks complete; OQ-006 release SLO part | CI/docs/evidence/ops | AC-029; all mandatory suites, upgrades, PERF-002 benchmark report, fresh advisories | No silent skip/fabricated SLO/unsupported security claim |

### TASK-001 start record — 2026-08-21

- Scope: `TASK-001` only; repository bootstrap, empty crate/binary skeletons and its deterministic verification gates. No TASK-002 domain behavior or later feature is authorized.
- Feature/Requirements: `FUNC-001`; `SEC-020`; `DATA-006` (the TASK-001 obligation is limited to preserving the accepted bundled SQLite pin/boundary; runtime integration remains owned by TASK-004).
- Decisions/gates read: `OQ-003`; `DEC-001`; `DEC-007`; `DEC-019`; `DEC-020`; `BASE-001`; `BASE-011`; `BASE-014`; `BASE-016`; `ADR-0003`.
- Acceptance obligations: `AC-050`; `AC-051`; `AC-052`; `AC-053`; `AC-054`.
- Verification obligations: `TEST-BOOT-001`; `TEST-BOOT-002`; `TEST-ARCH-001`; `TEST-NAME-001`; `TEST-SUPPLY-001`; `TEST-DOC-001`.
- Planned file scope: root `Cargo.toml`, `Cargo.lock`, `rust-toolchain.toml`, `deny.toml`, `.gitignore`; `.github/workflows/ci.yml`; `scripts/verify-task-001.sh`, `scripts/check-supply-chain.sh`; empty manifests/targets under `crates/` and `bins/`; TASK-001-only verification code/fixtures in `crates/mengxia-testkit/`; this living task record.
- Dependency direction: `domain/types/events -> ports -> application -> infrastructure adapters -> daemon/CLI composition roots`; forbidden edges remain exactly Specification §5.3 and are enforced against Cargo metadata plus a negative fixture.
- Trust/security answers: Cargo manifests, lockfiles, repository paths, Git inventory, advisory data and tool output are validation inputs and are not trusted merely because parsing succeeds. TASK-001 introduces no authenticated principal, authorization decision, tenant context, secret, persistence transaction, network/service runtime, retry, idempotent command or destructive behavior. External advisory availability is bounded by the verification process and MUST fail as `UNVERIFIABLE`, never PASS.
- Test/evidence plan: positive workspace/metadata/build/fmt/Clippy/test checks; forbidden-edge negative fixture; canonical-name and tracked-file hygiene checks; fail-closed locked source/license/advisory check; stable-ID positive and negative parser checks. Concurrency, runtime retry/idempotency, authentication and tenant tests are not applicable to an empty repository skeleton.
- Completion evidence required: every listed TEST ID maps to a deterministic command and passes; every listed AC is checked against command/diff evidence; `SEC-020` passes; no new regression, unresolved applicable blocker, scope expansion or architecture drift remains.

### TASK-001 completion record — 2026-08-21

- Scope result: only repository bootstrap, empty canonical crate/binary skeletons, CI/policy configuration and TASK-001 verification infrastructure were added. No TASK-002 behavior or later capability was implemented.
- Commit/worktree evidence: the repository baseline change containing this record is limited to the reviewed code/document/config candidate inventory; ignored `.DS_Store` and Cargo `target/` content is excluded, and the tracked worktree must be clean when the commit is handed off.
- `TEST-BOOT-001`: `PASS` — `scripts/verify-task-001.sh TEST-BOOT-001`; arm64 host, Rust/Cargo 1.98.0 and locked metadata verified.
- `TEST-BOOT-002`: `PASS` — `scripts/verify-task-001.sh TEST-BOOT-002`; format, build, check, Clippy with warnings denied and all workspace tests passed for all targets/features.
- `TEST-ARCH-001`: `PASS` — `scripts/verify-task-001.sh TEST-ARCH-001`; allowed internal graph passed, the committed `domain -> application` fixture and explicit forbidden infrastructure edges were rejected, and pure crates explicitly forbid unsafe code.
- `TEST-NAME-001`: `PASS` — `scripts/verify-task-001.sh TEST-NAME-001`; the 17-package canonical inventory, approved code/document/config path allowlist, candidate tracked-file hygiene and explicit nested-build/editor/log/coverage/environment ignore matrix passed; ignored pre-existing `.DS_Store` and Cargo `target/` files remain untracked.
- `TEST-SUPPLY-001`: `PASS` — `scripts/verify-task-001.sh TEST-SUPPLY-001`; cargo-deny 0.20.2, lock/source/license/bans/current RustSec checks passed; the deterministic unavailable simulation returned `UNVERIFIABLE` with exit status 2.
- `TEST-DOC-001`: `PASS` — `scripts/verify-task-001.sh TEST-DOC-001`; canonical definitions/references/ranges/task lifecycle/dependencies passed, while unknown/duplicate/malformed/unmet negative cases were rejected.
- `AC-050`: `PASS` — pinned toolchain, locked complete metadata and all-target build/check/test evidence from `TEST-BOOT-001` and `TEST-BOOT-002`.
- `AC-051`: `PASS` — metadata direction, committed negative fixture, explicit forbidden-edge cases and pure-crate unsafe prohibition evidence from `TEST-ARCH-001`.
- `AC-052`: `PASS` — canonical package/binary/path inventory, Git candidate-inventory hygiene and required `.gitignore` coverage evidence from `TEST-NAME-001`.
- `AC-053`: `PASS` — exact internal dependency versions, Cargo.lock, fail-closed deny policy, fresh advisory fetch and explicit unavailable result from `TEST-SUPPLY-001`.
- `AC-054`: `PASS` — deterministic closed stable-ID registry, complete TASK-001 record and negative traceability cases from `TEST-DOC-001`.
- Security result — `SEC-020`: `PASS`; no third-party production dependency was added, CI actions/tool versions are exact-pinned, and advisory unavailability cannot be reported as clean. Runtime SQLite hardening under `DATA-006` remains correctly deferred to TASK-004; TASK-001 preserves Rust 1.98.0 and SQLite 3.53.4 decision traceability.
- Baseline/diff result: `BASELINE-003` records and resolves the stale pre-TASK-001 Current State descriptions; no new regression remains, and review found no secret, debug bypass, public API behavior, migration, architecture drift or later-task implementation.

### TASK-002 start record — 2026-08-21

- Scope: `TASK-002` only; typed UUIDv7 IDs, SHA-256 digest value, UTC timestamp, RevisionNo and the minimal safe typed error baseline. No TASK-003 or later behavior is authorized.
- Feature/Requirements: `FUNC-001`; `REQ-001`; `API-010`; `DATA-012`; `SEC-017`; `SEC-020`.
- Decisions/gates read: `BASE-011`; `BASE-013`; `BASE-014`; `ADR-0003`; `ADR-0005`; `REVIEW-GAP-003`; completed `TASK-001` evidence.
- Acceptance obligations: `AC-055`; `AC-056`; `AC-057`; `AC-058`; `AC-059`.
- Verification obligations: `TEST-TYPE-001`; `TEST-PARSE-001`; `TEST-TIME-001`; `TEST-ERROR-001`; `TEST-ARCH-002`; `TEST-SUPPLY-002`; `TEST-DOC-002`.
- Planned file scope: root/workspace Cargo dependency declarations and lockfile; `crates/mengxia-types`; the minimal error module in `crates/mengxia-domain`; TASK-002-only tests/verification wiring; synchronized canonical/current-state lifecycle records. No proto, schema, migration, persistence, storage, Provider, Plugin, IPC or binary behavior.
- Public contract: exact Specification §8.1.1 and §14 contracts incorporated from the user-accepted `docs/proposals/TASK-002-GATE-PROPOSAL.md`.
- Security answers: all textual values are untrusted, exactly bounded, strictly parsed and canonicalized; error values retain no raw rejected input. This task has no authenticated operation, authorization decision, tenant, secret store, persistence transaction, network/process/file side effect, retry, idempotent command, migration or destructive behavior. ID generation is concurrency-tested and uses direct fallible OS time/entropy with the stateless UUID builder; it uses no MengXia-owned or dependency-owned shared counter/generator.
- Dependency answer: exact `uuid` 1.24.1/std, `getrandom` 0.4.3/std, `time` 0.3.55/std+formatting+parsing and dev-only `proptest` 1.11.0/std pins/features are accepted with default features disabled and must pass the existing fail-closed lock/license/advisory policy.
- Completion evidence required: every listed TEST ID maps to a deterministic command and passes; every listed AC and applicable security requirement has evidence; TASK-001 baseline remains green; no new regression, scope expansion, public API drift or unresolved applicable blocker remains.

### TASK-002 completion record — 2026-08-21

- Commit/worktree state: branch `main`, parent baseline commit `60b344571874946dc7fb77936ca1d50f40cb045d`; this record is part of the reviewed TASK-002 candidate and therefore does not self-claim its resulting commit hash. The completion handoff must report that hash and a clean tracked worktree.
- `TEST-TYPE-001`: `PASS` — `scripts/verify-task-002.sh TEST-TYPE-001`; UUIDv7 generation, marker typing, trait surface, byte/text round trips, deterministic time/entropy failure seams and parallel uniqueness sample passed.
- `TEST-PARSE-001`: `PASS` — `scripts/verify-task-002.sh TEST-PARSE-001`; malformed, noncanonical, non-ASCII, wrong UUID version/variant and numeric/time boundary inputs were rejected.
- `TEST-TIME-001`: `PASS` — `scripts/verify-task-002.sh TEST-TIME-001`; UTC year/nanosecond bounds, unique canonical `Z` text and checked revision exhaustion passed.
- `TEST-ERROR-001`: `PASS` — `scripts/verify-task-002.sh TEST-ERROR-001`; all 25 stable codes round-trip exactly and typed value/domain errors expose only static safe diagnostics.
- `TEST-ARCH-002`: `PASS` — `scripts/verify-task-002.sh TEST-ARCH-002`; exact public dependency surface, forbidden production edges and marker-mismatch compile-fail fixture passed.
- `TEST-SUPPLY-002`: `PASS` — `scripts/verify-task-002.sh TEST-SUPPLY-002`; exact pins/features/lock/license/advisory graph passed, production resolves only `getrandom` 0.4.3, dev-only `proptest` resolves 0.3.4, and unavailable advisory data fails as `UNVERIFIABLE`.
- `TEST-DOC-002`: `PASS` — `scripts/verify-task-002.sh TEST-DOC-002`; stable IDs, start/completion records and synchronized current-state markers passed positive and stale-state negative checks.
- `AC-055`: `PASS` — `TEST-TYPE-001`, `TEST-PARSE-001` and `TEST-ARCH-002` prove opaque marker-safe UUIDv7 values, canonical codecs and fallible stateless generation.
- `AC-056`: `PASS` — `TEST-TYPE-001` and `TEST-PARSE-001` prove exact 32-byte/lowercase-hex digest behavior without hashing APIs.
- `AC-057`: `PASS` — `TEST-TIME-001` and `TEST-PARSE-001` prove bounded UTC timestamps, unique canonical text and checked revisions.
- `AC-058`: `PASS` — `TEST-ERROR-001` proves the exact stable error taxonomy, typed mappings and input-safe diagnostics.
- `AC-059`: `PASS` — `TEST-ARCH-002` and `TEST-SUPPLY-002` prove the accepted public/dependency boundary and fail-closed supply policy.
- `SEC-017`: `PASS` — strict bounded parsers reject ambiguous/noncanonical/untrusted input and errors retain no rejected input; `TEST-PARSE-001` and `TEST-ERROR-001` provide negative evidence.
- `SEC-020`: `PASS` — exact dependency pins/features, lockfile, license/source/bans/advisory checks and the auditable dev-only duplicate path pass `TEST-SUPPLY-002` and `TEST-ARCH-002`.
- Baseline comparison: `scripts/verify-task-001.sh` passed after TASK-002, including format/build/check/Clippy/all-workspace tests, architecture/naming/supply/document gates. No pre-existing failure was reclassified and no new regression remains.
- Diff/scope result: only accepted TASK-002 values/errors, exact dependency policy, fixtures/tests/scripts and synchronized lifecycle documents changed. No proto, Serde, schema, migration, persistence, storage, IPC, binary, Provider, Plugin, authentication/authorization or destructive behavior was added; no test was deleted or weakened.
- Unexecuted required tests: none. TASK-003 and later tasks remain unauthorized and were not started.

### Accepted TASK-004-before-TASK-003 sequencing — 2026-08-21

- Decision: user selected Option A from `docs/proposals/TASK-003-GATE-PROPOSAL.md`.
- Reason: TASK-003 must compare peer UID with the durable recorded Library owner, while TASK-004 owns first-create owner persistence and the Library lock.
- Boundary: TASK-004 produces an opened Library context containing durable owner/lock authority; TASK-003 consumes that context only. Proto/framing/IPC crates cannot depend on SQLite or infer owner authority from eUID, environment, CLI or request fields.
- Stable-ID guarantee: no Task ID is renumbered or split. This is an execution dependency correction, not a Feature/Requirement/AC reassignment.
- Downstream invariants: TASK-006 continues to depend on TASK-004 and TASK-005; TASK-007 continues to depend on TASK-003 and TASK-006; TASK-011 depends on TASK-003 and the completed TASK-010 package foundation. The dependency graph must remain acyclic.
- Completion: TASK-004 is `DONE` under Specification v1.1.13, ADR-0006, the accepted supplement, the exact start record and the completion evidence below. TASK-003 remains `PENDING` and unauthorized until its own stable registry/start gate is reviewed; no later behavior was started.

### TASK-003 start record — 2026-08-25

```text
TASK: TASK-003
STATUS: IN_PROGRESS
DEPENDENCIES: TASK-002; TASK-004; BASE-007; BASE-008; BASE-012; BASE-013;
  BASE-014; BASE-016; BASE-017; DEC-007; DEC-012; DEC-016; DEC-017;
  DEC-019; DEC-021; DEC-022; ADR-0001; ADR-0004; ADR-0005
REQUIREMENTS: FUNC-001; API-001; API-002; API-003; API-008; API-009;
  API-010; SEC-005; SEC-013; SEC-014; SEC-017; SEC-020; SEC-021;
  REL-001; REL-006; CFG-001; CFG-003
ACCEPTANCE: AC-060; AC-061; AC-062; AC-063; AC-064
TESTS: TEST-PROTO-001; TEST-FRAME-001; TEST-HANDSHAKE-001;
  TEST-IPC-MACOS-001; TEST-ENDPOINT-003; TEST-CONFIG-003; TEST-AUTH-001;
  TEST-CLI-001; TEST-ARCH-003; TEST-SUPPLY-003; TEST-DOC-003
AUTHORIZED: exact §4 scope only
FORBIDDEN: exact §4 forbidden list
```

### TASK-003 completion record — 2026-08-26

- Evidence commit: `4f7bf27855b05c5080790aae3221ee10ae662431`; reviewed GitHub Actions run `32914222948` completed `SUCCESS` for both `Rust 1.98 arm64 macOS` and `TASK-003 real second-UID authorization` on the required `macos-26` runner. The exact toolchain preflight, retained TASK-001/TASK-002/TASK-004 baselines, all ten unprivileged mappings and the privileged mapping passed.
- Local developer evidence: `./scripts/verify-task-003.sh` passed after the final test-fixture correction. The real second-UID branch remained correctly excluded from local PASS ownership and was executed only by the formal wrapper.
- Diff result: implementation remains inside accepted §4. No product operation, Admin capability, persistence write, migration 0001+, CAS, TCP/HTTP, Provider/Plugin behavior, secret, debug bypass, dependency expansion or public authority leak was introduced. Required unexecuted tests: none.

`AC-060`: `PASS`; EVIDENCE: TEST-FRAME-001
`AC-061`: `PASS`; EVIDENCE: TEST-PROTO-001+TEST-HANDSHAKE-001
`AC-062`: `PASS`; EVIDENCE: TEST-IPC-MACOS-001
`AC-063`: `PASS`; EVIDENCE: TEST-AUTH-001+TEST-CLI-001+TEST-ARCH-003
`AC-064`: `PASS`; EVIDENCE: TEST-HANDSHAKE-001+TEST-ENDPOINT-003+TEST-CONFIG-003

`TEST-PROTO-001`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-PROTO-001
`TEST-FRAME-001`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-FRAME-001
`TEST-HANDSHAKE-001`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-HANDSHAKE-001
`TEST-IPC-MACOS-001`: `PASS`; EVIDENCE: scripts/verify-task-003-formal-second-uid.sh#TEST-IPC-MACOS-001
`TEST-ENDPOINT-003`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-ENDPOINT-003
`TEST-CONFIG-003`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-CONFIG-003
`TEST-AUTH-001`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-AUTH-001
`TEST-CLI-001`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-CLI-001
`TEST-ARCH-003`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-ARCH-003
`TEST-SUPPLY-003`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-SUPPLY-003
`TEST-DOC-003`: `PASS`; EVIDENCE: scripts/verify-task-003.sh#TEST-DOC-003

- `SEC-005`: `PASS` — peer identity is derived from the accepted Unix channel before any frame is read; caller actor/Admin fields cannot override it.
- `SEC-013`: `PASS` — malformed framing/proto/depth/version inputs fail closed with bounded work and safe errors.
- `SEC-014`: `PASS` — ordinary Client authorization is bound to the durable opened-Library owner UID; Admin remains disabled.
- `SEC-017`: `PASS` — configuration, endpoint and frame inputs are typed and bounded before mutation or decode.
- `SEC-020`: `PASS` — locked/offline dependency, descriptor, generator and supply-chain checks pass without ambient code generation.
- `SEC-021`: `PASS` — endpoint ownership, ACL, marker, collision and stale-cleanup matrices preserve fail-closed authority.

FORMAL_SECOND_UID_CI_REPOSITORY: XiaTian-X/MengXia
FORMAL_SECOND_UID_CI_WORKFLOW: .github/workflows/ci.yml
FORMAL_SECOND_UID_CI_JOB: task-003-second-uid
FORMAL_SECOND_UID_CI_RUNNER: macos-26
FORMAL_SECOND_UID_CI_COMMIT: 4f7bf27855b05c5080790aae3221ee10ae662431
FORMAL_SECOND_UID_CI_RUN: 32914222948
FORMAL_SECOND_UID_CI_RESULT: PASS

### TASK-004 start record — 2026-08-22

```text
TASK: TASK-004
STATUS: IN_PROGRESS
DEPENDENCIES: TASK-002; BASE-011; BASE-013; BASE-014; BASE-015; BASE-017;
  DEC-017; DEC-020; DEC-021; DEC-022; ADR-0001; ADR-0003; ADR-0004;
  ADR-0005; ADR-0006
REQUIREMENTS: FUNC-001; DATA-001; DATA-005; DATA-006; DATA-007; DATA-011;
  REL-001; SEC-017; SEC-020; SEC-021; CFG-001; CFG-003
ACCEPTANCE: AC-065; AC-066; AC-067; AC-068; AC-069; AC-070; AC-071;
  AC-072; AC-073
TESTS: TEST-SQLITE-004; TEST-CONFIG-004; TEST-BOOTSTRAP-004; TEST-PATH-004;
  TEST-MIGRATION-004; TEST-LOCK-004; TEST-QUEUE-004; TEST-ERROR-004;
  TEST-RECOVERY-004; TEST-WAL-004; TEST-CORRUPTION-004; TEST-ARCH-004;
  TEST-SUPPLY-004; TEST-DOC-004
AUTHORIZED: Cargo.toml; Cargo.lock; narrow workspace/naming/supply policy metadata;
  .github/workflows/ci.yml for the exact attested macos-26 gate only;
  crates/mengxia-store-sqlite/**; crates/mengxia-platform-fs/**;
  docs/provenance/macos-acl-ffi-toolchain-v1.toml;
  migrations/sqlite/0000_store_bootstrap.sql;
  third_party/libsqlite3-sys-0.38.2/**; TASK-004 tests/scripts/fixtures;
  synchronized canonical documents; the canonical error registry/module only for
  STORAGE_BUSY and STORAGE_CONFIGURATION_ERROR
FORBIDDEN: TASK-003 transport/daemon/CLI/Admin; migration 0001 or later;
  domain repositories; Blob/CAS, Provider, Plugin, Credential, Project, Rights,
  GC/Purge or product behavior; raw SQL API; custom VFS; system SQLite; unbounded
  wait/retry/detached work; architecture/public-interface expansion
```

- Accepted contract: `docs/proposals/TASK-004-GATE-PROPOSAL.md`, incorporated by
  Specification v1.1.13. The supplement's exact matrices control where this compact
  record summarizes behavior.
- Entry evidence: TASK-001/TASK-002 remain green; Option A/BASE-017 and ADR-0003,
  ADR-0004, ADR-0005, ADR-0006
  are accepted; AC-065..AC-073 and all fourteen TEST IDs are canonically defined;
  the developer/attested build distinction prevents local builds from claiming
  formal supply-chain PASS.
- Completion rule: do not mark DONE until each AC and TEST above has reproducible
  PASS evidence and the complete pre-existing workspace baseline remains green.
- Gate evidence update — 2026-08-24: `scripts/verify-task-004.sh` now maps all
  fourteen TEST IDs to executable commands, retains format/check/Clippy/full-workspace
  baselines, and is invoked by the reviewed arm64 `macos-26` workflow. The complete
  script passes locally in the default non-attested developer class, including
  environment rejection and compile/lint negative fixtures. Formal CI initially
  rejected the byte-distinct App Store-derived tool pins before Cargo; the corrected
  profile now uses reviewed runner-XIP clang/libtool bytes and emits observed digests
  before fail-closed comparison. Reviewed CI run `32695815747` passed the exact
  preflight, retained TASK-001 baseline and all fourteen TASK-004 gates.
- Code-review correction — 2026-08-24: the accepted §5.3 first-create clock/UUID
  production orchestration and `ID_GENERATION_UNAVAILABLE` mapping were absent even
  though the previous local gate passed (`REPO_STALE`). Fresh bootstrap now performs
  read-only parent authorization, samples each source exactly once before any root
  mutation, persists the one identity/timestamp through owner open and restart, and
  has absent/empty-root failure evidence for clock, timestamp and UUID source errors.
  `TEST-BOOTSTRAP-004` and `TEST-ERROR-004` include these cases; formal CI evidence
  passed in run `32695815747`.

### TASK-004 completion record — 2026-08-24

- Evidence commit: `bfcb15124cfc89e30656559e84a04c88be1561db`; reviewed GitHub Actions run `32695815747` completed `SUCCESS` on `macos-26-arm64` image `20260728.0273.1` in 4m07s. The exact attested Xcode/SDK/clang preflight, retained TASK-001 gates and complete TASK-004 gate script all passed.
- Local developer evidence: default non-attested `scripts/verify-task-004.sh TEST-SUPPLY-004` passed its tool/source/environment policy, advisories, bans, licenses, sources and retained format/check/Clippy/full-workspace test baseline without requiring runner-XIP tool bytes.
- `TEST-SQLITE-004`: `PASS`
- `TEST-CONFIG-004`: `PASS`
- `TEST-BOOTSTRAP-004`: `PASS`
- `TEST-PATH-004`: `PASS`
- `TEST-MIGRATION-004`: `PASS`
- `TEST-LOCK-004`: `PASS`
- `TEST-QUEUE-004`: `PASS`
- `TEST-ERROR-004`: `PASS`
- `TEST-RECOVERY-004`: `PASS`
- `TEST-WAL-004`: `PASS`
- `TEST-CORRUPTION-004`: `PASS`
- `TEST-ARCH-004`: `PASS`
- `TEST-SUPPLY-004`: `PASS`
- `TEST-DOC-004`: `PASS`
- `AC-065`: `PASS` — exact bundled SQLite and reviewed runner-XIP toolchain evidence passed before Cargo with no fallback.
- `AC-066`: `PASS` — path/bootstrap/lock gates prove fail-closed first-create authority and durable intent ordering.
- `AC-067`: `PASS` — migration/reopen/corruption gates prove the immutable bootstrap schema, checksum and typed singleton contract.
- `AC-068`: `PASS` — lock/recovery gates prove one retained Library authority, finite contention and no split-brain cleanup guess.
- `AC-069`: `PASS` — queue tests prove bounded admission, exact terminal disposition and joined shutdown.
- `AC-070`: `PASS` — architecture/supply gates prove bootstrap-only schema, isolated FFI, source-pinned SQLite and no raw/later capability.
- `AC-071`: `PASS` — SIGKILL, WAL/SHM and deterministic corruption matrices recover proven state or fail closed with redacted errors.
- `AC-072`: `PASS` — configuration tests prove pure typed tightening-only validation before mutation without production source precedence claims.
- `AC-073`: `PASS` — real/synthetic path and ACL matrices prove retained whole-prefix authority and isolated bounded FFI.
- `SEC-017`: `PASS` — typed/bounded input and path/config/schema validation fail closed before mutation; diagnostics retain no rejected input.
- `SEC-020`: `PASS` — exact source/tool/dependency pins, offline lock, advisory, bans, license and source gates pass in formal CI.
- `SEC-021`: `PASS` — owner/mode/ACL/no-follow/retained-descriptor and lock/recovery negative matrices pass without unauthorized cleanup.
- Baseline/diff result: no TASK-001 regression, public API expansion, architecture drift, migration rewrite, secret, debug bypass or TASK-003/later behavior was introduced. Required unexecuted tests: none.

### TASK-005 accepted gate / pre-start record — 2026-08-26

- Status: `PENDING / READY FOR START`; this is not an `IN_PROGRESS` record and grants
  no implementation authority.
- Accepted contract: Specification v1.1.18, ADR-0007 and
  `docs/proposals/TASK-005-GATE-PROPOSAL.md`.
- Stable acceptance: AC-074, AC-075, AC-076, AC-077, AC-078, AC-079, AC-080,
  AC-081.
- Stable tests: TEST-CONFIG-005, TEST-NAMESPACE-005, TEST-PATH-005,
  TEST-SOURCE-005, TEST-STREAM-005, TEST-CONTROL-005, TEST-RESOURCE-005,
  TEST-PROMOTE-005, TEST-LOCATION-005, TEST-RECOVERY-005, TEST-ORPHAN-005,
  TEST-CONCURRENCY-005, TEST-ERROR-005, TEST-LIFECYCLE-005, TEST-ARCH-005,
  TEST-SUPPLY-005, TEST-DOC-005.
- Activation condition: copy the proposal §16.1 exact start record into this Plan,
  switch canonical/AGENTS lifecycle to `IN_PROGRESS`, and run the retained document
  and TASK-003 aggregate gates once before production edits.
- Completed-task disposition: TASK-004 remains `DONE`; its current two-entry
  namespace is valid repository reality. The bounded optional-`storage`
  compatibility change is an authorized TASK-005 implementation obligation, not a
  retroactive TASK-004 failure. TASK-003 has no required production change.

### TASK-005 start record — 2026-08-26

STATUS: IN_PROGRESS
SCOPE: TASK-005 ONLY — Local BlobStorage/CAS custody primitive; no product ingest,
       database registration, domain Location persistence, deletion or GC.

FEATURE: FUNC-002 (storage precondition only; feature remains incomplete)
REQUIREMENTS:
  DATA-002, DATA-003, DATA-004, DATA-013, PERF-001, REL-001, REL-004, REL-006,
  SEC-017, SEC-020, SEC-021,
  CFG-001, CFG-003, BASE-009, BASE-011, BASE-013, BASE-014, BASE-015,
  BASE-016, BASE-017, BASE-018
DECISIONS:
  ADR-0002, ADR-0003, ADR-0004, ADR-0005, ADR-0006, ADR-0007
PREREQUISITES: TASK-002 DONE; TASK-004 DONE
ACCEPTANCE:
  AC-074, AC-075, AC-076, AC-077, AC-078, AC-079, AC-080, AC-081
TESTS:
  TEST-CONFIG-005, TEST-NAMESPACE-005, TEST-PATH-005, TEST-SOURCE-005,
  TEST-STREAM-005, TEST-CONTROL-005, TEST-RESOURCE-005, TEST-PROMOTE-005,
  TEST-LOCATION-005, TEST-RECOVERY-005, TEST-ORPHAN-005,
  TEST-CONCURRENCY-005, TEST-ERROR-005, TEST-LIFECYCLE-005, TEST-ARCH-005,
  TEST-SUPPLY-005, TEST-DOC-005
DEVELOPER_GATE: scripts/verify-task-005.sh developer (FAST_PASS only)
FORMAL_COMPLETION_GATE: scripts/verify-task-005.sh formal (all TEST IDs PASS)
AUTHORIZED_FILES: proposal §3.1 exact list and symbol restrictions
FORBIDDEN: proposal §3.2; TASK-006 and later remain unauthorized

### TASK-005 local completion candidate — 2026-08-27 (historical pre-CI state)

- Worktree evidence: the exact §3.1 implementation scope and tests are present but
  uncommitted. `scripts/verify-task-005.sh developer` passes after the final scope
  and lifecycle corrections.
- Full local evidence: `scripts/verify-task-005.sh formal` passes on the current APFS
  host, including all seventeen TEST IDs, 30 KILL points, 78 named fault seams,
  generated 1/10/100 GiB O(buffer) streams, supply-chain checks, retained
  TASK-001/TASK-002/TASK-004/TASK-003 gates and workspace-wide offline tests.
- Diff evidence: every changed path is inside proposal §3.1; the two CAS/recovery
  integration tests live under the authorized `mengxia-storage-local/tests/**`
  boundary. No TASK-006 schema/domain/registration, product API, delete/GC,
  Provider/Plugin/Admin behavior, secret, debug bypass or unbounded worker was added.
- Remaining evidence at that point: a committed candidate still had to pass the
  reviewed `macos-26` main CI job running `scripts/verify-task-005.sh formal`; until
  then TASK-005 correctly remained `IN_PROGRESS`. The completed evidence follows.

### TASK-005 completion record — 2026-08-27

- Scope result: TASK-005's Local BlobStorage/CAS custody primitive is implemented
  within proposal §3.1 only. No product ingest, database/domain registration,
  migration 0001+, source deletion, orphan deletion, GC/Purge, Admin, Plugin,
  Provider, Credential or later-task behavior was added.
- Evidence commit: `f516faafe50707b88f51f25c03be07f917f8943f` (implementation
  commit `88e7b3413db5607651f2c842f6d0c1f03d513968` plus the exact
  Clippy build-class gate correction); reviewed GitHub Actions run `33073580258`
  completed `SUCCESS` on `macos-26`.
- Gate correction evidence: run `33072816350` passed the seventeen fast TASK-005
  mappings, then correctly failed closed because the new gate retained attested FFI
  class around Cargo's legitimate Clippy workspace wrapper. Classification:
  `REPO_STALE`. The correction reused the established TASK-001/004 Clippy-only
  environment boundary, added an architecture regression assertion and did not
  weaken the build script or production behavior.
- `TEST-CONFIG-005`: `PASS`
- `TEST-NAMESPACE-005`: `PASS`
- `TEST-PATH-005`: `PASS`
- `TEST-SOURCE-005`: `PASS`
- `TEST-STREAM-005`: `PASS`
- `TEST-CONTROL-005`: `PASS`
- `TEST-RESOURCE-005`: `PASS`
- `TEST-PROMOTE-005`: `PASS`
- `TEST-LOCATION-005`: `PASS`
- `TEST-RECOVERY-005`: `PASS`
- `TEST-ORPHAN-005`: `PASS`
- `TEST-CONCURRENCY-005`: `PASS`
- `TEST-ERROR-005`: `PASS`
- `TEST-LIFECYCLE-005`: `PASS`
- `TEST-ARCH-005`: `PASS`
- `TEST-SUPPLY-005`: `PASS`
- `TEST-DOC-005`: `PASS`
- `AC-074`: `PASS` — source-free typed configuration, exact path headroom and
  config/authority binding fail before mutation.
- `AC-075`: `PASS` — Blob root, fixed Library binding, internal directories/files
  and local source authority are descriptor-first, no-follow, exact-case and bounded;
  no raw path/fd/lock/general opener escapes the infrastructure boundary.
- `AC-076`: `PASS` — the retained regular-file handle, before/after identity and one
  EOF probe detect source mutation; success, failure and crash never alter source
  bytes or metadata.
- `AC-077`: `PASS` — SHA-256 and exact length use one O(buffer) stream; every accepted
  cancellation/deadline checkpoint is joined, and formal 1/10/100 GiB evidence
  keeps media outside DB/protocol/logs.
- `AC-078`: `PASS` — one atomic logical/physical admission enforces all concurrency,
  size, staging and free-space limits without a second backpressure result or
  oversubscription.
- `AC-079`: `PASS` — exact-case no-replace promotion, rehash, sync ordering and
  verified dedup produce durable canonical bytes; backend-instance identity and the
  opaque 85-byte locator remain stable across same-inode root rename.
- `AC-080`: `PASS` — every named crash/fault prefix and bounded orphan/recovery path
  preserves or reports evidence, accounts safely and never guesses ownership or
  deletes prior-process staging automatically.
- `AC-081`: `PASS` — joined workers/channels, panic paths, shutdown and lock lifetime
  have one bounded terminal disposition with no detached work.
- `SEC-017`: `PASS` — untrusted config/path/source/metadata/digest inputs are typed,
  bounded and mapped to static redacted errors.
- `SEC-020`: `PASS` — locked offline build, exact attested toolchain, advisories,
  bans, licenses and sources passed reviewed CI.
- `SEC-021`: `PASS` — descriptor-first no-follow authority, owner/mode/ACL checks,
  exact-case no-clobber publish and fail-closed cleanup/recovery matrices pass.
- Formal detail: all 30 KILL points, 78 fault seams and generated 1/10/100 GiB
  O(buffer) streams passed; retained TASK-001/TASK-002/TASK-004/TASK-003 and full
  workspace gates passed. Required unexecuted tests: `NONE`.
- Diff review: no scope creep, architecture drift, accidental API expansion,
  migration rewrite, secret, debug bypass, unbounded retry/queue or backward-
  compatibility regression was found.
- Lifecycle result: TASK-005 is `DONE`; implementation authority is `NONE`;
  this remained true until TASK-006 received the independent start gate below.

### TASK-006 start record — 2026-08-28

STATUS: IN_PROGRESS
SCOPE: TASK-006 ONLY — Asset domain, CommandRecord/event persistence and immutable
       0001_library_assets; no source/CAS orchestration or product transport.

FEATURES: FUNC-002; FUNC-003 (domain/persistence contribution only)
REQUIREMENTS:
  REQ-001, REQ-002, REQ-004, REQ-005, REQ-008, REQ-011, REQ-012,
  DATA-001, DATA-007, DATA-009, DATA-010, DATA-011, DATA-013,
  SEC-017, SEC-020, SEC-021, REL-001, REL-004, REL-005, REL-006
DECISIONS:
  BASE-007, BASE-008, BASE-009, BASE-011, BASE-013, BASE-014, BASE-016,
  BASE-017, BASE-018,
  DEC-003, DEC-006, DEC-007, DEC-008, DEC-016, DEC-017, DEC-018,
  DEC-019, DEC-020, DEC-021, DEC-022,
  ADR-0001, ADR-0002, ADR-0003, ADR-0004, ADR-0005, ADR-0006, ADR-0007, ADR-0008
PREREQUISITES: TASK-004 DONE; TASK-005 DONE
ACCEPTANCE:
  AC-082, AC-083, AC-084, AC-085, AC-086, AC-087, AC-088, AC-089, AC-090
CONTRIBUTOR_ACCEPTANCE: AC-002, AC-005, AC-006, AC-007, AC-008
TESTS:
  TEST-DOMAIN-006, TEST-MAPPER-006, TEST-MIGRATION-006, TEST-SCHEMA-006,
  TEST-COMMAND-006, TEST-CONCURRENCY-006, TEST-EVENT-006, TEST-CUSTODY-006,
  TEST-ERROR-006, TEST-RECOVERY-006, TEST-LIFECYCLE-006, TEST-ARCH-006,
  TEST-SUPPLY-006, TEST-DOC-006
DEVELOPER_GATE: scripts/verify-task-006.sh developer
FORMAL_COMPLETION_GATE: scripts/verify-task-006.sh formal
AUTHORIZED_FILES: proposal §3 exact list and restrictions
FORBIDDEN: proposal §3.1; TASK-007 and later remain unauthorized

Activation evidence: reviewed proposal v0.2.1 closed all external findings; the
user accepted the candidate and authorized execution on 2026-08-28. The exact
migration bytes/hash and existing crate/lifecycle dependency boundaries were
revalidated, then document/naming/format and retained TASK-005 developer gates
passed before production edits. The accepted contract is proposal v0.2.2 and
Specification v1.1.22.

### TASK-006 completion record — 2026-08-29

- Scope result: implemented only the accepted Asset domain, typed DTO/row boundaries,
  CommandRecord/event persistence, immutable `0001_library_assets`, recovery and
  bounded single-writer lifecycle. No TASK-007 IPC/CLI/source/CAS orchestration,
  destructive behavior, later migration, dependency or unsafe/FFI expansion was added.
- Evidence commit: `60b6616c20d677632ca25b8b72340fc3a639db54`.
- Review correction commit: `10455605556984e48def16efc27fb52338109944`.
- Local command: `scripts/verify-task-006.sh formal` — `PASS` on the exact correction.
- External evidence: reviewed GitHub Actions run `33257331689` at
  `10455605556984e48def16efc27fb52338109944` — TASK-006 formal aggregate `PASS`
  in 12m05s; retained TASK-003 real second-UID job `PASS` in 6m48s.
- First-run disposition: run `33256714550` found a `REPO_STALE` retained TASK-005
  Blob-lock lifetime race caused by a close-on-exec descriptor inherited during a
  concurrent spawn. The private lock guard now explicitly unlocks on drop and a
  surviving-duplicate-descriptor regression passes; public API, migrations,
  dependencies and architecture boundaries are unchanged.
- `TEST-DOMAIN-006`: `PASS` — aggregate/value/state/cap invariants and marker
  separation, including boundary/property and compile-fail evidence.
- `TEST-MAPPER-006`: `PASS` — exact domain/row round trips and malformed-row classes.
- `TEST-MIGRATION-006`: `PASS` — fixed 0001 bytes/digest/order, 0000 preservation,
  upgrade, reopen and rollback behavior.
- `TEST-SCHEMA-006`: `PASS` — complete schema/table/index/FK/trigger/row allowlist
  and corruption negatives.
- `TEST-COMMAND-006`: `PASS` — command binding, external/pure claim, replay,
  rejection and recovery state matrix.
- `TEST-CONCURRENCY-006`: `PASS` — duplicate command, shared Blob, expected-revision
  and queue/shutdown races.
- `TEST-EVENT-006`: `PASS` — atomic state/outcome/event allocation, rollback,
  overflow and append-only denial.
- `TEST-CUSTODY-006`: `PASS` — consumed DurableBlob/single Member, shared
  Blob/distinct Asset and Location-only mutation assertions.
- `TEST-ERROR-006`: `PASS` — exact variant/code/retry/static-display mapping and
  redaction canaries.
- `TEST-RECOVERY-006`: `PASS` — migration/transaction SIGKILL and statement-fault
  prefixes have exact restart dispositions.
- `TEST-LIFECYCLE-006`: `PASS` — receipt drop, panic, backpressure, joined shutdown
  and Library-lock lifetime remain bounded.
- `TEST-ARCH-006`: `PASS` — dependency/public surface/file scope and forbidden
  fixtures reject unauthorized expansion.
- `TEST-SUPPLY-006`: `PASS` — locked/offline/minimal dependencies, advisories,
  licenses and sources pass.
- `TEST-DOC-006`: `PASS` — supplement/ADR/requirements/AC/TEST/lifecycle and
  downstream ownership agree.
- `AC-082`: `PASS` — typed aggregate/value/row boundaries enforce the accepted
  Asset graph invariants without exposing persistence representation.
- `AC-083`: `PASS` — immutable 0001 migration and complete reopen validation preserve
  0000 and reject incompatible prefixes/corruption.
- `AC-084`: `PASS` — managed registration consumes exact custody proof, preserves
  shared Blob versus distinct Asset identity and rejects invalid graph construction.
- `AC-085`: `PASS` — durable command claim, duplicate, completion, rejection and
  prior-runtime recovery produce the exact replay/conflict/fail-closed outcomes.
- `AC-086`: `PASS` — expected-revision mutation and append-only events are atomic,
  monotonic and conflict-safe.
- `AC-087`: `PASS` — state, command outcome, provenance and domain events commit or
  roll back together with allocator integrity.
- `AC-088`: `PASS` — persisted custody/location data remains opaque, bounded and
  separated from Asset identity and revision semantics.
- `AC-089`: `PASS` — writer admission, receipt loss, panic, shutdown and recovery
  retain one bounded joined disposition without detached work.
- `AC-090`: `PASS` — exact file/dependency/public-surface scope, supply policy,
  documentation and all retained repository gates pass with no regression.
- `SEC-017`: `PASS` — untrusted DTO/row/configuration inputs are typed, bounded and
  mapped to static redacted errors; malformed rows fail closed.
- `SEC-020`: `PASS` — locked offline build, pinned toolchain, advisories, bans,
  licenses and sources passed reviewed CI.
- `SEC-021`: `PASS` — opaque custody authority, transaction/recovery fail-closed
  behavior, immutable migrations and negative architecture tests pass.
- `SEC-005`: `NOT_APPLICABLE`; `SEC-013`: `NOT_APPLICABLE`; `SEC-014`:
  `NOT_APPLICABLE` — TASK-006 exposes no product transport/authentication boundary,
  and architecture tests prove no caller-supplied principal or tenant claim entered.
- Baseline comparison: all retained TASK-001/TASK-002/TASK-004/TASK-003/TASK-005,
  workspace, Clippy and supply-chain gates pass. No new regression remains.
- Required unexecuted tests: `NONE`.
- Diff review: no scope creep, accidental API expansion, architecture drift,
  migration rewrite, unnecessary dependency, unsafe expansion, secret/debug bypass,
  unbounded retry/queue or backward-compatibility regression remains.
- Lifecycle result: TASK-006 is `DONE`; implementation authority is `NONE`;
  TASK-007 and every later task remain unauthorized pending an independent gate.

### TASK-007 start record — 2026-08-30

```text
TASK007_CANONICAL_GATE: ACCEPTED
TASK007_LIFECYCLE: IN_PROGRESS
TASK007_IMPLEMENTATION_AUTHORITY: TASK_007_ONLY

SCOPE: TASK-007 ONLY — authenticated single-command copy ingest from CLI through
       durable CAS and atomic Asset registration; changed storage instances fail
       closed and are not rebound.
FEATURE: FUNC-002
REQUIREMENTS:
  REQ-001, REQ-002, REQ-008, REQ-010, REQ-011, REQ-013,
  DATA-002, DATA-003, DATA-004, DATA-009, DATA-013,
  API-001, API-002, API-003, API-008, API-010,
  SEC-005, SEC-013, SEC-017, SEC-020, SEC-021,
  REL-001, REL-004, REL-005, REL-006, PERF-001, CFG-001, CFG-003
PREREQUISITES: TASK-003 DONE; TASK-005 DONE; TASK-006 DONE
DECISIONS:
  BASE-007, BASE-009, BASE-011, BASE-013, BASE-014, BASE-015, BASE-016,
  BASE-017, BASE-018,
  DEC-003, DEC-006, DEC-007, DEC-008, DEC-016, DEC-017, DEC-018,
  DEC-019, DEC-020, DEC-021, DEC-022,
  ADR-0002, ADR-0004, ADR-0005, ADR-0007, ADR-0008, ADR-0009
ACCEPTANCE: AC-001, AC-002, AC-003, AC-004, AC-005, AC-006, AC-007, AC-008, AC-009
TESTS:
  TEST-PROTO-007, TEST-CLI-007, TEST-CONFIG-007, TEST-AUTH-007,
  TEST-DIGEST-007, TEST-INGEST-007, TEST-SOURCE-007, TEST-CUSTODY-007,
  TEST-COMMAND-007, TEST-CONCURRENCY-007, TEST-CANCEL-007,
  TEST-RECOVERY-007, TEST-ROOT-007, TEST-ERROR-007, TEST-LIFECYCLE-007,
  TEST-ARCH-007, TEST-SUPPLY-007, TEST-DOC-007, TEST-ENDTOEND-007
DEVELOPER_GATE: scripts/verify-task-007.sh developer
FORMAL_COMPLETION_GATE: scripts/verify-task-007.sh formal
AUTHORIZED_FILES: accepted proposal v0.1.4 §3 exact list and restrictions
FORBIDDEN: proposal §3.1; root rebind and TASK-008+ remain unauthorized
```

Activation evidence: independent review of proposal v0.1.2 found one existing-store
fatal-gate mismatch, an incomplete wire safe-message contract and an abbreviated
Decision list. Proposal v0.1.3 closed those three against the real TASK-003/005/006
interfaces; v0.1.4 additionally records the reviewed protocol-intent, endpoint
pre-publication recovery, retained-evidence and cross-kind raw-ID corrections without
changing migrations or later-task authority. The user authorized correction and
TASK-007-only implementation. Canonical document, naming, formatting and retained
baseline gates must pass before completion review.

Local completion-review checkpoint — 2026-08-31: the TASK-007 candidate, all
nineteen developer mappings, full workspace tests, Clippy, docs, naming and retained
developer aggregates pass after correcting `REVIEW-CONFLICT-016` through `018`.
Those corrections restore legacy handshake range/error fidelity, complete config
file post-read authority revalidation and retain the product-session permit through
terminal response close. Required unexecuted evidence is the reviewed formal
`macos-26` aggregate (including the separate real-second-UID job); that evidence is
now supplied by the completion record below.

### TASK-007 completion record — 2026-08-31

- Exact reviewed head: `084f8269d0e9421bf909ae7d9a44e83cae3e9a9a`.
- Formal evidence: arm64 `macos-26` GitHub Actions run `33401785647`; TASK-007
  aggregate PASS in 10m37s and retained TASK-003 real second-UID PASS in 8m47s.
- Acceptance: `AC-001`, `AC-002`, `AC-003`, `AC-004`, `AC-005`, `AC-006`,
  `AC-007`, `AC-008`, `AC-009` are `PASS` through the exact mapped tests.
- Security: `SEC-005`, `SEC-013`, `SEC-017`, `SEC-020`, `SEC-021` are `PASS`.
- Reliability/data: `REL-001`, `REL-004`, `REL-005`, `REL-006`, `DATA-002`,
  `DATA-003`, `DATA-004`, `DATA-009`, `DATA-013` are `PASS`.
- Tests: `TEST-PROTO-007`, `TEST-CLI-007`, `TEST-CONFIG-007`, `TEST-AUTH-007`,
  `TEST-DIGEST-007`, `TEST-INGEST-007`, `TEST-SOURCE-007`, `TEST-CUSTODY-007`,
  `TEST-COMMAND-007`, `TEST-CONCURRENCY-007`, `TEST-CANCEL-007`,
  `TEST-RECOVERY-007`, `TEST-ROOT-007`, `TEST-ERROR-007`,
  `TEST-LIFECYCLE-007`, `TEST-ARCH-007`, `TEST-SUPPLY-007`, `TEST-DOC-007` and
  `TEST-ENDTOEND-007` pass with formal stress, retained gates, workspace, Clippy,
  doc/naming and supply-chain checks; required unexecuted tests: `NONE`.
- Baseline/diff: no new regression, migration change, public authority expansion,
  root rebind, source deletion, adopt/reference, Admin/TCP or TASK-008+ behavior.
- Lifecycle: TASK-007 is `DONE`; implementation authority is `NONE`.

### TASK-008 start record — 2026-09-04

```text
TASK008_CANONICAL_GATE: ACCEPTED
TASK008_LIFECYCLE: IN_PROGRESS
TASK008_IMPLEMENTATION_AUTHORITY: TASK_008_ONLY

SCOPE: TASK-008 ONLY — bounded Library verification/issues/status, Asset inspect/list,
       one-member no-clobber materialization and Core observability/health baseline.
FEATURES: FUNC-001, FUNC-003, FUNC-010
REQUIREMENTS:
  REQ-001, REQ-010, REQ-011, REQ-013,
  DATA-002, DATA-003, DATA-004, DATA-009, DATA-013,
  API-001, API-002, API-003, API-008, API-010, API-011,
  SEC-005, SEC-012, SEC-013, SEC-017, SEC-020, SEC-021,
  REL-001, REL-004, REL-005, REL-006, REL-008,
  OPS-001, OPS-002, OPS-003, OPS-004,
  CFG-001, CFG-003
PREREQUISITES: TASK-003 DONE; TASK-004 DONE; TASK-005 DONE;
               TASK-006 DONE; TASK-007 DONE
DECISIONS:
  BASE-001, BASE-002, BASE-003, BASE-004, BASE-007, BASE-010,
  BASE-011, BASE-012, BASE-013, BASE-014, BASE-016, BASE-017,
  BASE-018, BASE-019,
  DEC-016, DEC-017, DEC-019, DEC-020, DEC-021, DEC-022,
  REVIEW-CONFLICT-021, REVIEW-CONFLICT-022, REVIEW-CONFLICT-023,
  REVIEW-CONFLICT-024, REVIEW-CONFLICT-025, REVIEW-CONFLICT-026,
  REVIEW-CONFLICT-027, REVIEW-CONFLICT-028, REVIEW-CONFLICT-029,
  REVIEW-CONFLICT-030, REVIEW-CONFLICT-031,
  ADR-0002, ADR-0004, ADR-0005, ADR-0007, ADR-0008, ADR-0009,
  ADR-0010, ADR-0011
ACCEPTANCE: AC-017, AC-018, AC-019
AC-015_EVIDENCE: prerequisite local-first health seam only; final PASS owned TASK-015
TESTS:
  TEST-PROTO-008, TEST-CLI-008, TEST-CONFIG-008, TEST-AUTH-008,
  TEST-CURSOR-008, TEST-QUERY-008, TEST-PAGINATION-008, TEST-VERIFY-008,
  TEST-CORRUPTION-008, TEST-DESTINATION-008, TEST-MATERIALIZE-008,
  TEST-RECOVERY-008, TEST-CANCEL-008, TEST-OBSERVABILITY-008,
  TEST-HEALTH-008, TEST-ERROR-008, TEST-LIFECYCLE-008, TEST-ARCH-008,
  TEST-SUPPLY-008, TEST-DOC-008, TEST-ENDTOEND-008
DEVELOPER_GATE: scripts/verify-task-008.sh developer
FORMAL_COMPLETION_GATE: scripts/verify-task-008.sh formal
AUTHORIZED_FILES: accepted proposal v0.2.5 §3 exact list and restrictions
FORBIDDEN: proposal §3.1; migrations/root rebind/deletion/Admin/TASK-009+ remain unauthorized
```

Activation evidence: independent review of proposal v0.2.4 rechecked its allocator-
bounded query plans against bundled SQLite 3.53.4, immutable migration 0001, the
existing command/replay state machine, platform authority and protocol build/test
surfaces. The review found no unresolved blocker. Proposal v0.2.5 records the
acceptance-only transition; the user authorized implementation after a successful
review. ADR-0011 and Specification v1.1.30 are the canonical contract. Documentation
gates must pass before STEP-2, and no step automatically enters TASK-009.

### TASK-008 completion record — 2026-09-08

- Exact reviewed head: `7aeb032a75edbe85050cf470d910bc53a85d74cf`.
- Formal evidence: arm64 `macos-26` GitHub Actions run `34188886713`; repository
  formal aggregate PASS in 7m58s and retained TASK-003 real second-UID PASS in 1m12s.
- Acceptance: `AC-017`, `AC-018` and `AC-019` are `PASS`; the AC-015 prerequisite
  health seam passes without claiming TASK-015's complete Provider obligation.
- Security: `SEC-005`, `SEC-012`, `SEC-013`, `SEC-017`, `SEC-020` and `SEC-021`
  are `PASS` through server-derived identity, bounded inputs/work, destination and
  no-clobber authority, redaction, immutable migration and supply-chain evidence.
- Tests: `TEST-PROTO-008`, `TEST-CLI-008`, `TEST-CONFIG-008`, `TEST-AUTH-008`,
  `TEST-CURSOR-008`, `TEST-QUERY-008`, `TEST-PAGINATION-008`, `TEST-VERIFY-008`,
  `TEST-CORRUPTION-008`, `TEST-DESTINATION-008`, `TEST-MATERIALIZE-008`,
  `TEST-RECOVERY-008`, `TEST-CANCEL-008`, `TEST-OBSERVABILITY-008`,
  `TEST-HEALTH-008`, `TEST-ERROR-008`, `TEST-LIFECYCLE-008`, `TEST-ARCH-008`,
  `TEST-SUPPLY-008`, `TEST-DOC-008` and `TEST-ENDTOEND-008` pass;
  required unexecuted tests: `NONE`.
- Regression handling: run `34083459898` caught the TASK-008-introduced client help
  compatibility regression at retained `TEST-CONFIG-003`; commit `853e69d` restored
  the exact stable TASK-003 line and added a local assertion. The final completion
  rerun exposed a read-receipt/slot-release ordering race; commit `7aeb032` made
  read-slot release precede observable completion and added exact lifecycle
  assertions. The complete local repository gate and final formal run then passed.
- Baseline/diff: no migration/schema/dependency/unsafe change, CAS path disclosure,
  root rebind, overwrite/delete/adopt, Admin/Provider/Plugin/Credential/GC capability,
  unbounded queue/retry or TASK-009+ behavior.
- Lifecycle: TASK-008 is `DONE`; implementation authority is `NONE`.

### TASK-009 start record — 2026-09-09

```text
TASK009_CANONICAL_GATE: ACCEPTED
TASK009_SPECIFICATION_VERSION: 1.1.34
TASK009_LIFECYCLE: IN_PROGRESS
TASK009_IMPLEMENTATION_AUTHORITY: TASK_009_ONLY

SCOPE: TASK-009 ONLY — forward migration 0002, extensible bounded command/event
       outcomes, Asset revision/lifecycle product operations and Project/Subject/
       WorkRevision/Take semantic commands/queries.
FEATURES: FUNC-003, FUNC-004
REQUIREMENTS:
  REQ-003, REQ-004, REQ-006, REQ-007, REQ-008, REQ-010, REQ-011,
  REQ-012, REQ-013, REQ-014,
  DATA-001, DATA-007, DATA-009, DATA-010, DATA-011, DATA-012,
  API-001, API-002, API-003, API-008, API-010, API-011,
  SEC-005, SEC-013, SEC-014, SEC-017, SEC-020, SEC-021,
  REL-001, REL-004, REL-005, REL-006,
  OPS-001, OPS-002, OPS-003, OPS-004, CFG-001, CFG-003
PREREQUISITES: TASK-006 DONE; TASK-008 DONE; REVIEW-GAP-005 CLOSED;
               ADR-0012 ACCEPTED
DECISIONS:
  BASE-001, BASE-002, BASE-003, BASE-004, BASE-007, BASE-010,
  BASE-011, BASE-012, BASE-014, BASE-016, BASE-018, BASE-019,
  DEC-001, DEC-002, DEC-003, DEC-004, DEC-006, DEC-007, DEC-008,
  DEC-015, DEC-016, DEC-017, DEC-019, DEC-020, DEC-021,
  ADR-0001, ADR-0003, ADR-0004, ADR-0008, ADR-0009, ADR-0010,
  ADR-0011, ADR-0012
ACCEPTANCE: AC-011, AC-091, AC-092, AC-093, AC-094, AC-095,
            AC-096, AC-097
UNSCORED_PREREQUISITE_ONLY: AC-010; REQ-003
CONTRIBUTOR_ONLY: AC-016; AC-041; REQ-006; REQ-015
TESTS:
  TEST-MIGRATION-009, TEST-SCHEMA-009, TEST-OUTCOME-009,
  TEST-REPLAY-009, TEST-EVENT-009, TEST-DOMAIN-009, TEST-JSON-009,
  TEST-CONFIG-009, TEST-PROTO-009, TEST-CLI-009, TEST-AUTH-009,
  TEST-PROJECT-009, TEST-SUBJECT-009, TEST-WORK-009, TEST-TAKE-009,
  TEST-ASSET-LIFECYCLE-009, TEST-CONCURRENCY-009,
  TEST-PAGINATION-009, TEST-CORRUPTION-009, TEST-RECOVERY-009,
  TEST-ERROR-009, TEST-OBSERVABILITY-009, TEST-LIFECYCLE-009,
  TEST-ARCH-009, TEST-SUPPLY-009, TEST-DOC-009,
  TEST-ENDTOEND-009
DEVELOPER_GATE: scripts/verify-task-009.sh developer
FORMAL_COMPLETION_GATE: scripts/verify-task-009.sh formal
AUTHORIZED_FILES: accepted proposal v0.1.5 §3 exact list
FORBIDDEN: accepted proposal §3.1; TASK-010+ remains unauthorized
```

Activation evidence: independent review recomputed the migration candidate bytes and
SHA-256, executed a populated exact-0001 upgrade with bundled SQLite 3.53.4, and
found no unresolved design/security conflict in proposal v0.1.5 or ADR-0012. The
retained developer baseline passed before the user explicitly authorized start.
No completion evidence is claimed by this record.

Scope-correction evidence: the full workspace baseline exposed one stale TASK-008
test that bound v1.2 hashes to the mutable current protocol path. Proposal v0.1.4
binds those hashes to frozen TASK-008 fixtures, adds exact current-v1.3 provenance
evidence, and adds only `task_008_foundation.rs`, the ingest test fake and the
creative query adapter to the exact whitelist. This correction does not reopen
TASK-008 behavior or authorize TASK-010+.

Retained-formal scope-correction evidence: after the complete developer gate passed,
the recursive formal gate exposed a stale TASK-003 integration fixture that tried
to start the current protocol-1.3 daemon with decode depth 3. Proposal v0.1.5 adds
only `scripts/run-task-003-cli-tests.sh` and permits only the daemon startup value 5;
its historical protocol-1.0 client depth-3 assertions remain unchanged.

### TASK-009 completion record — 2026-09-11

- Exact reviewed head: `fa7a0047c95c8b8eba12e859284223a1a78f51e2`.
- Formal evidence: arm64 `macos-26` GitHub Actions run `34552988098`; repository
  formal aggregate PASS in 10m18s and retained TASK-003 real second-UID PASS in
  1m16s.
- Acceptance: `AC-011`, `AC-091`, `AC-092`, `AC-093`, `AC-094`, `AC-095`,
  `AC-096` and `AC-097` are `PASS`. `AC-010`/`REQ-003` remain unscored
  prerequisites; `AC-016`/`AC-041`/`REQ-006`/`REQ-015` remain contributor-only
  and retain their terminal owners.
- Security: `SEC-005`, `SEC-013`, `SEC-014`, `SEC-017`, `SEC-020` and `SEC-021`
  are `PASS` through server-derived identity, single-Library authorization,
  bounded canonical input, transaction/replay integrity, redaction and migration/
  supply-chain evidence.
- Tests: `TEST-MIGRATION-009`, `TEST-SCHEMA-009`, `TEST-OUTCOME-009`,
  `TEST-REPLAY-009`, `TEST-EVENT-009`, `TEST-DOMAIN-009`, `TEST-JSON-009`,
  `TEST-CONFIG-009`, `TEST-PROTO-009`, `TEST-CLI-009`, `TEST-AUTH-009`,
  `TEST-PROJECT-009`, `TEST-SUBJECT-009`, `TEST-WORK-009`, `TEST-TAKE-009`,
  `TEST-ASSET-LIFECYCLE-009`, `TEST-CONCURRENCY-009`, `TEST-PAGINATION-009`,
  `TEST-CORRUPTION-009`, `TEST-RECOVERY-009`, `TEST-ERROR-009`,
  `TEST-OBSERVABILITY-009`, `TEST-LIFECYCLE-009`, `TEST-ARCH-009`,
  `TEST-SUPPLY-009`, `TEST-DOC-009` and `TEST-ENDTOEND-009` pass;
  required unexecuted tests: `NONE`.
- Regression handling: the full workspace baseline exposed a stale TASK-008 test
  that bound v1.2 hashes to the mutable current protocol; v0.1.4 moved the frozen
  v1.2 fixtures to TASK-008 and locked exact v1.3 provenance. The retained formal
  gate then exposed TASK-003's stale current-daemon depth; v0.1.5 changed only that
  fixture's daemon floor to 5 while preserving its protocol-1.0 depth-3 clients.
- Baseline/diff: no change outside proposal §3, no migration 0000/0001 rewrite,
  unauthorized unsafe/dependency expansion, secret, root rebind, Admin,
  Provider/Plugin, Credential, Rights, destructive behavior or TASK-010+ feature.
- Lifecycle: TASK-009 is `DONE`; implementation authority is `NONE`.

```text
TASK009_CANONICAL_GATE: ACCEPTED
TASK009_SPECIFICATION_VERSION: 1.1.34
TASK009_LIFECYCLE: DONE
TASK009_IMPLEMENTATION_AUTHORITY: NONE
```

### Post-TASK-009 ledger-validation correction — 2026-09-11

- Classification and decision: `REVIEW-CONFLICT-032` through
  `REVIEW-CONFLICT-035` were confirmed as `REPO_STALE`/`TEST_EVIDENCE` before
  implementation; `REVIEW-CONFLICT-036` separated historical delivery evidence
  from current repository evidence.
- Exact correction implementation: `c3fa74a`; it adds no migration, protocol,
  dependency, authority, destructive behavior or TASK-010+ feature.
- Corrected contracts: one shared closed current-operation registry; ListWork
  distinguishes missing Project scope from an existing empty Project; persisted
  Project policy and Work specification bytes are reparsed and required to remain
  byte-canonical; normal current-schema reopen checks FK, sequence allocators,
  command/event ownership and complete Project/Subject/Work/Take/relationship
  semantics before worker admission.
- Evidence: focused store unit/integration regressions, Clippy with `-D warnings`,
  `scripts/verify-task-009.sh developer`, and the synchronized complete repository
  developer/formal gates pass. Reviewed run `34559210695` subsequently passes the
  formal aggregate and real second-UID jobs for exact descendant head
  `05bce461b18fad6da77efe085913c1142c98c9e6`; later MAINT-001 PR and
  merged-main runs retain the same completed-task coverage.
- Lifecycle: this is a bounded correction to completed TASK-009; TASK-009 remains
  `DONE`, implementation authority returns to `NONE`, and every later task keeps
  its independent start gate.

### TASK-010 independent review and active start record — 2026-09-11

- `REVIEW-CONFLICT-053` records the independent acceptance decision.
- Proposal v0.2.3 and ADR-0014 passed independent review and are accepted only for
  the pure TASK-010 foundation.
- `REVIEW-CONFLICT-049` removes the v0.1.1 durable host path, descriptor-launch
  assumption and Gate-A runtime/service responsibilities.
- TASK-010 is one foundation gate: canonical manifest bytes, typed dependency
  declarations and pure typed/sorted PermissionDiff. AC-098..AC-100 and nine stable
  tests are assigned. `REVIEW-CONFLICT-050` freezes identity mismatch, parser caps
  and runtime-offline schema behavior; `REVIEW-CONFLICT-051` freezes deterministic
  instance errors and the final manifest graph; `REVIEW-CONFLICT-052` freezes the
  sole AC/TEST authority, numeric classification, API-001 sub-scope owners,
  phase-entry gates and terminal/contributor ownership for AC-020..AC-023.
- The final-manifest dependency preflight includes every root/package/security/
  testkit edge, retains 117 packages, adds exactly 40 named/versioned/checksummed
  registry packages, passes Rust 1.98 workspace/all-target offline builds, and passes
  cargo-deny only with proposal §4.1's per-crate MIT-0 plus narrow exact policy
  delta. The repository Cargo/lock/deny files remain unchanged until an accepted
  start record authorizes STEP-1; any graph deviation stops before manifest code.
- TASK-012 owns managed executable custody/object-to-process proof. TASK-013 owns
  authenticated install, migrations 0003/0004, grants/revocations/audit and AC-027.
- `OQ-010` remains open for privileged effects but does not block TASK-010
  foundation or TASK-011 after foundation completion.
- Independent replay retained 117 packages, selected the exact 40 frozen additions,
  reproduced lock SHA-256
  `302df8141acee77aa58ecb796a53ecbb4faf9f6cd55dc384667bb08e725c0b2e`,
  built offline without resolver/network features and passed cargo-deny advisories,
  bans, licenses and sources with only proposal §4.1's narrow policy delta.

```text
TASK010_CANONICAL_GATE: ACCEPTED
TASK010_LIFECYCLE: IN_PROGRESS
TASK010_IMPLEMENTATION_AUTHORITY: TASK_010_FOUNDATION_ONLY

SCOPE: TASK-010 foundation only — canonical manifest bytes, bounded offline
       inspection, typed RuntimeDependency declarations and pure PermissionDiff.
FEATURES: FUNC-006 contributor; API-001 Manifest JSON Schema sub-scope
REQUIREMENTS: SEC-003, SEC-010, SEC-016 contributors; SEC-017 and SEC-020
              for the exact TASK-010 input and dependency boundaries only
PREREQUISITES: TASK-001 DONE; TASK-002 DONE; ADR-0014 ACCEPTED;
               independent proposal v0.2.3 review PASS
ACCEPTANCE: AC-098, AC-099, AC-100
TESTS: all nine TEST-*-010 IDs in IMPLEMENTATION_SPEC.md §20.0.9
DEVELOPER_GATE: scripts/verify-task-010.sh developer
FORMAL_COMPLETION_GATE: scripts/verify-task-010.sh formal
AUTHORIZED_FILES: accepted proposal §10 exact list
FORBIDDEN: filesystem/store/migration/app/ports/proto/CLI/daemon/Admin/install/
           grant/revocation/activation/execution/TASK-011+
```

This record is the sole TASK-010 implementation authority. It authorizes no
subsequent task and expires when TASK-010 is completed or blocked.

### TASK-010 completion record — 2026-09-12

- Exact implementation head: `e2311ed1dea992ce85db2547a1af799d0d8cf045`.
- Reviewed evidence: PR `#4`, arm64 `macos-26` run `34667611801`; formal repository
  aggregate PASS in 9m50s, developer validation PASS in 9m30s, retained real
  second-UID PASS in 58s, dependency review and Merge gate PASS. CodeQL run
  `34667610304` passed Actions, C/C++ and Rust analysis.
- Acceptance: `AC-098`, `AC-099` and `AC-100` are `PASS` for the exact pure
  foundation scope. `FUNC-006`, whole `API-001`, `SEC-003`, `SEC-010`, `SEC-016`,
  global `SEC-017` and global `SEC-020` remain contributor/sub-scope claims with
  their named later owners.
- Tests: `TEST-MANIFEST-010`, `TEST-PACKAGE-010`, `TEST-DEPENDENCY-010`,
  `TEST-DIFF-010`, `TEST-PUBLISHER-010`, `TEST-BOUNDS-010`, `TEST-ARCH-010`,
  `TEST-SUPPLY-010` and `TEST-DOC-010` pass; required unexecuted tests: `NONE`.
- Review corrections: `REVIEW-CONFLICT-054` maps every stable ID directly to its
  complete responsibility tests even in component mode; `REVIEW-CONFLICT-055`
  removes stale current-authority prose and adds negative traceability assertions.
- Baseline/diff: exactly the 28 proposal §10 paths changed; no filesystem, store,
  migration, app, ports, proto, CLI, daemon, unsafe, secret, Admin, install, grant,
  revocation, activation, execution or TASK-011+ behavior was introduced.
- Lifecycle: TASK-010 foundation is `DONE`; implementation authority is `NONE`.

```text
TASK010_CANONICAL_GATE: ACCEPTED
TASK010_SPECIFICATION_VERSION: 1.1.45
TASK010_LIFECYCLE: DONE
TASK010_IMPLEMENTATION_AUTHORITY: NONE
TASK010_EXACT_REVIEWED_HEAD: e2311ed1dea992ce85db2547a1af799d0d8cf045
TASK010_REVIEWED_MACOS_RUN: 34667611801
```

### Post-TASK-007 correction start record — 2026-09-01

- Authority: the user explicitly authorized the exact reviewed correction set; this
  is maintenance of completed evidence/contracts, not TASK-008 implementation.
- `REVIEW-CONFLICT-019`: test-only TASK-003 endpoint and TASK-004 path fixture
  allocation/cleanup may change to prevent stale PID/counter collisions while
  retaining the exact real owner/mode/ACL/crash semantics.
- `REVIEW-CONFLICT-020`: TASK-007 application/port validation and tests may change
  only to enforce pairwise raw-byte uniqueness across its five graph/Location and
  two event IDs before transaction mutation.
- Documentation-only planning corrections: `REVIEW-CONFLICT-021` assigns the
  remaining Asset operations; `REVIEW-CONFLICT-022` moves only the Core
  OPS-001..OPS-003 baseline to TASK-008 while SEC-008 remains TASK-013 policy scope;
  `REVIEW-GAP-005` blocks TASK-009 until an extensible forward CommandRecord outcome
  migration is accepted.
- Explicitly unchanged: migration 0000/0001 bytes, AdmissionGate fatal read/write
  denial, prior-process orphan preservation/accounting, root rebind, Admin and all
  TASK-008+ production behavior.
- Required evidence: targeted collision and seven-ID regressions, complete
  `mengxia-platform-fs`/`mengxia-ports`/`mengxia-app` tests, TASK-003 retained gate,
  TASK-007 developer/formal gates, document traceability, format/Clippy/workspace
  tests and reviewed formal CI before this correction claims final external PASS.
  The synchronized document-traceability regression may change only to enforce the
  corrected TASK-008/TASK-009/TASK-013 ownership and dependency sets.

### Post-TASK-007 correction local verification — 2026-09-01

- Targeted collision-retry/RAII-cleanup and seven-object uniqueness regressions:
  `PASS`.
- `cargo fmt --all -- --check`, `git diff --check`, complete package/workspace,
  architecture and document-traceability checks: `PASS` through the aggregate gates.
- `./scripts/verify-task-003.sh`: `PASS` twice consecutively without an intervening
  cleanup, proving the corrected fixture namespace remains repeatable.
- `./scripts/verify-task-007.sh developer`: `PASS`.
- `./scripts/verify-task-007.sh formal`: local `PASS`, including release 1/10/100 GiB
  scaling evidence; this is not a reviewed CI attestation.
- Local correction work is complete and its temporary authority is revoked to
  `NONE`. Reviewed formal CI run `33482363576` passed at exact commit
  `7c361399211d4551f16b1397195d7ad6f7e05479`; TASK-008, root rebind and all later
  production work remain unauthorized.

### TASK-011 start record — 2026-09-13

The user authorized proceeding after the corrected proposal v0.1.2 passed
independent re-review. ADR-0017 accepts the exact finite private protocol/log/
session caps and one-live-test-child rule. TASK-003 and TASK-010 are DONE; OQ-010,
TASK-012 production process/sandbox limits and every privileged capability remain
outside this authority.

```text
TASK011_CANONICAL_GATE: ACCEPTED
TASK011_LIFECYCLE: IN_PROGRESS
TASK011_IMPLEMENTATION_AUTHORITY: TASK_011_PRIVATE_PROTOCOL_ONLY
TASK011_PROPOSAL_VERSION: 0.1.2
TASK011_ADR: ADR-0017_ACCEPTED
TASK011_OQ006: TASK011_PROTOCOL_LOG_SESSION_CAPS_ACCEPTED_LATER_SUBSCOPES_OPEN

SCOPE: TASK-011 only — frozen mengxia.plugin.v1 control protocol, closed wire
       validation, caller-supplied bounded private-stream session and one-live-child
       test-only hostile conformance harness.
FEATURES: FUNC-006 and FUNC-007 contributors only
REQUIREMENTS: API-001, API-002, API-004; SEC-005, SEC-017, SEC-020, SEC-021;
              REL-001, REL-006; CFG-001, CFG-003
PREREQUISITES: TASK-003 DONE; TASK-010 foundation DONE; ADR-0017 ACCEPTED;
               proposal v0.1.2 independent review PASS
ACCEPTANCE: AC-101, AC-102, AC-103
TESTS: all twelve TASK-011 IDs in IMPLEMENTATION_SPEC.md §20.0.10
DEVELOPER_GATE: scripts/verify-task-011.sh developer
FORMAL_COMPLETION_GATE: scripts/verify-task-011.sh formal plus reviewed PR/main CI
AUTHORIZED_FILES: accepted proposal §10 exact list
FORBIDDEN: install/grant/revoke/activation/executable-custody/production-spawn/
           kill/sandbox/Broker/Core/Admin/DB/CAS/persistence/migration/CLI/daemon/
           TASK-012+
```

This record is the sole TASK-011 implementation authority. It expires on
completion or a newly discovered blocker and cannot activate TASK-012.

### TASK-011 completion record — 2026-09-13

```text
STATUS: PASS
TASK011_EXACT_PR_HEAD: fc817200d2a60c88c4d16cc5e4c60a6be2dd1cbf
TASK011_REVIEWED_PR_RUN: 34761111053
TASK011_REVIEWED_PR_CODEQL_RUN: 34761109339
TASK011_MERGED_MAIN_HEAD: 8416e01335e4fb8ff58e3381cf888fbcf69b9005
TASK011_MERGED_MAIN_RUN: 34761648787
TASK011_MERGED_MAIN_CODEQL_RUN: 34761648812
ACCEPTANCE: AC-101 PASS; AC-102 PASS; AC-103 PASS
SECURITY: SEC-005 PASS; SEC-017 PASS; SEC-020 PASS; SEC-021 PASS
TESTS: TEST-PROTO-011 PASS; TEST-WIRE-011 PASS;
       TEST-AUTHORITY-011 PASS; TEST-BOUNDS-011 PASS;
       TEST-QUEUE-011 PASS; TEST-STDERR-011 PASS;
       TEST-DEADLINE-011 PASS; TEST-LIFECYCLE-011 PASS;
       TEST-HOSTILE-011 PASS; TEST-ARCH-011 PASS;
       TEST-SUPPLY-011 PASS; TEST-DOC-011 PASS
REQUIRED_UNEXECUTED_TESTS: NONE
TASK011_LIFECYCLE: DONE
TASK011_IMPLEMENTATION_AUTHORITY: NONE
```

PR `#12` exact source head `fc817200d2a60c88c4d16cc5e4c60a6be2dd1cbf`
passed reviewed run `34761111053`: formal arm64 macOS, real second-UID, shared
supply, dependency review, fast validation and 167/167 exact Merge-gate IDs.
CodeQL run `34761109339` passed Rust, C/C++ and Actions with no open PR alerts.
Merged main `8416e01335e4fb8ff58e3381cf888fbcf69b9005` passed repository run
`34761648787` with 167/167 attribution and CodeQL run `34761648812` with no open
main alerts. Earlier failed diagnostic runs are not completion evidence.

All AC-101..AC-103, applicable SEC-005/017/020/021 and the twelve TASK-011 stable
tests pass; required unexecuted tests are `NONE`. Diff review found no change
outside accepted §10 and no production spawn/kill, sandbox, Broker, Core, Admin,
persistence, migration, CLI, daemon, install, activation, credential, secret or
TASK-012+ behavior. Lifecycle: TASK-011 is `DONE`; implementation authority is
`NONE`. This completion record does not authorize TASK-012.

### TASK-011 post-completion correction completion — 2026-09-14

Status: `DONE / VERIFIED`. Current implementation authority: `NONE`.
`TASK_011_SESSION_CORRECTION_ONLY` is revoked; the following start and local
verification records are historical and grant no current authority.

Implementation head `96bc2224030fd054f3f272a4ee6ee5a179766ec6` passed PR `#14`
repository run `34808311370` and CodeQL run `34808310341`, and was squash-merged
as `b7ce104750a5aff54ee7576d2adb0ceb0c1fa3d2`. Exact merged-main repository run
`34808937770` and CodeQL run `34808937066` passed. The implementation and
merged-main commits have the same tree
`d34850ebdb806bf6fb225339e9606b11988e2eab`. PR and main repository runs passed
the fixed Rust 1.98 arm64 macOS formal components, real second-UID authorization,
shared supply-chain policy and fail-closed Merge gate. PR and main CodeQL passed
Actions, C/C++ and Rust analyses.

All twelve stable TASK-011 IDs and the strengthened cancellation, deadline,
abandonment and caught-panic regressions are therefore external completion
evidence. No protocol, descriptor, limit, dependency, error-taxonomy, production
process, sandbox, Broker, Core/Admin, persistence, installation, activation or
TASK-012+ behavior changed. Build outputs and local logs remain ignored.

### TASK-011 post-completion correction start record — 2026-09-14

```text
CLASSIFICATION: REPO_STALE / TEST_EVIDENCE
DECISION: REVIEW-CONFLICT-056
LIFECYCLE: IN_PROGRESS
AUTHORITY: TASK_011_SESSION_CORRECTION_ONLY
BASELINE: babdde763672ce2eec3c87ec43f57d2a70250d32
AUTHORIZED_FILES: crates/mengxia-plugin-host/src/session.rs;
                  crates/mengxia-testkit/tests/task_011_foundation.rs;
                  scripts/verify-task-011.sh;
                  TASK-011 decision/plan/document-test evidence as required
FORBIDDEN: protocol/schema/descriptor/limits/dependency/error-taxonomy changes;
           production process custody/spawn/kill/reap; sandbox; Broker; Core;
           Admin; DB/CAS/persistence; install/activation; TASK-012+
REQUIRED_EVIDENCE: deterministic cancellation/deadline/abandonment/panic tests;
                   complete TASK-011 developer gate; git diff --check
```

This temporary authority exists only to correct the reviewed session lifecycle
and its overstated test evidence. It expires on completion or a new blocker and
cannot activate TASK-012.

### TASK-011 post-completion correction local verification — 2026-09-14

- `cargo test --locked --offline -p mengxia-plugin-host`: `PASS`.
- TASK-011 foundation suite: `19 passed`, including deterministic admitted-ping
  abandonment, shutdown-wait abandonment, caught driver-poll panic, application
  write/partial-write/flush deadlines and cancellation/deadline commit checks.
- `./scripts/verify-task-011.sh developer component`: all twelve stable TASK-011
  mappings `PASS` after their direct obligations were strengthened.
- `./scripts/verify-task-011.sh developer`: `PASS`, including format, workspace
  Clippy/all-target tests, proto regeneration, architecture, supply, hostile child,
  document traceability and `git diff --check`.
- Scope review: no protocol/descriptor/limit/dependency/error-code change and no
  production process, sandbox, Broker, Core/Admin, persistence or TASK-012+
  behavior.
- Local correction lifecycle: `DONE`; implementation authority returns to
  `NONE`. The completion record above supersedes this historical local-only
  checkpoint with reviewed PR/main evidence.

## 6. Phases and gates

| Phase | Tasks | Entry gate | Exit evidence |
|---|---|---|---|
| 0 Intake/decisions | documentation only | repository inspected | `DONE` for recorded foundation decisions; TASK-005's contract and completion evidence are accepted; later tasks retain their own gates |
| 1 Foundation authority/data | TASK-001..TASK-004 | Phase 0 complete | build + authenticated IPC + fixed/hardened SQLite evidence |
| 2 Managed custody | TASK-005..TASK-009 | Phase 1 | copy-ingest/recovery/domain E2E and crash evidence |
| 3A Plugin package/protocol | TASK-010..TASK-011 | TASK-010: accepted own gate after TASK-001/TASK-002; TASK-011: completed TASK-010 plus TASK-003 and accepted frame/log/process caps; no Admin/OQ-010 gate for TASK-010 | canonical package/schema/diff plus hostile private-protocol evidence |
| 3B Managed executable/sandbox | TASK-012 | completed TASK-011; OQ-001/OQ-002 and Plugin resource caps accepted | managed-object launch binding plus exact sandbox and hostile evidence |
| 3C Plugin authority | TASK-013 | TASK-007/TASK-008/TASK-009/TASK-010/TASK-012 complete; OQ-010 accepted | authenticated install/grant/revocation, caller-bound Lease/Broker, audit and terminal AC-020 evidence |
| 4 Runtime/brokers | TASK-014..TASK-016 | Phase 3C complete | durable runtime, secret/egress/SSRF/canary and terminal AC-023 evidence |
| 5 Provider/rights/destructive | TASK-017..TASK-022 | relevant OQ decisions | Provider portability, rights and destructive lifecycle E2E |
| 6 Release | TASK-023 | enabled scope complete | P0 traceability manifest and benchmark/security evidence |

Security is not deferred to one phase: authenticated identity, validation, boundedness, error/redaction and audit foundations enter at the first task that exposes the relevant boundary.

## 7. Change and completion rules

- A structural dependency/authority/data decision change is recorded in `DECISIONS.md` and, when long-lived or difficult to reverse, an ADR before code.
- Applied migration bytes are immutable. A later task adds a new migration; it never edits an applied one.
- A task may remain `DONE` only while its evidence is reproducible on the supported platform/version. A security regression reopens the task/gate.
- `PROJECT_INTAKE_REPORT.md` is refreshed for the TASK-001-complete bootstrap state and foundation toolchain/platform evidence; it MUST be refreshed again when repository or host facts change and MUST distinguish empty boundaries from implemented product behavior.
- `IMPLEMENTATION_REVIEW.md` must be updated after Phase 0 and before release with a second full review and final readiness verdict.
