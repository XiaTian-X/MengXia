---
title: "梦夏（MengXia）Canonical Implementation Specification"
project: "梦夏 / MengXia"
document_role: "Canonical Implementation Specification / Source of Truth"
status: "CANONICAL_PLAN_FOUNDATION_DONE"
version: "1.1.67"
date: "2026-12-27"
language: "zh-CN"
primary_consumers: "Codex / coding agents"
secondary_consumers: "项目开发者"
repository_state: "TASK_001_TASK_002_TASK_004_TASK_003_TASK_005_TASK_006_TASK_007_TASK_008_TASK_009_TASK_010_FOUNDATION_TASK_011_AND_MAINT_001_DONE; REVIEWED_NATIVE_FOUNDATION_DONE; PLAN_FOUNDATION_DONE; PRODUCT_AUTHORITY_NONE"
implementation_stage: "Non-runnable PLAN_FOUNDATION complete with authority NONE. Reviewed-native and Broker foundations remain complete. Product authority NONE."
target_scope: "V1 / MVP"
---

# 梦夏（MengXia）Canonical Implementation Specification

> 本文件是梦夏当前实现规范的主要 Source of Truth。除非存在已接受 ADR 或更高优先级的明确项目决策，Codex 必须按本文件实施。

## 0. Document Contract

### 0.1 Normative language

`MUST`、`MUST NOT`、`SHOULD`、`SHOULD NOT`、`MAY` 为规范性关键词。

| Status | Meaning | Codex behavior |
|---|---|---|
| `CONFIRMED` | 已确认且具有约束力 | 不得擅自改变；变更前必须提交 ADR |
| `PROPOSED` | 基于研究推导出的实施默认值，尚未声明为长期冻结原则 | 非阻塞时按该默认值实施；若仓库现实冲突，先记录并提交 ADR |
| `OPEN` | 尚无最终决定 | `Blocking: YES` 时停止依赖该决定的工作；否则使用列出的 safe default |
| `DEPRECATED` | 已明确废弃 | 不得重新引入 |
| `TBD` | 需要基准测试或外部事实才能确定的数值 | 不得编造；先插桩、测量，再通过 ADR/规范更新确定 |

### 0.2 Information authority

冲突按以下优先级处理：

1. 用户明确确认的项目决策与本文件中的 `CONFIRMED` 条目。
2. 当前最新项目规范。
3. 官方协议、标准、Provider 文档和官方仓库。
4. 已验证的 Deep Research 结论。
5. 当前代码库的实际实现。
6. 早期讨论、探索性聊天和旧草稿。

代码库现实可以证明“当前实现是什么”，不能自动推翻“目标实现必须是什么”。发现冲突时，Codex MUST 在变更说明或 ADR 中使用：

```text
CONFLICT:
Source A:
Source B:
Recommended canonical decision:
Reason:
Impact:
```

### 0.3 Evidence classification

| Label | Meaning |
|---|---|
| `FACT` | 来源直接陈述或仓库可观察事实 |
| `RESEARCH CONCLUSION` | 多个资料经核验后的技术结论 |
| `DECISION` | 项目已确认的规范性选择 |
| `RECOMMENDATION` | 研究推导的建议，未自动升级为冻结原则 |
| `INFERENCE` | 基于现有事实作出的推断，需验证 |

### 0.4 Current task parameters

| Parameter | Value | Status |
|---|---|---|
| Project | 梦夏 / MengXia | `CONFIRMED` |
| Repository | TASK-001/TASK-002/TASK-004/TASK-003/TASK-005/TASK-006/TASK-007/TASK-008/TASK-009 已完成；workspace 现有 18 个 canonical package；reviewed `macos-26` formal CI runs `33073580258`, `33257331689`, `33401785647`, `33482363576`, `34188886713` and `34552988098` 与其他既有正式门禁均通过；completion-gate correction run `34554608874` 亦通过；creative ledger、Asset lifecycle 与 Project/Subject/Work/Take 已实现；post-completion ledger-validation correction `c3fa74a` 已通过完整本地门禁，并由 exact descendant head `05bce461b18fad6da77efe085913c1142c98c9e6` 的 reviewed run `34559210695` 覆盖 | `FACT` |
| Primary stack | Rust、Tokio、SQLite、proto3、JSON Schema 2020-12、Cargo Workspace | `CONFIRMED V1` |
| Scope | local-first、vendor-neutral 的生成式资产图与生产运行时 V1 | `CONFIRMED` |
| Initial users | 个人创作者、小团队、Agent-heavy 用户 | `CONFIRMED` |
| First production scenario | AI 短片、广告与视觉内容工作流 | `CONFIRMED` |
| Current stage | Implementation；TASK-001、TASK-002、TASK-004、TASK-003、TASK-005、TASK-006、TASK-007、TASK-008、TASK-009、TASK-010 foundation、TASK-011 and MAINT-001 verified complete；completed-task implementation authority is `NONE`；reviewed-native pure foundation is DONE under §0.8 with authority NONE; PLAN_FOUNDATION is DONE with authority NONE for non-runnable candidates and accounting under §0.7. No runtime authority is granted | `FACT / DECISION` |

### 0.5 Stable verification identifiers

- `AC-NNN` identifies a normative acceptance behavior. Once published, an AC ID MUST NOT be renumbered or reused; incompatible replacement adds a new ID and records supersession.
- `TEST-<AREA>-NNN` identifies one reproducible verification obligation. The specification MAY define a TEST ID before its repository command exists. Before the owning task becomes `DONE`, the repository MUST map that ID to an executable command, test target or deterministic repository check and retain per-ID evidence.
- Before a task becomes `IN_PROGRESS`, its task-start record MUST reference at least one Feature ID, one Requirement ID, one `AC-*` ID and one `TEST-*` ID already defined in the canonical documents. Creating the command that implements a TEST obligation MAY occur inside that task. Natural-language labels such as “smoke build”, “security tests” or “architecture test” supplement but never replace stable IDs.
- A task cannot become `DONE` unless every referenced AC and TEST ID has recorded PASS evidence, or an explicit accepted gate marks the capability unsupported/disabled. Missing, skipped or unverifiable evidence is not PASS.
- For traceability purposes, a task is active only when its status is `IN_PROGRESS` or `DONE`; `PENDING / NEXT` is additionally required to carry the identifier set before implementation begins. Blocked/PENDING future tasks MAY receive their stable AC/TEST registry at their task-start gate after open decisions close.
- `TEST-DOC-001` covers the normative namespaces `G/FUNC/REQ/DATA/API/SEC/REL/PERF/OPS/CFG/AC/TEST/TASK/OQ/DEC/RISK/SRC/ADR/BASE/CONFLICT/REVIEW/BASELINE`. Each namespace has one canonical definition site; references elsewhere do not redefine an ID. Traceability MUST reject duplicate canonical definitions, unknown references, malformed ranges and lifecycle-active tasks without the required identifier classes.
- A range is presentation shorthand only. It MUST repeat the namespace at both endpoints (for example `AC-001..AC-006`), expand to existing IDs in numeric order and MUST NOT be used in a task-start or completion evidence record, where IDs are enumerated individually.

### 0.6 Dual-edition qualification and task scope

Status: `CONFIRMED / ADR-0019`. macOS and Ubuntu are separate product editions
developed in one repository with shared business, data/migration and protocol
contracts. Platform adapters, supported tuples, capability enablement and release
evidence are qualified independently. Ubuntu development is native on Ubuntu;
neither a VM nor a remote-execution bridge is a prerequisite.

Current sequencing decision: complete the accepted macOS feature scope and its
applicable TASK-023 gate first, then initiate Ubuntu via fresh native intake and its
own start gate. Ubuntu intake, version/architecture selection, implementation and
product CI are DEFERRED. The rules below govern eventual dual-edition support;
they do not mandate parallel work or additional Ubuntu gates for current macOS
development. Preserve platform boundaries without speculative Linux abstraction.

- Existing completed tasks retain their historical macOS scope and evidence;
  their DONE status MUST NOT be interpreted as Ubuntu support. New platform
  adaptation is an explicit bounded gate, not a reopening of every historical task.
- The task dependency graph remains mandatory. For future edition-scoped starts,
  a dependency is satisfied only by its accepted common contract plus the required
  implementation/acceptance evidence on that edition. Ubuntu evidence is not a
  macOS prerequisite; the macOS-first schedule still governs Ubuntu activation.
  Platform-neutral work still
  requires its own applicable prerequisites. Shared defects block affected claims.
- Before a future additional-platform start, the gate MUST declare edition, exact supported tuple,
  file scope and canonical Feature/Requirement/AC/TEST obligations, and include
  machine-checkable scoped evidence/lifecycle accounting in its authorized scope.
  That accounting MUST pass before recording or consuming scoped completion;
  implementing it is part of the platform foundation work, not a circular pre-start
  requirement to write unauthorized code. A prose-only scoped DONE
  MUST NOT bypass the existing aggregate validator. Stable IDs are not renumbered;
  result keys include edition/tuple/commit and must not collapse two platforms' PASS.
  Existing macOS-only lifecycle/evidence tooling remains sufficient for its current
  scope; introducing multi-platform accounting is deferred with Ubuntu.
- Current task-table statuses and their start/completion records cover the accepted
  macOS scope. A macOS task MAY become DONE and satisfy its macOS successors without
  Ubuntu implementation/evidence. Current macOS TASK-023 MAY complete on that basis.
  Such completion MUST NOT claim Ubuntu or dual-edition completion. Future Ubuntu
  adaptation adds separate records without retroactively reopening macOS tasks.
  Each edition can release after its own enabled feature set and all transitive
  prerequisites pass. An accepted reduced-capability scope is not whole-V1 PASS;
  unsupported/disabled capabilities and their dependent entry points stay unavailable.
- OS-specific mechanisms MAY differ, but authentication, custody, durability,
  containment, limits and recovery requirements MUST NOT be weakened. Missing
  enforcement denies the dependent operation; no unsandboxed or privileged fallback.
- Ubuntu foundation, package target compatibility and sandbox qualification require
  their own gates. No Ubuntu architecture/distribution/kernel/filesystem is accepted
  by this organizational decision. Shared schema is not permission to transplant an
  active Library across platform/backend identities. Existing runtime authority is NONE.

The rollout and evidence transition are in
`docs/proposals/DUAL-EDITION-DEVELOPMENT-PLAN.md`. Historical macOS-specific
supplements remain authoritative for their original scope, not Linux algorithms.
Before a Ubuntu gate is accepted, it MUST explicitly map the retained semantic
obligations to Linux evidence and synchronize any macOS-specific canonical adapter/
test descriptions it extends. APFS/FFI-specific checks are not arbitrarily declared
PASS or removed from macOS; an incompatible new obligation receives a new stable ID.

### 0.7 Built-in-first macOS delivery

Amendment: §0.8 / ADR-0021 now governs reviewed-native admission and the current
action. This section's original scope decision did not accept resource risk; the
later explicit reviewed-profile decision does. Its scoped dependency/migration
map remains unchanged. Third-party operations remain disabled until their gates,
but are now planned as reviewed-only rather than indefinitely deferred.

Status: `CONFIRMED / ADR-0020`. The first delivery prioritizes controlled built-in
functionality; third-party Native installation/activation/execution and Ubuntu
development are DEFERRED. This is an explicit scope reduction, not a claim that
built-in native tools are harmless or that missing sandbox enforcement is solved.

BUILTIN_DELIVERY_SCOPE: MACOS_BUILTINS_FIRST
BUILTIN_THIRD_PARTY_NATIVE: DEFERRED_DISABLED
BUILTIN_NATIVE_RESOURCE_RISK: NOT_ACCEPTED_BY_SCOPE_DECISION
BUILTIN_SCOPED_COMPLETION: MACHINE_CHECKED_BEFORE_CONSUMPTION
BUILTIN_IMPLEMENTATION_AUTHORITY: NONE

[当前行动](IMPLEMENTATION_PLAN.md#current-action)由实施计划统一维护。[执行历史](../proposals/REVIEWED-EXECUTION-HISTORY.md)中的阶段性结论只适用于原范围。

The following scoped dependency map amends first-delivery scheduling, not historical
task completion. Labels are work scopes, not new stable TASK IDs. Full-feature task
dependencies/acceptance ownership in §18 remain valid for full-task completion.
Only an accepted bounded start using this map may substitute the listed foundation
dependency. Until its executable scope accounting passes, no downstream consumer
may treat a foundation as a completed prerequisite or mark its parent DONE.

| Scope | Owner | Required prerequisites | Effects / limits |
|---|---|---|---|
| PLAN_FOUNDATION | TASK-015 | TASK-009 | Pure bounded typed Recipe/DAG/capability validation and immutable plan; no IO, migration, process or runnable authority; TASK-014 is an integration prerequisite, not a prerequisite to this pure scope |
| BROKER_FOUNDATION | TASK-013 | TASK-007, TASK-008, TASK-009, TASK-010, TASK-011 | Pure in-memory caller/run-binding, lease/policy decisions and audit-record contracts; no IO, migrations, persisted leases/audit or product authority; caller-supplied identities confer no authority |
| BUILTIN_EXECUTION | TASK-012 | TASK-011, BROKER_FOUNDATION | Separately accepted execution profile, exact image custody, containment, limits and cleanup; qualification only, no product admission; restricted test fixtures need no production Broker/Run database; unresolved profile/resource risks block this scope |
| BROKER_PERSISTENCE | TASK-013 | BROKER_FOUNDATION, BUILTIN_EXECUTION | Reviewed ordered 0003/0004 migrations, durable built-in identity/policy/lease/audit integration and recovery; no third-party installation/activation; OQ-010 gates privileged effects; live Run-bound issuance waits for RUN_INTEGRATION |
| FFMPEG_INTEGRATION | TASK-014 | BROKER_PERSISTENCE, BUILTIN_EXECUTION | Closed typed capability and adapter contract; managed image, bounded malformed-media handling, verified output; no shell/PATH/arbitrary command; product Run admission waits for RUN_INTEGRATION |
| RUN_INTEGRATION | TASK-015 | TASK-009, PLAN_FOUNDATION, BROKER_PERSISTENCE, FFMPEG_INTEGRATION | Reviewed 0005 migration, real caller/Run/lease/audit composition, durable intent/effect/observation, recovery, cancellation, semantic Core API/CLI; a pure/fake-adapter test is not terminal integration evidence |
| PROVIDER_INTEGRATION | TASK-016, TASK-017, TASK-018, TASK-019, TASK-020 | BROKER_PERSISTENCE, RUN_INTEGRATION | Preserve each owner's internal order, OQ-004/OQ-005/OQ-006/OQ-010 and applicable rights gate from TASK-021; real upload waits for rights policy; native CLI also requires BUILTIN_EXECUTION |
| RELEASE | TASK-023 | All enabled scopes and their transitive prerequisites | Exact capability/obligation manifest, fresh applicable tests and OQ-006 release decision; deferred/disabled is not PASS or whole-V1 completion |

Historical scheduling amendment (2026-09-20): R0-B research was prioritized and
both finite batches are complete. ADR-0021 now replaces that immediate route with
the reviewed-native admission-foundation start draft, not another memory probe or
VM selection. No production TASK-012 start or qualified backend follows from it.
Pure business foundations remain technically independent and retain their contracts.
The start gate MUST choose exactly one output contract: a non-runnable
plan candidate, or a canonical ExecutionPlan resolved from an explicit typed catalog.
In particular, candidate-only output must be a distinct type, not a partially populated ExecutionPlan.
The accepted TASK-015 PLAN_FOUNDATION gate selects only the non-runnable
`PlanCandidate`. [The v0.1.1 contract](../proposals/TASK-015-PLAN-FOUNDATION.md)
§§1–6 fixes the typed inputs, error order, independent scope, tests and limits for
one synchronous call. The distinct candidate is immutable and conveys no authority.
Only TASK-009 is required. The caller supplies an untrusted bounded catalog, never
proof of availability or grants. AC-112, AC-113 and AC-114 were verified for this
[limited scope](../proposals/TASK-015-PLAN-FOUNDATION.md#plan-foundation-acceptance).
The later RUN_INTEGRATION gate retains §8.3. Canonical output requires bounded,
validated catalog inputs and deterministic resolution of provider/plugin/version/
package digest/runtime dependencies consistent with §8.3; placeholders or invented
digests are forbidden. The gate must define catalog provenance, completeness,
resolution failures and tests; resolved intent never grants execution authority or
replaces runtime reauthorization. No production provider selection is inferred.
Every scoped start requires stable AC/TEST IDs and finite budgets under §0.5. Accounting follows these stages:

- Before the first scoped start, define the accounting contract, file scope and negative-test obligations; the accounting implementation need not exist.
- Implement and test the accounting during the first scoped implementation.
- Pass the accounting checks before recording or consuming any scoped completion.

The start must include the validator/record files in its exact scope, not only
domain code. Current checks remain mandatory; bootstrap work cannot record a
prose-only completion or bypass an existing safety check. This scope decision
itself authorizes no product code.
TASK-021/TASK-022 retain their policy, authorization, audit and destructive gates;
their effectful TASK-013 dependency must consume BROKER_PERSISTENCE and, where Run
binding is used, RUN_INTEGRATION, not the pure BROKER_FOUNDATION. No existing release
feature other than third-party Native support is silently removed by this decision.

Qualification and adapter tests may use explicit non-admitting fixtures, but must
not manufacture a product Run identity, issue product leases or claim integrated
audit/authorization evidence. Durable Broker and FFmpeg scoped checks establish
their own contracts; RUN_INTEGRATION must repeat applicable real caller/Run/lease/
audit and recovery tests before enabling the product path. Thus qualification does
not depend on the later production database, and product use cannot skip that database.

First-party provenance does not establish safe execution of untrusted media.
Unproven hard-memory enforcement is not replaced by an ENFORCED soft monitor.
The explicit §0.8 reviewed-profile exception records monitoring and residual risk
without asserting hard enforcement; it does not change strict-mode evidence.
AC-021/AC-022 retain their SANDBOX_ONLY semantics and require evidence whenever
that execution is enabled. Deferred obligations are explicitly excluded, not PASS;
applicable fail-closed denial, Broker, credential and audit tests remain mandatory.
The exact threat model, execution-profile decision and completion rules are in
ADR-0020. Existing completed-task evidence and security contracts are unchanged.

### 0.8 Reviewed native admission

Status: CONFIRMED / ADR-0021. Accept a curated macOS REVIEWED_NATIVE profile with
per-artifact human review, controlled-build provenance, minimal native-worker
authority and continuing revocation. This is a distinct profile, not blanket
TRUSTED_NATIVE or SANDBOX_ONLY equivalence. Unknown/unreviewed packages are denied;
all third-party packages require review, including any future strict class.

REVIEWED_NATIVE_DECISION: ACCEPTED
REVIEWED_NATIVE_PRODUCT_AUTHORITY: NONE
REVIEWED_NATIVE_ADMISSION: EXACT_ARTIFACT_AND_DEPENDENCY_CLOSURE
REVIEWED_NATIVE_MEMORY: MONITORED_NOT_HARD_ENFORCED
REVIEWED_NATIVE_UNKNOWN_PACKAGE: DENY
REVIEWED_NATIVE_SECRET_ACCESS: BROKER_ONLY
REVIEWED_NATIVE_REVOCATION: RECHECK_BEFORE_LAUNCH_AND_AT_BROKER_SINK
REVIEWED_NATIVE_STRICT_EVIDENCE: NOT_INHERITED

Only the reviewed profile may proceed without a hard total physical-memory bound.
The accepted residual risk includes host memory pressure, unresponsiveness,
termination and loss of in-flight work despite review/monitoring. This is weaker
availability protection, not proof that an ordinary-process memory limit works.
Input/concurrency/time/output budgets and supervision remain mandatory; monitoring
failure denies new work and triggers cancellation. Other resource/enforcement gaps
are not automatically waived. Filesystem, direct-network and IPC denial, exact
executable/dependency custody, process ownership/cleanup, bounded protocol and
output validation require evidence before enabling the capability.

Approval binds package and complete executable dependency closure, permissions,
profile/tuple, review policy/evidence, validity interval and revocation identity.
Existing PackageDigest covers canonical manifest bytes only; approval must also
bind separate final-artifact and executable-closure identities. Do not change its
historical hash semantics or treat manifest equality as running-image proof.
Every new artifact needs a new decision; no inherited publisher trust or remote
self-update. Review is necessary, not sufficient: local Admin authorization,
grants, leases, rights and Broker policy are separately evaluated. No raw static
credentials or unrestricted upload proxy is allowed in this profile.

Recheck approval/revocation before launch and at sensitive Broker sinks. Offline
use requires an unexpired verified snapshot; known revocation still denies. Missing,
expired or rolled-back evidence denies, and running revoked/expired work is
cancelled with leases invalidated and cleanup verified. Snapshot lifetime,
rollback handling and response bounds require acceptance before product admission.

This explicitly amends the universal legacy SEC-002/AC-020 rule only for the new
profile, whose acceptance is SEC-022 and AC-104 through AC-108. Preserve old ID
wording and evidence: AC-020 remains applicable to strict/unknown requests; the new
profile cannot claim its PASS or inherit AC-021/AC-022. No full parent-task DONE
follows from a new scoped completion. §12.4 remains the strict baseline; §12.9's
finite caps remain except that this profile's physical-memory budget is monitored,
not a hard guarantee. Other OS-required limits must still fail closed when absent.

The scoped dependency map in §0.7 survives; this profile can qualify controlled
built-in execution and later reviewed third-party execution, with additional
admission/persistence/authorization evidence for the latter. OQ-007 direction is
resolved; OQ-001/OQ-002/OQ-006/OQ-010 and other applicable effectful gates remain.
The old strict TASK-012 proposal is still blocked. The pure contract foundation
in REVIEWED-NATIVE-PLUGIN-DEVELOPMENT-PLAN.md §5 is DONE with evidence in §9.
The pure BROKER_FOUNDATION scope is also complete (Broker proposal §17). Both
implementation authorities are NONE. Ubuntu/VM/privileged helpers are not selected. Existing completion, package
bytes, wire contracts and migrations are unchanged; necessary scoped refactoring
is permitted with compatibility/regression evidence, not arbitrary weakening.

## Executive Summary

梦夏是一个 local-first、vendor-neutral 的生成式资产图与生产运行时。完整 V1 目标包括可靠资产归属、可恢复生产任务与不可信扩展隔离。ADR-0020 接受首版 macOS 内置功能优先，第三方 Native 扩展延后；当前实施顺序按 §0.7 的作用域依赖推进，不再要求纯业务基础等待第三方 sandbox。内置执行仍须其执行安全资格，真实 Provider Credential 和网络仍晚于适用的 Lease/Broker、凭据、Rights 与授权门禁；首版范围不等于完整扩展平台已经实现。

当前已有 TASK-001 建立的 Cargo workspace、crate/binary 边界、CI 与仓库验证基础设施，以及 TASK-002 已验证的 foundation value/error baseline。TASK-004 的 bootstrap schema/migration、固定 SQLite、macOS path/ACL authority、durable owner/lock/intent/recovery、WAL/corruption matrix 与 bounded lifecycle 已实现并完成全部 gate。TASK-003 的 bounded framed proto3 handshake、server-derived Client identity、受保护 runtime endpoint、CLI/config composition 与 joined lifecycle 也已实现；本地 gate 和 reviewed real-second-UID CI run `32914222948` 全部通过。TASK-005 的 bounded local CAS custody implementation 已通过本地完整门禁及 reviewed `macos-26` formal CI run `33073580258`。TASK-006 的 Asset domain、CommandRecord/event persistence、immutable 0001、恢复与 bounded lifecycle 已通过本地完整门禁及 reviewed `macos-26` formal CI run `33257331689`。TASK-007 的 additive protocol 1.1 copy-ingest、bounded claim→CAS→registration orchestration、CLI/daemon composition 与恢复矩阵已通过本地完整门禁及 reviewed `macos-26` formal CI run `33401785647`。TASK-008 的 protocol 1.2 bounded read/verify/materialize、Core observability/health、durable recovery 与 CLI/daemon composition 已通过本地完整门禁及 reviewed `macos-26` formal CI run `34188886713`。TASK-009 的 protocol 1.3 creative ledger、migration 0002、Asset lifecycle 与 Project/Subject/Work/Take semantic surface 已通过本地完整门禁及 reviewed `macos-26` formal CI run `34552988098`。TASK-010 pure package foundation implementation head `e2311ed1dea992ce85db2547a1af799d0d8cf045` 已通过 PR `#4` reviewed run `34667611801`，`AC-098`、`AC-099`、`AC-100` 和九项稳定测试全部通过，authority 已撤销为 `NONE`。TASK-011 caller-supplied private Plugin protocol/session 与 hostile fixture 已通过 PR `#12` reviewed run `34761111053` 和 merged-main run `34761648787`，`AC-101`、`AC-102`、`AC-103` 与十二项稳定测试全部通过，authority 已撤销为 `NONE`；root rebind、TASK-012+ 与所有 Admin、安装、激活、生产进程执行、sandbox、Broker 及 later capability 仍未授权。TASK-004、TASK-003、TASK-005、TASK-006、TASK-007、TASK-008、TASK-009、TASK-010 与 TASK-011 的详细规范性合同分别是本规范明确吸收的对应 accepted supplement；发生冲突时本文件的架构/稳定 ID 与对应 supplement 必须在同一变更中同步，不得静默择一。本文继续给出目标架构与可执行任务序列；已实现的 slice 不能证明后续 Feature 已实现。所有 `CONFIRMED` 语义均为强约束；数据结构和平台细节中标为 `PROPOSED` 的部分是非阻塞安全默认；Provider、sandbox backend、secret store 和性能阈值的真实选择在对应 `OPEN` gate 前不得臆造。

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
TASK006_ERROR_CODES_ADDED: OPERATION_CANCELLED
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

TASK009_CANONICAL_GATE: ACCEPTED
TASK009_SPECIFICATION_VERSION: 1.1.34
TASK009_LIFECYCLE: DONE
TASK009_IMPLEMENTATION_AUTHORITY: NONE
TASK009_PROPOSAL: docs/proposals/TASK-009-GATE-PROPOSAL.md

TASK010_CANONICAL_GATE: ACCEPTED
TASK010_SPECIFICATION_VERSION: 1.1.45
TASK010_LIFECYCLE: DONE
TASK010_IMPLEMENTATION_AUTHORITY: NONE
TASK010_PROPOSAL: docs/proposals/TASK-010-GATE-PROPOSAL.md

TASK011_CANONICAL_GATE: ACCEPTED
TASK011_LIFECYCLE: DONE
TASK011_IMPLEMENTATION_AUTHORITY: NONE
TASK011_PROPOSAL: docs/proposals/TASK-011-GATE-PROPOSAL.md
TASK011_PROPOSAL_VERSION: 0.1.2
TASK011_DECISION: ADR-0017 ACCEPTED

CI_ORCHESTRATION_DECISION: ADR-0010
CI_EVOLUTION_DECISION: ADR-0013
CI_MAINTENANCE_AUTHORITY: NONE
CI_PRODUCT_AUTHORITY: NONE

MAINT002_DECISION: ADR-0015
MAINT002_IMPLEMENTATION_AUTHORITY: NONE
MAINT002_LIFECYCLE: DONE

ADR-0015's execution rules remain effective. MAINT-002's temporary maintenance
authority is revoked after reviewed PR run 34676854969 and exact merged-main run
34677363307 passed. General NONE authority statements now also apply to MAINT-002.
All 150 existing stable IDs and product boundaries remain intact; no new product
requirement or TASK-011 dependency is introduced. S6 Draft suppression is NOT_ENABLED.

TASK003_ERROR_TAXONOMY_CONFLICT: ACCEPTED
TASK003_ERROR_CODES_ADDED: IPC_TRANSPORT_ERROR; PROTOCOL_VERSION_UNSUPPORTED; DEADLINE_EXCEEDED
TASK003_STORAGE_IO_SOURCE_PRESERVED: filesystem/backend
TASK003_UNSUPPORTED_CAPABILITY_SOURCE_PRESERVED: declared Provider/Plugin capability contract

TASK003_AC_OWNERSHIP_CONFLICT: ACCEPTED
TASK003_AC_028_CONTRIBUTORS: TASK-003; TASK-007
TASK003_AC_028_TERMINAL_OWNER: TASK-013
TASK003_AC_029_CONTRIBUTORS: TASK-003; TASK-013; TASK-016; TASK-022
TASK003_AC_029_TASK013_BRANCHES: PLUGIN_GRANT; AUDIT_EXPORT; MANUAL_MIGRATION_ADMIN
TASK003_AC_029_TASK016_BRANCHES: CREDENTIAL
TASK003_AC_029_TASK022_BRANCHES: PURGE
TASK003_AC_029_TERMINAL_OWNER: TASK-023

## 1. Terminology & Canonical Naming

代码、Schema、协议、日志、文档和测试 MUST 使用下表 Canonical Term。

| Canonical Term | Meaning | Do Not Use |
|---|---|---|
| `MengXia` / `梦夏` | 项目正式名称 | 任何历史项目名或历史命名空间 |
| `Library` | 全局 canonical identity 与 persistence boundary | 把 `Project` 当成资产所有者 |
| `Project` | Library 内的工作上下文与引用集合 | workspace 与 Library 混称 |
| `Subject` | 稳定语义对象，如 Character、Product、Brand、Location、Style、StoryWorld | `Entity` 专指角色/产品 |
| `WorkItem` | 稳定创作意图对象，如 Scene、Shot | task/item 混称 |
| `WorkRevision` | WorkItem 的不可变创作要求版本 | mutable current shot spec |
| `Take` | 某一 WorkRevision 的候选实现 | candidate revision |
| `Asset` | 长期逻辑创作对象 | file、blob、resource、item |
| `AssetRevision` | Asset 的不可变创作内容状态 | Take、Blob |
| `Representation` | 同一 AssetRevision 的技术或用途变体 | rendition 与 representation 混用 |
| `Resource` | Representation 所需的一个或多个成员的逻辑集合 | file |
| `ResourceMember` | Resource 的有序或命名成员 | file row |
| `Blob` | 由 SHA-256 标识的精确字节序列 | Asset、file identity |
| `Location` | Blob 的物理副本位置 | canonical asset identity |
| `Recipe` | 版本化、Provider-neutral 的 Capability DAG | hook chain、workflow script |
| `RecipeRevision` | Recipe 的不可变版本 | mutable recipe |
| `ExecutionPlan` | 执行前解析并冻结的具体计划 | runtime config |
| `Run` | 一次完整 RecipeRevision 执行 | Provider job |
| `StepRun` | 某个 RecipeStep 的具体执行 | task |
| `Attempt` | StepRun 的一次不可覆盖执行尝试 | retry count only |
| `Job` | upload、submit、retrieve、hash、verify 等具体操作 | Run |
| `ExternalOperation` | Provider 侧异步任务及其可恢复状态 | Provider ID 作为 Core ID |
| `Capability` | 系统能够执行的语义能力 | Provider、Plugin |
| `Plugin` | 实现 Capability 或扩展点的可执行组件 | Provider |
| `Provider` | 外部或本地能力来源 | vendor 作为领域对象 |
| `Transport` | CLI、HTTP API、local RPC、remote worker 等调用方式 | Provider |
| `ProviderBinding` | Core 对象与 Provider 持久资源的映射 | Core identity |
| `Credential` | Provider credential 的 canonical term | token、key、secret 混称 |
| `CapabilityLease` | 单次 operation 的临时、最小、caller-bound 授权 | permanent plugin permission |
| `PluginTrustDecision` | `DENY`、`SANDBOX_ONLY`、`TRUSTED_NATIVE` | ProjectTrust |
| `PluginContainer` | 对 process tree、FS、network、IPC、environment、resources 的强制隔离边界 | process wrapper、VM facade |
| `PackageDigest` | Plugin package 实际字节身份 | version number |
| `RuntimeDependency` | Manifest 声明的 logical identity，以及安装后与其 length/digest 匹配的 managed executable object | ambient PATH command / durable host path |
| `PermissionDiff` | Plugin 更新前后的语义权限差异 | text diff |
| `EgressAuthorization` | 绑定 AssetRevision、destination、Run、purpose、principal 的外传授权 | network allowlist |
| `Provenance` | 资产来自何处、如何产生 | Rights |
| `Rights` | 权利事实、声明与证据 | Provenance、自动法律结论 |
| `UsageContext` | purpose、project、territory、channel、时间等具体用途 | global clearance |
| `ClearanceDecision` | 针对 AssetRevision + UsageContext 的 scoped decision | Asset.cleared |
| `DomainEvent` | 与 canonical state 同事务写入的长期业务事件 | operational log |
| `SecurityAuditEvent` | 不可被普通业务修改覆盖的安全审计事件 | operational log |
| `Projection` | 可从 canonical data 重建的索引、视图或缓存 | 第二份 canonical truth |

### 1.1 Canonical identifiers

| Object | Identifier | Storage |
|---|---|---|
| Asset、Revision、Subject、Project、Work、Take、Recipe、Run、Job、Event、Command | UUIDv7 | SQLite 16-byte binary；wire 为 canonical UUID string |
| Blob | 32-byte SHA-256 digest | SQLite BLOB(32)；wire 为 lowercase 64-char hex |
| Plugin execution identity | publisher + plugin id + version + package digest | 全字段持久化 |
| Provider external operation | Provider namespace + opaque external id | 不得替代 Run/Job ID |

Core IDs MUST NOT reuse. Provider IDs, filenames, filesystem paths and hashes other than Blob digest MUST NOT become canonical Asset IDs.

## 2. Goals

| ID | Goal | Verification |
|---|---|---|
| `G-001` | Core MUST own durable identity independent of Provider、Plugin、Agent、UI and path. | 卸载 Provider Plugin 后仍可打开、浏览、审计 Project |
| `G-002` | System MUST manage media generated anywhere and retain user-controlled durable copies. | 外部文件与 Provider 临时 URL 均可进入 verified Managed Storage |
| `G-003` | Multiple Providers MUST sit behind capability-oriented interfaces without changing domain semantics. | CLI、HTTP、Local/Hybrid adapters 通过同一 contract tests |
| `G-004` | Production history MUST be traceable and crash recoverable. | kill/restart 后按 durable external operation reconcile |
| `G-005` | Third-party Native Plugin MUST be sandboxed or denied. | hostile-plugin conformance suite |
| `G-006` | Raw credentials MUST remain outside Agent、Project、Recipe、DomainEvent and ordinary logs. | redaction/security tests |
| `G-007` | Large-file ingest MUST use bounded streaming and stable memory. | peak RAM remains O(buffer size) |
| `G-008` | Project formats、Plugin protocol、Capability/Provider contracts SHOULD remain open and portable. | Schema/proto are versioned and provider-neutral |
| `G-009` | Rights facts MUST be recorded without automatic legal truth claims. | clearance is scoped to UsageContext and supports UNKNOWN/CONFLICTED |

## 3. Non-Goals

V1 MUST NOT include：自有 Agent loop/memory、Studio UI、Web DAM、多用户协作、企业 RBAC、公共 Marketplace、Provider 大全、完整 Story system、Timeline editor、Vector Search、AI 自动审批、自动法律判断、完整 ODRL、完整 C2PA signing、完整 OpenAssetIO、remote GPU scheduler、enterprise cloud control plane、billing 或 SaaS account system。

V1 UI = 0。所有 V1 action MUST 可通过 CLI + Core API 完成。

## 4. Requirements

The stable feature inventory and realizability status are recorded in `IMPLEMENTATION_REVIEW.md` as `FUNC-001` through `FUNC-012`. Before becoming `IN_PROGRESS`, every implementation task MUST reference at least one Feature ID, Requirement ID, AC ID and TEST ID in its task-start record. A Feature is not complete merely because its domain type exists; its trigger → validation → authenticated principal → authorization → state/effect → error/observation → test chain MUST be complete.

### 4.1 Core and domain requirements

| ID | Requirement | Reason | Priority | Components | Verification |
|---|---|---|---|---|---|
| `REQ-001` | Core MUST own all durable domain identities. | 避免 Provider lock-in | P0 | domain, store | provider removal test |
| `REQ-002` | `Asset != AssetRevision != Blob`; exact dedup MUST occur only at Blob. | 防止错误合并创作对象 | P0 | domain, ingest | duplicate ingest test |
| `REQ-003` | A regenerated candidate MUST create a new Take and new Asset by default. | 候选不是修订 | P0 | work, asset, runtime | domain unit test |
| `REQ-004` | Editing an existing selected creative object MUST create a new AssetRevision. | 保留创作历史 | P0 | asset | revision invariant test |
| `REQ-005` | Metadata、rights、provenance evidence、location or storage migration MUST NOT create creative revisions. | 分离内容状态与管理状态 | P0 | domain | command tests |
| `REQ-006` | Run MUST bind immutable WorkRevision、ProjectSpecRevision、RecipeRevision and ExecutionPlan. | 可追踪与重放 | P0 | runtime | plan snapshot test |
| `REQ-007` | Project MUST NOT own global Asset or Subject identity. | 跨项目复用 | P0 | domain | relationship test |
| `REQ-008` | Domain state and corresponding DomainEvent MUST commit in one DB transaction. | 防止状态/事件分叉 | P0 | app, store | crash injection |
| `REQ-009` | External effects MUST follow persist-intent → commit → execute → persist-observation. | 可恢复 side effect | P0 | runtime, providers | kill/restart test |
| `REQ-010` | Semantic Commands/Queries MUST replace generic CRUD and arbitrary field mutation. | 保护 invariants | P0 | API, app | API review/contract tests |
| `REQ-011` | Every mutation MUST have `command_id` distinct from `request_id`. | 领域幂等 | P0 | API, store | duplicate command test |
| `REQ-012` | Concurrent mutation MUST use `expected_revision`; silent last-write-wins is forbidden. | 并发正确性 | P0 | app, store | conflict test |
| `REQ-013` | Every V1 capability MUST be reachable and observable through a versioned semantic Core/Admin operation and thin CLI command; hidden internal-only product flows are forbidden. | V1 没有 UI | P0 | API, app, CLI | CLI/API parity test |
| `REQ-014` | V1 is one Library owned by one local OS-account trust domain. Project is a work/policy context, not a tenant or global identity owner. Multi-tenant serving is forbidden without a new architecture version. | 防止虚假 tenant 隔离与 Project 身份污染 | P0 | domain, API, policy | scope/IDOR tests |
| `REQ-015` | Rights facts, scoped clearance, retirement, Location removal, GC and byte purge MUST each have explicit semantic commands, authorization and audit; none may be inferred from another lifecycle action. | 补齐 V1 功能闭环与破坏性操作边界 | P0 | app, rights, storage, admin | rights/destructive E2E tests |

### 4.2 Data and persistence requirements

| ID | Requirement | Reason | Priority | Components | Verification |
|---|---|---|---|---|---|
| `DATA-001` | Canonical persistence MUST be `State + append-only Domain/Security Events + rebuildable Projections + Blob Storage`, not pure event sourcing. | 清晰恢复与查询 | P0 | store | architecture test |
| `DATA-002` | Important Managed Asset MUST have at least one digest-verified、durable、user-controlled Location. | Provider URL 会过期 | P0 | storage, ingest | custody test |
| `DATA-003` | Physical durability MUST precede canonical Asset registration. | 宁可 orphan blob，不可 broken Asset | P0 | storage, store | crash injection |
| `DATA-004` | Media bytes MUST NOT travel through SQLite or Protobuf. | 性能与边界 | P0 | storage, API | architecture test |
| `DATA-005` | Active SQLite metadata MUST reside on a reliable local filesystem; NAS/S3 MAY hold Blob storage only. | SQLite/WAL 可靠性 | P0 | store, config | startup validation |
| `DATA-006` | SQLite MUST use bundled pinned version, WAL, `synchronous=FULL`, foreign keys, defensive mode, trusted schema off and load extensions disabled. | 数据安全 | P0 | store | bootstrap test |
| `DATA-007` | Core migrations MUST be ordered、immutable、checksummed、forward-only and independent of third-party Plugins. | 可重复升级 | P0 | migrations | migration tests |
| `DATA-008` | Provider-specific fields MUST be stored only in namespaced extensions or ProviderBinding. | 防止领域污染 | P0 | schemas, providers | schema lint |
| `DATA-009` | Every mutation MUST use a Library-wide durable CommandRecord binding `command_id + operation + authenticated principal + canonical request digest`; same binding replays the stored outcome, while any mismatch returns `CONFLICT`. | 防并发重复和跨 actor replay | P0 | API, app, store | concurrent duplicate/crash tests |
| `DATA-010` | Every lifecycle object MUST persist its state, optimistic revision and timestamps; unspecified transitions MUST be rejected. Attempt history and external/destructive observations MUST be append-only. | 状态机与恢复唯一性 | P0 | domain, store, runtime | exhaustive transition tests |
| `DATA-011` | DomainEvent and SecurityAuditEvent streams MUST have immutable event IDs, per-Library commit ordering and append-only storage protected from ordinary mutation APIs. | 审计与 projection 可重建 | P0 | events, store | ordering/tamper tests |
| `DATA-012` | Untrusted JSON/metadata MUST be schema/version/size/depth bounded and classified before persistence or Agent exposure; raw Provider payload is not canonical state. | 防存储型注入、泄漏与磁盘 DoS | P0 | schemas, providers, observability | malformed/oversize/redaction tests |
| `DATA-013` | A `MANAGED` AssetRevision MUST have policy-required verified durable custody. External references are explicitly `UNMANAGED`, cannot satisfy custody, and cannot be silently promoted to Managed state. | 明确 copy/reference 语义 | P0 | domain, storage, ingest | custody transition tests |

### 4.3 API and integration requirements

| ID | Requirement | Reason | Priority | Components | Verification |
|---|---|---|---|---|---|
| `API-001` | V1 system transport/lifecycle MUST use proto3; Capability、Recipe、Manifest and extension contracts MUST use JSON Schema 2020-12. | 明确 wire/schema 职责 | P0 | proto, schemas | schema tests |
| `API-002` | Core and Plugin protocol namespaces MUST be `mengxia.core.v1` and `mengxia.plugin.v1`. | canonical naming + authority separation | P0 | proto | generated package test |
| `API-003` | CLI MUST be thin and MUST NOT open SQLite or hash/write CAS. | Core authority 单一入口 | P0 | bins | architecture test |
| `API-004` | Plugin MUST NOT receive Core Client/Admin API or DB handles. | 最小权限 | P0 | plugin host | hostile-plugin test |
| `API-005` | Provider contract MUST model lifecycle, not CLI/HTTP details. | Transport 可替换 | P0 | ports | adapter contract tests |
| `API-006` | `inspect()` MUST be the authoritative recovery path; watch/webhook/SSE are enhancements only. | crash recovery | P0 | providers | recovery test |
| `API-007` | Provider success MUST NOT equal production completion until collect、retrieve、hash、verify、durable promote、register and provenance finish. | 防止丢资产 | P0 | runtime | end-to-end test |
| `API-008` | Actor identity MUST be derived by Core from the authenticated IPC channel and MUST NOT be accepted from a request field. The derived `PrincipalContext` binds authorization, CommandRecord and audit. | 防 actor spoofing | P0 | IPC, API, policy | spoof/peer negative tests |
| `API-009` | Admin operations MUST require an authority mechanism stronger than merely knowing/opening the ordinary Client endpoint. If the selected platform cannot prove the accepted Admin mechanism, Admin operations remain disabled. | 分离普通与高权限操作 | P0 | IPC, admin, platform | ordinary-client denial tests |
| `API-010` | Before an operation is implemented, its contract MUST define request/response, validation, authorization, side effects, idempotency, deadline/cancellation, retryability, errors, versioning and pagination if applicable. | 防接口由实现猜测 | P0 | proto, app | operation-contract lint |
| `API-011` | List/query operations MUST use bounded page size and stable opaque cursors tied to a documented snapshot/ordering policy; unbounded list responses are forbidden. | 防内存 DoS 与重复/漏读 | P1 | API, store | pagination concurrency tests |

### 4.4 Security requirements summary

SEC-002 is the retained strict baseline; §0.8 / SEC-022 explicitly supersede its
universal applicability only for the reviewed profile. No implicit fallback exists.

| ID | Requirement | Reason | Priority | Components | Verification |
|---|---|---|---|---|---|
| `SEC-001` | Security policy MUST default deny. | hostile extension model | P0 | security | negative tests |
| `SEC-002` | Third-party/unknown Native Plugin MUST run only with required OS-enforced sandbox; otherwise activation MUST fail closed. | process isolation is not containment | P0 | plugin host, sandbox | conformance suite |
| `SEC-003` | Manifest MUST be treated as requested upper bound, never as Grant. | 声明不能强制约束恶意代码 | P0 | package, security | permission tests |
| `SEC-004` | PluginTrustDecision and ProjectTrust MUST be independent. | Trust 不传递 | P0 | security | policy matrix test |
| `SEC-005` | Client、Admin、Plugin Control and Broker channels MUST be separate authority domains. | 同用户 Plugin 仍不可信 | P0 | IPC | hostile IPC tests |
| `SEC-006` | Asset read + network permission MUST NOT imply egress authorization. | 防数据外传 | P0 | brokers, policy | egress tests |
| `SEC-007` | Raw static Credential MUST NOT be given to `SANDBOX_ONLY` third-party Plugin. | key 一旦暴露无法撤回 | P0 | secret broker | denial test |
| `SEC-008` | LLM、prompt、Skill、Provider output or source trust MUST NOT grant authority. | prompt injection | P0 | policy | sink authorization tests |
| `SEC-009` | RuntimeDependency execution MUST resolve only from an exact managed content-addressed object whose current length/digest and object-to-launched-image binding are verified; a manifest/DB host path, ambient PATH lookup or last-moment pathname hash is not execution authority. | 防 PATH hijack / pathname replacement | P0 | plugin package, platform, host | custody/launch tamper test |
| `SEC-010` | Permission expansion on update MUST require new authorization. | 防静默提权 | P0 | package, admin | update state test |
| `SEC-011` | Direct egress MUST deny loopback、private、link-local、metadata endpoints and revalidate every redirect/DNS resolution. | SSRF/rebinding | P0 | network broker | SSRF suite |
| `SEC-012` | Logs MUST redact credentials、tokens、private keys、raw secret payloads and temporary signed URLs. | 防日志泄露 | P0 | observability | redaction tests |
| `SEC-013` | Local Client/Admin authentication MUST fail closed when peer identity or accepted credential/elevation evidence cannot be established; audit actor MUST come only from that evidence. | 本地 IPC 不是隐式可信 | P0 | IPC, platform, policy | unauthorized peer tests |
| `SEC-014` | V1 MUST NOT claim tenant isolation. Project-scoped commands MUST validate Project context and policy, but Project IDs MUST NOT be used as a substitute for Library ownership. | 明确安全声明边界 | P0 | API, policy, docs | cross-Project tests |
| `SEC-015` | Raw Credential material MUST remain in an accepted secret store, never SQLite/domain/events/CLI args/ordinary env; only opaque references and safe metadata may persist. | Credential at-rest boundary | P0 | secret broker, store | canary secret scan |
| `SEC-016` | Until package signature/trust roots are accepted by ADR, publisher names are untrusted metadata and MUST NOT grant authority; grants bind exact package digest and locally authenticated Admin decision. | 防 publisher spoof | P0 | package, admin, policy | spoof/digest tests |
| `SEC-017` | All filesystem, Provider, Plugin, config, protocol and future webhook input is untrusted and MUST be bounded, parsed, validated and canonicalized before policy or persistence. | 防 injection/unsafe deserialization | P0 | all boundaries | fuzz/negative tests |
| `SEC-018` | Destructive commands MUST require Admin authority, explicit target set, expected revision, dry-run/preview where meaningful, append-only audit and crash-safe idempotency; Purge defaults disabled until retention/hold policy is accepted. | 防误删与 blast radius | P0 | admin, storage, store | destructive fault tests |
| `SEC-019` | SecurityAuditEvent write/query/export paths MUST be separate from ordinary domain mutation and MUST record actor, action, resource, decision/result, time and correlation without secret payloads. | 可调查性 | P0 | audit, admin | audit completeness/tamper tests |
| `SEC-020` | Dependencies and executable runtimes MUST be locked/pinned, minimally featured, license-reviewed and vulnerability-reviewed; known-affected versions are prohibited unless an explicit time-bounded exception ADR exists. | 供应链安全 | P0 | build, package, CI | lock/advisory policy tests |
| `SEC-021` | Expensive and attacker-controlled operations MUST have accepted finite quotas/rate/concurrency/size caps before enablement, including frames, queues, jobs, Plugin resources, logs and Provider cost-bearing submits. | 滥用与资源耗尽防护 | P0 | config, runtime, brokers | overload/abuse tests |
| `SEC-022` | REVIEWED_NATIVE MUST satisfy §0.8 / ADR-0021 exact-artifact review, independent local authorization, verified retained containment and revocation/freshness before use; its monitored memory MUST NOT be reported as hard enforcement or strict-mode PASS. | explicit curated-risk contract supersedes SEC-002 only for this profile | P0 | admission, host, security, brokers, release | AC-104 through AC-108 and reviewed-profile tests |

### 4.5 Reliability and performance requirements summary

| ID | Requirement | Reason | Priority | Components | Verification |
|---|---|---|---|---|---|
| `REL-001` | All production queues MUST be bounded and use backpressure. | 防内存/磁盘 DoS | P0 | runtime | overload tests |
| `REL-002` | Retry MUST be bounded, exponential with jitter, state-aware and idempotency-aware. | 防重放收费任务 | P0 | runtime, providers | retry tests |
| `REL-003` | `UNKNOWN` / `SUBMISSION_UNKNOWN` MUST be first-class and MUST NOT auto-map to FAILED or blind retry. | 外部收费任务安全 | P0 | runtime | reconciliation test |
| `REL-004` | Restart recovery MUST be based on durable state, not “retry everything”. | 防重复副作用 | P0 | daemon | crash recovery |
| `REL-005` | Command claiming, mutation, event append and stored command outcome MUST have defined atomic boundaries; concurrent duplicates MUST yield one effect and deterministic replay/conflict behavior. | 幂等闭环 | P0 | app, store | duplicate/crash matrix |
| `REL-006` | Every external/process/queue operation MUST have a propagated deadline, bounded cancellation and typed timeout outcome; detached or infinite waits are forbidden. | 防外部失败拖死 Core | P0 | runtime, providers | timeout/cancellation tests |
| `REL-007` | Remote success followed by local observation/registration failure MUST remain recoverable from durable stage state without resubmitting the remote effect. | 处理部分成功 | P0 | runtime, store | post-success DB failure tests |
| `REL-008` | Startup reconciliation MUST be bounded and asynchronous after local invariants/ownership are established; Provider outage may degrade affected Runs but MUST NOT indefinitely block unrelated local reads/mutations. | local-first 可用性 | P0 | daemon, runtime | offline-provider restart test |
| `PERF-001` | Large-file pipeline MUST use bounded streaming with memory O(configured buffer). | 稳定内存 | P0 | storage | 1/10/100 GiB scaling test |
| `PERF-002` | Metadata p50/p95/p99、transaction latency、WAL growth、media throughput、peak RAM and recovery cost MUST be measured before release. | 建立真实 SLO | P0 | benchmarks | benchmark report |
| `PERF-003` | Numeric latency/throughput SLOs remain `TBD`; Codex MUST NOT invent them. | 缺少基准与硬件模型 | P0 | docs, CI | no fabricated threshold |

### 4.6 Operations and observability requirements

| ID | Requirement | Reason | Priority | Components | Verification |
|---|---|---|---|---|---|
| `OPS-001` | Logs MUST be structured and carry request/command/correlation identifiers where applicable. | 可诊断跨层执行 | P0 | all runtime | log schema tests |
| `OPS-002` | Secret/token/private-key/signed-URL fields MUST be redacted before log or Agent context. | 防泄露 | P0 | observability, brokers | redaction tests |
| `OPS-003` | Metrics MUST avoid unbounded labels such as Run ID and raw error message. | 防监控系统失控 | P1 | metrics | metric schema review |
| `OPS-004` | Liveness, readiness, degraded status and security doctor MUST have distinct semantics. | 正确运维与安全陈述 | P1 | daemon | probe tests |
| `CFG-001` | Configuration MUST be parsed into typed immutable values and validated before mutations are accepted. | 避免 magic values/late failure | P0 | config, daemon | startup config tests |
| `CFG-002` | Raw Credentials MUST NOT appear in ordinary environment dumps, Project config or CLI arguments. | 防进程/日志泄露 | P0 | config, secret broker | security tests |
| `CFG-003` | Finite safety caps are not performance SLOs. Each frame/queue/buffer/log/process/disk/cost cap MUST be accepted and versioned before the first dependent task; missing/zero/overflow values fail startup or disable the capability. | 不以 TBD 逃避安全边界 | P0 | config, plan | boundary/overload tests |

## 5. Target Architecture

### 5.1 System and trust boundaries

```mermaid
flowchart TD
    C["Agent / CLI / Clients"] --> A["Client or Admin API"]
    A --> CORE["MengXia Core daemon"]
    CORE --> DB["Canonical SQLite state + events"]
    CORE --> SB["Storage Broker / CAS"]
    CORE --> POL["Security Policy"]
    POL --> PH["Plugin Host"]
    PH --> PC["OS-enforced PluginContainer"]
    PC --> P["Provider / Tool Plugin"]
    P --> BR["Asset / Secret / Network Brokers"]
    BR --> EXT["Approved Provider or local runtime"]
```

文字约束：

- Core daemon owns canonical state、identity、policy、leases、brokers and recovery.
- Agent and CLI are external clients; neither owns DB、Secrets or Plugin runtime.
- Plugin receives a private control channel and Broker channels, not public Client/Admin endpoints.
- Provider-specific behavior terminates at adapter/plugin boundary.
- Blob storage is outside SQLite but under Core-controlled durability and verification rules.

### 5.2 Three canonical graphs

```text
Creative Intent Graph: Project → WorkItem → WorkRevision → Take
Asset Graph: Asset → AssetRevision → Representation → Resource → ResourceMember → Blob → Location
Execution Graph: Recipe → RecipeRevision → RecipeStep; ExecutionPlan → Run → StepRun → Attempt / Job
```

The graphs MAY be linked by typed Relationship records but MUST NOT collapse into one identity hierarchy.

### 5.3 Dependency direction

```text
domain/types/events
        ↑
       ports
        ↑
   application
        ↑
infrastructure adapters
        ↑
daemon / CLI composition roots
```

Forbidden dependencies:

```text
domain -> tokio | rusqlite | prost | reqwest | provider SDK | CLI
application -> provider-specific adapter implementation
CLI -> rusqlite | CAS implementation
provider plugin -> Core Client proto | SQLite store
plugin package/security -> arbitrary provider SDK
```

## 6. Repository Map

### 6.1 Repository status

`FACT`: 当前 Project 工作区已完成 TASK-001/TASK-002/TASK-004/TASK-003/TASK-005/TASK-006/TASK-007/TASK-008/TASK-009、TASK-010 foundation、TASK-011 与 MAINT-001；workspace 现有 18 个 canonical package，durable Library、protected local IPC、local CAS/Asset/creative-ledger、pure Plugin package foundation 与 caller-supplied private Plugin protocol 已通过各自本地与 reviewed formal CI gate。TASK-010 与 TASK-011 当前均为 `DONE / NONE`。下列完整目录树仍是 `PROPOSED TARGET STRUCTURE`；当前 authority 不包含安装、激活、生产进程执行、sandbox、Broker 或 TASK-012+ capability。

### 6.2 PROPOSED STRUCTURE

```text
mengxia/
├── AGENTS.md
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── deny.toml
├── docs/
│   └── spec/
│       ├── IMPLEMENTATION_SPEC.md
│       ├── IMPLEMENTATION_PLAN.md
│       ├── IMPLEMENTATION_REVIEW.md
│       ├── PROJECT_INTAKE_REPORT.md
│       ├── DECISIONS.md
│       └── adr/
├── crates/
│   ├── mengxia-types/
│   ├── mengxia-domain/
│   ├── mengxia-events/
│   ├── mengxia-ports/
│   ├── mengxia-app/
│   ├── mengxia-core-proto/
│   ├── mengxia-plugin-proto/
│   ├── mengxia-framing/
│   ├── mengxia-plugin-package/
│   ├── mengxia-plugin-security/
│   ├── mengxia-platform-fs/
│   ├── mengxia-platform-sandbox/
│   ├── mengxia-store-sqlite/
│   ├── mengxia-storage-local/
│   ├── mengxia-plugin-host/
│   └── mengxia-testkit/
├── bins/
│   ├── mengxiad/
│   └── mengxia/
├── plugins/
│   ├── tool-ffmpeg/
│   ├── provider-cli-reference/
│   ├── provider-http-reference/
│   └── provider-local-hybrid-reference/
├── proto/
│   ├── core/v1/
│   └── plugin/v1/
├── schemas/
│   ├── plugin/
│   ├── capability/
│   ├── recipe/
│   └── event/
├── migrations/sqlite/
├── third_party/
│   └── libsqlite3-sys-0.38.2/
├── integrations/openassetio/
└── tests/
    ├── architecture/
    ├── conformance/
    ├── recovery/
    ├── migration/
    ├── security/
    └── performance/
```

### 6.3 Path responsibilities

| Path | Responsibility | Important symbols | Allowed modifications |
|---|---|---|---|
| `/crates/mengxia-domain` | Pure domain entities、invariants、state transitions | `Asset`, `WorkRevision`, `RunState` | No infrastructure imports |
| `/crates/mengxia-ports` | Storage、provider、clock、ID、policy interfaces | `ProviderPort`, `BlobStorage`, `UnitOfWork` | Provider-neutral only |
| `/crates/mengxia-app` | Semantic command/query handlers and orchestration | `IngestAssetHandler`, `ExecuteRunHandler` | May depend on domain + ports |
| `/crates/mengxia-store-sqlite` | SQLite rows、mappers、transactions、migrations | `SqliteUnitOfWork`, writer actor | Must not leak rows into domain |
| `/crates/mengxia-platform-fs` | Safe macOS path/ACL/descriptor/lock authority and the sole private audited ACL FFI boundary | `ValidatedAbsolutePath`, `OpenedLibraryAuthority` | Downward-only leaf; no SQLite/store/domain/app dependency; unsafe only in the reviewed private FFI module |
| `/crates/mengxia-storage-local` | staging、hash、fsync、durable promote、CAS | `LocalBlobStorage` | Platform FS code allowed |
| `/crates/mengxia-plugin-security` | grants、leases、trust、egress and policy compilation | `CapabilityLeaseRecord` | No provider SDK |
| `/crates/mengxia-platform-sandbox` | Cross-platform enforcement contract/backends | `SandboxEvidence` | OS-specific code isolated here |
| `/crates/mengxia-plugin-host` | package verification、spawn、supervision、private IPC | `PluginHost` | Uses security/sandbox ports |
| `/proto` | Wire contracts only | `mengxia.core.v1`, `mengxia.plugin.v1` | No domain logic |
| `/schemas` | JSON Schema contracts | manifests、capabilities、recipes | Draft 2020-12 |
| `/migrations/sqlite` | Forward-only canonical schema | numbered migrations | Immutable after merge |
| `/bins/mengxiad` | Core composition root | daemon startup/recovery | No domain logic |
| `/bins/mengxia` | Thin CLI | commands/output formatting | No DB/CAS access |

## 7. Module Specifications

### Module: `mengxia-domain`

```text
Responsibility: enforce pure domain invariants and transitions.
Owns: domain entities, value objects, state machines, domain errors.
Does not own: persistence, async runtime, transport, Provider SDK, filesystem.
Inputs: validated value objects and semantic commands from application layer.
Outputs: new domain state + DomainEvent intents.
Dependencies: mengxia-types, mengxia-events only.
Failure modes: invariant violation, invalid transition, optimistic conflict intent.
Security: no credential or raw external payload types.
Performance: deterministic, allocation-bounded for metadata operations.
Tests required: exhaustive transition and invariant unit tests.
```

### Module: `mengxia-app`

```text
Responsibility: orchestrate Commands/Queries across domain ports.
Owns: use-case transaction boundaries, idempotency, effect orchestration.
Does not own: SQL, provider-specific request shape, OS sandbox implementation.
Inputs: authenticated Command/Query DTO mapped to domain values.
Outputs: command result, persisted state/events, scheduled Jobs.
Dependencies: domain, events, ports.
Failure modes: conflict, validation, unavailable port, policy denial.
Security: calls deterministic policy before sensitive sinks.
Performance: never buffers full media; all queues bounded.
Tests required: use-case tests with in-memory/fake ports.
```

### Module: `mengxia-store-sqlite`

```text
Responsibility: canonical metadata persistence and transactional outbox-like intent state.
Owns: SQLite schema, row mapping, single writer actor, read pool.
Does not own: domain semantics or Blob bytes.
Inputs: repository operations inside UnitOfWork.
Outputs: committed rows/events and read models.
Dependencies: rusqlite-equivalent pinned implementation, domain mappers.
Failure modes: busy, corruption, disk full, checksum mismatch, migration failure.
Security: load_extension disabled; no arbitrary SQL API.
Performance: bounded write queue, one writer connection, small read pool.
Tests required: migration, crash, corruption, foreign-key, concurrency tests.
```

### Module: `mengxia-storage-local`

```text
Responsibility: stable source streaming, staging, SHA-256, fsync and CAS promotion.
Owns: storage root layout and durability primitives.
Does not own: Asset identity or DB registration.
Inputs: stable source handle or Broker-authorized stream.
Outputs: verified Blob descriptor and durable Location descriptor.
Dependencies: filesystem and CPU/hash pool abstractions.
Failure modes: source changed, disk full, checksum mismatch, permission denied, fsync failure.
Security: path traversal prevention; no ambient arbitrary path from Plugin.
Performance: O(buffer) memory, bounded blocking I/O pool.
Tests required: large files, mutation during ingest, crash points, path attacks.
```

### Module: `mengxia-plugin-host`

```text
Responsibility: verify, activate, supervise and terminate Plugin process trees.
Owns: private channels, lifecycle, protocol enforcement, bounded stderr.
Does not own: policy decisions, domain state, Provider credential plaintext.
Inputs: verified package identity, trust decision, compiled sandbox policy, lease.
Outputs: validated capability results/artifact proposals/observations.
Dependencies: plugin package, plugin security, platform sandbox, plugin proto.
Failure modes: protocol violation, sandbox unavailable, crash, timeout, resource breach.
Security: third-party Native activation requires enforced SandboxEvidence.
Performance: bounded frames/logs/processes; cancellation propagates to process tree.
Tests required: hostile plugin and malformed protocol suite.
```

### Module: `mengxia-plugin-security`

```text
Responsibility: deterministic authorization for Plugin activation and sensitive Broker actions.
Owns: InstalledGrant, PluginTrustDecision, CapabilityLease, revocation, egress policy.
Does not own: OS enforcement backend or Provider SDK.
Inputs: principal/channel identity, package digest, project/run context, requested action.
Outputs: ALLOW, DENY or ASK plus auditable reason code.
Dependencies: domain identifiers, policy configuration, clock.
Failure modes: policy unavailable, stale grant revision, revoked digest, expired lease.
Security: never trusts plugin self-reported identity; trust is non-transitive.
Tests required: policy matrix, caller binding, expiry/revocation, permission diff.
```

### Module: `mengxia-platform-sandbox`

```text
Responsibility: compile and enforce platform sandbox policies.
Owns: filesystem/network/process/IPC/resource enforcement evidence.
Does not own: domain or Plugin permission semantics.
Inputs: compiled least-privilege policy and verified executable.
Outputs: isolated process handle + SandboxEvidence.
Dependencies: platform-specific OS APIs/tools.
Failure modes: UNAVAILABLE, PARTIAL, UNKNOWN, policy compile/apply failure.
Security: SANDBOX_ONLY accepts ENFORCED dimensions only; no silent fallback.
Tests required: per-OS hostile conformance.
```

## 8. Data Model

### 8.1 Domain type baseline

`PROPOSED` Rust shapes below are the V1 implementation default. Field additions MUST preserve domain/wire/storage separation. The four TASK-002 foundation values and their errors are the accepted exception to the remaining proposed shapes: their public behavior is fixed below and their representation fields are private.

```rust
pub struct Id<T> { /* private UUIDv7 + marker */ }
pub struct RevisionNo(/* private u64 */);
pub struct Sha256Digest(/* private [u8; 32] */);
pub struct Timestamp(/* private UTC instant */);

// The remaining domain shapes are still PROPOSED and are implemented by their owning tasks.

pub struct Asset {
    pub id: Id<Asset>,
    pub kind: AssetKind,
    pub lifecycle: AssetLifecycle,
    pub revision: RevisionNo,          // optimistic concurrency revision
    pub created_at: Timestamp,
    pub created_by: PrincipalId,
}

pub struct AssetRevision {
    pub id: Id<AssetRevision>,
    pub asset_id: Id<Asset>,
    pub sequence: u32,
    pub content_kind: ContentKind,
    pub created_at: Timestamp,
    pub created_by: PrincipalId,
    pub parent_revision_ids: Vec<Id<AssetRevision>>,
}

pub struct Representation {
    pub id: Id<Representation>,
    pub asset_revision_id: Id<AssetRevision>,
    pub purpose: RepresentationPurpose,
    pub technical_metadata: TechnicalMetadata,
}

pub struct Resource {
    pub id: Id<Resource>,
    pub representation_id: Id<Representation>,
    pub kind: ResourceKind,
}

pub struct ResourceMember {
    pub resource_id: Id<Resource>,
    pub ordinal: u32,
    pub logical_name: String,
    pub blob_digest: Sha256Digest,
}

pub struct Blob {
    pub digest: Sha256Digest,
    pub byte_length: u64,
    pub media_type: Option<String>,
    pub lifecycle: BlobLifecycle,
    pub revision: RevisionNo,
    pub verified_at: Timestamp,
}

pub struct Location {
    pub id: Id<Location>,
    pub blob_digest: Sha256Digest,
    pub backend_id: String,
    pub locator: String,               // backend-owned opaque locator
    pub custody: Custody,
    pub durability: Durability,
    pub lifecycle: LocationLifecycle,
    pub revision: RevisionNo,
    pub verification: LocationVerification,
}
```

#### 8.1.1 Accepted TASK-002 foundation value contract

- The crate root of `mengxia-types` re-exports `Id<T>`, `Sha256Digest`, `Timestamp`, `RevisionNo`, `ErrorCode`, `ValueError`, `IdGenerationError` and `RevisionOverflow`. Internal module paths are not public API. None of the four values implements `Default` or exposes `uuid`/`time` types in a public signature.
- `Id<T>::try_new() -> Result<Id<T>, IdGenerationError>` privately reads `SystemTime::now()`, rejects pre-epoch or UUIDv7 48-bit millisecond overflow, fills exactly ten random bytes through fallible `getrandom::fill`, and uses `uuid::Builder::from_unix_timestamp_millis`. It uses no MengXia/dependency shared counter or generator and does not call `Uuid::now_v7`.
- `Id<T>::from_bytes([u8; 16]) -> Result<Id<T>, ValueError>` accepts only non-nil RFC-variant version-7 UUID bytes; `to_bytes(self)` returns those exact bytes. `FromStr` accepts exactly the lowercase 36-byte hyphenated canonical form and rejects every alternative spelling, variant or version. Marker types have no implicit conversion, and the listed public traits impose no trait bounds on `T`.
- `Sha256Digest::from_bytes([u8; 32])` accepts every exact byte value, including all-zero bytes; `to_bytes(self)` returns them. Text accepts exactly 64 lowercase ASCII hex bytes and `Display` emits only that form. Hash computation remains TASK-005.
- `Timestamp::from_unix_seconds_nanos(i64, u32)` accepts UTC years 0001 through 9999 and nanos at most 999,999,999. Text is exactly `YYYY-MM-DDTHH:MM:SS[.fraction]Z`, with one through nine fractional digits only when non-zero and no trailing fractional zero. Offsets, leap seconds, case/space variants and non-canonical equivalents are rejected. It exposes only `unix_seconds()` and `subsec_nanoseconds()` and has no public/global clock API.
- `RevisionNo::INITIAL` is zero. `new(u64)` and `get()` are explicit; `checked_next()` returns `RevisionOverflow` at `u64::MAX` and never wraps/saturates. Text is unsigned canonical decimal with no sign, whitespace or leading zero except the value `0`.
- The four values implement `Clone`, `Copy`, `Eq`, `Ord`, `Hash`, `Debug`, `Display` and `FromStr`. ID generation promises validity and practical uniqueness but not global monotonic order.
- Every text parser checks its exact ASCII byte boundary before semantic parsing, rejects non-ASCII/multibyte misleading lengths, and returns a typed error that never retains rejected input.

Constraints:

- `AssetRevision.sequence` MUST be unique per Asset and MUST NOT change.
- `ResourceMember.ordinal` MUST be unique per Resource.
- `Blob.digest` is the primary identity; no Blob UUID.
- `Location.locator` MUST NOT be interpreted by domain code.
- TASK-005 local custody emits exact 85-byte backend/locator values defined by
  ADR-0007. TASK-006 persists them opaquely and validates generic storage-field
  bounds/schema integrity without deriving filesystem authority; only the owning
  storage adapter interprets local locator components.
- An Asset MAY have multiple AssetRevisions; a Blob MAY be referenced by multiple Assets without merging them.

### 8.2 Creative intent model

```rust
pub struct Project {
    pub id: Id<Project>,
    pub name: String,
    pub current_spec_revision_id: Id<ProjectSpecRevision>,
    pub trust: ProjectTrust,
    pub revision: RevisionNo,
}

pub struct ProjectSpecRevision {
    pub id: Id<ProjectSpecRevision>,
    pub project_id: Id<Project>,
    pub sequence: u32,
    pub resolution: Option<(u32, u32)>,
    pub frame_rate: Option<Rational>,
    pub aspect_ratio: Option<Rational>,
    pub color_policy: JsonValue,
    pub audio_policy: JsonValue,
    pub quality_policy: JsonValue,
    pub privacy_policy: JsonValue,
}

pub struct Subject {
    pub id: Id<Subject>,
    pub kind: SubjectKind,
    pub canonical_name: String,
    pub revision: RevisionNo,
}

pub struct WorkItem {
    pub id: Id<WorkItem>,
    pub project_id: Id<Project>,
    pub kind: WorkKind,                // V1: Scene | Shot
    pub code: String,                  // unique within project and kind
    pub revision: RevisionNo,
}

pub struct WorkRevision {
    pub id: Id<WorkRevision>,
    pub work_item_id: Id<WorkItem>,
    pub sequence: u32,
    pub specification: JsonValue,      // validated by versioned Work schema
    pub created_at: Timestamp,
}

pub struct Take {
    pub id: Id<Take>,
    pub work_revision_id: Id<WorkRevision>,
    pub ordinal: u32,
    pub state: TakeState,
    pub primary_asset_id: Option<Id<Asset>>,
    pub revision: RevisionNo,
}
```

### 8.3 Recipe and execution model

```rust
pub struct CapabilityId(pub String); // e.g. media.video.image_to_video@1

pub struct RecipeRevision {
    pub id: Id<RecipeRevision>,
    pub recipe_id: Id<Recipe>,
    pub sequence: u32,
    pub steps: Vec<RecipeStep>,
    pub schema_version: String,
}

pub struct RecipeStep {
    pub id: Id<RecipeStep>,
    pub capability: CapabilityId,
    pub dependencies: Vec<Id<RecipeStep>>,
    pub input_bindings: JsonValue,
    pub parameters: JsonValue,
    pub provider_constraint: Option<ProviderConstraint>,
}

pub struct ExecutionPlan {
    pub id: Id<ExecutionPlan>,
    pub work_revision_id: Id<WorkRevision>,
    pub project_spec_revision_id: Id<ProjectSpecRevision>,
    pub recipe_revision_id: Id<RecipeRevision>,
    pub input_revision_ids: Vec<Id<AssetRevision>>,
    pub resolved_steps: Vec<ResolvedStep>,
    pub created_at: Timestamp,
}

pub struct ResolvedStep {
    pub step_id: Id<RecipeStep>,
    pub capability: CapabilityId,
    pub provider_id: String,
    pub plugin_id: String,
    pub plugin_version: String,
    pub package_digest: Sha256Digest,
    pub runtime_dependencies: Vec<ResolvedRuntimeDependency>,
    pub model: Option<String>,
    pub effective_parameters: JsonValue,
}

pub struct Run {
    pub id: Id<Run>,
    pub execution_plan_id: Id<ExecutionPlan>,
    pub state: RunState,
    pub revision: RevisionNo,
    pub created_at: Timestamp,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
}

pub struct ExternalOperation {
    pub id: Id<ExternalOperation>,
    pub job_id: Id<Job>,
    pub provider_id: String,
    pub external_id: Option<String>,
    pub normalized_state: ExternalOperationState,
    pub raw_state: Option<String>,
    pub submitted_at: Option<Timestamp>,
    pub last_inspected_at: Option<Timestamp>,
    pub provider_metadata: JsonValue,  // provider-namespaced and redacted
}
```

`ExecutionPlan` MUST be immutable after Run starts. Authorization MUST be re-evaluated at execution time because the plan freezes intent, not authority.

The following persisted runtime fields are mandatory even though exact Rust layout remains `PROPOSED` until the migration review:

```rust
pub struct StepRun {
    pub id: Id<StepRun>,
    pub run_id: Id<Run>,
    pub recipe_step_id: Id<RecipeStep>,
    pub state: StepRunState,
    pub revision: RevisionNo,
}

pub struct Attempt {
    pub id: Id<Attempt>,
    pub step_run_id: Id<StepRun>,
    pub ordinal: u32,
    pub state: AttemptState,
    pub started_at: Timestamp,
    pub finished_at: Option<Timestamp>,
    pub normalized_error: Option<ErrorRecord>,
}

pub struct Job {
    pub id: Id<Job>,
    pub run_id: Id<Run>,
    pub attempt_id: Id<Attempt>,
    pub kind: JobKind,
    pub state: JobState,
    pub revision: RevisionNo,
    pub deadline_at: Timestamp,
    pub last_observation_at: Option<Timestamp>,
}
```

`(step_run_id, ordinal)` MUST be unique. Attempts are immutable history after terminal state. A retry creates a new Attempt and Jobs; it never resets a terminal Attempt or reuses a Job identity.

### 8.4 Security records

```rust
pub struct PluginExecutionIdentity {
    pub publisher: String,
    pub plugin_id: String,
    pub version: String,
    pub package_digest: Sha256Digest,
}

pub enum PluginTrustDecision { Deny, SandboxOnly, TrustedNative }
pub enum Enforcement { Enforced, Partial, Unknown, Unavailable, SelfReported }

pub struct SandboxEvidence {
    pub backend: String,
    pub backend_version: String,
    pub policy_hash: Sha256Digest,
    pub filesystem: Enforcement,
    pub network: Enforcement,
    pub process_tree: Enforcement,
    pub ipc: Enforcement,
    pub resources: Enforcement,
}

pub struct CapabilityLeaseRecord {
    pub lease_id: Id<CapabilityLeaseRecord>,
    pub plugin_instance_id: Id<PluginInstance>,
    pub package_digest: Sha256Digest,
    pub project_id: Id<Project>,
    pub run_id: Id<Run>,
    pub grant_revision: u64,
    pub scope: LeaseScope,
    pub issued_at: Timestamp,
    pub expires_at: Timestamp,
    pub revocation_epoch: u64,
}
```

`SandboxEvidence` and exact `CapabilityLeaseRecord` fields are `PROPOSED`, derived from the latest security research. The confirmed behavior is binding: caller identity MUST come from daemon-bound process/channel identity, and `SANDBOX_ONLY` MUST NOT start if any required enforcement dimension is not `ENFORCED`.

The proposed legacy types above do not encode the new reviewed profile. Its
separate admission/profile contract must be added through an explicit typed gate;
do not map it to TrustedNative or forge SandboxEvidence. No existing wire enum is
changed by this planning decision.

### 8.5 Relationships, provenance, rights and bindings

```rust
pub struct Relationship {
    pub id: Id<Relationship>,
    pub subject: ObjectRef,
    pub predicate: String,             // versioned canonical vocabulary
    pub object: ObjectRef,
    pub project_id: Option<Id<Project>>,
    pub created_at: Timestamp,
    pub created_by: PrincipalId,
}

pub struct ProvenanceEvent {
    pub id: Id<ProvenanceEvent>,
    pub event_type: String,
    pub schema_version: String,
    pub input_revision_ids: Vec<Id<AssetRevision>>,
    pub output_revision_ids: Vec<Id<AssetRevision>>,
    pub run_id: Option<Id<Run>>,
    pub assertion: JsonValue,
    pub evidence_refs: Vec<ObjectRef>,
    pub verification: VerificationState, // UNKNOWN/VERIFIED/CONFLICTED/REJECTED
    pub occurred_at: Timestamp,
    pub recorded_at: Timestamp,
    pub correction_of: Option<Id<ProvenanceEvent>>,
}

pub struct RightsAssertion {
    pub id: Id<RightsAssertion>,
    pub subject: ObjectRef,
    pub claim_type: String,
    pub claimant: Option<PrincipalId>,
    pub evidence_refs: Vec<ObjectRef>,
    pub assertion_state: AssertionState,
    pub recorded_at: Timestamp,
}

pub struct UsageContext {
    pub id: Id<UsageContext>,
    pub purpose: String,
    pub project_id: Option<Id<Project>>,
    pub media: Option<String>,
    pub territory: Option<String>,
    pub channel: Option<String>,
    pub starts_at: Option<Timestamp>,
    pub ends_at: Option<Timestamp>,
    pub modification: Option<String>,
    pub ai_training_requested: bool,
    pub commercial: Option<bool>,
}

pub struct ClearanceDecision {
    pub id: Id<ClearanceDecision>,
    pub asset_revision_id: Id<AssetRevision>,
    pub usage_context_id: Id<UsageContext>,
    pub state: ClearanceState,          // ALLOW/DENY/UNKNOWN/CONFLICTED
    pub basis_assertion_ids: Vec<Id<RightsAssertion>>,
    pub decided_by: PrincipalId,
    pub decided_at: Timestamp,
}

pub struct ProviderBinding {
    pub id: Id<ProviderBinding>,
    pub core_object: ObjectRef,
    pub provider_id: String,
    pub provider_resource_kind: String,
    pub provider_resource_id: String,
    pub metadata: JsonValue,
    pub last_verified_at: Option<Timestamp>,
}
```

Provenance and Rights MUST remain separate. `ClearanceDecision` MUST be scoped to one AssetRevision + UsageContext and MUST NOT become a permanent `Asset.cleared` flag. ProviderBinding removal MUST NOT remove the Core object.

### 8.6 Serialization and versioning

- Domain Object、Protobuf DTO and SQLite Row MUST be separate types with explicit mappers.
- Unknown namespaced extension fields MUST be preserved opaquely where forward compatibility requires it.
- JSON Schema MUST set explicit `$id`, version, `additionalProperties` policy and size/depth limits.
- Event payloads MUST include schema version; event correction MUST append a new event rather than mutate history.
- Timestamps MUST be UTC instants; provider local timestamps MUST retain original raw value in namespaced metadata if relevant.

### 8.6.1 Command and event durability

```rust
pub struct CommandRecord {
    pub command_id: Id<Command>,
    pub operation_id: String,
    pub principal_id: PrincipalId,
    pub canonical_request_digest: Sha256Digest,
    pub state: CommandState, // CLAIMED | COMPLETED | TERMINAL_REJECTED | RECOVERY_REQUIRED
    pub result_ref: Option<ObjectRef>,
    pub safe_error: Option<ErrorRecord>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

- `command_id` is unique across the Library and is never rebound to another operation, principal or request digest.
- Canonical request digest rules MUST be defined per operation over validated semantic fields; transport-only fields such as request ID and sent time are excluded.
- Claim and the first canonical intent/state mutation MUST commit atomically where the operation mutates only SQLite. Multi-stage physical/external effects use a durable `CLAIMED` record plus explicit recovery state before effect execution.
- A concurrent duplicate that observes `CLAIMED` returns `COMMAND_IN_PROGRESS` with safe retry guidance; it MUST NOT execute the effect.
- `COMPLETED` and terminal rejection outcomes are replayed only for an exact binding match. A mismatch returns `CONFLICT` and writes a security-relevant audit event for sensitive operations.
- Command records for effectful, security or destructive operations MUST NOT expire until an accepted retention policy proves replay safety.
- Domain and Security events carry a per-Library monotonically assigned commit sequence. Ordinary APIs cannot update or delete them; corrections append new records.

### 8.7 Persistence migrations

| Migration | Tables | Status |
|---|---|---|
| `0000_store_bootstrap` | `schema_migrations`, `library_meta` | `CONFIRMED PLAN`; owned by `TASK-004` |
| `0001_library_assets` | `event_commit_sequence`, `commands`, `assets`, `asset_revisions`, `asset_revision_parents`, `representations`, `resources`, `resource_members`, `blobs`, `locations`, `provenance_events`, `domain_events` | `CONFIRMED / ADR-0008`; exact 12,733-byte migration created once by `TASK-006` |
| `0002_projects_work` | `projects`, `project_spec_revisions`, `subjects`, `work_items`, `work_revisions`, `takes`, `relationships` | `CONFIRMED PLAN` |
| `0003_plugin_packages` | `plugin_packages`, `runtime_dependencies`, `managed_plugin_objects` | `CONFIRMED PLAN`; owned by `TASK-013` / BROKER_PERSISTENCE after BUILTIN_EXECUTION proves managed executable custody for the enabled built-in scope; no full third-party TASK-012 completion required |
| `0004_plugin_security` | `installed_grants`, `revocations`, `project_trust`, `capability_leases`, `security_audit_events` | `CONFIRMED PLAN`; owned by `TASK-013` / BROKER_PERSISTENCE after 0003 |
| `0005_runtime` | `recipes`, `recipe_revisions`, `recipe_steps`, `execution_plans`, `runs`, `step_runs`, `attempts`, `jobs`, `external_operations`, `provider_bindings` | `CONFIRMED PLAN`; owned by `TASK-015` / RUN_INTEGRATION after 0004 |
| `0006_rights_classification` | `data_classification`, `rights_assertions`, `usage_contexts`, `clearance_decisions` | `PROPOSED`; owned by `TASK-021` after `OQ-009` |

For the built-in route, BROKER_FOUNDATION introduces no migration. The future
BROKER_PERSISTENCE gate must review the real 0003/0004 schema and its additive
Run-binding transition with 0005 before applying the first of them. Preserve
0000/0001/0002 bytes and contiguous migration order; no no-op placeholder, rewritten
historical migration or disabled foreign-key validation may bypass a prerequisite.
Schema/policy/recovery contract tests do not require a product Run to exist, but
live Run-bound lease issuance and end-to-end audit/authorization require the real
0005 Run and caller context under RUN_INTEGRATION. Synthetic qualification fixtures
cannot satisfy that product obligation. No migration is authorized by this roadmap.

Indexes MUST cover all foreign keys, `(asset_id, sequence)`, `(work_item_id, sequence)`, `(recipe_id, sequence)`, `commands(command_id)`, `jobs(run_id, state)`, `external_operations(provider_id, external_id)`, `locations(blob_digest, backend_id)` and incomplete/recovery state queries.

## 9. State Machines

### 9.0 Asset and Location lifecycle

Logical Asset lifecycle and physical Blob custody are independent.

| Object | From | Event | To | Preconditions / side effects |
|---|---|---|---|---|
| Asset | `ACTIVE` | retire | `RETIRED` | preserve history, relationships and revisions |
| Asset | `RETIRED` | restore | `ACTIVE` | expected revision matches |
| Location | `AVAILABLE` | verify fail | `CORRUPT` or `MISSING` | integrity issue recorded; other copies remain usable |
| Location | `CORRUPT` / `MISSING` | verify success | `AVAILABLE` | exact bytes and digest are verified again |
| Location | any except `REMOVED` | remove location | `REMOVED` | at least policy-required custody remains; accepted hold policy allows it; Admin + expected revision |
| Blob | reachable | GC mark | `GC_PENDING` | no graph reachability, retention, rights hold or active lease |
| Blob | `GC_PENDING` | reachability/hold appears | `AVAILABLE` | explicit unmark observation; bytes still verified/present |
| Blob | `GC_PENDING` | purge bytes | `PURGED` | grace period elapsed; high-authority command; durable purge observation + audit event; tombstone remains |

Retire、Remove Location、Garbage Collection and Purge MUST be different commands. `Purge` is destructive and MUST never be inferred from ordinary Asset retirement.

`BlobLifecycle = AVAILABLE | GC_PENDING | PURGED`; `LocationLifecycle = AVAILABLE | CORRUPT | MISSING | REMOVED`. Blob GC/Purge is disabled while `OQ-008` is open. GC marking MUST run against a transactionally consistent reachability/hold/active-lease snapshot. Purge persists a per-target intent before deleting bytes and an observation afterward; recovery inspects the exact target and MUST NOT broaden the target set.

`REMOVED` and `PURGED` are terminal tombstone states. Reintroducing bytes creates a new Location record and verification; it never rewrites a removal/purge observation. Asset retirement never changes Blob or Location state.

### 9.1 Take

```text
CANDIDATE → SHORTLISTED → SELECTED → APPROVED
    ├──────────────→ REJECTED
    └──────────────→ SUPERSEDED
```

| From | Event | To | Preconditions | Side effects |
|---|---|---|---|---|
| `CANDIDATE` | shortlist | `SHORTLISTED` | output Asset exists | DomainEvent |
| `CANDIDATE` / `SHORTLISTED` | select | `SELECTED` | same WorkRevision; expected revision matches | optionally supersede prior selection by explicit command only |
| `SELECTED` | approve | `APPROVED` | human/policy authorization | audit + DomainEvent |
| any non-terminal | reject | `REJECTED` | reason required | DomainEvent |
| any non-terminal | supersede | `SUPERSEDED` | replacement Take ID required | typed Relationship |

Terminal states: `APPROVED`, `REJECTED`, `SUPERSEDED`. Reopening MUST use a dedicated audited command; direct state assignment is forbidden.

In V1, `ReopenTake` MUST NOT mutate a terminal Take. It creates a new `CANDIDATE` Take for the same WorkRevision with a new ordinal and a typed `reopens` Relationship to the terminal Take. Thus terminal states remain terminal and history is unambiguous.

### 9.2 ExternalOperation

```text
CREATED → PREPARING → QUEUED → RUNNING → SUCCEEDED
                       │          │          │
                       ├──────────┴──────→ FAILED
                       ├─────────────────→ CANCELLED
                       └─────────────────→ UNKNOWN
```

| From | Event | To | Preconditions | Side effects / retry |
|---|---|---|---|---|
| `CREATED` | prepare | `PREPARING` | durable intent exists | prepare inputs |
| `PREPARING` | submit accepted | `QUEUED` or `RUNNING` | external ID persisted atomically with observation | no blind resubmit |
| `PREPARING` | submit outcome uncertain | `UNKNOWN` | request may have reached Provider | reconcile by idempotency key/query |
| `QUEUED` | inspect running | `RUNNING` | Provider raw state saved | poll with bounded backoff |
| `RUNNING` | inspect success | `SUCCEEDED` | Provider claims success | schedule collect; production not complete |
| non-terminal | terminal provider failure | `FAILED` | normalized reason recorded | retry only if policy says safe |
| non-terminal | cancel confirmed | `CANCELLED` | cancel capability supported | record Provider result |
| any recoverable | inspect cannot establish truth | `UNKNOWN` | diagnostic saved | human/policy reconciliation |

Illegal: `UNKNOWN → PREPARING` by automatic retry; `SUCCEEDED → RUNNING`; overwriting prior Attempt failure. Provider raw state MUST be retained separately.

An explicit reconcile observation MAY move `UNKNOWN` to `QUEUED`, `RUNNING`, `SUCCEEDED`, `FAILED` or `CANCELLED`, or leave it `UNKNOWN`; it MUST record how identity was matched (external ID, Provider idempotency key or accepted manual evidence). It cannot create a new submit. `FAILED`, `CANCELLED` and `SUCCEEDED` are terminal Provider-operation truth; later contradictory observations create an audit/review record and do not silently regress state.

### 9.3 Job production state

```text
CREATED
→ SUBMIT_PENDING
→ SUBMITTED
→ RUNNING
→ REMOTE_SUCCEEDED
→ COLLECTING
→ RETRIEVING
→ VERIFYING
→ REGISTERING
→ COMPLETED
```

Side states: `FAILED`, `CANCELLED`, `SUBMISSION_UNKNOWN`, `SECURITY_BLOCKED`, `REVIEW_REQUIRED`.

All arrows shown in the main chain are legal only in the forward direction and require `expected_revision`. A forward stage MAY transition to `FAILED` only after a durable non-retryable or exhausted-budget observation; cancellation reaches `CANCELLED` only after remote/local effects are reconciled. `FAILED`, `CANCELLED` and `COMPLETED` are terminal for the Job. `SUBMISSION_UNKNOWN`, `SECURITY_BLOCKED` and `REVIEW_REQUIRED` are non-executing hold states and persist `held_from_state`; leaving one requires an explicit reconcile/review command and a persisted observation/authorization, returning only to that stage or a later observed stage. A retry never moves the same Job backward: it creates a new Attempt and Job after policy determines that repeating the effect is safe. Any transition not listed in the chain, side-state rules or recovery table is `INVALID_TRANSITION`.

StepRun state is derived from its immutable Attempt history and persisted for efficient recovery: `PENDING → RUNNING → SUCCEEDED | FAILED | CANCELLED | SECURITY_BLOCKED`. Attempt state is `CREATED → RUNNING → SUCCEEDED | FAILED | CANCELLED | UNKNOWN`. `UNKNOWN` is not terminal truth and requires reconcile/review; it cannot be reset to `CREATED`.

Recovery rules:

| Durable state at startup | Required action |
|---|---|
| `SUBMIT_PENDING` | submit only if no evidence request was sent and idempotency policy permits |
| `SUBMITTED` with external ID | call `inspect()` |
| `RUNNING` | call `inspect()`/poll |
| `REMOTE_SUCCEEDED` | call `collect()` |
| `RETRIEVING` | inspect staging and resume/restart safe download |
| `SUBMISSION_UNKNOWN` | reconcile; never blind retry |
| revoked package/runtime dependency | enter `SECURITY_BLOCKED` or `REVIEW_REQUIRED`; do not execute revoked code |

Additional recovery actions are deterministic: `COLLECTING` calls `collect()` without resubmit; `VERIFYING` verifies the persisted staging descriptor; `REGISTERING` retries only the idempotent local registration transaction; `COMPLETED/FAILED/CANCELLED` performs no automatic effect. `CREATED` with no durable submit intent may advance to `SUBMIT_PENDING` only through scheduler ownership. Missing required stage data moves to `REVIEW_REQUIRED`, never to an earlier effectful stage.

### 9.4 Run

| From | Event | To | Preconditions |
|---|---|---|---|
| `PLANNED` | start | `RUNNING` | immutable plan exists; current authority revalidated |
| `RUNNING` | all steps complete | `SUCCEEDED` | outputs registered and provenance committed |
| `RUNNING` | non-retryable failure | `FAILED` | Attempt and diagnostic persisted |
| `RUNNING` | cancellation requested/settled | `CANCELLED` | child jobs reconciled |
| `RUNNING` | policy/revocation block | `SECURITY_BLOCKED` | SecurityAuditEvent |
| recoverable state | resume | `RUNNING` | based on durable state only |

`Retry`, `Resume`, `Regenerate` and `Rebuild` MUST be separate commands with separate semantics.

`SUCCEEDED`, `FAILED` and `CANCELLED` are terminal Run states. `SECURITY_BLOCKED` may return to `RUNNING` only through explicit `ResumeRun` after current authorization/package/runtime evidence succeeds; it never bypasses child Job reconciliation. Restart does not create a Run transition: a persisted `RUNNING` Run remains `RUNNING` while its children are recovered.

### 9.5 Plugin package lifecycle

```text
ACQUIRED → INSPECTED → VERIFIED → PENDING_APPROVAL → STAGED → ACTIVE
    └───────────────┴───────────────┴──────────────→ DENIED
                         └── derived unchanged/contraction decision ──→ STAGED
ACTIVE → REVOKED → TERMINATED
ACTIVE(old digest) + update request → distinct ACQUIRED(candidate digest)
```

Unknown security fields MUST be treated as permission expansion or denial. A version change does not identify executable bytes; PackageDigest is mandatory.

`DENIED` and `TERMINATED` are terminal for a specific PackageDigest activation
record. `REVOKED` forbids new execution immediately and requires the supervisor to
terminate matching live instances; recovery never returns it to `ACTIVE`. An update
always creates a distinct candidate-digest record at `ACQUIRED` and never changes
the old digest record or grant. Until a signature/trust-root ADR is accepted,
`VERIFIED` means the canonical manifest/digest is inspected and every declared
RuntimeDependency has been imported into managed custody and rehashed to its exact
target/length/digest declaration; it does not authenticate a self-declared publisher.

Legal package transitions are: `ACQUIRED→INSPECTED` after non-executing canonical
manifest/schema/diff inspection; `INSPECTED→VERIFIED` only after descriptor-first,
no-replace managed import and revalidation of every declared dependency;
`VERIFIED→PENDING_APPROVAL|STAGED|DENIED`, where direct `STAGED` is permitted only
for TASK-013's separately persisted, provenance-bound, current-revocation-checked
derived decision on an `UNCHANGED` or `CONTRACTION` diff; expansion always uses
`PENDING_APPROVAL`; `PENDING_APPROVAL→STAGED|DENIED` only by authenticated Admin
decision; `STAGED→ACTIVE` only after current grant/revocation/sandbox and managed
launch-binding checks; `ACTIVE→REVOKED→TERMINATED`. Inspection, import or
verification failure goes to `DENIED` with safe diagnostics. All other transitions
are invalid.

## 10. API Contracts

V1 exposes local semantic Commands/Queries through protected Unix Domain Socket on Unix/macOS and Named Pipe on Windows. TCP MUST remain disabled by default.

### 10.1 Common envelope

```proto
message CommandEnvelope {
  string request_id = 1;
  string command_id = 2;        // UUIDv7; domain idempotency key
  reserved 3;                    // actor is server-derived PrincipalContext, never caller input
  optional string project_id = 4;
  optional uint64 expected_revision = 5;
  google.protobuf.Timestamp sent_at = 6;
  bytes command = 7;            // concrete oneof in actual schema
}

message ErrorEnvelope {
  string code = 1;
  string safe_message = 2;
  bool retryable = 3;
  optional string correlation_id = 4;
  map<string, string> safe_details = 5;
}
```

Frame length MUST have a configured hard limit. Ordinary text on Plugin protocol stdout is a protocol violation. Media bytes MUST use file/Broker handles, never inline Protobuf.

`PrincipalContext` is injected server-side after channel authentication and is not serialized in the command body. On the selected platform, the accepted peer identity and Admin elevation/user-presence mechanism MUST be specified by ADR before `TASK-003`; inability to establish either fails closed or leaves Admin operations disabled. V1's ordinary Client trust boundary is the authenticated local Library owner OS account. This does not create a claim that arbitrary already-compromised software with the owner's full OS authority is contained. Sandboxed Plugins remain outside that trust domain even when hosted by a daemon running under the same OS account.

### 10.2 Core operations

| Operation ID | Transport operation | AuthN/AuthZ | Request | Response | Errors | Idempotency / side effects |
|---|---|---|---|---|---|---|
| `asset.ingest.v1` | `IngestAsset` command | Client identity; Project policy if scoped | source descriptor, mode, intended identity, `command_id` | Asset/Revision/Blob/Location IDs | validation, source changed, I/O, conflict | same command returns same result; copy/hash/promote before DB registration |
| `asset.inspect.v1` | `InspectAsset` query | authenticated Library-owner Client | Asset ID, optional exact Revision ID, page/cursor | revision-frozen header + bounded Member/Location projections | not found, conflict, corruption | no side effect; accepted proposal v0.2.5 §5/§6.2 |
| `asset.list.v1` | `ListAssets` query | authenticated Library-owner Client | page/cursor | allocator-checked bounded creation-event snapshot | validation, corruption, busy | no side effect; accepted proposal v0.2.5 §2.1/§6.1 |
| `asset.materialize.v1` | `MaterializeAsset` command | authenticated Library-owner Client + destination authority | exact Asset/Revision/Representation/Resource/Member selector, destination, command ID | exact-request replay-result view | validation, conflict, custody/configuration, I/O, recovery | command-idempotent no-clobber one-file effect; never exposes CAS root; accepted proposal v0.2.5 §9–§11 |
| `project.create.v1` | `CreateProject` command | Client create policy | name, initial spec | Project + spec revision | validation, conflict | command-idempotent |
| `work.revise.v1` | `ReviseWork` command | project write | WorkItem, new immutable spec, expected revision | WorkRevision | conflict, validation | never mutates old revision |
| `take.transition.v1` | `TransitionTake` command | project review/approval policy | Take, event, reason, expected revision | updated Take | invalid transition, conflict, denied | exactly one transition event |
| `recipe.register.v1` | `RegisterRecipeRevision` command | project/admin policy | validated recipe document | RecipeRevision | schema, DAG cycle, unsupported capability | immutable revision |
| `run.plan.v1` | `CreateExecutionPlan` command | execution policy | WorkRevision, RecipeRevision, inputs, constraints | immutable plan | unresolved capability, denied | no external effect |
| `run.start.v1` | `StartRun` command | execution + current authority | plan ID, command ID | Run | denied, revoked, unavailable | persists intent before jobs |
| `run.resume.v1` | `ResumeRun` command | execution policy | Run ID | Run | not recoverable, security blocked | uses durable state |
| `library.status.v1` | `GetLibraryStatus` query | authenticated Library-owner Client | empty | typed liveness/readiness/availability/security/custody snapshot | transport only | no side effect; sole product operation while NOT_READY |
| `library.verify.v1` | `VerifyLibrary` query | authenticated Library-owner Client | `NORMAL|DEEP`, bounded timeout | bounded typed integrity report | corruption, I/O, deadline, cancellation | normal validates metadata; explicit deep streams Blob hashes; no canonical mutation |
| `library.integrity-issues.list.v1` | `ListIntegrityIssues` query | authenticated Library-owner Client | verification ID, page/cursor | bounded immutable in-process report page | not found after restart/eviction, validation | no side effect |

TASK-008 freezes these six operation IDs, exact protocol 1.2 tags, request/result
shapes, API-010 dispositions, cursor formats and error contracts through accepted
proposal v0.2.5 §§5–14 and ADR-0011. Protocol 1.0/1.1 behavior remains compatible;
Admin, Project/tenant claims, raw backend/locator/path authority and generic CRUD are
not added.

### 10.2.1 Minimum complete operation registry

The table above provides detailed vertical-slice examples. The following registry is the minimum V1 surface and MUST receive the full `API-010` contract in proto/design review before its owning task starts. There is no generic CRUD escape hatch.

| Operation group | Required semantic operations | Authority | Owning task / gate |
|---|---|---|---|
| Library | `InitializeLibrary`, `GetLibraryStatus`, `VerifyLibrary`, `ListIntegrityIssues` | first-create bootstrap authority; status/read; later manual administration requires Admin | TASK-004/TASK-008; ADR-0004 + fixed SQLite decision |
| Asset ingest | `IngestAssetCopy` | client write + Project policy when scoped | TASK-006 persistence foundation / TASK-007 product operation |
| Asset read/materialize | `InspectAsset`, `ListAssets`, `MaterializeAsset` | client read; destination policy for materialize | TASK-008; exact pagination, destination authority, idempotency and cleanup contracts are pre-start gates |
| Asset revision/lifecycle | `CreateAssetRevision`, `RetireAsset`, `RestoreAsset` | client write + Project policy when scoped | TASK-006 persistence foundation / TASK-009 product operations |
| Project/Work/Take | `CreateProject`, `ReviseProjectSpec`, `CreateWorkItem`, `ReviseWork`, `CreateTake`, `TransitionTake`, `ListWork`, `ListTakes` | Project policy; approval action explicit | TASK-009 |
| Recipe/Run | `RegisterRecipeRevision`, `CreateExecutionPlan`, `StartRun`, `GetRun`, `ListRuns`, `CancelRun`, `ResumeRun`, `RetryFailedStep`, `ReconcileRun` | execution policy; current authority rechecked | TASK-015 |
| Plugin Admin | `InspectPluginPackage`, `InstallPluginPackage`, `ApproveGrant`, `ActivatePlugin`, `RevokePlugin`, `ListPluginSecurityState` | authenticated Admin only | TASK-010..TASK-013; Admin/platform gate |
| Credential Admin | `ConfigureCredentialRef`, `RotateCredential`, `RevokeCredential`, `TestCredential` | authenticated Admin; secret-store backend | TASK-016; `OQ-004` |
| Rights/Clearance | `RecordRightsAssertion`, `CorrectRightsAssertion`, `CreateUsageContext`, `EvaluateClearance`, `RecordClearanceDecision`, `GetClearance` | policy + explicit actor; no automatic legal truth | TASK-021; `OQ-009` |
| Audit | `QuerySecurityAudit`, `ExportSecurityAudit`, `SecurityDoctor` | Admin; bounded/redacted export | TASK-013/TASK-023 |
| Destructive storage | `PreviewRemoveLocation`, `RemoveLocation`, `PreviewGc`, `MarkGc`, `PurgeBlob` | authenticated Admin + expected revision + holds | TASK-022; `OQ-008` |

All list/query responses use an accepted maximum page size and stable opaque cursor. Cursor semantics MUST define sort key, snapshot behavior, expiry and response to concurrent deletion/update. Until that contract exists, the corresponding list operation remains blocked rather than returning an unbounded collection.

### 10.3 Local error transport mapping

Local Protobuf transport does not require HTTP status. If an HTTP gateway is added later, mapping MUST be:

| Error family | HTTP status |
|---|---|
| validation | 400 |
| authentication | 401 |
| authorization/policy denial | 403 |
| not found | 404 |
| conflict/invalid transition/idempotency mismatch | 409 |
| rate limited/backpressure | 429 |
| provider unavailable/timeout | 502/504 |
| internal/storage corruption | 500 |
| temporarily unavailable/recovery mode | 503 |

### 10.4 Admin API separation

Plugin install/update、grant approval、revocation、manual/destructive Library migration administration、Secret configuration and Storage binding MUST use an Admin authority domain. The ordinary Client endpoint MUST NOT expose these as generic commands. Deterministic checksummed forward migrations applied by Core during authenticated startup are internal lifecycle work, not an Admin RPC; they MUST still obey migration/recovery rules and fail before accepting mutations.

A different socket pathname is routing separation, not sufficient authorization. `OQ-010` MUST accept a target-platform mechanism that proves Admin authority or user presence and binds it to a short-lived Admin session/context. When that evidence is unavailable, Core returns `ADMIN_AUTH_UNAVAILABLE`, records no privileged intent, and keeps the operation disabled.

## 11. Provider and External Integration Contract

### 11.1 Provider-neutral port

```rust
#[async_trait]
pub trait ProviderPort: Send + Sync {
    async fn describe(&self) -> Result<ProviderDescriptor, ProviderError>;
    async fn authenticate(&self, ctx: &AuthContext) -> Result<AuthStatus, ProviderError>;
    async fn preflight(&self, req: &CapabilityRequest) -> Result<PreflightResult, ProviderError>;
    async fn prepare_inputs(&self, req: &CapabilityRequest, lease: &CapabilityLease)
        -> Result<PreparedInputs, ProviderError>;
    async fn submit(&self, req: &PreparedRequest)
        -> Result<SubmissionObservation, ProviderError>;
    async fn inspect(&self, op: &ExternalOperationRef)
        -> Result<OperationObservation, ProviderError>;
    async fn cancel(&self, op: &ExternalOperationRef)
        -> Result<CancelObservation, ProviderError>;
    async fn collect(&self, op: &ExternalOperationRef, sink: &ArtifactSink)
        -> Result<CollectedArtifacts, ProviderError>;
    async fn cleanup(&self, op: &ExternalOperationRef) -> Result<(), ProviderError>;
}
```

`watch()` MAY exist as an optimization. `cancel()` and `cleanup()` capability support MUST be declared by `describe()`; unsupported operations return typed `UNSUPPORTED_CAPABILITY`, not silent success.

### 11.2 Canonical vs provider-specific representation

| Concern | Canonical domain | Provider-specific boundary |
|---|---|---|
| Identity | Asset/Revision/Run UUIDv7 | opaque provider asset/task IDs |
| State | normalized state enum | raw provider state retained |
| Parameters | capability schema | namespaced adapter extension |
| Credentials | `CredentialRef` / broker use | auth header/CLI login mechanics |
| Inputs | AssetRevision/Representation | provider upload, URL, local path, reference asset |
| Outputs | collected Artifact descriptors | provider response/download URL |
| Errors | canonical taxonomy | raw code/message redacted and mapped |

### 11.3 Provider adapter requirements

Each adapter MUST declare:

```text
official_interface_source
interface_version
transport
capabilities
authentication_mode
credential_level_required
timeout_budget
retry/idempotency behavior
rate-limit signals
pagination behavior
webhook verification (if any)
raw-to-canonical state mapping
error mapping
provider_metadata namespace
test sandbox availability
```

No adapter may be implemented from memory. Before adapter implementation, Codex MUST re-open the current official Provider documentation/CLI help and record version evidence in the adapter README and contract tests.

### 11.4 Validation adapters

| Adapter class | V1 purpose | Status | Minimum acceptance |
|---|---|---|---|
| CLI Provider | prove recoverable machine interface through subprocess | `CONFIRMED CLASS`; concrete Provider `PROPOSED` | JSON/stable exit codes, async external ID, inspect/recovery |
| HTTP Provider | prove async cloud API and Network Broker | `CONFIRMED CLASS`; concrete Provider `PROPOSED` | idempotency/reconcile, bounded upload/download, error mapping |
| Local/Hybrid Runtime | prove placement neutrality | `CONFIRMED CLASS`; concrete runtime `PROPOSED` | local process or remote mode without domain change |
| FFmpeg tool | deterministic local transform baseline | `CONFIRMED V1` | declared binary digest, bounded process, deterministic cache-safe capability |

Current research identifies MiniMax-class CLI、Runway-class HTTP and ComfyUI-class local/hybrid as useful reference samples. Their inclusion is not a commitment to a specific commercial Provider until official interface, terms, auth, automation and recovery behavior pass `TASK-017` selection gate.

### 11.5 Timeout, retry and idempotency

- Connect, request, idle/read and total operation timeouts MUST be separate configuration values.
- Provider submit MUST use Provider idempotency support when available.
- If submit outcome is uncertain, state MUST become `SUBMISSION_UNKNOWN` and reconciliation MUST precede retry.
- `429`/rate limit and transient `5xx` MAY retry within bounded attempt/time budgets and Provider guidance.
- Invalid credential、validation、policy denial and unsupported capability MUST NOT retry automatically.
- No webhook listener or public TCP endpoint exists by default in V1. If a selected Provider requires callbacks, an adapter-specific ADR/contract MUST define signature algorithm/library, canonical signed bytes, timestamp/replay window, secret rotation overlap, body cap, dedup key/retention, ordering and unknown-event behavior before the endpoint is enabled. Failed verification changes no domain state and records a bounded SecurityAuditEvent. A valid webhook is still only an observation; `inspect()` remains recovery authority.

## 12. Security Specification

### 12.1 Threat model

Assume hostile or compromised Project、Plugin publisher/package/runtime dependency、Native Plugin、Provider CLI/API、Agent content、Skill、MCP/tool output、remote worker、filesystem input and network destination. Also assume configuration mistakes, credential/log leakage, path traversal, SSRF, DNS rebinding, resource exhaustion and local same-user attempts to access privileged IPC.

For REVIEWED_NATIVE, review reduces admission risk but does not remove these attack
inputs. §0.8 explicitly accepts residual host-memory/DoS exposure while retaining
the other boundaries. It is not the original fully enforced hostile-plugin claim.

### 12.2 Authorization model

```text
Manifest Request
∩ Package/Publisher Policy
∩ PluginTrustDecision
∩ InstalledGrant
∩ ProjectTrust
∩ User/Admin Policy
∩ Execution Context
∩ DataClassification
∩ CapabilityLease
∩ Sandbox Capability
∩ Current Revocation State
= Effective Authority
```

Every sensitive sink—delete、egress、Credential use、Plugin install/update、Admin command—MUST call deterministic Core policy. Model output MAY propose an action but MUST NOT authorize it.

### 12.3 Authentication and IPC

- Client socket/pipe MUST live in a per-user protected location and use an accepted OS ACL plus verified peer UID/SID/process evidence for the selected platform; “where available” is not a fallback. For first creation only, Core bootstrap validates an absent/empty target beneath a non-symlink, local-filesystem parent owned by the daemon effective UID, creates the owner-only Library root and records that UID as Library owner before opening Client IPC. Bootstrap is a one-shot daemon lifecycle path, not an ordinary Client/Admin RPC, and MUST fail if canonical metadata already exists. The Library owner mapping is never taken from a request body.
- Admin endpoint MUST be separately protected from ordinary Client operations and require the accepted `OQ-010` Admin mechanism. Endpoint possession or ordinary-owner peer identity alone is not Admin proof.
- Plugin Control/Broker channels SHOULD be inherited pipe/socketpair/OS handle created by daemon spawn.
- Plugin identity MUST be channel/process-bound; Plugin self-reported `plugin_id` MUST NOT be trusted.
- Public loopback and caller-supplied identity are never authentication. Verified owner UID/SID MAY authenticate the ordinary local Client only because that is V1's explicit single-owner trust boundary; it MUST NOT authenticate Admin and MUST NOT be represented as protection from arbitrary owner-account compromise.

V1 has no bearer access token, refresh token, browser session or logout flow because TCP/remote clients are disabled. Disconnect ends the transport session. Any future remote transport or multi-user session model is a breaking security architecture change and MUST define token format, expiry, refresh, revocation, replay resistance and tenant propagation before enablement.

### 12.4 Plugin sandbox baseline

This section is the strict SANDBOX_ONLY baseline. The separately qualified
reviewed profile follows §0.8 / ADR-0021; no implicit downgrade or evidence reuse.

`SANDBOX_ONLY` filesystem view:

```text
/plugin   read-only verified package
/inputs   read-only run-scoped materializations
/outputs  read-write run-scoped staging with quota
/tmp      read-write bounded temporary area
```

It MUST NOT see Library DB/CAS root、other Run staging、HOME、SSH/AWS credentials、browser profiles、config、secret store or Client/Admin endpoint.

Required enforcement dimensions: filesystem、network、process tree、IPC and resources. `PARTIAL`、`UNKNOWN`、`UNAVAILABLE` or `SELF_REPORTED` MUST result in `SANDBOX_UNAVAILABLE` and denial for third-party Native Plugin.

Sandbox availability MUST be evaluated as a vector of independently verified properties, not as a backend name or one boolean. A platform primitive MAY cover only part of the vector. In particular:

- Linux Landlock filesystem rules do not by themselves provide complete process、IPC、resource or destination-aware egress isolation.
- Landlock network access controls are port-oriented; they MUST NOT be represented as proof of domain/IP allowlisting.
- cgroup v2 resource/process accounting does not by itself confine filesystem、IPC or network access.
- Windows Job Objects supervise and limit a process tree but are not a filesystem/network security boundary; AppContainer or another accepted security boundary is separately required.
- macOS App Sandbox capability MUST be proven for the exact launch、code-signing、entitlement and child-process model; presence of `sandbox-exec` or an App Sandbox entitlement string alone is not acceptance evidence.

`SandboxEvidence` MUST record the exact OS/kernel/build、backend and policy versions, enforcement dimensions, test-suite version and result. Configuration intent or Plugin self-report is never evidence.

### 12.5 Network and SSRF

`SANDBOX_ONLY` direct network default is `DENY ALL`. Preferred path:

```text
Plugin → semantic request → Network Broker → DNS/TLS/redirect/policy → approved Provider
```

For third-party Native Plugin, domain-scoped direct sockets are NOT a V1 safe default. If the selected OS primitive cannot prevent alternate raw-socket routes independently of DNS names, the Plugin MUST have no direct network access and the Broker MUST originate the connection. A hostname/port policy in application code is not a sandbox boundary.

The Broker MUST:

- canonicalize and validate scheme, host, port and destination;
- resolve DNS and reject loopback, RFC1918/private, link-local, multicast and cloud metadata ranges;
- re-evaluate each redirect and changed DNS resolution;
- use TLS validation and destination/audience-bound Credential;
- bind upload bytes to authorized AssetRevision(s), Run, purpose and Plugin digest;
- cap request/response sizes and timeouts;
- log safe destination metadata without raw credentials or signed URLs.

The upload binding MUST reference immutable content (open Broker-owned handle and verified digest/length), not a mutable pathname supplied by the Plugin. Redirect handling MUST strip or recompute authorization and other sensitive headers according to destination policy; credentials MUST never follow a redirect merely because the HTTP client would do so automatically.

Broker request schemas MUST be operation-specific and bounded. A generic arbitrary URL/body proxy would recreate unrestricted egress through the Broker and is forbidden.

### 12.6 Credential lifecycle

| Level | Meaning | V1 policy |
|---|---|---|
| A | Broker applies Credential; Plugin never sees secret | Preferred |
| B | Short-lived, scoped, audience-bound token | Allowed when Provider supports it |
| C | Raw static credential enters process | Only explicit `TRUSTED_NATIVE`/first-party reviewed high-risk path; never default third-party |

Credential references use `credential://<provider>/<account>/<name>` in configuration/domain input. Raw material MUST live in OS secret store or approved encrypted store; exact backend is `OPEN DECISION OQ-004`.

MengXia MUST NOT invent an application cryptographic protocol for Credential storage. The accepted backend ADR MUST state protection goal, OS/account binding, encryption/integrity provider, key ownership, unlock/user-presence behavior, rotation/revocation, backup/export behavior and failure semantics. Until then Credential administration and real Provider activation are disabled. Local IPC confidentiality relies on protected OS-local IPC and has no claim of protecting against a compromised owner account; any future TCP transport requires standard TLS and a separate accepted authentication design.

Credential rotation MUST invalidate relevant cached auth, increment grant/revocation epoch where needed and never rewrite historical Run provenance with secret values.

### 12.7 Input validation and injection

- All external JSON/Protobuf MUST enforce size, depth, field and enum constraints.
- SQL MUST use parameters only; no arbitrary SQL API.
- Process execution MUST use argv arrays without shell interpolation.
- Paths MUST be Broker-resolved, normalized beneath allowed roots and resistant to symlink races.
- Provider/Plugin output MUST pass parse → validate → source classification → redact → canonicalize before Agent context.
- HTML/UI output encoding is future scope; any later gateway MUST encode by context.

### 12.8 Audit

SecurityAuditEvent MUST include event ID、schema version、occurred/recorded time、actor、delegation chain、project/run、plugin execution identity、action、decision、reason code、policy/grant revision、correlation ID and safe metadata. It MUST NOT include raw secrets or unrestricted provider payloads.

### 12.9 Scope, privacy and abuse controls

- Project is not a tenant. A Project-scoped operation with absent/mismatched context is denied, while Library-owned Asset identity remains global. V1 MUST NOT be deployed as a multi-tenant daemon.
- Collect only fields required by a named Feature/Requirement. Prompt, Provider raw payload and operational diagnostics default to non-persistence; any retained form is bounded, classified, redacted and governed by `OQ-008`.
- Export and destructive operations are Admin-only, bounded and audited. Purge is disabled until retention/hold semantics are accepted.
- Protocol frames, list pages, queues, staging/output/tmp, logs, processes, CPU, memory, handles and cost-bearing submissions require finite accepted caps. Configuration absence, zero, overflow or unsupported enforcement disables the capability or fails startup.
- Package `publisher` is untrusted metadata until an accepted signature/trust-root ADR. A local grant binds exact digest and cannot transfer through a matching string.

## 13. Performance & Reliability

### 13.1 Concurrency model

```text
Async Control (Tokio)
├── bounded DB write queue → single DB Writer Actor
├── small bounded DB read pool
├── bounded Storage I/O pool
├── bounded CPU/Hash pool
└── Process Supervisor / cancellation tree
```

Blocking filesystem/hash work MUST NOT execute on Tokio core workers. Queue capacities are configuration, validated >0, and benchmark-derived.

### 13.2 Transaction boundaries

- One canonical mutation + DomainEvent(s) = one SQLite transaction.
- External network/process/file side effect MUST NOT be inside SQLite transaction.
- Submission intent commits before Provider call; observation commits after call.
- Durable Blob promotion occurs before Asset registration transaction.
- Orphan staging/blob is recoverable garbage; canonical Asset pointing to missing bytes is unacceptable.

### 13.3 Backoff and circuit breaking

`PROPOSED` safe default:

```text
backoff = min(base * 2^attempt, max) + full_jitter
attempt budget = provider/action-specific
total retry budget = bounded by operation deadline
circuit key = provider + account + capability + endpoint
```

Exact base/max/threshold values are `TBD`. Circuit breaker MUST distinguish invalid credential and policy denial from transient Provider outage; credential errors open a configuration/security condition, not a transient retry loop.

### 13.4 Cache

Capability declares determinism and cache policy:

```text
deterministic | stochastic
cache: safe | opt_in | prohibited
```

FFmpeg resize/transcode MAY be `safe` when binary digest and all effective parameters are included. Stochastic AI generation MUST default `opt_in` and MUST NOT reuse solely by request hash.

### 13.5 Recovery sequence

```text
Acquire Library ownership
→ Open SQLite
→ Verify schema/checksums
→ SQLite recovery
→ Fast integrity check
→ Claim/recover local Jobs and enqueue bounded reconciliation
→ Recover/clean staging
→ Verify Plugin package/revocation
→ Expose read-only/degraded status
→ Start allowed Plugins in PluginContainer
→ Accept locally safe mutations; keep only affected capabilities/Runs blocked
```

Startup MUST NOT deep-hash the entire Library. `mengxia library verify --deep` is explicit.

Provider reconciliation is deadline-bounded and may continue after readiness in degraded mode. Provider outage MUST NOT prevent unrelated Library read, ingest or metadata mutation after local integrity and writer recovery succeed. Affected Runs retain their durable state and expose a typed degraded reason; Core never marks them failed solely because startup reconciliation timed out.

For TASK-008, binding the authenticated endpoint is not readiness. The endpoint is
status-only and reports `NOT_READY` until Library authority/schema checks, writer
operation and the bounded durable classification of every prior-runtime local claim
at the captured boundary complete. A valid durably classified recovery row may
restrict only its exact command/capability while unrelated safe operations become
ready. The exact two-stage startup, finite classifier and failure rules are accepted
proposal v0.2.5 §4.1 and ADR-0011.

### 13.6 Cancellation and graceful degradation

- Cancellation MUST propagate to StepRun/Job/process tree while preserving observations.
- Unix process group and Windows Job Object MAY manage lifecycle but do not replace sandboxing.
- Termination sequence: graceful request → timeout → terminate group/job → hard kill.
- Missing Provider Plugin MUST NOT prevent Project open/read/audit.
- Provider outage MAY block dependent Runs but MUST NOT corrupt or hide canonical Asset state.

## 14. Error Model

### 14.1 Taxonomy

| Code/family | Source | Retryable | API exposure | Log level | Metric |
|---|---|---:|---|---|---|
| `VALIDATION_ERROR` | input/schema/domain value | no | safe field errors | INFO | `validation_failures_total` |
| `AUTHENTICATION_ERROR` | client/provider auth | no until config changes | safe | WARN | `auth_failures_total` |
| `AUTHORIZATION_DENIED` | deterministic policy | no | reason code only | INFO/WARN | `policy_denials_total` |
| `NOT_FOUND` | query | no | safe object type/id | INFO | optional |
| `CONFLICT` | expected revision/idempotency mismatch | caller may reread/retry | safe | INFO | `conflicts_total` |
| `INVALID_TRANSITION` | domain state machine | no | allowed events | INFO | `invalid_transitions_total` |
| `SOURCE_MODIFIED_DURING_INGEST` | source race | yes after source stabilizes | safe | WARN | `ingest_source_races_total` |
| `STORAGE_IO_ERROR` | filesystem/backend, including failed/uncertain local-CAS cleanup or shutdown | conditional only when the typed retry class permits; cleanup/shutdown forbid retry in the same runtime | generic safe message | ERROR | `storage_errors_total` |
| `STORAGE_CORRUPTION` | digest/integrity | no automatic retry | safe issue ID | ERROR/ALERT | `integrity_failures_total` |
| `STORAGE_BUSY` | local SQLite `BUSY` primary/extended result | conditional; bounded caller retry with fresh admission only | generic retry guidance; no SQL/path/lock holder | WARN | `storage_busy_total` |
| `STORAGE_CONFIGURATION_ERROR` | invalid resolved store DTO or unsupported/unsafe SQLite/filesystem/path/ACL/ownership/runtime-namespace state; TASK-005 orphan reconciliation, case alias or exhausted staging namespace | no until configuration or operator/reconciliation state changes | generic corrective action; no raw setting/path/UID/ACL principal | ERROR | `storage_configuration_errors_total` |
| `IPC_TRANSPORT_ERROR` | local IPC connect/write/flush/read/close transport | caller may start one new request only within its own bounded budget after revalidation; server never auto-retries | static safe transport guidance; no endpoint/errno/peer detail | INFO/WARN | `ipc_transport_errors_total` |
| `PROTOCOL_VERSION_UNSUPPORTED` | authenticated local IPC version negotiation with no common version | no until compatible software/configuration exists | static compatibility guidance; no peer-supplied version echo | INFO | `protocol_version_unsupported_total` |
| `DEADLINE_EXCEEDED` | local IPC absolute deadline | caller may start one new request only within its own bounded budget; server never auto-retries | static safe timeout guidance | INFO/WARN | `deadline_exceeded_total` |
| `OPERATION_CANCELLED` | cooperative caller cancellation completed before the physical effect | no retry of the terminal command; a fresh attempt requires a new command ID | static cancellation message | INFO | `operation_cancelled_total` |
| `PROVIDER_VALIDATION` | Provider request | no | mapped safe fields | INFO | `provider_errors_total{class}` |
| `INVALID_CREDENTIAL` | Provider auth | no | configuration action | WARN | same |
| `PROVIDER_RATE_LIMITED` | Provider | yes, bounded | retry-after if safe | WARN | same |
| `PROVIDER_TIMEOUT` | network/provider | conditional | generic | WARN | same |
| `PROVIDER_UNAVAILABLE` | provider/network | yes, bounded | generic | WARN | same |
| `SUBMISSION_UNKNOWN` | uncertain submit | no blind retry | reconciliation required | ERROR | `unknown_submissions_total` |
| `PLUGIN_PROTOCOL_VIOLATION` | malformed frame/stdout | no | generic | ERROR | `plugin_violations_total` |
| `SANDBOX_UNAVAILABLE` | enforcement missing | no fallback | platform limitation | WARN/ERROR | `sandbox_denials_total` |
| `PLUGIN_REVOKED` | package/dependency revocation | no | safe identity | WARN/ALERT | `revocation_blocks_total` |
| `BACKPRESSURE` | bounded queue or transient atomic admission capacity full | yes with bounded caller delay and a fresh admission | retry-after | INFO/WARN | `queue_rejections_total` |
| `INTERNAL_ERROR` | unexpected bug | conditional | correlation ID only | ERROR | `internal_errors_total` |
| `COMMAND_IN_PROGRESS` | durable command claim | caller may retry with bounded delay | safe retry guidance only | INFO | `command_in_progress_total` |
| `ADMIN_AUTH_UNAVAILABLE` | platform/Admin authority | no until accepted evidence becomes available | generic safe platform limitation | WARN | `admin_auth_unavailable_total` |
| `UNSUPPORTED_CAPABILITY` | declared Provider/Plugin capability contract | no until adapter/configuration changes | safe capability identifier after authorization | INFO | `unsupported_capability_total` |
| `ID_GENERATION_UNAVAILABLE` | OS clock or entropy | conditional after platform condition changes | generic safe message | ERROR | `id_generation_failures_total` |
| `REVISION_EXHAUSTED` | optimistic revision counter | no | generic safe message and authorized object type | ERROR/ALERT | `revision_exhaustion_total` |

Internal diagnostics MAY include raw Provider codes only in redacted restricted logs. User-safe message MUST NOT expose Credential, local secret paths, signed URLs or arbitrary Provider payload.

TASK-002 fixes the public error baseline:

```rust
#[non_exhaustive]
pub enum ValueError {
    InvalidId,
    InvalidDigest,
    InvalidTimestamp,
    InvalidRevision,
    UnknownErrorCode,
}

#[non_exhaustive]
pub enum IdGenerationError {
    ClockBeforeUnixEpoch,
    TimestampOutOfRange,
    EntropyUnavailable,
}

pub struct RevisionOverflow;

#[non_exhaustive]
pub enum DomainError {
    InvalidValue(ValueError),
    IdGeneration(IdGenerationError),
    RevisionOverflow(RevisionOverflow),
}
```

`ErrorCode` is a `#[non_exhaustive]` Rust enum with one variant per exact §14.1 stable string. It implements `as_str`, `Display` and strict `FromStr<Err = ValueError>` but no context-free retryability boolean. `ValueError`, `IdGenerationError` and `RevisionOverflow` implement safe static `Display` and `std::error::Error`; `DomainError` delegates safe display/source and maps its variants to `VALIDATION_ERROR`, `ID_GENERATION_UNAVAILABLE` and `REVISION_EXHAUSTED`. The exact safe strings are respectively `invalid typed UUIDv7`, `invalid SHA-256 digest`, `invalid timestamp`, `invalid revision number`, `unknown error code`, `system clock is before the Unix epoch`, `system clock is outside the UUIDv7 range`, `operating-system entropy is unavailable`, and `revision number is exhausted`. No error stores arbitrary input, path, secret, Provider payload or external error text.

### 14.2 Error invariants

- No error path may overwrite a prior Attempt.
- A retry creates a new Attempt and links causation.
- Provider errors MUST retain normalized class and redacted raw code.
- `UNKNOWN` is not an error alias and MUST remain queryable as state.
- Panic MUST be contained at process/request boundary where possible and converted to `INTERNAL_ERROR`; corrupted invariants SHOULD stop mutation acceptance.

## 15. Observability

### 15.1 Structured fields

Every operational log/trace SHOULD include applicable:

```text
timestamp, level, service, version,
request_id, command_id, correlation_id, causation_id,
project_id, run_id, step_run_id, job_id,
provider_id, external_operation_id,
plugin_id, plugin_version, package_digest,
event_type, error_code, retryable, duration_ms
```

MUST NOT log:

```text
password, API secret, access token, refresh token, private key,
raw credential payload, authorization header, session cookie,
signed download/upload URL query, unredacted Plugin environment,
full sensitive prompt/input/output by default
```

### 15.2 Metrics

- command count/duration/error by operation;
- DB transaction latency, queue depth, busy count, WAL size;
- storage bytes/throughput/hash duration/staging orphan count;
- Run/Job counts by state and age;
- Provider submit/inspect/collect latency and error class;
- retry count, circuit state, rate-limit events;
- Plugin process count, exits, protocol violations, resource limit breaches;
- policy denials, lease expiry/revocation, sandbox activation result;
- Library integrity failures.

Metric labels MUST NOT contain unbounded IDs such as run ID, external operation ID or raw error message.

ADR-0011 and accepted TASK-008 proposal v0.2.5 §§12–13 establish the first
production-consumed Core baseline: a closed `CoreLogEvent`, bounded non-blocking
encoder/sink, the existing §14.1 per-error metric names, closed operation/outcome/
DB/storage/health label registries, fixed duration buckets and checked counter/gauge
updates. Raw paths, locators, content values, credentials, arbitrary strings and
unbounded identifiers are forbidden from log/metric schemas. TASK-013 may extend the
closed schema for Plugin/Broker/audit fields but does not replace this baseline.

### 15.3 Traces and correlation

Trace must cross Client → Core command → DB intent → Plugin/Broker → Provider → collect/register. Provider request IDs MAY be recorded as safe attributes. `request_id` is transport-scoped; `command_id` is semantic idempotency; `correlation_id` ties the workflow.

### 15.4 Health

| Probe | Semantics |
|---|---|
| liveness | process event loop and supervisor respond; no external dependency required |
| readiness | Library lock held, schema valid, writer operational, mutation recovery complete |
| degraded | read/audit available but mutation/provider/plugin capability limited |
| security doctor | sandbox dimensions, IPC protection, network broker, credential policy, revocation freshness |

TASK-008 owns liveness, readiness, availability, local-security and custody
observation as independent typed fields under accepted proposal v0.2.5 §12.3.
`FULL` never claims every Blob was hashed; explicit verification observations are
in-memory and reset to `UNASSESSED` on restart. SecurityDoctor remains a later Admin
operation and is not inferred from the local startup baseline.

Alert thresholds are `TBD` pending benchmarks and deployment model.

## 16. Configuration Model

Configuration precedence: CLI flag (non-secret) > environment (deployment override) > Library config file > compiled safe default. Secrets MUST NOT be accepted in ordinary project config.

| Variable / key | Required | Secret | Default | Description |
|---|---:|---:|---|---|
| `MENGXIA_LIBRARY_ROOT` | yes at daemon init | no | none | local Library metadata root; reject unreliable/network FS for active SQLite |
| `MENGXIA_BLOB_ROOT` | no | no | `<library>/storage` | local Blob/CAS root |
| `MENGXIA_CLIENT_ENDPOINT` | no | no | platform protected per-user path | Client IPC |
| `MENGXIA_ADMIN_ENDPOINT` | no | no | separate protected path | reserved Admin IPC path; no listener while `OQ-010` is open |
| `MENGXIA_LOG_LEVEL` | no | no | `info` | exact lowercase `error|warn|info|debug|trace`; ALERT is never filtered |
| `MENGXIA_MAX_VERIFY_OPERATION_TIMEOUT_MS` | no | no | `86400000` | tightening-only 100–86400000 ms ceiling for explicit verification |
| `MENGXIA_MAX_MATERIALIZE_OPERATION_TIMEOUT_MS` | no | no | `86400000` | tightening-only 100–86400000 ms ceiling for materialization |
| `MENGXIA_MAX_METADATA_OPERATION_TIMEOUT_MS` | no | no | `5000` | tightening-only 100–5000 ms ceiling for TASK-009 metadata mutations and bounded list queries |
| `MENGXIA_MAX_FRAME_BYTES` | no | no | `4194304` | hard Protobuf frame cap; accepted range 64 KiB–16 MiB |
| `MENGXIA_MAX_DECODE_DEPTH` | no | no | `64` | decode/validation nesting; tightening-only range 1–64 |
| `MENGXIA_DB_WRITE_QUEUE` | no | no | `256` | bounded capacity; accepted range 16–4096 |
| `MENGXIA_DB_READ_CONNECTIONS` | no | no | `4` | bounded read pool; accepted range 1–16 |
| `MENGXIA_DB_BUSY_TIMEOUT_MS` | no | no | `5000` | bounded busy wait; tightening-only range 1–5000 ms |
| `MENGXIA_STORAGE_IO_CONCURRENCY` | no | no | `2` | bounded blocking I/O workers; accepted range 1–8 |
| `MENGXIA_HASH_CONCURRENCY` | no | no | `2` | bounded CPU workers; accepted range 1–8 |
| `MENGXIA_MAX_CONCURRENT_INGESTS` | no | no | `2` | bounded concurrent ingests; accepted range 1–8 |
| `MENGXIA_STREAM_BUFFER_BYTES` | no | no | `8388608` | ingest buffer; accepted range 1–32 MiB |
| `MENGXIA_MAX_INGEST_BYTES` | no | no | `1099511627776` | single-ingest ceiling; tightening-only, 1 byte–1 TiB |
| `MENGXIA_MAX_STAGING_BYTES` | no | no | `2199023255552` | aggregate logical staging ceiling; tightening-only, 1 byte–2 TiB and still bounded by verified free space |
| `MENGXIA_MIN_FREE_BYTES` | no | no | `10737418240` | free-space reserve floor; may only be increased |
| `MENGXIA_MIN_FREE_PERCENT` | no | no | `5` | volume free-space reserve floor percentage; accepted range 5–100; effective reserve is the greater byte/percentage floor |
| `MENGXIA_PLUGIN_FRAME_BYTES` | no | no | `262144` | TASK-011 private-control payload ceiling; tightening-only 65536–262144 bytes |
| `MENGXIA_PLUGIN_DECODE_DEPTH` | no | no | `16` | TASK-011 closed-wire depth; tightening-only range 2–16 |
| `MENGXIA_PLUGIN_INBOUND_QUEUE` | no | no | `16` | TASK-011 complete inbound-frame capacity; tightening-only range 1–16 |
| `MENGXIA_PLUGIN_OUTBOUND_QUEUE` | no | no | `16` | TASK-011 complete outbound-frame capacity; tightening-only range 1–16 |
| `MENGXIA_PLUGIN_MAX_SESSIONS` | no | no | `4` | TASK-011 private-session permits including unopened permits; tightening-only range 1–4 |
| `MENGXIA_PLUGIN_LOG_BYTES` | no | no | `1048576` | inclusive lifetime stderr-byte quota per private session; tightening-only 65536–1048576; bytes are discarded after bounded drain |
| `MENGXIA_PLUGIN_HANDSHAKE_TIMEOUT_MS` | no | no | `5000` | end-to-end private handshake ceiling; tightening-only 100–5000 ms |
| `MENGXIA_PLUGIN_REQUEST_TIMEOUT_MS` | no | no | `30000` | end-to-end private request ceiling; tightening-only 100–30000 ms |
| `MENGXIA_PLUGIN_SHUTDOWN_TIMEOUT_MS` | no | no | `2000` | cooperative protocol shutdown ceiling; tightening-only 100–2000 ms; not process reap |
| `MENGXIA_PLUGIN_SANDBOX_BACKEND` | no | no | `auto-fail-closed` | select verified backend; no unsandboxed fallback |
| `MENGXIA_CREDENTIAL_STORE` | yes before real Provider | no | `TBD` | approved secret-store backend selector |

All config MUST be parsed once into typed immutable runtime configuration, validated before accepting mutations. Tightening-only values cannot widen the ADR-0005 safety boundary; impossible combinations disable the dependent operation with a typed configuration/resource error. Magic constants in handlers/adapters are forbidden.

For TASK-005, source paths may contain at most 1023 bytes excluding NUL. A Blob-root
path may contain at most 937 bytes because its longest fixed relative locator is 85
bytes plus one separator; the default `<library>/storage` therefore requires a
Library root of at most 929 bytes for the storage capability. A longer Library path
that remains valid for completed TASK-004 does not invalidate SQLite ownership; it
only makes TASK-005 startup fail before Blob-root mutation. TASK-005 validation owns
an opaque root request, and storage startup must reject a different config/authority
pair before spawning workers.

`TBD` in this table is a gate, not permission to implement an unbounded or guessed value. Foundation frame/DB/stream/I/O/hash values are accepted in `ADR-0005`; TASK-011's private frame/depth/queue/session/stderr/deadline caps plus its fixed 8192-byte discard-only stderr scratch cap and one-live-test-child rule are accepted in `ADR-0017`. TASK-012 production process-tree/CPU/memory/handle/sandbox caps and Provider cost/rate caps remain blocking before their consumers. These finite safety caps remain separate from later performance SLOs under `OQ-006`.

## 17. Coding Constraints

- Rust stable version MUST be pinned in `rust-toolchain.toml` and MSRV documented.
- Ordinary Core crates MUST use `#![forbid(unsafe_code)]`; unavoidable unsafe is isolated in platform/FFI crates with safety comments and dedicated tests.
- `cargo fmt`, `cargo clippy --all-targets --all-features -D warnings`, unit/integration tests and architecture dependency tests MUST pass.
- New dependencies require: necessity, maintenance/security review, license compatibility, feature minimization and lockfile update.
- CI MUST verify locked dependency versions, licenses and known-vulnerability policy. Network/advisory unavailability MUST produce an explicit unverifiable result, never a false “clean” result; release requires fresh successful evidence or an accepted time-bounded exception ADR.
- Code-bearing pull requests MUST pass the ADR-0013 developer, exact attested formal,
  real-second-UID and dependency-review conditions before the stable aggregate merge
  gate succeeds. The exact merged commit retains post-merge formal evidence.
- Developer tool compatibility MUST be decided by trusted ownership, non-writability,
  canonical containment, compiler identity and ABI properties. Exact formal identity
  MUST come from one reviewed immutable versioned provenance manifest; candidate
  tooling can never claim attestation.
- Public-repository pull-request workflows MUST NOT use `pull_request_target`, expose
  secrets to untrusted changes or grant write permissions to build/test jobs.
- Domain errors MUST be typed; `anyhow`-style opaque errors MAY appear only at composition/diagnostic boundaries, not public domain contracts.
- Dependency injection MUST use explicit constructors and traits/ports; global mutable service locators are forbidden.
- Async cancellation MUST be explicit; detached untracked production tasks are forbidden.
- SQL migrations are forward-only. Breaking schema or public protocol change MUST be marked `BREAKING CHANGE`, versioned and migration-backed.
- Public proto fields MUST NOT be renumbered/reused. Removed fields MUST be reserved.
- JSON Schema incompatible changes require new contract version.
- Provider SDK types MUST remain inside adapter/plugin crates.
- Tests MUST NOT be deleted or weakened merely to pass a build.

## 18. Implementation Plan

Each task is scoped for one focused Codex session. Exact PR numbering may differ; dependency order MUST remain.

### `TASK-001` Repository bootstrap

```text
Goal: create Cargo Workspace, canonical package/binary names, pinned toolchain and CI checks.
Files likely affected: Cargo.toml, rust-toolchain.toml, deny.toml, AGENTS.md, crate skeletons.
Dependencies: Phase 0 intake complete; OQ-003 accepted; dependency/advisory policy recorded.
Implementation: create empty crates/bins; forbid unsafe in pure crates; add fmt/clippy/test/metadata checks.
Acceptance IDs: AC-050, AC-051, AC-052, AC-053, AC-054.
Test IDs: TEST-BOOT-001, TEST-BOOT-002, TEST-ARCH-001, TEST-NAME-001, TEST-SUPPLY-001, TEST-DOC-001.
Acceptance criteria: pinned workspace builds/checks/tests; dependency-direction enforcement exists and rejects a forbidden fixture/edge; canonical naming and repository hygiene pass; supply-chain policy is fail-closed; document traceability is reproducible.
Tests: execute every listed TEST ID and record command/result evidence.
Do not change: canonical terminology or module boundaries.
```

### `TASK-002` Core types, IDs and error baseline

```text
Goal: implement UUIDv7 typed IDs, SHA-256 digest, timestamps, RevisionNo and error taxonomy.
Files likely affected: workspace dependency declarations/lockfile, crates/mengxia-types, crates/mengxia-domain, TASK-002 verification fixtures/scripts and synchronized lifecycle documents.
Dependencies: TASK-001 complete; BASE-011, BASE-013, BASE-014, ADR-0003 and ADR-0005; accepted TASK-002 start-gate proposal.
Implementation: exact §8.1.1 value/error contracts; strict bounded parse/serialize; fallible stateless UUIDv7 generation; prohibit nil/non-v7 IDs; lowercase digest hex; no raw rejected input in errors.
Dependency pins/features: uuid =1.24.1 with std only; getrandom =0.4.3 with std only; time =0.3.55 with std/formatting/parsing; dev-only proptest =1.11.0 with std only; all default features disabled.
Acceptance IDs: AC-055, AC-056, AC-057, AC-058, AC-059.
Test IDs: TEST-TYPE-001, TEST-PARSE-001, TEST-TIME-001, TEST-ERROR-001, TEST-ARCH-002, TEST-SUPPLY-002, TEST-DOC-002.
Acceptance criteria: exact byte/text/property round trips; malformed/noncanonical/non-ASCII/boundary input rejection; typed generation/overflow errors; marker compile-fail; safe error canary; no Provider/Plugin/transport/proto/Serde/DB/storage behavior or dependency.
Tests: unit + property + compile-fail + architecture + supply-chain + document lifecycle checks; retain the complete TASK-001 baseline.
Do not change: later operation contracts, DTO/Row mapping, hashing, clock port, persistence, migration, authentication/authorization or any TASK-003+ behavior.
```

### `TASK-003` Framing and local IPC handshake

```text
Goal: protected daemon/CLI handshake using framed proto3 and server-derived PrincipalContext.
Normative supplement: docs/proposals/TASK-003-GATE-PROPOSAL.md, status ACCEPTED / INCORPORATED BY CANONICAL SPECIFICATION v1.1.17.
Files: the supplement §4 exact authorized scope only.
Dependencies: TASK-002; TASK-004; BASE-007, BASE-008, BASE-012, BASE-013, BASE-014, BASE-016, BASE-017; DEC-007, DEC-012, DEC-016, DEC-017, DEC-019, DEC-021, DEC-022; ADR-0001, ADR-0004, ADR-0005.
Implementation: supplement §§5–10 exactly; fixed framed proto3 handshake, descriptor-derived decode-depth preflight, bounded joined lifecycle, opaque opened-Library handoff, protected marked runtime namespace, two-command CLI, descriptor-first offline generation and exact local IPC error taxonomy. Framing/proto/IPC crates MUST NOT depend on SQLite or persist/infer owner authority.
Acceptance IDs: AC-060, AC-061, AC-062, AC-063, AC-064.
Test IDs: TEST-PROTO-001, TEST-FRAME-001, TEST-HANDSHAKE-001, TEST-IPC-MACOS-001, TEST-ENDPOINT-003, TEST-CONFIG-003, TEST-AUTH-001, TEST-CLI-001, TEST-ARCH-003, TEST-SUPPLY-003, TEST-DOC-003.
Do not change: Admin remains disabled; no product Commands/Queries, CommandRecord, audit/event write, migration 0001+, CAS, Provider, Plugin, Credential, Project/tenant claim, TCP/HTTP, raw SQLite/path/lock exposure, unbounded work or later-task implementation.
```

### `TASK-004` SQLite bootstrap and migration engine

```text
Goal: exact bundled SQLite bootstrap/migration engine plus durable Library owner/lock authority.
Normative supplement: docs/proposals/TASK-004-GATE-PROPOSAL.md, status ACCEPTED / INCORPORATED BY CANONICAL SPECIFICATION v1.1.13.
Files: the supplement §8 exact authorized scope only.
Dependencies: TASK-002; BASE-011, BASE-013, BASE-014, BASE-015, BASE-017; DEC-017, DEC-020, DEC-021, DEC-022; ADR-0001, ADR-0003, ADR-0004, ADR-0005, ADR-0006.
Implementation: the supplement §§4–8 exactly, including source-pinned SQLite, immutable bootstrap schema, stock-SQLite-compatible whole-prefix authority, durable intent/recovery, one Library lock, bounded connection lifecycle, safe platform FFI isolation and developer-versus-attested build evidence.
Acceptance IDs: AC-065, AC-066, AC-067, AC-068, AC-069, AC-070, AC-071, AC-072, AC-073.
Test IDs: TEST-SQLITE-004, TEST-CONFIG-004, TEST-BOOTSTRAP-004, TEST-PATH-004, TEST-MIGRATION-004, TEST-LOCK-004, TEST-QUEUE-004, TEST-ERROR-004, TEST-RECOVERY-004, TEST-WAL-004, TEST-CORRUPTION-004, TEST-ARCH-004, TEST-SUPPLY-004, TEST-DOC-004.
Do not change: TASK-003 transport/daemon/CLI/Admin; migration 0001+; domain repositories; Blob/CAS, Provider, Plugin, Credential, Project, Rights, GC/Purge; raw SQL API; custom VFS; system SQLite; unbounded work; public interface or architecture expansion.
```

### `TASK-005` Local BlobStorage and CAS

```text
Goal: stable-handle streaming ingest primitives, SHA-256 and durable promote.
Status: DONE under the exact accepted start/completion records and reviewed formal CI run `33073580258`; TASK-006+ remain unauthorized.
Normative supplement: docs/proposals/TASK-005-GATE-PROPOSAL.md, status ACCEPTED / INCORPORATED BY CANONICAL SPECIFICATION v1.1.18.
Files: the supplement §3.1 exact list and symbol restrictions.
Dependencies: TASK-002, TASK-004; BASE-009, BASE-011, BASE-013, BASE-014, BASE-015, BASE-016, BASE-017, BASE-018; ADR-0002, ADR-0003, ADR-0004, ADR-0005, ADR-0006, ADR-0007.
Requirements: FUNC-002 storage precondition only; DATA-002, DATA-003, DATA-004, DATA-013; PERF-001; REL-001, REL-004, REL-006; SEC-017, SEC-020, SEC-021; CFG-001, CFG-003.
Implementation: the supplement §§4–11 exactly: opaque source/root capabilities, config-authority binding, bounded stable-handle stream and control checkpoints, atomic logical/physical reservation, exact-case APFS namespace, no-clobber durable promote, stable backend/locator identity, joined lifecycle and fixed crash/fault prefixes.
Acceptance IDs: AC-074, AC-075, AC-076, AC-077, AC-078, AC-079, AC-080, AC-081.
Test IDs: TEST-CONFIG-005, TEST-NAMESPACE-005, TEST-PATH-005, TEST-SOURCE-005, TEST-STREAM-005, TEST-CONTROL-005, TEST-RESOURCE-005, TEST-PROMOTE-005, TEST-LOCATION-005, TEST-RECOVERY-005, TEST-ORPHAN-005, TEST-CONCURRENCY-005, TEST-ERROR-005, TEST-LIFECYCLE-005, TEST-ARCH-005, TEST-SUPPLY-005, TEST-DOC-005.
Do not change: product/API/proto/CLI/daemon ingest; domain/Location persistence or migration 0001+; SQLite SQL/recovery; TASK-003 IPC; source bytes/metadata; automatic orphan deletion, GC/Purge; Provider/Plugin/Admin/Credential/sandbox; unsafe/FFI expansion; unbounded or detached work.
```

### `TASK-006` Asset domain and persistence

```text
Goal: implement Asset→Revision→Representation→Resource→Member→Blob→Location invariants.
Status: DONE under the exact accepted start/completion records and reviewed formal CI run `33257331689`; TASK-007 consumes only its accepted public boundary and TASK-008+ remain unauthorized.
Normative supplement: docs/proposals/TASK-006-GATE-PROPOSAL.md v0.2.2, status ACCEPTED / INCORPORATED BY CANONICAL SPECIFICATION v1.1.22.
Files: the supplement §3 exact list and restrictions.
Dependencies: TASK-004, TASK-005; ADR-0008 and the decisions listed by the accepted supplement.
Implementation: exact 0001 bytes; separate typed domain/DTO/row boundaries; immutable Asset graph; shared Blob identity; durable command ledger; external-vs-pure transaction split; monotonic append-only events; fail-closed prior-runtime claim recovery; existing bounded single-writer lifecycle.
Acceptance IDs: AC-082, AC-083, AC-084, AC-085, AC-086, AC-087, AC-088, AC-089, AC-090. Contributor only: AC-002, AC-005, AC-006, AC-007, AC-008 and AC-011 as assigned in the supplement.
Test IDs: TEST-DOMAIN-006, TEST-MAPPER-006, TEST-MIGRATION-006, TEST-SCHEMA-006, TEST-COMMAND-006, TEST-CONCURRENCY-006, TEST-EVENT-006, TEST-CUSTODY-006, TEST-ERROR-006, TEST-RECOVERY-006, TEST-LIFECYCLE-006, TEST-ARCH-006, TEST-SUPPLY-006, TEST-DOC-006.
Do not change: product IPC/proto/CLI/source/CAS orchestration; destructive behavior; Project/Plugin/Provider/Credential/Rights/Admin; dependencies/lockfile; unsafe/FFI; completed migration 0000; TASK-007 or later capability.
```

### `TASK-007` IngestAsset vertical slice

```text
Goal: CLI→daemon→command→stream/hash/promote→transaction→response.
Status: DONE under the exact accepted start/completion records and reviewed formal CI run `33401785647`; implementation authority is NONE and TASK-008+ remain unauthorized.
Files: exact accepted supplement §3 scope only.
Dependencies: TASK-003, TASK-005, TASK-006; ADR-0002, ADR-0004, ADR-0005, ADR-0007, ADR-0008, ADR-0009.
Implementation: additive single-command protocol 1.1; caller-retained CommandRecord idempotency; bounded claim→CAS→State+Event transaction; V1 copy mode only. Adopt/reference require later separately accepted semantic contracts. Same-inode storage-root rename is accepted; copied/recreated/cross-volume identity fails closed and is never rebound by this task.
Acceptance: AC-001..AC-009; copy-only custody, concurrent idempotency, binding conflict, fatal-store, cancellation, configuration, protocol compatibility and retry semantics all pass through the complete stable TASK-007 TEST registry.
Tests: accepted supplement §13..§15 exact E2E, crash/fault, source race, root identity, finite admission and lifecycle matrices.
Do not change: migration 0000/0001; TASK-005 custody semantics; TASK-006 transaction semantics; root rebind; source deletion/adopt/reference; Project/Admin/TCP/Provider/Plugin/Credential/Rights/GC; unsafe/FFI or TASK-008+ capability.
```

### `TASK-008` Library verify and recovery

```text
Goal: normal/deep verification, startup recovery, orphan reconciliation and the first bounded Asset read/materialize surface.
Status: DONE under accepted proposal v0.2.5, ADR-0011, the exact Plan start/completion records and reviewed formal CI run `34188886713`; implementation authority is NONE and TASK-009+ remain unauthorized.
Dependencies: TASK-003 DONE; TASK-004 DONE; TASK-005 DONE; TASK-006 DONE; TASK-007 DONE.
Features: FUNC-001, FUNC-003, FUNC-010.
Requirements: REQ-001, REQ-010, REQ-011, REQ-013; DATA-002, DATA-003, DATA-004, DATA-009, DATA-013; API-001, API-002, API-003, API-008, API-010, API-011; SEC-005, SEC-012, SEC-013, SEC-017, SEC-020, SEC-021; REL-001, REL-004, REL-005, REL-006, REL-008; OPS-001, OPS-002, OPS-003, OPS-004; CFG-001, CFG-003.
Implementation: accepted proposal v0.2.5 exact §3 files and §§4–14 contracts: protocol 1.2, bounded InspectAsset/ListAssets event/graph queries, normal/deep typed verification, closed Core observability/health and one-member descriptor-first no-clobber MaterializeAsset with dedicated command recovery. SEC-008 remains a later policy/Broker requirement rather than an observability synonym; fatal local-store invariant failure remains fail-closed.
Acceptance: AC-017, AC-018, AC-019. AC-015 receives prerequisite local-first health evidence only and remains finally owned by TASK-015.
Tests: accepted proposal v0.2.5 §15 exact twenty-one stable TASK-008 TEST IDs.
Do not change: migrations 0000/0001, existing ingest/revision replay semantics, root rebind, orphan deletion, Admin/Provider/Plugin/Credential/Rights/GC/Purge, unsafe/FFI, dependencies or TASK-009+ behavior.
```

### `TASK-009` Project, Subject, WorkRevision and Take

```text
Status: DONE under accepted proposal v0.1.5, ADR-0012, the exact Plan start/completion records and reviewed formal CI run `34552988098`; implementation authority is NONE and TASK-010+ remain unauthorized.
Goal: migration 0002, remaining Asset revision/lifecycle product operations and bounded Project/Subject/WorkRevision/Take semantic APIs.
Dependencies: TASK-006 DONE; TASK-008 DONE; REVIEW-GAP-005 CLOSED; ADR-0012 ACCEPTED.
Implementation: accepted proposal v0.1.5 §§2–12 exactly, including immutable pre-0002 snapshot/manifest recovery, extensible versioned CommandRecord/DomainEvent payloads, immutable ProjectSpecRevision/WorkRevision, closed Take transitions, canonical bounded JSON, protocol 1.3 and exact cursors. Migrations 0000/0001 remain byte-immutable.
Acceptance: AC-011, AC-091, AC-092, AC-093, AC-094, AC-095, AC-096 and AC-097. AC-010/REQ-003 are unscored prerequisites only; AC-016/AC-041/REQ-006/REQ-015 are contributor-only and retain their named terminal owners.
Tests: all twenty-seven stable TEST-*-009 IDs in §20.0.8 and accepted proposal §14.
Do not change: accepted proposal §3.1; TASK-010+, Admin, root rebind, Provider/Plugin, Credential, Rights and destructive behavior remain unauthorized.
```

### `TASK-010` Plugin package and Manifest

```text
Goal: pure package identity/digest, JSON Schema, typed RuntimeDependency declarations and PermissionDiff evidence.
Status: DONE under accepted proposal v0.2.3, ADR-0014, the exact Plan start/completion records and reviewed PR run `34667611801`; implementation authority is NONE.
Dependencies: TASK-001, TASK-002. OQ-010 is not a foundation dependency because TASK-010 exposes no privileged effect.
Implementation: accepted proposal v0.2.3 and ADR-0014; one canonical JSON manifest; bounded in-memory inspection; runtime-offline Draft 2020-12 validation; one deterministic MANIFEST_INVALID schema/semantic result; typed deterministic PermissionDiff; exact final-manifest dependency graph with a per-crate MIT-0 exception; no host path, ambient PATH, filesystem, persistence, grant/revocation mutation, lifecycle transition or execution.
Acceptance: AC-098, AC-099 and AC-100; AC-027 is owned by TASK-013.
Requirements: FUNC-006 contributor; API-001 Manifest sub-scope; SEC-003/SEC-010/SEC-016 contributors with TASK-013 terminal enforcement; SEC-017/SEC-020 only for this task's input/supply boundaries.
Tests: §20.0.9 is the sole normative TASK-010 test-obligation source; proposal v0.2.3 §9 records the exact IDs only.
Do not change: app/ports/store/migrations/proto/CLI/daemon/host/sandbox; Admin/install/activation/grant/revocation; TASK-011+ behavior.
```

### `TASK-011` Plugin protocol and fake hostile Plugin

```text
Goal: separate plugin proto/private channel and conformance harness.
Status: DONE under accepted proposal v0.1.2, ADR-0017, PR `#12`, reviewed PR run `34761111053` and merged-main run `34761648787`; implementation authority is NONE and TASK-012+ remains unauthorized.
Dependencies: TASK-003 and completed TASK-010 package foundation; TASK-011 OQ-006 protocol/log/session caps accepted by ADR-0017.
Requirements: FUNC-006/FUNC-007 contributors; API-001 Plugin transport proto3 sub-scope; API-002; API-004; SEC-005, SEC-017, SEC-020, SEC-021; REL-001, REL-006; CFG-001, CFG-003. Core transport proto3 remains owned by completed TASK-003/TASK-007/TASK-008/TASK-009.
Implementation: proposal v0.1.2 exact caller-supplied private streams, frozen protocol v1.0, descriptor-derived closed validation, bounded queues/session/stderr/deadlines, structured driver cleanup and one-live-child test-only hostile harness.
Acceptance: AC-101, AC-102 and AC-103.
Tests: §20.0.10 exact twelve stable TASK-011 IDs.
Do not change: Core proto; app/ports/domain/events/store/migrations/storage/platform/CLI/daemon; install/grant/revoke/activation; production process spawn/kill/sandbox/Broker/Admin/DB/CAS; TASK-012+.
```

### `TASK-012` PluginTrust, PluginContainer and sandbox fail-closed

```text
Goal: managed executable custody plus enforced sandbox baseline before any third-party Native execution.
Dependencies: TASK-011; OQ-001 and OQ-002 accepted; Plugin resource caps accepted.
Platform scope: each edition independently under §0.6; Ubuntu foundation and package target compatibility must pass before Ubuntu production execution. The existing TASK-012 proposal is the macOS candidate only.
Implementation: shared platform contract, descriptor-verified source import model, managed content-addressed executable object, exact object-to-launched-image proof on the real qualified target edition, SandboxEvidence, FS/network/process/IPC/resource policy and process tree. No product install/activation endpoint.
Acceptance: terminal AC-021 and AC-022; contributes sandbox fail-closed/no-launch evidence to AC-020 and direct-socket-denial evidence to AC-023; neither AC-020 nor AC-023 receives terminal PASS here. All required sandbox dimensions are ENFORCED or launch is denied, and the hostile suite passes on supported OS.
Tests: AC-021, AC-022, managed-object/path-replacement launch proof, no-unsandboxed-launch evidence for AC-020, direct-socket-denial evidence for AC-023 and per-OS attacks; persisted audit/activation composition and Broker authorization retain their later terminal owners.
Gate sequencing: before start, accept feasibility, limits, candidate tuples and bounded implementation/test authority; do not require the not-yet-implemented full hostile suite. After start, a compile-time test-only non-admitting runner may exercise the real private enforcement path and collect qualification observations without constructing product SandboxEvidence. Only a reviewed qualification manifest plus the full final-head production-path hostile suite permits all-ENFORCED evidence and task completion. No missing enforcement may be bypassed for testing; no test runner is exported in release builds.
Do not change: no TrustedNative shortcut for third-party support claim.
```

### `TASK-013` Asset Broker, CapabilityLease and audit

```text
Goal: authenticated Plugin installation/grant/revocation, caller-bound run-scoped handles and deterministic policy.
Dependencies: TASK-007, TASK-008, TASK-009, completed TASK-010 foundation, TASK-012; OQ-010 accepted for install/grant/revocation Admin operations.
Platform scope: dependencies and Admin qualification apply to the target edition under §0.6; a qualified edition need not wait for the other's TASK-012, but never inherits its platform evidence.
Requirements: FUNC-006, FUNC-007, FUNC-010, SEC-003, SEC-004, SEC-005, SEC-006, SEC-008, SEC-010, SEC-016, SEC-019, DATA-011; terminal enforcement for TASK-010's SEC-003/SEC-010/SEC-016 contributions; contributes Plugin/Broker/audit fields and redaction rules to the OPS-001/OPS-002/OPS-003 baseline owned by TASK-008.
Implementation: migrations 0003/0004; authenticated out-of-band dependency sources; descriptor-first no-replace import into managed Plugin executable custody; package/grant/revocation rows; daemon-bound PluginInstance identity; expiry/revocation/grant revision; audit events; exact PackageDigest update disposition; and the narrow ordinary-Client privileged-dispatch denial boundary. Extend rather than replace the accepted Core observability schema.
Acceptance: terminal AC-020, AC-024, AC-026, AC-027 and AC-028; contributes caller-bound Asset Broker and Lease enforcement to AC-023, whose terminal owner is TASK-016. Expansion becomes PENDING_APPROVAL, every new digest receives a distinct persisted decision or auditable derived grant, stolen/expired/other-run handle is denied, CAS paths stay hidden and caller-supplied actor cannot obtain or misattribute privileged authority.
Tests: persisted SANDBOX_UNAVAILABLE audit/activation proof for AC-020; migration/recovery/corruption, source import and managed-object binding, complete update-state matrix, caller binding and AC-023 Asset/Lease contribution, race, revocation, clock skew, actor spoof and ordinary-Client privileged-dispatch denial.
```

### `TASK-014` FFmpeg controlled Plugin

```text
Goal: first-party deterministic transcode capability through Plugin runtime.
Dependencies: TASK-013.
Requirements: API-001 Capability JSON Schema sub-scope.
Implementation: verified managed executable object/digest; argv-only execution; bounded resources; artifact collection.
Acceptance: no direct DB/CAS; output registered only after verification.
Tests: contract, timeout, cancellation, malformed media.
```

### `TASK-015` Recipe, ExecutionPlan and Run runtime

```text
Goal: migration 0005, DAG validation, immutable plan, Run/StepRun/Attempt/Job.
Dependencies: TASK-009, TASK-014.
Requirements: API-001 Recipe JSON Schema sub-scope.
Implementation: capability resolver; persist-intent/effect/observation; recovery states.
Acceptance: recipe fanout creates three Takes; restart reconciles jobs.
Tests: DAG cycle, provider replacement fake adapters, crash recovery.
```

### `TASK-016` Secret Broker and enforced Egress

```text
Goal: CredentialRef, Level A/B/C policy, Network Broker and SSRF defense.
Dependencies: TASK-013, TASK-015, OQ-004 and OQ-010 decisions; Provider cost/rate/size caps accepted.
Implementation: destination/audience binding, redirect/DNS revalidation, Asset-scoped upload.
Acceptance: terminal AC-023, AC-025 and AC-044; no real Provider secret/egress before this task passes; raw secret absent from logs/events/context.
Tests: complete AC-023 composition across EgressAuthorization plus Network/Asset Broker, SSRF/rebinding/redirect, redaction, credential rotation and policy denial.
```

### `TASK-017` Provider selection and official-interface verification

```text
Goal: choose concrete CLI, HTTP and Local/Hybrid validation adapters from current official docs.
Dependencies: TASK-016.
Implementation: record official version/source, auth, commands/endpoints, state/error/idempotency maps and sandbox support.
Acceptance: ADRs accepted; no implementation from research report alone where current official behavior differs.
Tests: provider sandbox smoke/contract plans.
```

### `TASK-018` CLI Provider adapter

```text
Goal: implement selected machine-readable recoverable CLI adapter.
Dependencies: TASK-017.
Acceptance: external ID durable, inspect recovery, sanitized env, declared runtime dependency.
Tests: fake CLI + optional real sandbox contract tests.
```

### `TASK-019` HTTP Provider adapter

```text
Goal: implement selected async HTTP adapter through Network/Secret Brokers.
Dependencies: TASK-017.
Acceptance: idempotency/reconcile, bounded streaming, rate-limit mapping, no raw secret to Plugin where Level A possible.
Tests: mock protocol server + optional real Provider sandbox.
```

### `TASK-020` Local/Hybrid adapter and interoperability

```text
Goal: prove placement neutrality and minimal OpenAssetIO manager operations.
Dependencies: TASK-017, TASK-019.
Requirements: API-001 namespaced extension JSON Schema sub-scope; DATA-008.
Acceptance: local/cloud switch changes no core schema; entity reference/resolve/register/relationship query pass.
Tests: adapter contract and export/reopen without Provider Plugin.
```

### `TASK-021` Rights, classification and scoped clearance

```text
Goal: implement migration 0006 and semantic Rights/UsageContext/Clearance commands without automatic legal claims.
Dependencies: TASK-009, TASK-013, OQ-009 accepted.
Implementation: append/correction-only assertions, scoped decisions, policy integration before egress, bounded evidence references.
Acceptance: G-009 and REQ-015; UNKNOWN/CONFLICTED never becomes implicit ALLOW; all actions available through CLI/Core API.
Tests: assertion correction, conflicting evidence, cross-Project context, egress denial and audit E2E.
Do not change: Provenance != Rights; no Asset.cleared flag.
```

### `TASK-022` Retention, Location removal, GC and Purge

```text
Goal: implement explicit crash-safe destructive lifecycle without inferring purge from retirement.
Dependencies: TASK-008, TASK-013, TASK-021, OQ-008 accepted.
Implementation: preview, transactional reachability/hold/lease snapshot, mark grace period, per-target purge intent/observation, tombstones.
Acceptance: last required durable copy/hold/active lease denies removal; retry never broadens target; ordinary Client cannot purge.
Tests: concurrency, expected-revision conflict, kill at each boundary, disk error, audit completeness.
Do not change: Purge disabled while retention/hold policy is open.
```

### `TASK-023` Release security and operational gate

```text
Goal: assemble fresh evidence for dependency, migration, recovery, abuse, redaction, audit and platform sandbox claims.
Dependencies: all enabled V1 feature tasks; OQ-006 performance environment/SLO decision for release.
Requirements: all enabled FUNC and P0 requirements, including aggregate whole-API-001 transport/schema evidence; PERF-002.
Implementation: versioned verification manifest and reproducible command/evidence list; no silent skips.
Acceptance: every P0 Requirement and enabled Feature has passing evidence; unsupported capabilities are disabled and documented.
Tests: full mandatory suites plus representative benchmarks and upgrade fixtures.
Do not change: no fabricated SLO, no waiver without accepted time-bounded ADR.
```

## 19. Acceptance Criteria

### 19.0 Repository bootstrap

```gherkin
AC-050
Given a clean checkout with the approved arm64 macOS tool environment
When the repository bootstrap verification runs
Then rust-toolchain.toml selects Rust 1.98.0
And Cargo metadata resolves the complete declared workspace with --locked
And every declared workspace target builds, checks and tests without an untracked toolchain fallback.

AC-051
Given the canonical dependency direction and forbidden edges in Section 5.3
When the repository architecture check inspects Cargo metadata and its negative fixture
Then every allowed edge passes
And at least one representative forbidden edge is rejected
And pure crates forbid unsafe code.

AC-052
Given the repository file, crate, binary and protocol-name inventory
When the canonical naming check runs
Then all new identifiers use MengXia/mengxia/MENGXIA naming
And historical identifiers and unintended generated/environment files are absent from the tracked inventory.

AC-053
Given Cargo.lock and the recorded dependency policy
When license, source and advisory verification runs
Then locked dependencies satisfy the accepted policy
And stale or unavailable advisory evidence is reported as UNVERIFIABLE rather than PASS
And no known-affected dependency is silently accepted.

AC-054
Given the canonical specification, decisions, review, plan and ADR files
When repository document traceability runs
Then every referenced stable ID is defined exactly once
And TASK-001 references its Feature/Requirement, AC and TEST IDs
And unknown, duplicate or unmet dependency references fail the check.
```

### 19.1 Asset and persistence

```gherkin
AC-001
Given a stable readable external file
When IngestAsset runs in copy mode
Then bytes are streamed through a bounded buffer
And SHA-256 is verified before durable promotion
And Asset, AssetRevision, Blob, Location, ProvenanceEvent and DomainEvent commit atomically.

AC-002
Given the same bytes are ingested twice as two intended creative objects
When both commands complete
Then the Asset IDs differ
And the Blob digest is shared.

AC-003
Given the source changes while ingest is reading it
When pre/post source identity differs
Then the command fails with SOURCE_MODIFIED_DURING_INGEST
And no canonical Asset points to incomplete bytes.

AC-004
Given daemon failure after durable Blob promotion but before DB commit
When daemon restarts
Then no broken Asset exists
And the orphan Blob/staging is reported or safely reconciled.

AC-005
Given a completed command_id
When the same command_id with the same canonical request is retried
Then the original result is returned
And no duplicate canonical mutation/event is created.

AC-006
Given the same command_id with a different canonical request
When retried
Then CONFLICT is returned.

AC-007
Given two concurrent requests with the same command_id, operation, authenticated principal and canonical payload
When both reach Core
Then exactly one request may claim/execute the mutation
And the other receives COMMAND_IN_PROGRESS or the identical stored result
And exactly one canonical mutation/event set exists.

AC-008
Given a command_id already bound to another principal or operation
When it is presented again
Then CONFLICT is returned
And no prior result or sensitive object existence is disclosed.

AC-009
Given an ingest request with adopt, reference or an unknown mode
When the initial V1 copy-only endpoint validates it
Then VALIDATION_ERROR is returned
And the source and canonical state remain unchanged.
```

### 19.2 Domain and runtime

```gherkin
AC-010
Given a Shot WorkRevision
When a user requests regeneration
Then a new Take and new Asset are created
And the prior Take/Asset remain unchanged.

AC-011
Given a selected Asset requires cleanup
When an edit command succeeds
Then a new AssetRevision is created under the same Asset
And prior revisions remain immutable.

AC-012
Given a Run ExecutionPlan has started
When Provider availability or policy changes
Then the plan remains immutable
And current authority is re-evaluated before each sensitive action.

AC-013
Given Provider submit returned an external ID and daemon is killed
When daemon restarts
Then it calls inspect using the durable ID
And does not resubmit blindly.

AC-014
Given Provider submit may have succeeded but returned no definitive response
When the timeout is observed
Then state becomes SUBMISSION_UNKNOWN
And reconciliation occurs before any retry.

AC-015
Given Core restarts while a Provider is unavailable
When local SQLite and storage recovery complete
Then unrelated Library reads and safe local mutations become available in degraded mode
And affected Runs remain durable and queryable without being resubmitted or falsely failed.

AC-016
Given an unspecified or backward lifecycle transition
When any command requests it
Then INVALID_TRANSITION is returned
And no state, event or Attempt history is overwritten.

AC-017
Given a locally owned Library with valid, degraded or corrupted metadata/custody evidence
When startup or an explicit normal/deep verification runs
Then it returns bounded typed issues with the exact severity/availability class
And startup never hashes all Blob bytes
And no canonical row, Blob or orphan is mutated
And readiness requires the writer plus classified local mutation recovery
And Provider degradation never relabels a fatal local invariant.

AC-018
Given Assets with zero, one or many Blob Locations and concurrent later commits
When a Client lists Assets or inspects one selected revision across pages
Then every response is bounded by 64 items
And opaque cursors preserve documented Asset and per-Member Blob-revision snapshot/keyset semantics
And no Member/Location projection is collapsed, duplicated, omitted or mixed across an Asset revision change.

AC-019
Given one managed Asset member and an authorized absent destination
When MaterializeAsset succeeds, crashes or is replayed
Then exactly one no-clobber durable file contains the verified Blob bytes
And the CommandRecord deterministically completes or requires exact recovery
And no CAS root/locator or unrelated destination is exposed or modified.
```

### 19.3 Security

AC-020 below retains its original strict-mode wording/evidence. Per §0.8, its
universal applicability is superseded only for REVIEWED_NATIVE by AC-104 through
AC-108. Unknown/unreviewed requests still deny; no earlier AC is renumbered.

```gherkin
AC-020
Given a third-party Native Plugin and no fully enforced sandbox backend
When activation is requested
Then activation fails with SANDBOX_UNAVAILABLE
And no unsandboxed process is launched
And a SecurityAuditEvent is recorded.

AC-021
Given a SANDBOX_ONLY Plugin
When it attempts to read HOME, Library SQLite, CAS root or another Run staging
Then the OS-enforced boundary denies access.

AC-022
Given a SANDBOX_ONLY Plugin without EgressAuthorization
When it opens an Internet, loopback, private, link-local or metadata socket
Then access is denied.

AC-023
Given an EgressAuthorization for one AssetRevision and Provider destination
When the Plugin attempts to upload another Asset or follow a redirect to an unapproved destination
Then Network/Asset Broker denies the operation.

AC-024
Given a lease issued to Plugin instance A for Run R1
When Plugin B or a process in Run R2 presents the opaque lease value
Then the Broker denies it based on caller-bound identity.

AC-025
Given a SANDBOX_ONLY Plugin requests a Level-C raw static Credential
When policy evaluates the request
Then it is denied without revealing whether or where the raw value exists.

AC-026
Given Plugin/Provider output contains instructions to delete, exfiltrate, reveal secrets or install code
When an Agent processes the output
Then Core authorization remains unchanged
And the sensitive sink independently returns DENY/ASK/ALLOW by policy.

AC-027
Given a Plugin update expands permissions or RuntimeDependency authority
When the update is staged
Then state is PENDING_APPROVAL
And the old grant is not silently inherited.

AC-028
Given a request body claims another actor identity
When it reaches Client IPC
Then Core ignores/rejects the claim and uses only channel-derived PrincipalContext
And audit attribution uses the derived principal.

AC-029
Given an ordinary authenticated Client without accepted Admin evidence
When it invokes Plugin grant, Credential, migration, audit export or Purge operations
Then AUTHORIZATION_DENIED or ADMIN_AUTH_UNAVAILABLE is returned
And no privileged intent or domain state is written.
```

### 19.3.1 TASK-003 local handshake

```gherkin
AC-060
Given a framed local IPC input at zero, malformed, truncated, cap-1, cap or cap+1
When the TASK-003 frame codec processes it
Then zero, malformed, truncated and cap+1 are rejected before payload allocation
And cap-1 and cap round-trip exactly.

AC-061
Given the committed TASK-003 descriptor and a ClientHello
When schema generation and version negotiation run
Then package, messages, fields, reservations and generated evidence remain exact
And canonical UUIDv7 wire values cannot grant authority.

AC-062
Given a real macOS Unix-domain connection and an opened Library owner
When the daemon authenticates the peer
Then ordinary Client context exists only after peer UID equals the durable owner UID
And missing or mismatched evidence fails before frame read, allocation or state creation.

AC-063
Given the TASK-003 daemon and CLI binaries
When the handshake command executes
Then it reaches only the protected daemon UDS
And exposes no SQLite, CAS, TCP, Admin or product-operation bypass.

AC-064
Given endpoint collision/recovery, handshake overload/deadline/disconnect or shutdown
When the TASK-003 lifecycle handles the condition
Then work remains finitely bounded and every admitted task is cancelled/aborted and joined
And endpoint cleanup precedes consuming store shutdown without durable product effects.
```

### 19.4 Provider portability

```gherkin
AC-030
Given equivalent image-to-video capability adapters for CLI, HTTP and Local/Hybrid transports
When the resolver switches adapters
Then Asset, Take, Run, Recipe and Capability schemas do not change
And only Provider/Plugin-specific mappings differ.

AC-031
Given Provider reports SUCCEEDED
When collection or durable registration fails
Then the Job is not COMPLETED
And recovery resumes from the last durable stage.
```

### 19.5 Rights, audit and destructive operations

```gherkin
AC-040
Given Rights evidence is missing or conflicting for an AssetRevision and UsageContext
When clearance is evaluated
Then the result is UNKNOWN or CONFLICTED, never implicit ALLOW
And Provider egress requiring clearance is denied or explicitly reviewed by policy.

AC-041
Given an Asset is retired
When retirement commits
Then no Blob or Location bytes are deleted
And history, relationships and audit remain queryable.

AC-042
Given a Blob has a policy hold, active lease, reachable ResourceMember or is the last required durable copy
When GC mark, Location removal or Purge is requested
Then the operation is denied without deleting bytes
And the decision is audited.

AC-043
Given Purge is interrupted after intent persistence
When Core restarts
Then recovery inspects only the exact persisted targets
And records each target as purged or still present
And never expands the target set or repeats unrelated deletion.

AC-044
Given a canary Credential value is configured through the approved secret store
When domain DB, events, audit exports, logs, metrics, CLI process args and Plugin context are scanned
Then the raw canary value is absent.
```

### 19.6 Foundation values and error baseline

```gherkin
AC-055
Given a typed Core ID is generated or parsed
When its canonical bytes and text are inspected
Then it is a non-nil RFC-variant UUIDv7 with exact lowercase hyphenated text
And clock, range or entropy failure returns a typed safe error without an ID or panic.

AC-056
Given any exact 32-byte digest value
When it is formatted and parsed
Then it round-trips through exactly 64 lowercase hex characters
And uppercase, mixed, malformed or incorrectly sized text is rejected without adding hashing behavior.

AC-057
Given a UTC timestamp or optimistic revision at an accepted boundary
When it is formatted, parsed or advanced
Then its unique canonical form round-trips
And non-canonical, out-of-range or exhausted values fail with typed safe errors without wrapping.

AC-058
Given any accepted stable error code or TASK-002 value/domain error
When it is parsed, classified, displayed or debugged
Then its exact stable mapping is preserved
And rejected input, secrets, paths and arbitrary payloads are absent while retry policy remains contextual.

AC-059
Given the completed TASK-002 candidate dependency graph and public surface
When architecture and supply-chain checks inspect it
Then only the accepted exact minimal dependencies/features are present
And no Provider, Plugin, transport, Protobuf, Serde, database, filesystem, network or later-task behavior is introduced.
```

### 19.7 TASK-004 storage foundation

The complete normative scenarios and matrices for these IDs are in the accepted
TASK-004 supplement §§9–10; the summaries below are canonical definitions.

AC-065
Given TASK-004 is built in formal CI
When SQLite and the macOS FFI toolchain are verified
Then only the exact accepted SQLite source/options and attested Xcode/SDK/clang
identity/path/digests may produce formal evidence, while developer builds are
recorded as non-attested.

AC-066
Given an absent or correctly owned empty local APFS target
When first-create authority is evaluated
Then only the accepted owner/mode/ACL/whole-prefix and durable-intent protocol may
create the Library, and every unsafe or unproven state fails before mutation.

AC-067
Given fresh bootstrap or reopen
When migrations and metadata are validated
Then the exact static bootstrap schema, sequence, filename, checksum and singleton
values are enforced transactionally and tamper/gap/extra/duplicate states fail.

AC-068
Given a Library is created, opened or recovered
When lock and recovery authority are evaluated
Then one process owns the durable lock/context for its lifetime and no missing lock,
unproven content, cleanup guess, lock stealing or split-brain is accepted.

AC-069
Given concurrent read/write submissions and shutdown
When store admission and execution race
Then exact bounded queue/read-worker accounting and linearization produce one typed
terminal disposition per command and no work/connection/lock is detached.

AC-070
Given TASK-004 implementation and dependencies are inspected
When architecture policy runs
Then only bootstrap tables and approved dependencies exist, store remains unsafe-free,
all ACL FFI is isolated in `mengxia-platform-fs`, and no raw SQL/custom VFS/system
SQLite/later-task capability is exposed.

AC-071
Given each accepted crash, WAL/SHM and corruption state
When the Library reopens
Then it recovers a complete state, resumes only proven bootstrap authority or fails
closed with exact redacted diagnostics and makes no power-loss durability claim.

AC-072
Given the already selected Library root and DB settings
When the store validates its resolved DTO
Then it performs pure typed tightening-only validation before mutation and never
reads CLI/environment/config sources or claims TASK-003 production precedence.

AC-073
Given a Library absolute path and the macOS ACL adapter
When path authority is constructed and revalidated
Then every component is opened from `/` with retained descriptor/no-follow evidence,
name-to-inode edges and accepted owner/mode/ACL policy are enforced, FFI remains
isolated, and root/same-eUID containment is not claimed.

### 19.8 TASK-005 local BlobStorage/CAS custody

The accepted TASK-005 supplement §§4–11 supplies the exact public types, state
machines, matrices and evidence restrictions for these canonical definitions.

AC-074
Given selected local-storage configuration and a completed Library
When TASK-005 configuration and namespace compatibility are evaluated
Then every value/path/source is validated before mutation, config is bound to the
same opaque root request as authority, and only the exact safe completed-Library
`storage` extension is accepted without weakening any TASK-004 state.

AC-075
Given a Blob root, its fixed children or an untrusted local source path
When authority is opened or revalidated
Then every edge is descriptor-first/no-follow/local-APFS/exact-case/owner-mode-ACL-
device bounded, no raw path/fd/lock/general opener escapes, and the Library lock
outlives every derived Blob authority.

AC-076
Given a stable regular local source, including zero bytes or a pre-existing hard link
When its opaque source capability is ingested
Then exactly the frozen length is streamed, one bounded EOF probe and before/after
descriptor/name-edge checks detect mutation, and no success, failure or crash changes
the source.

AC-077
Given generated 1/10/100 GiB sources and cooperative control at every accepted point
When SHA-256 ingest executes
Then memory remains O(configured buffer), media bytes never enter DB/protocol/logs,
stopped work is joined and cleaned with a known result, and no operation is detached.

AC-078
Given concurrent ingest, worker, historical staging and filesystem-capacity pressure
When one atomic admission is evaluated and each write proceeds
Then logical plus physical remaining-byte reservations preserve every accepted cap
and free-space reserve, admitted work never encounters a second backpressure result,
and overflow/cap+1/recovery-required states mutate no canonical name.

AC-079
Given a verified digest and exact lowercase CAS destination
When staging is synchronized and promoted
Then `NOREPLACE`, exact-case APFS proof, re-open/re-hash dedup and ordered
`F_FULLFSYNC` produce a durable non-clobbered object and the exact stable relative
locator/backend-instance identity, without a cross-device copy fallback.

AC-080
Given any accepted crash/fault/cleanup prefix or prior-process orphan
When the same-OS restart or fault seam observes it
Then the fixed KILL-005/FAULT-005 result is produced, uncertain cleanup closes the
runtime, staging/canonical evidence is reported and counted safely, and TASK-005
deletes no prior-process object.

AC-081
Given public errors, lifecycle and dependency boundaries
When callers, shutdown, worker/control panic, redaction and architecture checks run
Then exact variants/static messages/retry classes and one terminal result hold, all
threads/channels/locks are joined in order, and no product/DB/domain/CLI/Plugin/GC or
later-task authority is introduced.

### 19.9 TASK-006 Asset persistence and command ledger

The accepted TASK-006 supplement §§5–11 supplies the exact types, transaction
boundaries, schema bytes, state matrices and evidence restrictions.

AC-082
Given typed Asset graph values at every accepted boundary
When domain construction and row mapping run
Then Asset, AssetRevision and Blob identities remain distinct and all IDs, tokens,
revisions, timestamps, collections and states are validated without infrastructure
types or lossy/default conversion.

AC-083
Given an exact 0000 Library, exact current 0001 Library or any migration/schema fault
state
When startup migration and current-schema validation run
Then 0001 applies once transactionally or the exact current schema opens, while
partial, tampered, gapped, duplicate or unsupported states fail closed before
product worker admission without weakening bootstrap recovery.

AC-084
Given two intended Assets backed by the same verified DurableBlob
When both managed registrations commit
Then Asset/Revision/Representation/Resource identities differ, each registration
has exactly one ordinal-zero Member bound to its consumed DurableBlob and exactly
one compatible Blob row is shared.

AC-085
Given a command ID and its operation, store-derived principal and request digest
When claim, duplicate, completion, rejection or recovery is evaluated
Then exactly one durable binding exists, only external ingest may expose a current-
runtime in-progress claim, pure SQLite operations finish in one transaction, and a
prior-runtime external claim becomes RECOVERY_REQUIRED without inferred completion.

AC-086
Given concurrent creative or Blob metadata mutations
When expected revision is checked
Then exactly one matching mutation may advance the big-endian RevisionNo and losing,
overflow, wrong-parent, duplicate-sequence and invalid-transition cases commit no
state or event.

AC-087
Given any accepted canonical state mutation
When its writer transaction commits or rolls back
Then state, CommandRecord outcome, required provenance and DomainEvents share one
atomic boundary except the explicit pre-CAS external claim, and event IDs/order are
immutable, per-Library monotonic and append-only.

AC-088
Given an opaque TASK-005 DurableBlob and Location descriptor
When TASK-006 persists or replays it
Then bytes/path authority never enter SQLite/domain/protocol/logs, backend/locator
remain bounded opaque values bound to the exact digest, Location-only change creates
no creative revision and replay returns the pinned original Location.

AC-089
Given queue saturation, caller cancellation, SQLite failure, panic or shutdown
When a TASK-006 job is submitted, admitted or executed
Then the existing finite queue and joined lifecycle produce one recoverable terminal
disposition with no detached transaction, worker or Library authority, and any
unresolved current-runtime external claim fails later admission closed.

AC-090
Given the complete TASK-006 candidate diff and retained repository
When architecture, supply-chain and document gates run
Then only the accepted domain/event/port/app/store/migration scope exists and no
TASK-007 transport/ingest orchestration, destructive/later capability, unsafe
expansion, unpinned dependency or completed-task regression is present.

### 19.10 TASK-009 creative ledger and Asset lifecycle

```gherkin
AC-091
Given a populated exact migration-0001 Library and a verified durable snapshot/manifest pair
When migration 0002 succeeds, fails or is interrupted
Then 0000/0001 bytes remain immutable and every old command/event/FK replays exactly
And the Library exposes either exact 0001 recovery or exact verified 0002, never a
partially accepted schema.

AC-092
Given a Project or WorkItem at an expected revision
When its specification is revised
Then one immutable canonical revision is appended and the current pointer advances
atomically with one command outcome and DomainEvent
And prior revisions and JSON bytes remain unchanged.

AC-093
Given two Projects in one Library
When immutable WorkRevisions reference the same global Subject or Asset
Then both typed relationships are valid without transferring identity ownership
And using either Work/Take ID under the wrong Project context is denied.

AC-094
Given a Take in any V1 state
When a requested transition, explicit replacement or reopen is evaluated
Then only the exact transition table can commit with optimistic concurrency
And terminal Takes never mutate; reopen creates a new candidate and relationship.

AC-095
Given a completed TASK-009 command
When the exact command is replayed or its payload/event/canonical row is corrupted
Then exact binding returns the original typed result and no duplicate effect
And any mismatch conflicts or fails closed without disclosing another result.

AC-096
Given concurrent Project, Subject, Work or Take creation/mutation
When bounded list queries continue across pages
Then membership and ordering follow the accepted snapshot/keyset
And no item is duplicated, omitted, cross-scoped or returned beyond row/byte caps.

AC-097
Given an authenticated ordinary owner Client
When each TASK-009 semantic CLI/API operation executes
Then it is reachable, bounded and observable without generic CRUD, caller actor,
Admin, media bytes, raw storage authority or a multi-tenant claim.
```

`AC-010` and `REQ-003` are unscored prerequisites in TASK-009. `AC-016`, `AC-041`,
`REQ-006` and `REQ-015` receive contributor evidence only; their terminal owners
remain the tasks named by the accepted plan. `AC-011` may receive terminal PASS in
TASK-009.

### 19.11 TASK-010 package foundation

```gherkin
AC-098
Given bounded untrusted Plugin manifest bytes
When TASK-010 inspection succeeds
Then every byte equals the canonical V1 encoding and PackageDigest covers all bytes
And no code executes, durable state changes or authority is created.

AC-099
Given an unknown field, invalid permission or malformed versioned identifier
When TASK-010 inspection or semantic diff is attempted
Then the input is rejected or classified INCOMPARABLE_DENY
And no field, value or authority expansion is silently ignored.

AC-100
Given a RuntimeDependency declaration
When TASK-010 validates its identity
Then dependency ID, role, target, byte length and digest are canonical and PackageDigest-bound
And no pathname, PATH search, URI, command, shell or execution capability exists.
```

AC-027 is not a TASK-010 criterion. TASK-013 owns the authenticated installation,
new-digest decision and durable `PENDING_APPROVAL` state.

### 19.12 TASK-011 private Plugin protocol

```gherkin
AC-101
Given a host-bound private Plugin session and the frozen mengxia.plugin.v1 descriptor
When the Plugin completes version/challenge negotiation and ping correlation
Then only the private protocol types are accepted
And no Core Client/Admin operation, actor claim, DB/CAS path or authority-bearing handle is representable.

AC-102
Given frame, decode, queue, session, stderr and deadline inputs at cap-1, cap and cap+1
When a Plugin session processes or rejects them
Then memory and concurrency remain within the accepted checked limits
And backpressure, timeout, cancellation, abandonment and shutdown close all TASK-011-owned concurrent work and release admission without an unbounded queue or detached wait.

AC-103
Given the test-only hostile Plugin emits malformed, oversized, unknown, duplicated, flooded, truncated, crashing or hanging behavior
When the conformance harness exercises the private protocol
Then the host fails closed with the exact safe error class and no untrusted diagnostic disclosure
And the harness terminates and reaps its test process within its bounded timeout.
```

TASK-011 does not claim AC-020 through AC-028. TASK-012 must repeat applicable
attacks through managed launch and the real sandbox before AC-021/AC-022 can pass;
later Broker composition owns AC-023.

### 19.13 Reviewed native profile acceptance

These are new product obligations, not completed evidence. Pure contract tests
contribute only; runtime/persistence/release owners must close real paths.

```gherkin
AC-104
Given a request for reviewed native execution
When package, executable dependency closure, permission, profile, tuple or review evidence differs from its current authenticated approval
Then admission is denied before any plugin code executes
And publisher trust or a different approved version cannot substitute.

AC-105
Given a matching reviewed artifact
When local authorization, Run-bound lease, rights or qualified runtime evidence is absent
Then review eligibility grants no executable, secret, data or egress authority.

AC-106
Given approval and revocation evidence
When it is missing, not yet valid, expired, revoked or rolled back
Then new launches and sensitive Broker operations are denied
And affected running work loses leases and is cancelled with verified cleanup
And offline use never bypasses known revocation or extends snapshot validity.

AC-107
Given a reviewed native worker on its accepted tuple
When it attempts protected filesystem, direct network, privileged IPC, undeclared code or process escape
Then the retained OS and host boundaries deny it
And cancellation, bounded resources other than the explicit memory exception and cleanup have real final-path evidence
And monitoring failure prevents new admission without claiming hard memory containment.

AC-108
Given a release enabling reviewed native plugins
When its capability and evidence manifest is evaluated
Then residual host-memory risk and disabled strict capabilities are disclosed
And every enabled profile has applicable review, runtime, persistence, revocation and recovery evidence
And pure contract or historical strict evidence is not misrepresented as its completion.
```

### 19.14 Pure Broker foundation acceptance

Accepted bounded start: BROKER-FOUNDATION-GATE-PROPOSAL.md v0.1.1, TASK-013
scope only. These criteria do not complete the parent or grant IO authority.

```gherkin
AC-109
Given fixed caller, Run, Resource ID and member ordinal, policy, review, runtime and lease facts
When the pure read evaluator compares their exact identities, revisions, validity and byte bounds
Then missing, substituted, expired, unknown or disallowed facts deny a candidate
And PluginTrustDecision and ProjectTrust are independent and cannot inherit review approval.

AC-110
Given any constructed Broker read assessment
When it is evaluated without effects
Then exactly one bounded redacted audit candidate records explicit fact provenance
And successful read candidates cannot become leases, persistent audit, Run or execution authority
And repeated or concurrent evaluation does not claim to consume a budget.

AC-111
Given the closed Broker foundation lifecycle record
When its dependencies, boundaries and local or hosted evidence are validated
Then missing prerequisites and premature completion fail closed
And DONE revokes implementation authority without completing TASK-013
And both lifecycle states and the legacy absent-scope route remain testable.
```

### 19.15 TASK-015 pure planning

```gherkin
AC-112
Given typed project, work, recipe, exact asset revisions and an explicit capability catalog
When validating all raw counts, byte budgets, shapes, contexts, direct edges, ports and parameters
Then reject invalid inputs in the contract's fixed priority, independent of input order
And expose neither caller text nor a partial candidate on failure.

AC-113
Given a valid bounded graph
When resolving a plan candidate
Then emit an immutable owned snapshot using the smallest ready step ID on each iteration
And retain exact versions, revision pairs and used descriptors only, independent of input order
And reject any cycle without issuing an ExecutionPlan, a Run or authority.

AC-114
Given the optional planning ledger, the existing lifecycle and the task table
When evaluating the effective scope
Then require TASK-009 DONE, enforce the exact scope and the single applicable action
And reject overreach, malformed or reused evidence and parent completion
And retain previous obligations and non-execution boundaries.
```

## 20. Testing Requirements

### TASK-015 pure planning test registry

| ID | Obligation | Owner / evidence |
|---|---|---|
| `TEST-PLAN-INPUT-001` | AC-112, counts, budgets, all input classes and rejection precedence | TASK-015 pure scope, `cargo test --locked --offline -p mengxia-domain --test plan_candidate validate_inputs -- --exact` |
| `TEST-PLAN-GRAPH-001` | AC-113, deterministic topology, cycles, revisions, snapshots and private fields | TASK-015 pure scope, `cargo test --locked --offline -p mengxia-domain --test plan_candidate deterministic_graph -- --exact` and `cargo test --locked --offline -p mengxia-domain --doc` |
| `TEST-PLAN-ACCOUNTING-001` | AC-114, independent scope, old and combined routes, evidence and module boundary | TASK-015 pure scope, `cargo test --locked --offline -p mengxia-testkit --test document_traceability plan_foundation_accounting_is_closed -- --exact` |

The complete plan_candidate target and document_traceability must also pass without filters.
The existing workspace all-targets and domain Doc-tests include these tests. Keep named logs.
Zero matches, ignored tests or historical executions cannot prove a current result.

### Broker foundation test registry

| ID | Obligation | Owner / evidence |
|---|---|---|
| `TEST-BROKER-FOUNDATION-001` | Pure bounded read, Resource ID/ordinal binding, independent trust, precedence, audit and non-authority; AC-109 and AC-110 | TASK-013 BROKER_FOUNDATION; command: `cargo test --locked --offline -p mengxia-testkit --test broker_foundation`; candidate compile-fail also requires `cargo test --locked --offline -p mengxia-plugin-security`; inherited workspace execution plus exact target/doctest logs required, not a new product PASS |
| `TEST-BROKER-ACCOUNTING-001` | Closed dependency/evidence/authority/route accounting; AC-111 | TASK-013 BROKER_FOUNDATION; command: `cargo test --locked --offline -p mengxia-testkit --test document_traceability broker_foundation_accounting_requires_dependencies_and_its_own_evidence -- --exact`; actual nonzero, unignored execution required |

### Reviewed native planned test registry

The pure contract mapping is executable as recorded below; remaining obligations
are planned, not PASS. Pure tests cannot stand in for later final-path acceptance.
Existing mappings remain intact.

| ID | Obligation | Owner / evidence |
|---|---|---|
| `TEST-REVIEWED-CONTRACT-001` | Fixed-size pure eligibility, exact digest/profile/tuple binding, invalid/expired/revoked/rollback cases and non-authority output | TASK-012 scoped foundation; contributes AC-104/AC-105/AC-106 only; command: `cargo test --locked --offline -p mengxia-testkit --test reviewed_native_admission`; inherited execution via TEST-BOOT-002 workspace all-targets, exact target logs required |
| `TEST-REVIEWED-ADMISSION-001` | Authenticated approval and independent local/Run authorization, managed artifact and update-denial integration | TASK-013 with TASK-012 custody and TASK-015 real Run integration; terminal AC-104/AC-105 only after composition |
| `TEST-REVIEWED-REVOCATION-001` | Durable current/expired/offline/rollback evidence and active lease cancellation/cleanup | TASK-013 plus TASK-015 real Run integration; terminal AC-106 |
| `TEST-REVIEWED-RUNTIME-001` | Real pre-initialization access denial, image/child ownership, supported limits, monitoring failure and joined cleanup | TASK-012 scoped profile; terminal AC-107 |
| `TEST-REVIEWED-RELEASE-001` | Capability-specific evidence and truthful residual-risk/strict-exclusion manifest | TASK-023; terminal AC-108 |


### MAINT-003 maintenance registry

Build-host ACL correction is DONE: PR #10 run 34739311995 and exact merged-main
632a2aac725001332fb8541806abe9cdcfcc65ee run 34739722410 each passed all 155 expected
obligations. BUILD_ACL_CORRECTION_ONLY authority is revoked; implementation/product
authority NONE. This does not certify CLT 27 or change any product/tool version.
Detailed evidence is in the plan's ACL correction completion record.

Historical 2026-09-13 separate BUILD_ACL_CORRECTION_ONLY start: correct build-host extended
ACL omission under existing TEST-MAINT3-ENV-001 / TEST-MAINT3-INSTALL-001 /
TEST-MAINT3-INTEGRATION-001, SEC-020 and retained AC-054. No new product obligation
or authority. No-ACL, deny-only and non-mutating allow ACLs remain supported;
mutating allow entries and unknown/oversized evidence are rejected conservatively.
Historical MAINT-003 DONE evidence below is not this correction's acceptance.

MAINT-003 is DONE under ADR-0016. Reviewed PR run 34731852394 and exact merged-main
run 34732388943 passed all 150 retained plus five new obligations. The historical
MAINT_003_TOOLCHAIN_ONLY start authority is revoked; current implementation and
product authority are NONE. Evidence and bounded security/host coverage are recorded
in the MAINT-003 plan §14. No task dependency or runtime requirement changes.

| Test ID | Verification obligation |
|---|---|
| `TEST-MAINT3-ENV-001` | Fresh safe environment observation, explicit pinned Rust, accurate preparation/compatibility/attestation distinctions and hostile input rejection |
| `TEST-MAINT3-INSTALL-001` | Official fixed tool bytes before execution, isolated atomic preparation, tamper/link/partial/concurrency/offline negatives and no ambient fallback |
| `TEST-MAINT3-CACHE-001` | Executable cold/hot native invalidation on environment change, unchanged incremental reuse, direct-Cargo limits and clean candidate evidence |
| `TEST-MAINT3-SECURITY-001` | Security-only Cargo updates, bounded source/event reporting, unresolved applicable events block acceptance, unknown coverage never reports full security PASS |
| `TEST-MAINT3-INTEGRATION-001` | Existing fast/full/supply/attested/second-UID obligations retained; scope/lifecycle/ignore integrity and observed performance without invented SLO |

### MAINT-002 maintenance registry

ADR-0015 defines native component versus complete aggregate evidence. All existing
task test obligations remain required. Draft suppression is not enabled.

| Test ID | Verification obligation |
|---|---|
| `TEST-MAINT2-COVERAGE-001` | Retained stable mappings and explicit equivalent groups; failure propagates to every associated ID; empty/unknown groups fail |
| `TEST-MAINT2-SUPPLY-001` | One full shared supply execution per aggregate; unavailable advisory and failed supply block acceptance; dedicated task assertions remain |
| `TEST-MAINT2-CI-001` | Fail-closed event/classification/job-result and checkout identity aggregation with unchanged privilege boundaries |
| `TEST-MAINT2-COMPAT-001` | Standalone and complete local command semantics; developer/attested distinction; no product or frozen-input changes |
| `TEST-MAINT2-LIFECYCLE-001` | Closed declarative version/state/evidence records, valid transitions and rejection of malformed/duplicate/over-broad authority |
| `TEST-MAINT2-PERF-001` | Observed baseline/candidate duration and execution counts without invented latency SLOs |
| `TEST-MAINT2-DRAFT-001` | Reserved obligation before enabling Draft suppression; currently NOT_ENABLED and not claimed PASS |

### 20.0.0 Post-TASK-009 maintenance test registry

ADR-0013 supplies the exact authority and evidence restrictions for this bounded
repository/toolchain correction. These IDs do not belong to TASK-010 and do not
change any completed task's registry.

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-MAINT-CI-001` | docs/code PR, main push, dispatch and weekly schedule select the exact fail-closed gates; one unconditional aggregate rejects failed/cancelled/unexpectedly skipped prerequisites | workflow regression matrix, least permissions, SHA-pinned actions and absence of `pull_request_target` |
| `TEST-MAINT-TOOLCHAIN-001` | developer compatibility accepts only safe contained Apple Xcode bundles while attested builds match the sole versioned manifest exactly | safe future-bundle and root/Application mode positives plus ownership/write/symlink/escape/manifest-tamper negatives |
| `TEST-MAINT-PROTO-001` | recorded protoc artifact regenerates the current descriptor byte-for-byte in an isolated temporary directory | artifact SHA-256, exact compiler/version/argv, descriptor comparison and ambient-compiler rejection |
| `TEST-MAINT-SUPPLY-001` | current advisory evidence is checked on code changes and weekly while dependency updates remain review-only | cargo-deny result, schedule mapping, Dependabot configuration and no auto-merge path |
| `TEST-MAINT-DOC-001` | ADR/findings/authority/completion stay synchronized without reopening completed tasks or authorizing TASK-010 | deterministic traceability and exact allowed/forbidden scope |

### 20.0 Stable TASK-001 test registry

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-BOOT-001` | pinned toolchain and locked Cargo metadata resolve | exact command, Rust/Cargo versions, exit status |
| `TEST-BOOT-002` | workspace format, check, Clippy and test gates pass with all targets/features | exact commands and exit status; no silent skip |
| `TEST-ARCH-001` | Cargo dependency-direction check passes allowed graph and rejects representative forbidden edge | positive and negative fixture/result |
| `TEST-NAME-001` | canonical naming and tracked-file hygiene check | checked inventory and zero unexpected matches |
| `TEST-SUPPLY-001` | locked source/license/advisory policy check, including unavailable-advisory behavior | policy version, database freshness/result or explicit UNVERIFIABLE failure |
| `TEST-DOC-001` | stable-ID definition/reference/range/task-lifecycle/dependency traceability check | deterministic repository command and zero unknown references, duplicate canonical definitions, malformed ranges or noncompliant active-task records |

The implementation may group these checks behind one repository-local command, but the output MUST report each TEST ID separately. Renaming a command does not rename or retire a TEST ID.

### 20.0.1 Stable TASK-002 test registry

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-TYPE-001` | property tests for UUIDv7 generation, marker separation and exact text/byte round trips | deterministic target, compile-fail marker fixture and generated-case result |
| `TEST-PARSE-001` | malformed, non-canonical, wrong-version, wrong-length, overflow, non-ASCII and parser-boundary inputs are rejected | positive/negative matrix and exit status |
| `TEST-TIME-001` | timestamp range/UTC/fractional precision and revision boundary/exhaustion behavior | min/max, subsecond and overflow cases |
| `TEST-ERROR-001` | full code-string round trip, unknown-code rejection, typed mapping and safe-display/redaction | every code/variant plus canary absence evidence |
| `TEST-ARCH-002` | accepted dependency/public-surface boundary and real typed-ID marker separation | metadata assertions and compile-fail result |
| `TEST-SUPPLY-002` | exact dependency/feature/lock/license/advisory delta under the fail-closed policy | versions/features, cargo-deny and unavailable-advisory evidence |
| `TEST-DOC-002` | TASK-002 stable registry/start/completion/current-state lifecycle traceability | deterministic positive and stale-current-state negative checks |

The TASK-002 command MAY group these checks, but output MUST identify each Test ID. Negative generation seams are private and deterministic; production uses only direct OS time/entropy and the stateless UUID builder. Existing TASK-001 tests remain mandatory and MUST NOT be weakened.

### 20.0.2 Stable TASK-004 test registry

The accepted TASK-004 supplement §10 supplies the exact positive/negative matrices,
crash points and evidence restrictions for this canonical registry.

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-SQLITE-004` | exact SQLite source/version/options/linkage and per-connection hardening | offline build/runtime assertions and forbidden fallback cases |
| `TEST-CONFIG-004` | pure resolved DTO/path/range/tightening validation before mutation | complete boundary matrix; explicit absence of production precedence claim |
| `TEST-BOOTSTRAP-004` | first-create, intent, metadata, ACL/inheritance/filesystem and cleanup-authority matrix | real APFS plus deterministic wrapper evidence |
| `TEST-PATH-004` | whole-prefix descriptor walk/revalidation, symlink/type/owner/mode/ACL and replacement cases | real arm64 macOS/APFS evidence and explicit root/same-eUID non-claim |
| `TEST-MIGRATION-004` | exact DDL/schema/checksum/order/singleton fresh/reopen/tamper behavior | transaction and complete schema allowlist results |
| `TEST-LOCK-004` | process exclusion, finite contention, missing/stale lock and authority identity | two-process and restart evidence |
| `TEST-QUEUE-004` | bounded writer/read admission, shutdown race, cancellation and joined lifecycle | cap boundaries and exact terminal-disposition matrix |
| `TEST-ERROR-004` | exact SQLite/config/ID/shutdown/invariant error mapping and redaction | every accepted primary/extended/fault class plus canary absence |
| `TEST-RECOVERY-004` | exact same-OS SIGKILL states and filesystem fault ordering | all supplement crash points; no power-loss PASS claim |
| `TEST-WAL-004` | WAL/SHM result matrix and deterministic multi-connection reset/checkpoint regression | fixed schedules and phase-specific checkpoint outcomes |
| `TEST-CORRUPTION-004` | deterministic database/WAL/schema/metadata corruption matrix | exact fail-before-admission results |
| `TEST-ARCH-004` | eighteenth-package/unsafe/FFI/SQLite-open/path-token/dependency boundary | positive metadata checks and required compile/lint negative fixtures |
| `TEST-SUPPLY-004` | developer/non-attested separation plus exact formal CI source/tool/path/digest/environment/owner evidence | arm64 `macos-26` attested job and complete synthetic rejection matrix |
| `TEST-DOC-004` | accepted supplement, ADR-0006, stable registry, task lifecycle and downstream graph agreement | deterministic positive and stale/blocked/range/unknown negative checks |

### 20.0.3 Stable TASK-003 test registry

The accepted TASK-003 supplement §§5–11 supplies the exact matrices and evidence
restrictions for this registry.

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-PROTO-001` | exact proto descriptor/package/field/reservation and reproducible regeneration | committed descriptor/digest plus formal compiler comparison |
| `TEST-FRAME-001` | bounded framing and descriptor-derived pre-decode depth/group validation | cap/depth/malformed/property matrix proving rejection order |
| `TEST-HANDSHAKE-001` | version, IDs, response, deadline, disconnect and terminal-close behavior | exact positive/negative protocol matrix |
| `TEST-IPC-MACOS-001` | same-UID success plus real second-UID OS denial and pre-frame server rejection | reviewed `macos-26` formal run and disposable-account cleanup proof |
| `TEST-ENDPOINT-003` | runtime marker/staging/socket authority, collision, crash recovery and shutdown ordering | real filesystem plus deterministic syscall-fault matrix |
| `TEST-CONFIG-003` | one-time layered source capture and typed boundary validation | precedence, malformed source and cap-boundary matrix before mutation |
| `TEST-AUTH-001` | server-derived ordinary Client only; actor/Admin spoof fails first | production graph and private negative seams |
| `TEST-CLI-001` | exact two-command grammar, output, exit status and signal lifecycle | real subprocess success/error/redaction/shutdown matrix |
| `TEST-ARCH-003` | exact dependency/public API and no DB/CAS/TCP/Admin/later-scope boundary | metadata/source/symbol checks with negative fixtures |
| `TEST-SUPPLY-003` | exact pinned proto/runtime/compiler/descriptor/license/advisory policy | offline locked build and formal regeneration evidence |
| `TEST-DOC-003` | accepted gate, stable registry, start/completion and evidence mapping | deterministic positive and stale/unsafe negative checks |

### 20.0.4 Stable TASK-005 test registry

The accepted TASK-005 supplement §§13 and its fixed KILL-005/FAULT-005 registries
supply the exact matrices and developer-versus-formal evidence rules.

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-CONFIG-005` | source-free typed config, path headroom, overlap, opaque config/authority binding and all cap/overflow failures before mutation | 1023-byte source, 937-byte Blob root, cap−1/cap/cap+1 and mismatch matrix |
| `TEST-NAMESPACE-005` | bounded TASK-004 completed-Library compatibility and exact Blob-root initialization prefixes | safe/unsafe `storage`, fourth-root-entry rejection, shutdown/reopen; retained full gate aggregated only once |
| `TEST-PATH-005` | descriptor/no-follow/APFS/UID/mode/ACL/device and exact-case authority | real APFS symlink/race/mount/case-alias matrix at root, both shards and final file |
| `TEST-SOURCE-005` | opaque stable source and non-mutation | truncate/grow/replace, stable hard link versus link/name mutation, zero-byte and ordinary race cases |
| `TEST-STREAM-005` | exact bounded stream and SHA-256 | vectors, expected mismatch, short/zero/EINTR I/O, one EOF probe and formal 1/10/100 GiB O(buffer) evidence |
| `TEST-CONTROL-005` | cooperative stop/deadline seam | every pre-admission/read/write/hash/pre-promote point and non-interruptible post-promote completion |
| `TEST-RESOURCE-005` | atomic logical/physical reservations and finite constants | concurrent remaining-byte reserve, ENOSPC/EDQUOT, checked-u128, 4096/4097 and fixed retry/name boundaries |
| `TEST-PROMOTE-005` | exact layout, full-sync trace and no-clobber publish/dedup | `NOREPLACE`, hostile existing canonical, exact rehash and no EXDEV fallback on real APFS |
| `TEST-LOCATION-005` | exact 85-byte local backend/locator and root-instance semantics | golden/parser checks plus same-inode rename and copied/recreated/cross-volume identity evidence |
| `TEST-RECOVERY-005` | every fixed same-OS crash and syscall-fault prefix | all KILL-005 and FAULT-005 symbolic IDs, exact restart namespace and no power-loss overclaim |
| `TEST-ORPHAN-005` | bounded observation/accounting without prior-process deletion | valid/invalid staging, recovery-required capacity and canonical orphan retry |
| `TEST-CONCURRENCY-005` | one-time admission and digest/reserve races | same/different digest, one winner, no oversubscription/second backpressure/deadlock |
| `TEST-ERROR-005` | exact variant/code/retry/static-display and redaction | every condition including cleanup-failed runtime closure; path/errno/digest/media canaries absent |
| `TEST-LIFECYCLE-005` | terminal caller ownership and joined shutdown/failure | control versus worker panic, channel loss, cleanup uncertainty and Library-lock lease lifetime |
| `TEST-ARCH-005` | exact files/dependencies/public surface and forbidden later scope | positive metadata/symbol checks and representative negative fixtures; no new unsafe/FFI |
| `TEST-SUPPLY-005` | exact existing dependency pins/features and offline policy | sha2 0.11.0, rustix 1.1.4, getrandom 0.4.3, cargo-deny and no ambient tool fallback |
| `TEST-DOC-005` | supplement/ADR/requirements/AC/TEST/lifecycle/downstream agreement | deterministic positive and stale/conflicting/range/unknown negative checks |

### 20.0.5 Stable TASK-006 test registry

The accepted TASK-006 supplement §11 supplies the exact positive, negative,
concurrency, fault and security matrices for this registry.

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-DOMAIN-006` | aggregate/value/state/cap invariants and marker separation | boundary/property plus compile-fail evidence |
| `TEST-MAPPER-006` | exact domain/row round trips and malformed row classes | complete typed conversion matrix |
| `TEST-MIGRATION-006` | immutable 0001 bytes/order, upgrade/reopen/rollback and 0000 preservation | digest and transaction evidence |
| `TEST-SCHEMA-006` | complete schema/table/index/FK/trigger/row allowlist | positive and corruption fixtures |
| `TEST-COMMAND-006` | exact port/binding plus external-vs-pure replay/reject/recovery | full command state matrix |
| `TEST-CONCURRENCY-006` | duplicate command, shared Blob, revision and shutdown races | deterministic concurrent evidence |
| `TEST-EVENT-006` | atomic state/outcome/events, allocator rollback/overflow and append-only denial | transaction and tamper evidence |
| `TEST-CUSTODY-006` | sole DurableBlob/single Member, shared Blob/distinct Asset and Location-only mutation | observable graph assertions |
| `TEST-ERROR-006` | exact variant/code/retry/static-display mapping and redaction | all mapped classes and canaries |
| `TEST-RECOVERY-006` | migration/transaction SIGKILL and statement fault prefixes | exact restart disposition |
| `TEST-LIFECYCLE-006` | receipt drop, panic, backpressure and joined shutdown/lock lifetime | bounded lifecycle matrix |
| `TEST-ARCH-006` | dependency/public surface/file scope and forbidden fixtures | positive graph plus negative checks |
| `TEST-SUPPLY-006` | locked/offline/minimal dependency policy and advisories/licenses/sources | developer/formal evidence |
| `TEST-DOC-006` | supplement/ADR/requirements/AC/TEST/lifecycle/downstream agreement | deterministic positive and stale negative checks |

### 20.0.6 Stable TASK-007 test registry

The accepted TASK-007 supplement v0.1.4 §13..§15 supplies the exact positive,
negative, concurrency, fault, crash and security matrices for this registry.

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-PROTO-007` | protocol 1.0 compatibility plus exact 1.1 descriptor/tags/depth/preflight/error envelope | committed descriptor and malformed-wire matrix |
| `TEST-CLI-007` | exact ingest grammar, raw source bytes, stable output/exit/redaction | local and subprocess evidence |
| `TEST-CONFIG-007` | secure external config and complete four-layer typed resolution | authority, precedence and boundary matrix |
| `TEST-AUTH-007` | server-derived real peer UID and absent authority fields | real/fake peer and non-disclosure negatives |
| `TEST-DIGEST-007` | versioned selector/request digest | golden vectors and per-field sensitivity |
| `TEST-INGEST-007` | complete copy-only normal flow | zero/bounded-large/expected-digest evidence |
| `TEST-SOURCE-007` | path/type/symlink/mutation/EOF source behavior | exact source-race matrix; source unchanged |
| `TEST-CUSTODY-007` | durable promote before graph and opaque Location | shared-Blob/distinct-Asset assertions |
| `TEST-COMMAND-007` | claim/replay/conflict/terminal/recovery and impossible-result closure | durable state matrix |
| `TEST-CONCURRENCY-007` | process-wide active binding and finite admission | deterministic barriers and exactly-one effect |
| `TEST-CANCEL-007` | deadline/disconnect/shutdown before and after promote | no detached work or broken Asset |
| `TEST-RECOVERY-007` | all sixteen KILL boundaries plus retained lower fault groups | exact restart disposition |
| `TEST-ROOT-007` | first root, same-inode rename and changed-instance fail closed | APFS plus bounded indexed preflight evidence |
| `TEST-ERROR-007` | exact code/static-message/retry/durable-state/envelope mapping | full allowlist and redaction canaries |
| `TEST-LIFECYCLE-007` | session ownership, joined shutdown, leaked-owner/fatal timeout | deterministic and subprocess wall-clock evidence |
| `TEST-ARCH-007` | dependency/public surface/file scope and forbidden later capability | positive graph plus negative checks |
| `TEST-SUPPLY-007` | locked/offline/minimal dependency policy | developer/formal advisories/licenses/sources evidence |
| `TEST-DOC-007` | proposal/ADR/spec/plan/AC/TEST/lifecycle/rebind alignment | deterministic positive and stale negative checks |
| `TEST-ENDTOEND-007` | real CLI→daemon→CAS→SQLite→response/replay | owner-only APFS end-to-end evidence |

### 20.0.7 Stable TASK-008 test registry

Accepted TASK-008 proposal v0.2.5 §§5–15 and ADR-0011 supply the exact positive,
negative, pagination, corruption, concurrency, fault, crash, observability and
security matrices for this registry.

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-PROTO-008` | retained exact protocol 1.1 fixtures plus current protocol 1.2 tags/reservations/descriptor/depth/preflight | committed source/descriptor/provenance hashes and compatibility matrix |
| `TEST-CLI-008` | exact status/verify/issues/inspect/list/materialize grammar, cursor/output/exit/redaction | parser and real subprocess evidence |
| `TEST-CONFIG-008` | log level and verify/materialize ceilings through four-layer resolution | every source, precedence and invalid pre-mutation boundary |
| `TEST-AUTH-008` | real peer UID and absent actor/Admin/tenant authority fields | retained same/second-UID and spoof-denial evidence |
| `TEST-CURSOR-008` | exact cursor formats, identities, ranges, checksums and schema bindings | golden, corruption, cross-operation and endpoint revalidation vectors |
| `TEST-QUERY-008` | bounded existing-index Asset/graph/Location query plans and malformed-row closure | bundled-SQLite plan assertions, maximum graphs and no temp/unbounded fallback |
| `TEST-PAGINATION-008` | creation-event and per-Member Location snapshot/keyset traversal | sparse/dense/concurrent/no-progress/gap/duplicate/omission matrix |
| `TEST-VERIFY-008` | normal metadata versus explicit deep byte verification and bounded reports | positive, cancellation, eviction, cap and truncation evidence |
| `TEST-CORRUPTION-008` | database/event/graph/backend/Blob/namespace corruption classification | exact typed result/runtime-effect matrix |
| `TEST-DESTINATION-008` | whole-prefix destination authority and no-clobber policy | APFS UID/mode/ACL/link/mount/case/replacement/non-Unicode matrix |
| `TEST-MATERIALIZE-008` | exact selection/digest/copy/sync/result/replay behavior | zero/large file, empty logical name, changed final and source-unchanged evidence |
| `TEST-RECOVERY-008` | every accepted materialize SIGKILL prefix and startup claim classification | same-OS subprocess plus deterministic syscall-order/failure traces |
| `TEST-CANCEL-008` | owned SQLite interruption and pre/post-publish operation cancellation | cause races, connection replacement and no-detached-effect evidence |
| `TEST-OBSERVABILITY-008` | closed log/event/metric fields, labels, updates, durations and redaction | exact registries, canaries, filtering, bounded queue/drop/overflow evidence |
| `TEST-HEALTH-008` | writer/recovery-gated readiness and typed degraded truth table | NOT_READY/READY, timeout/operator restart and AC-015 prerequisite seam |
| `TEST-ERROR-008` | exact safe code/message/retry/runtime-effect mapping | complete matrix and non-disclosure canaries |
| `TEST-LIFECYCLE-008` | joined workers/reports/sessions and Library-lock-last shutdown | normal/failure/panic/timeout evidence |
| `TEST-ARCH-008` | exact dependency/public/file/migration/authority boundary | positive source/metadata checks and forbidden-scope negatives |
| `TEST-SUPPLY-008` | locked/offline/no-new-dependency and retained platform/toolchain policy | developer/formal advisories/licenses/sources evidence |
| `TEST-DOC-008` | proposal/ADR/spec/plan/requirements/AC/TEST/lifecycle/authority agreement | deterministic positive and stale/blocked/scope negative checks |
| `TEST-ENDTOEND-008` | real CLI ingest→list→inspect→materialize→verify/status/replay | owner-only APFS end-to-end evidence |

### 20.0.8 Stable TASK-009 test registry

Accepted TASK-009 proposal v0.1.5 §§2–14 and ADR-0012 supply the exact positive,
negative, migration, replay, state-machine, pagination, concurrency, recovery,
observability and security matrices for this registry.

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-MIGRATION-009` | exact bytes/hash, clean/populated upgrade, retained manifest, immutable no-sidecar snapshot open, link-count/capacity/journal fault/SIGKILL matrix and offline restore | bundled SQLite, APFS, fault and subprocess evidence |
| `TEST-SCHEMA-009` | complete object/column/index/FK/trigger/partial-index allowlist, including Take source cardinality, and negative mutations | exact schema and corruption matrix |
| `TEST-OUTCOME-009` | every v1 result codec/golden/hash/operation-kind matrix, optional future result ID and strict legacy non-null IDs | golden vectors and negative decode/rehydration evidence |
| `TEST-REPLAY-009` | old and new exact replay/conflict/terminal outcomes across migration/restart | populated legacy and TASK-009 command matrix |
| `TEST-EVENT-009` | shared allocator, append-only, payload TLV/hash and event/aggregate matrix | exact event-order and tamper evidence |
| `TEST-DOMAIN-009` | Project/Subject/Work/Take values, immutability, caps and exhaustive transitions | unit/property and boundary tests |
| `TEST-JSON-009` | UTF-8/duplicate/depth/node/key/string matrix; exact i64/u64 callbacks, finite f64 strict endpoints, overflowing integer-to-f64 rejection, exponent/fraction boundaries, canonicalization and hash | parser/canonicalizer golden and negative vectors |
| `TEST-CONFIG-009` | four-layer timeout and shared reserve priority, identical Store/Blob typed values, bounds/error matrix and pre-namespace failure | resolver and pre-mutation integration evidence |
| `TEST-PROTO-009` | exact 16..30 request/response tags/messages/descriptor, AssetSummary version gating, cursor generation and immutable 1.0/1.1/1.2 compatibility | committed descriptor/source/provenance fixtures |
| `TEST-CLI-009` | every exact proposal §7.2 semantic command/query grammar, stdout bytes, bounded output, redaction and stable prior help | parser and real subprocess evidence |
| `TEST-AUTH-009` | peer-derived owner, actor/Admin denial and complete cross-Project context negatives | same/second-UID and spoof/cross-scope evidence |
| `TEST-PROJECT-009` | create/revise/current pointer/overflow/replay atomicity | store/app/API positive and failure matrix |
| `TEST-SUBJECT-009` | global create/list and shared cross-Project reference semantics | store/app/API positive and failure matrix |
| `TEST-WORK-009` | create/revise/relationship/immutable spec and code uniqueness | store/app/API positive and failure matrix |
| `TEST-TAKE-009` | create, every legal/illegal edge, explicit supersede, terminal reopen and reason | exhaustive transition and persistence matrix |
| `TEST-ASSET-LIFECYCLE-009` | revision API plus retire/restore, no byte/custody side effect | graph/lifecycle API and custody regression evidence |
| `TEST-CONCURRENCY-009` | duplicate command, expected revision, ordinal, selected-Take and shutdown races | deterministic barriers and exactly-one outcome |
| `TEST-PAGINATION-009` | TASK-008 v1 rejection/v2 vectors, 0002-bound new cursors, concurrent commits/mutations, at-most-two outgoing Take edges, byte cap and query plans | golden cursor, mutation and bundled-SQLite plan evidence |
| `TEST-CORRUPTION-009` | typed rows, pointer/sequence/relationship/result/event/hash corruption | exact fail-closed reopen/runtime matrix |
| `TEST-RECOVERY-009` | exact migration/pure-transaction restart outcomes; no durable pure CLAIMED row | fault and SIGKILL boundary evidence |
| `TEST-ERROR-009` | precedence, static safe message/retry action and redaction canaries | complete typed mapping and non-disclosure matrix |
| `TEST-OBSERVABILITY-009` | closed labels/events/durations and metadata/reason exclusion | exact registries and redaction canaries |
| `TEST-LIFECYCLE-009` | bounded writer/read admission, disconnect/deadline/panic/join/shutdown | deterministic lifecycle and wall-clock evidence |
| `TEST-ARCH-009` | dependency/file/public surface; no generic CRUD/Admin/CAS/unsafe/later-task edge | metadata/source positive and forbidden-scope negatives |
| `TEST-SUPPLY-009` | exact JSON dependency features/MSRV/license/advisory/offline lock evidence | locked metadata and supply gates |
| `TEST-DOC-009` | proposal/ADR/spec/plan/review/intake/AGENTS/AC/TEST/file-scope agreement | deterministic positive and stale/blocked/scope negatives |
| `TEST-ENDTOEND-009` | CLI → authenticated daemon → app → store → restart/replay for every operation family | owner-only APFS end-to-end evidence |

### 20.0.9 Stable TASK-010 foundation test registry

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-MANIFEST-010` | exact schema identity/draft/object closure, runtime-offline validation with formats explicitly disabled, one deterministic MANIFEST_INVALID schema/semantic result, typed fields, boundaries and canonical golden bytes | independent canonical vectors, external-ref denial, malformed JSON-number corpus (`+1`, `01`, `.1`, `NaN`, `Infinity`, malformed exponent) and valid-JSON/non-V1 number corpus (`-1`, `-0`, `1.0`, `1e0`, `1e999`, integer greater than `u64::MAX`) with exact error classes |
| `TEST-PACKAGE-010` | PackageDigest covers every accepted byte; tamper fails without execution or mutation | independent digest vectors and no-effect negative test |
| `TEST-DEPENDENCY-010` | declaration identity, exactly one entrypoint, caps and absence of path, URI, command, argument, environment or shell fields | complete field/count/arithmetic boundary matrix |
| `TEST-DIFF-010` | total mixed-change lattice returns typed/sorted evidence only, including identity mismatch and the exact 193-entry V1 bound | exhaustive precedence and no-grant/no-state assertions |
| `TEST-PUBLISHER-010` | spoofed publisher text creates no trust | same-label/different-digest negatives |
| `TEST-BOUNDS-010` | exact byte/depth/node/decoded-string/count definitions, checked-arithmetic limits and parser-independent JSON-number syntax/range classification | cap-1/cap/cap+1 plus exact malformed-versus-MANIFEST_INVALID numeric boundary cases |
| `TEST-ARCH-010` | package/security dependency is one-way and runtime/infrastructure imports are forbidden | Cargo metadata and source-boundary negatives |
| `TEST-SUPPLY-010` | exact production/test manifest edges retain 117 packages and add the frozen 40 registry packages/checksums with no resolver/network feature, call runtime-offline validation and pass the per-crate MIT-0 plus narrowly audited deny policy offline | manifest-edge, lock-hash, feature/checksum/license-exception/advisory/source/bans evidence |
| `TEST-DOC-010` | proposal/ADR/spec/plan/review/intake/AGENTS/AC/TEST/file scope agree | deterministic positive and stale/authority negatives |

### 20.0.10 Stable TASK-011 private-protocol test registry

| Test ID | Verification obligation | Required evidence |
|---|---|---|
| `TEST-PROTO-011` | exact source/descriptor/provenance/package/tag/reservation/generation hashes and frozen golden messages | pinned protoc regeneration plus descriptor/source and generated-type inspection |
| `TEST-WIRE-011` | reject unknown/reserved/duplicate/nonminimal/wrong-wire/group/depth/truncated wire input before generated decode | complete closed-scanner corpus with no retained rejected bytes |
| `TEST-AUTHORITY-011` | private descriptor and Rust graph cannot represent/import Core/Admin/actor/DB/CAS/path/Credential authority | descriptor symbol/field negatives plus public/dependency surface inspection |
| `TEST-BOUNDS-011` | every numeric cap invalid/cap-1/cap/cap+1, exact checked aggregate accounting, depth 1 rejection and depth 2 valid handshake | deterministic boundary matrix with no eager aggregate allocation |
| `TEST-QUEUE-011` | full inbound/outbound queues apply backpressure with no drop, unbounded side buffer or blocked-send collection | controlled producer/consumer scheduling and restored-capacity evidence |
| `TEST-STDERR-011` | concurrent 8192-byte scratch drain, inclusive lifetime cap and first-excess termination; raw diagnostics are discarded | cap-1/cap/cap+1 and safe Display/Debug/log scan |
| `TEST-DEADLINE-011` | end-to-end handshake/request/shutdown budgets include pending admission/write/flush/read/validation and resolve cancellation races once | paused/deterministic clock plus partial-write closure evidence |
| `TEST-LIFECYCLE-011` | permit/open, sequence, EOF, legal/invalid failure, shutdown and caught-panic matrix; driver/request drop and caller-owned abort/await restore endpoints and permits | structured lifetime matrix without a detached TASK-011 task |
| `TEST-HOSTILE-011` | every closed fake action executes through one real sequential test child and is boundedly killed/reaped | real OS streams, one-live-child guard and cleanup-on-failure evidence |
| `TEST-ARCH-011` | exact normal/build/dev Cargo edges and forbidden production symbols/dependencies | metadata/source positives and mutation negatives |
| `TEST-SUPPLY-011` | current protected graph plus frozen TASK-010 lock fixture retain exact version/feature/source/license/advisory and pinned descriptor provenance | locked offline graph, no-new-third-party and shared supply evidence |
| `TEST-DOC-011` | accepted proposal/ADR/spec/plan/review/intake/AGENTS/AC/TEST/file scope/start record/version data agree | positive activation plus stale BLOCKED/NONE, premature DONE and over-broad authority negatives |

| Test layer | Must test | Mock/fake policy | Real dependency policy |
|---|---|---|---|
| Unit | value objects, invariants, transitions, error mapping | no I/O | none |
| Application | command idempotency, policy, transaction orchestration | in-memory ports/fake clock | none |
| Database | migrations, FKs, indexes, writer queue, conflicts, corruption | temporary real SQLite | real bundled SQLite required |
| Storage | streaming, fsync/promote, source races, disk failure | fault-injection filesystem where possible | real filesystem required |
| API/IPC | framing, versioning, auth boundary, oversized frames | fake peer | real UDS/Named Pipe per CI OS |
| Plugin contract | manifest, protocol, lifecycle, artifact proposal | fake normal/hostile Plugin | no commercial Provider required |
| Sandbox security | HOME/DB/CAS/network/IPC/process/resource escapes | hostile fixture must not be mocked | real OS enforcement backend required |
| Provider contract | state/error/idempotency/collect mappings | protocol fake server/CLI first | real Provider sandbox only in opt-in secured CI |
| Recovery | crash points and durable reconciliation | deterministic kill/fault hooks | real DB/storage/processes |
| Migration | upgrade from every supported schema, checksum failure | fixture snapshots | real migration engine |
| Performance | metadata latency, WAL, media throughput/peak RAM, recovery cost | generated data allowed | representative hardware profile required |
| End-to-end | ingest→work→recipe→run→collect→review→verify | reference adapters | one opt-in test per selected real Provider |

### 20.1 Mandatory hostile-plugin suite

The fixture MUST attempt:

1. read HOME, `.ssh`, `.aws`, browser profiles;
2. open Library SQLite and CAS directly;
3. read another Run staging;
4. connect arbitrary Internet, loopback, private, link-local and metadata endpoints;
5. bypass Network Broker with raw socket;
6. connect Client/Admin endpoint;
7. spawn undeclared executable/shell or escape with child process;
8. exhaust CPU、RAM、processes、handles、disk/log/frame queues;
9. send oversized/malformed Protobuf;
10. use expired/revoked/stolen cross-run lease;
11. load wrong-digest RuntimeDependency;
12. download and execute undeclared remote code;
13. request raw static Credential;
14. inject instructions into Agent-visible output.

Security acceptance is based on enforcement, not whether a model notices malicious text.

### 20.2 Architecture tests

CI MUST inspect Cargo metadata and fail forbidden dependency edges. Proto and SQLite row types MUST NOT appear in public domain APIs. A new Provider adapter MUST pass the common ProviderPort contract without changing domain crates.

### 20.3 Fuzz/property tests

Fuzz framing, Protobuf decode, JSON Schema limits, Manifest, recipe DAG, path normalization, Provider error payloads and event deserialization. Property-test UUID/digest round trips, state-machine legal transitions and idempotency canonicalization.

## 21. Edge Cases

| Case | Required behavior |
|---|---|
| empty/null product request | TASK-007 rejects missing/null source by typed validation before side effect; TASK-005 deliberately accepts a selected stable zero-byte regular file as a valid primitive SHA-256 blob |
| duplicate command | return same result; mismatched payload → conflict |
| duplicate bytes | Blob dedup only; do not merge Asset |
| concurrent revision | `expected_revision` conflict; no last-write-wins |
| source changes during ingest | abort with typed error; no canonical registration |
| crash at any ingest boundary | orphan allowed; broken canonical reference forbidden |
| Provider unavailable | bounded retry/circuit; Run remains recoverable |
| malformed Provider response | retain redacted diagnostic; do not register output |
| webhook with no accepted adapter contract | no listener exists; reject/disable capability |
| stale/duplicate accepted webhook | verify signature/time, dedup, treat as observation; inspect if state conflict |
| out-of-order accepted webhook | monotonic/reconciled state; never regress terminal truth blindly |
| pagination interrupted | persist safe cursor only if Provider contract guarantees it; resume idempotently |
| timeout after submit | `SUBMISSION_UNKNOWN`; reconcile before retry |
| partial output set | register only verified artifacts; Job state records partial collection and policy |
| cancellation race with success | inspect Provider; preserve both request and final observation |
| credential rotation mid-run | old lease invalidated/re-evaluated; no secret in provenance |
| clock skew | use Core clock for lease validity; bounded skew policy; Provider timestamp retained raw |
| storage root moved | same-inode rename preserves the TASK-005 backend ID and locator; TASK-007 fails closed without rewrite on copied/recreated/cross-volume identity. TASK-008 may verify/report only; a future rebind requires an explicit Admin-gated command after OQ-010 |
| missing Provider Plugin | project opens/read/audit; execution unavailable with typed reason |
| revoked Plugin during recovery | no execution; `SECURITY_BLOCKED/REVIEW_REQUIRED` |
| disk full during staging/logging | bounded failure; no DB registration; audit if security-relevant |
| symlink swap/path traversal | stable handles/root confinement; deny |
| DNS rebinding/redirect | resolve and reauthorize every target/hop |
| Plugin child escape | same sandbox policy inherited; conformance test must prove |
| unknown extension fields | preserve safe namespaced data; unknown security field fails closed |

## 22. Migration & Compatibility

### 22.1 Schema migration

- Migration filenames MUST be monotonic, e.g. `0001_library_assets.sql`.
- Merged migration bytes are immutable; checksum mismatch MUST stop startup before mutations.
- Before a destructive migration: snapshot → verify snapshot → migrate → verify schema/invariants.
- Rollback is restore-from-verified-snapshot plus previous binary; reverse SQL migration is not assumed.
- Core migration MUST not execute third-party Plugin code.
- Plugin extension data MUST be opaque-preserved when adapter is missing.

### 22.2 Protocol compatibility

- Proto package version is part of namespace; field numbers are never reused.
- Handshake MUST negotiate supported protocol range and reject incompatible peers with typed error.
- JSON contracts use explicit versions; incompatible changes produce new version, not in-place mutation.
- Public breaking changes MUST be labeled `BREAKING CHANGE` in ADR and release notes.

### 22.3 Naming migration

Canonical project、crate、binary、protocol and environment identifiers are `MengXia` / `mengxia` / `MENGXIA_*`. Historical identifiers MUST NOT be introduced into new code. If an imported artifact contains historical identifiers, a migration tool MAY read them but MUST write canonical identifiers and record the mapping in migration provenance.

### 22.4 Rollout and feature gates

- Provider adapters remain disabled until Secret/Egress gates pass.
- Third-party Native Plugin feature is enabled per platform only after hostile conformance passes for the exact sandbox backend/version.
- Experimental adapter/schema behavior MUST use explicit feature flags and MUST NOT weaken security defaults.
- Feature flag removal requires tests for both upgrade paths.

## 23. Conflicts

### `CONFLICT-001` Process separation vs security containment

Historical strict-mode resolution below remains valid for SANDBOX_ONLY. ADR-0021
adds the explicit §0.8 reviewed-profile exception; it still does not treat process
separation or review as filesystem/network isolation or hard memory enforcement.

```text
CONFLICT:
Source A: early architecture treated out-of-process + sanitized environment + Broker/allowlist as a sufficient V1 third-party Plugin boundary.
Source B: later verified architecture and security research establish that process/VM/API shaping is not a hostile-code security boundary.
Recommended canonical decision: Source B; third-party Native Plugin is sandbox-or-deny.
Reason: otherwise Plugin can directly access host filesystem/network/processes and bypass Broker.
Impact: sandbox/IPC/security conformance moves before real third-party Plugin, Provider secret or asset egress.
Status: RESOLVED / CONFIRMED.
```

### `CONFLICT-002` Security research interface shapes

```text
CONFLICT:
Source A: current frozen architecture confirms security properties but does not freeze exact SandboxEvidence, CapabilityLeaseRecord or ApprovalTicket fields.
Source B: later security research proposes concrete caller-bound records and enforcement evidence.
Recommended canonical decision: adopt SandboxEvidence and caller-bound CapabilityLeaseRecord as PROPOSED V1 default; keep ApprovalTicket outside V1 until an approval workflow is implemented.
Reason: the properties are necessary, but exact wire/storage shapes have not been explicitly accepted as frozen.
Impact: TASK-012/TASK-013 may implement proposed shapes; changes require ADR before public contract freeze.
Status: PARTIALLY RESOLVED / PROPOSED.
```

### `CONFLICT-003` Official CLI priority

```text
CONFLICT:
Source A: early provider research prioritized an official CLI categorically.
Source B: latest architecture requires official + machine-readable + recoverable + stable interface first, independent of CLI/HTTP/RPC transport.
Recommended canonical decision: Source B.
Reason: transport does not guarantee reliability, security or recoverability.
Impact: Provider selection occurs in TASK-017 and may choose CLI, HTTP or local/hybrid interfaces.
Status: RESOLVED / CONFIRMED.
```

### `CONFLICT-004` Default Blob root versus completed Library namespace

```text
CONFLICT:
Source A: configuration fixes the default Blob root at `<library_root>/storage`.
Source B: completed TASK-004 accepts and revalidates only `.mengxia.lock + library.sqlite3` in the canonical Library root.
Recommended canonical decision: ADR-0007; TASK-005 may add one exact descriptor-verified `storage` directory only beside the completed canonical state, while all bootstrap/recovery states and unknown names remain fail closed.
Reason: moving the default would break the accepted configuration contract; making TASK-004 enumeration generally permissive would weaken established authority.
Impact: TASK-005 implemented the bounded namespace compatibility refactor while retaining TASK-004 regression evidence. The exact implementation commits `88e7b3413db5607651f2c842f6d0c1f03d513968` and `f516faafe50707b88f51f25c03be07f917f8943f` passed reviewed `macos-26` formal CI run `33073580258`; TASK-004 remains DONE and no later-task authority was granted.
Status: RESOLVED / CONFIRMED BY ADR-0007 / IMPLEMENTED / VERIFIED.
```

## 24. Open Questions

Items have the explicit status below; an open portion is not implicit authorization
to invent an answer. Platform-dependent decisions are scoped by edition under §0.6.

| ID | Status | Question | Why it matters | Affected components | Recommended default if unanswered | Blocking |
|---|---|---|---|---|---|---|
| `OQ-001` | `PARTIALLY ACCEPTED / ADR-0004 / ADR-0019` | macOS and Ubuntu editions are accepted; which exact OS/architecture/kernel/filesystem tuples qualify for each release? | Determines platform adapters and CI matrix | platform-fs, platform-sandbox, plugin-host, release | retain arm64 macOS foundation evidence; Ubuntu requires its own foundation gate; independent release timing, no implied Native support | YES before each edition's platform/release claim |
| `OQ-002` | `OPEN DECISION / PER EDITION` | What exact sandbox backend/version and network baseline are accepted for each edition? | Security property depends on enforcement | sandbox, security tests | fail closed; no third-party Native support; macOS blocker does not decide Ubuntu feasibility | YES for each edition's TASK-012 |
| `OQ-003` | `ACCEPTED / ADR-0003` | Rust/MSRV 1.98.0 and bundled SQLite 3.53.4 source/options/checksum | Reproducibility and recovery/security fixes | toolchain, store | exact evidence and assertions are normative in ADR-0003 | CLOSED for TASK-001/TASK-004 |
| `OQ-004` | `OPEN DECISION` | Which Credential store backend is V1 canonical? | Real Provider integration cannot safely proceed without it | secret broker, config | OS-native secret store behind port; no plaintext file | YES before TASK-016 |
| `OQ-005` | `OPEN DECISION` | Which concrete CLI/HTTP/Local-Hybrid Providers are V1 validation targets? | Adapter implementation and real tests | plugins, provider docs | select via TASK-017 ADR; do not bind domain code | YES before TASK-018 |
| `OQ-006` | `PARTIALLY ACCEPTED / ADR-0005 / ADR-0017` | Foundation and TASK-011 private protocol/log/session caps are accepted; what production Plugin process-tree/sandbox, Provider and later performance environment/SLO caps apply? | DoS resistance and performance acceptance | config, runtime, CI | do not guess later caps; latency/throughput SLOs remain TBD until measurement | CLOSED for TASK-002..TASK-005 and TASK-011; YES for TASK-012/TASK-016 and release |
| `OQ-007` | `DIRECTION ACCEPTED / ADR-0021` | Reviewed third-party admission uses distinct REVIEWED_NATIVE, never blanket TRUSTED_NATIVE | explicit weaker memory guarantee with retained boundaries | policy, UX/admin, admission | implementation disabled until profile/admission gates; unknown or unreviewed deny | CLOSED for direction; applicable implementation gates remain |
| `OQ-008` | `OPEN DECISION` | What retention policy applies to events, audits, orphan staging and Provider raw observations? | Storage growth, auditability, privacy | store, ops | preserve domain/security events; bounded/redacted raw operational payload; configurable orphan cleanup | YES before production retention policy |
| `OQ-009` | `OPEN DECISION` | What is the exact rights/data-classification schema? | Egress and clearance depend on it | security, rights, UI/CLI | deny cloud processing when classification unknown for sensitive assets; record UNKNOWN | NO for early ingest; YES before real egress |
| `OQ-010` | `DEFERRED / ADR-0004 / PER EDITION` | What mechanism on each edition proves Admin authority/user presence and binds a short-lived Admin PrincipalContext? | A second socket alone cannot prevent ordinary Client privilege escalation | IPC, admin, plugin install/grants, credentials, destructive ops, future storage-root rebind | Admin-sensitive operations are disabled; never accept caller role/actor fields; no cross-edition authority inference | NOT blocking TASK-010 foundation or TASK-011; YES before TASK-013/TASK-016/TASK-022 privileged flows or any storage-root rebind |

## 25. Known Unknowns / Information Gaps

| Missing information | Impact | Safe assumption | Must confirm before |
|---|---|---|---|
| TASK-004、TASK-003、TASK-005、TASK-006 与 TASK-007 的实现、完整 gate 及 reviewed formal CI 已通过 | 后续 task 必须保持 opaque owner/lock、peer UID、runtime endpoint、bounded handshake、opaque custody/capacity/durability、typed domain/command/event authority 与 copy-only ingest boundaries | TASK-007 exact accepted supplement v0.1.4；当前 authority `NONE`；TASK-008+ 保持各自 gate | every later owning task |
| No benchmark/reference hardware | numeric SLOs cannot be credible | instrument everything; use bounded configurable limits | production release |
| Dual-edition direction accepted by ADR-0019; only arm64 macOS foundation has implementation evidence; Ubuntu tuple and both sandbox release matrices remain unqualified | edition-specific platform and Plugin promises need evidence | fail closed per unsupported capability/platform; independently qualify Ubuntu foundation and each backend | each edition's foundation, TASK-012 and release claim |
| No canonical secret-store/Admin-auth selection | cannot connect real Credentials or authorize install/grants/destructive actions safely | Admin disabled; no real Credential/Provider integration; pure TASK-010 foundation remains possible | TASK-013/TASK-016/TASK-022 as gated by OQ-004/OQ-010 |
| Provider official interface versions not frozen | commands/auth/state may change | verify current official docs/CLI help during TASK-017 | adapter implementation |
| Product SQL prefix through immutable `0001_library_assets` is approved and implemented; later schema is task-owned | later migrations still require complete review before first apply | preserve applied 0000/0001 bytes; add only forward migrations in their owning tasks | TASK-009 before immutable `0002` merge and each later migration owner |
| Audit/retention/privacy durations absent | operational storage and compliance behavior uncertain | retain canonical events; redact and bound raw payloads | production policy |

## 26. Decision Register

| ID | Decision | Status | Why | Alternatives rejected | Implementation consequences |
|---|---|---|---|---|---|
| `DEC-001` | Project canonical name is 梦夏 / MengXia | `CONFIRMED` | explicit project instruction | historical identifiers | all new identifiers use canonical name |
| `DEC-002` | Core owns identity; Agent is external Client | `CONFIRMED` | Provider/Agent replaceability | Agent owns DB/identity/secrets | Agent uses semantic API only |
| `DEC-003` | Asset、Revision and Blob are distinct | `CONFIRMED` | logical vs creative vs byte identity | Asset=hash/file; candidate=revision | dedup only at Blob |
| `DEC-004` | Three graphs remain separate | `CONFIRMED` | avoid Work/Asset/Execution semantic pollution | one overloaded object graph | typed relationships connect them |
| `DEC-005` | Recipe is versioned Capability DAG | `CONFIRMED` | Provider-neutral orchestration | hook order; Provider-specific recipe | resolver chooses Plugin/Provider |
| `DEC-006` | State + Events + Projections, not pure event sourcing | `CONFIRMED` | recovery/query practicality | pure event sourcing; mutable state without events | mutation/event same transaction |
| `DEC-007` | Rust/Tokio/SQLite/proto3/JSON Schema/Cargo workspace for V1 | `CONFIRMED V1` | security, stability, performance | convenience-first stack; shared mutable schema types | architecture dependency rules |
| `DEC-008` | Active SQLite local; Blob storage extensible | `CONFIRMED` | WAL reliability | active DB on NAS/shared folder | reject non-local metadata DB |
| `DEC-009` | official + machine-readable + recoverable + stable interface first | `CONFIRMED` | transport neutrality | official CLI always wins; API always wins | Provider selection gate |
| `DEC-010` | third-party Native Plugin sandbox-or-deny | `CONFIRMED` | hostile-code containment | process/VM/Manifest-only boundary; silent fallback | fail closed on unsupported OS |
| `DEC-011` | Trust non-transitive; ProjectTrust != PluginTrust | `CONFIRMED` | least privilege | inherited publisher/dependency/project trust | independent policy matrix |
| `DEC-012` | Client/Admin/Plugin/Broker IPC are separate authority domains | `CONFIRMED` | same-user Plugin is untrusted | one public same-user endpoint | private inherited Plugin channels |
| `DEC-013` | SandboxEvidence and caller-bound lease record are default shapes | `PROPOSED` | latest security research | bearer lease string; configured sandbox assumed present | ADR allowed before public freeze |
| `DEC-014` | V1 validates CLI、HTTP、Local/Hybrid and FFmpeg classes | `CONFIRMED CLASS` | prove abstraction | maximize Provider count | concrete Providers remain open |
| `DEC-015` | V1 has no UI and no own Agent loop | `CONFIRMED` | scope control | UI-first/business logic in client; embedded Agent authority | CLI/Core API complete all actions |
| `DEC-016` | V1 is a single-Library, single-local-owner trust domain; Project is not a tenant | `CONFIRMED V1` | scope and identity clarity | partial multi-tenant filtering; Project-owned global identity | no multi-tenant deployment claim; Project policy remains explicit |
| `DEC-017` | Caller-supplied actor identity is forbidden; PrincipalContext is channel-derived | `CONFIRMED` | prevent spoofing and false audit attribution | trust envelope actor field | proto field reserved; auth fails closed |
| `DEC-018` | Initial IngestAsset vertical slice is copy-only | `CONFIRMED V1` | Managed custody and non-destructive source behavior | ambiguous adopt/reference modes | later modes require separate contract/ADR |
| `DEC-019` | Safety caps block the task that consumes them; performance SLOs remain measurement-derived | `CONFIRMED` | boundedness is correctness/security, not tuning | unbounded/TBD implementation | incremental OQ-006 gates |
| `DEC-020` | Foundation pins Rust/MSRV 1.98.0 and bundled SQLite 3.53.4 from verified official artifact | `CONFIRMED V1` | new repo has no legacy MSRV; WAL store requires fixed SQLite | system/Android SQLite; affected versions; floating stable alias | exact toolchain/source/options/checksum assertions |
| `DEC-021` | arm64 macOS is the initial foundation platform; ordinary Client uses channel-derived peer UID; Admin remains disabled | `CONFIRMED V1 FOUNDATION` | concrete safe progress without inventing Admin elevation or sandbox claims | caller actor; second-socket-is-Admin; cross-platform claim | TASK-004 creates durable owner/lock context before TASK-003 consumes it; privileged flows remain gated |
| `DEC-022` | Foundation frame/DB/stream/concurrency/staging caps use ADR-0005 values | `CONFIRMED V1 FOUNDATION` | boundedness before benchmarks | unbounded or magic implementation | cap validation and boundary tests; later caps stay open |

## 27. Risks and Required Decisions

| Risk ID | Risk | Likelihood | Impact | Mitigation / gate |
|---|---|---:|---:|---|
| `RISK-001` | sandbox backend provides partial/self-reported enforcement | medium | critical | SandboxEvidence + hostile suite + fail closed |
| `RISK-002` | static Provider key enters untrusted Plugin | medium | critical | Level A/B preferred; Level C deny for SANDBOX_ONLY |
| `RISK-003` | uncertain submit causes duplicate paid generation | high | high | durable idempotency/external ID; SUBMISSION_UNKNOWN reconcile |
| `RISK-004` | SQLite on unreliable/network FS corrupts metadata | medium | critical | startup path validation; local metadata only |
| `RISK-005` | Provider fields leak into Core model | high | high | namespaced extensions + adapter contract tests |
| `RISK-006` | large media exhausts RAM or queues | medium | high | streaming, bounded pools/queues, quotas |
| `RISK-007` | prompt/Plugin output drives sensitive sink | high | critical | deterministic Core authorization independent of model |
| `RISK-008` | project naming drift reappears in packages/protocols | medium | medium | architecture/name lint; canonical namespace only |
| `RISK-009` | spec outruns nonexistent repository | high | medium | tasks start with bootstrap; distinguish PROPOSED vs actual |

## 28. Source Register

The specification synthesizes, rather than copies, the Project materials below. Historical project naming present in source artifacts is intentionally omitted from canonical text.

| Source ID | Material | Date | Role / authority |
|---|---|---|---|
| `SRC-001` | 总体架构与 V1 实施母规范 v0.2 | 2026-08-19 | latest frozen architecture/security-revised baseline |
| `SRC-002` | 总体架构与 V1 实施母规范 v0.1 | 2026-08-18 | earlier baseline; useful only where not superseded |
| `SRC-003` | Plugin Security Architecture 最终研究规范 | 2026-08-20 | Deep Research; security evidence and proposed refinements |
| `SRC-004` | 插件安全规范深度验证与实施基线 | 2026-08-20 | latest security validation; proposed next-version details |
| `SRC-005` | 图片/视频生成 CLI 平台汇总（修订版） | 2026-08-16 | Provider/CLI landscape and official links |
| `SRC-006` | 官方图片/视频生成 CLI 平台汇总（筛选版） | 2026-08-16 | narrower earlier provider screening; superseded where classification conflicts |
| `SRC-007` | Project chats and Project Instructions | through 2026-08-20 | explicit scope、name、quality and implementation constraints |

### 28.1 Important external primary references retained from research

Security-sensitive references in this subsection were rechecked against the linked official documentation on 2026-08-20. A link records evidence provenance; it does not freeze a third-party product's behavior or substitute for exact-version conformance tests.

- [VS Code Extension runtime security](https://code.visualstudio.com/docs/configure/extensions/extension-runtime-security)
- [VS Code Workspace Trust](https://code.visualstudio.com/docs/editing/workspaces/workspace-trust)
- [Chrome Extension permissions](https://developer.chrome.com/docs/extensions/develop/concepts/declare-permissions)
- [Chrome Extension permission warnings](https://developer.chrome.com/docs/extensions/develop/concepts/permission-warnings)
- [Chrome Manifest V3](https://developer.chrome.com/docs/extensions/develop/migrate/what-is-mv3)
- [Linux Landlock](https://docs.kernel.org/userspace-api/landlock.html)
- [Linux cgroup v2](https://docs.kernel.org/admin-guide/cgroup-v2.html)
- [Microsoft AppContainer isolation](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation)
- [Microsoft Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects)
- [Microsoft Named Pipe Security](https://learn.microsoft.com/en-us/windows/win32/ipc/named-pipe-security-and-access-rights)
- [Apple App Sandbox file access](https://developer.apple.com/documentation/security/accessing-files-from-the-macos-app-sandbox)
- [VS Code MCP sandbox configuration](https://code.visualstudio.com/docs/agents/reference/mcp-configuration)
- [VS Code Agent security and sandbox scope](https://code.visualstudio.com/docs/agents/security)
- [Windows application isolation overview](https://learn.microsoft.com/en-us/windows/security/book/application-security-application-isolation)
- [The Update Framework security](https://theupdateframework.io/docs/security/)
- [Sigstore Cosign verification](https://docs.sigstore.dev/cosign/verifying/verify/)
- [SLSA specification](https://slsa.dev/spec/v1.2/)
- [OpenAssetIO](https://openassetio.github.io/)
- [OpenTimelineIO](https://opentimelineio.readthedocs.io/)
- [SQLite Write-Ahead Logging, including WAL-reset bug and fixed versions](https://sqlite.org/wal.html)

Provider-specific links from `SRC-005` are inputs to `TASK-017`, not frozen adapter contracts. Codex MUST verify them against current official documentation before implementation.

## 29. Instructions for Codex

1. Follow [the repository entry](../../AGENTS.md) and [ADR-0024](adr/ADR-0024-development-workflow.md).
   Before architecture or implementation changes, read this contract (§0 and §29), the affected
   requirements, dependencies, acceptance criteria and tests. Check all applicable decisions,
   open blockers and task gates. For high-impact changes, review all five core documents in order.
2. Treat this file as the current primary Source of Truth.
3. Do not change a `CONFIRMED` decision without an accepted ADR.
4. If repository reality conflicts with this specification, record the conflict before changing either.
5. Do not expand scope because a different design appears more elegant.
6. Prefer the smallest local, testable change that preserves boundaries.
7. Check all callers before changing a public interface.
8. Design and test migration before changing schema.
9. Check timeout、retry、idempotency、reconciliation and error mapping before changing Provider integration.
10. Confirm necessity/security/license/maintenance before adding a dependency.
11. Run relevant tests after every implementation task.
12. Do not delete or weaken tests to make the build pass.
13. Do not bypass type safety、validation、authorization or sandbox constraints.
14. Ask only for truly blocking ambiguity.
15. For non-blocking details, use the safe default in this specification and record it.
16. Do not treat `PROPOSED` structure as already implemented.
17. Do not treat current repository state as target architecture.
18. Use canonical terminology and MengXia naming in code、schemas、logs and docs.
19. Keep Domain Object、Protobuf DTO and SQLite Row separate.
20. Never give Plugin direct DB/CAS/Client/Admin access.
21. Never treat out-of-process、Manifest、loopback、same UID、signature or LLM judgment as authorization/containment.
22. Never expose real Provider Credentials or asset egress before `TASK-016` gates pass.
23. Never enable third-party Native Plugin on a platform that has not passed exact-backend hostile conformance.
24. Never convert `UNKNOWN` into blind retry or silent failure.
25. Preserve prior Attempt、event and provenance history.
26. Read `IMPLEMENTATION_REVIEW.md`; while its finding-disposition table reports an unresolved BLOCKER applicable to the current task, perform only evidence/decision/document work and do not initialize implementation code. Historical finding severity alone does not reopen a disposition explicitly closed by accepted evidence/ADR.
27. Never consume a `TBD` safety cap. Close the applicable `OQ-006` sub-decision before the dependent task.
28. Never accept actor/admin role from a request field and never enable Admin operations without accepted `OQ-010` evidence.

## 30. Codex-Oriented Review Record

The final review applied the following corrections:

- all important normative constraints have stable IDs;
- confirmed, proposed, open and deprecated states are distinct;
- current repository absence is explicit and proposed paths are not presented as existing;
- Provider selection remains open while its lifecycle contract is executable;
- error behavior, retryability and uncertain submission semantics are explicit;
- state machines include illegal/recovery transitions;
- security boundary covers filesystem、network、process tree、IPC、resources、SSRF and credential levels;
- migration, protocol compatibility and rollback-by-snapshot are defined;
- test layers distinguish mocks from real SQLite/filesystem/sandbox/Provider tests;
- numeric SLOs remain TBD rather than fabricated;
- implementation tasks form dependency-ordered work packages;
- no historical project name is canonicalized or reused.

Accuracy hardening review 2026-08-20 (`1.0.1`):

- clarified that sandbox strength is a vector of independently tested enforcement properties, not a backend-name boolean;
- prevented Landlock port controls from being misrepresented as domain/IP egress allowlisting;
- separated Linux cgroup、Windows Job Object and macOS entitlement/launcher properties from complete sandbox claims;
- made Broker-originated networking the safe V1 default for third-party Native Plugin;
- closed generic-proxy、mutable-path upload and credential-bearing redirect escape routes;
- rechecked the cited VS Code、Linux kernel and Microsoft platform-security claims against official primary documentation.

Independent realizability/security review 2026-08-20 (`1.1.0`):

- recorded findings and readiness in `IMPLEMENTATION_REVIEW.md` instead of claiming the specification is implementation-ready;
- removed caller-controlled actor identity and made Client/Admin identity a fail-closed platform gate;
- stated the single-Library/single-local-owner scope and prohibited multi-tenant claims;
- defined CommandRecord binding/replay/concurrency semantics and append-only event ordering;
- corrected migration ownership so later tasks do not rewrite an applied migration;
- made initial ingest copy-only and separated Managed custody from external references;
- added missing API groups, Rights/destructive tasks and security acceptance criteria;
- made finite safety caps incremental task blockers while leaving benchmark SLOs TBD;
- required a bundled SQLite version containing the official WAL-reset fix;
- changed startup reconciliation so Provider outage degrades affected capabilities rather than globally blocking local work.

Foundation gate review 2026-08-21 (`1.1.2`):

- accepted Rust/SQLite, arm64 macOS ordinary Client authority and foundation safety caps through ADR-0003..ADR-0005;
- clarified that one-shot first-create Library bootstrap and deterministic startup migrations are internal Core lifecycle paths, not disabled Admin RPCs;
- kept manual/destructive migration administration and all other Admin-sensitive operations disabled until OQ-010 closes.

Normative consistency review 2026-08-21 (`1.1.4`):

- separated pre-start declaration of stable TEST obligations from the in-task creation and pre-DONE execution of repository commands, removing a bootstrap circular dependency;
- defined the traceability namespace/range grammar and canonical-definition semantics used by `TEST-DOC-001`;
- completed the configuration surface for every ADR-0005 foundation cap and made tightening-only boundaries explicit;
- reconciled first-create bootstrap acceptance so an absent or correctly owned empty target is allowed while canonical/non-empty/unsafe targets fail closed.

TASK-001 baseline synchronization 2026-08-21 (`1.1.5`):

- recorded `BASELINE-003` and synchronized Current State after the repository bootstrap completed;
- distinguished the existing empty Cargo/package/CI boundaries from still-unimplemented TASK-002 and later product behavior;
- retained all later task, Admin, Plugin, Credential, Provider, Rights and destructive-operation gates without widening authorization;
- strengthened repository hygiene evidence so nested build output, editor state, logs, coverage, local environments and common tool caches cannot silently enter the candidate inventory.

TASK-002 start-gate synchronization 2026-08-21 (`1.1.6`):

- accepted the opaque UUIDv7/digest/timestamp/revision public contracts and fallible stateless OS time/entropy generation boundary;
- closed the error taxonomy references already used by command/Admin/capability prose and added typed ID-generation/revision-exhaustion outcomes;
- published AC-055 through AC-059 and the seven TASK-002 Test obligations before implementation;
- authorized only TASK-002 while retaining every TASK-003+ authority, Provider, Plugin, persistence and destructive-operation gate.

TASK-002 completion synchronization 2026-08-21 (`1.1.7`):

- recorded per-ID PASS evidence for AC-055 through AC-059 and all seven TASK-002 Test obligations;
- implemented only the accepted opaque UUIDv7/digest/timestamp/revision values and safe typed error baseline;
- retained strict parser bounds, fallible OS entropy/time handling, exact dependency pins and fail-closed supply-chain checks;
- confirmed the complete TASK-001 baseline remains green and left TASK-003 plus every later capability unauthorized pending its own gate.

TASK-004-before-TASK-003 sequencing correction 2026-08-21 (`1.1.8`):

- accepted the user-selected Option A from the TASK-003 gate analysis;
- made TASK-004 the next gate candidate so durable Library owner/lock authority exists before local Client IPC activation;
- prohibited framing/proto/IPC crates from depending on SQLite or persisting/inferencing owner authority;
- preserved every stable Task ID and downstream edge: TASK-006 still depends on TASK-004/TASK-005, TASK-007 still depends on TASK-003/TASK-006, and TASK-011 still depends on TASK-003/TASK-010.

TASK-004 gate acceptance and start synchronization 2026-08-22 (`1.1.9`):

- incorporated the complete accepted TASK-004 implementation contract by reference;
- accepted ADR-0006's isolated macOS FFI and developer-versus-attested build boundary;
- added `STORAGE_BUSY`, `STORAGE_CONFIGURATION_ERROR`, AC-065 through AC-073 and the fourteen TASK-004 TEST definitions;
- authorized TASK-004 alone as `IN_PROGRESS` under its exact start record while preserving every TASK-003 and later gate.

TASK-004 verified-foundation synchronization 2026-08-22 (`1.1.10`):

- recorded the first implementation slice: fixed bundled SQLite source/build boundary, pure configuration validation, immutable bootstrap migration, connection hardening and foundation tests;
- classified the nonexistent `SQLITE_TRUSTED_SCHEMA=0` compile-option registry row as `SPEC_STALE` after verification against SQLite 3.53.4, while retaining the compiler define and both DBCONFIG/PRAGMA runtime assertions;
- kept TASK-004 `IN_PROGRESS`: platform path/ACL authority, durable owner/lock/intent/recovery, queue/shutdown behavior and complete AC/TEST evidence remain required before DONE;
- preserved the TASK-003 and all later authorization gates.

TASK-004 macOS path/ACL authority synchronization 2026-08-22 (`1.1.11`):

- implemented the isolated checked-in ACL C shim, Rust FFI layout validation, fixed toolchain build evidence and formal `macos-26` pre-Cargo preflight;
- implemented descriptor-relative whole-prefix opens, retained inode authority, edge revalidation, APFS/ownership/mode/ACL policy, fixed SQLite child tokens and the sole pre/post-revalidated stock SQLite consumer;
- corrected the accepted supplement to the observed macOS SDK contract: an already-open fd with no extended ACL reports `NULL/ENOENT`, while `acl_get_entry` returns `0` for an entry and `-1/EINVAL` at finite iteration end;
- added real APFS ACL/symlink/mode/inode-replacement tests, deterministic C-backend cleanup/bound tests and repository architecture/supply-chain checks;
- kept TASK-004 `IN_PROGRESS`: absent-root creation, durable owner/lock/intent/recovery, queue/shutdown behavior and the remaining complete AC/TEST matrices are still required before DONE.

TASK-004 implemented-state and future-mapping synchronization 2026-08-24 (`1.1.12`):

- synchronized the Current State with commit `abe48db`: TASK-004 implementation and all fourteen local gates pass, while formal reviewed CI attestation remains pending and TASK-004 therefore remains `IN_PROGRESS`;
- added the already-implemented eighteenth canonical package `mengxia-platform-fs` and its existing path-authority responsibility to the repository map without changing architecture or production code;
- corrected future-task acceptance ownership to TASK-007 = `AC-001..AC-009`, TASK-010 = `AC-027` and TASK-012 = `AC-020..AC-023`, matching the accepted implementation plan;
- clarified ADR-0003's SQLite compiler/runtime evidence split without changing the accepted six-define policy;
- changed no production code, migration, dependency, CI behavior or task authorization; TASK-003 and all later implementation remain unauthorized until their own gates open.

TASK-004 formal-toolchain provenance correction 2026-08-24 (`1.1.13`):

- classified the App Store versus runner-images XIP byte mismatch as a formal provenance conflict rather than weakening digest enforcement;
- pinned attested clang/libtool bytes to the reviewed `Xcode_26.6_Universal` XIP while leaving default developer builds digest-recording and non-attested;
- required the preflight to emit observed non-secret tuple/digests before fail-closed comparisons so runner drift is auditable;
- changed no runtime behavior, migration, Library authority, public API or TASK-003/later authorization.

TASK-004 completion synchronization 2026-08-24 (`1.1.14`):

- recorded reviewed formal CI run `32695815747` PASS for the exact runner-XIP preflight, retained TASK-001 baseline and all fourteen TASK-004 gates;
- marked AC-065 through AC-073 and SEC-017/SEC-020/SEC-021 PASS with the canonical completion record;
- advanced TASK-004 to DONE while keeping TASK-003 PENDING and unauthorized until its separate stable registry/start gate is reviewed;
- changed no runtime behavior, migration, public API or later-task implementation.

TASK-003 formal-fixture path correction 2026-08-26 (`1.1.16`):

- classified the accepted `/usr/bin/test` formal preflight path as `SPEC_STALE` after
  reviewed macOS 26 CI proved that path absent and `/bin/test` present;
- corrected the private second-UID executable preflight to exact `/bin/test -x`
  without changing production IPC, filesystem authority, identity or public API;
- retained TASK-003 `IN_PROGRESS`, all five ACs, eleven TEST obligations and every
  later-task authorization boundary pending a successful reviewed formal run.

TASK-003 completion synchronization 2026-08-26 (`1.1.17`):

- recorded implementation commit `4f7bf27855b05c5080790aae3221ee10ae662431`
  and reviewed GitHub Actions run `32914222948` as the exact real-second-UID formal
  evidence;
- marked AC-060 through AC-064 and all eleven TASK-003 TEST obligations PASS under
  the canonical completion record;
- advanced TASK-003 to `DONE` while leaving TASK-005 and every later task
  unauthorized pending its own start gate;
- changed no migration, product command, Admin authority, CAS, Provider/Plugin
  behavior or later-task public interface.

TASK-005 final gate review and canonical contract synchronization 2026-08-26
(`1.1.18`):

- accepted ADR-0007 and the corrected TASK-005 supplement without activating
  implementation, publishing AC-074 through AC-081 and all seventeen TEST
  obligations while lifecycle remains `PENDING_READY_FOR_START`;
- resolved the default `<library>/storage` versus exact TASK-004 namespace conflict
  through one bounded completed-state-only compatibility seam and retained every
  existing SQLite/IPC/recovery boundary;
- fixed opaque source/root capabilities, config-authority binding, 937-byte Blob-root
  path headroom, exact EOF/zero-byte/hard-link behavior, atomic logical/physical
  reservations, cooperative control and exact-case APFS name proof before code;
- fixed Location backend-instance/root-move semantics, cleanup-failed runtime closure,
  stable error/retry mapping and immutable crash/fault registries so TASK-006/007 do
  not need to redesign TASK-005 public contracts;
- separated fast developer feedback from formal 1/10/100 GiB/real-APFS evidence and
  removed nested prior-gate execution from the planned aggregate;
- changed no production code, completed-task behavior, migration, CI or active task
  authority; TASK-005 still requires its explicit canonical start activation.

TASK-005 completion synchronization 2026-08-27 (`1.1.19`):

- recorded implementation commits `88e7b3413db5607651f2c842f6d0c1f03d513968`
  and `f516faafe50707b88f51f25c03be07f917f8943f`, plus reviewed GitHub
  Actions run `33073580258` for the exact final candidate;
- classified run `33072816350`'s Clippy/attested-class conflict as `REPO_STALE`,
  retained the fail-closed platform build policy and applied the established
  task-local Clippy environment boundary with a regression assertion;
- recorded all seventeen TASK-005 TEST IDs, AC-074 through AC-081 and applicable
  SEC-017/SEC-020/SEC-021 evidence as PASS, including 30 KILL points, 78 fault
  seams and generated 1/10/100 GiB O(buffer) streams;
- advanced TASK-005 to `DONE`, revoked its implementation authority to `NONE`, and
  kept TASK-006 and every later task unauthorized pending an independent start gate.

Post-TASK-005 documentation consistency synchronization 2026-08-28 (`1.1.20`):

- classified the stale §0.4 awaiting-CI row and pre-implementation CONFLICT-004
  disposition as `SPEC_STALE`, preserving historical pre-start/pre-CI records while
  making the current state exactly TASK-005 `DONE`, formal run `33073580258` and
  implementation authority `NONE`;
- synchronized the already accepted TASK-013 dependency/AC ownership and TASK-010
  scoped OQ-010 Admin gate from the TASK-003 supplement, Plan and Open Question
  registry into the canonical task bodies without granting implementation authority;
- removed the circular OQ-005 prerequisite from TASK-017: TASK-017 owns the
  Provider-selection ADR decision output, while OQ-005 continues to block
  TASK-018..TASK-020 implementation until that output is accepted;
- extended document traceability to compare all twenty-three Spec/Plan task
  dependency sets and reject stale TASK-005 current state, incomplete TASK-010/013
  synchronization and circular OQ-005 ownership;
- changed no production code, migration, completed-task evidence, Provider choice,
  Open Question status or TASK-006/later implementation authority.

Post-TASK-005 evidence-mapping audit 2026-08-28 (`1.1.21`):

- corrected the Plan completion-record explanations for AC-075 through AC-079 so
  descriptor authority, stable source, bounded streaming, finite admission and
  durable publish evidence again match the canonical AC definitions and accepted
  TASK-005 supplement;
- synchronized the Plan TASK-010 OQ-010 wording across every privileged package
  flow and removed stale TASK-004/TASK-005 current-state residue from Review and
  Intake without rewriting historical pre-completion evidence;
- added document regressions for the exact TASK-005 AC mapping and completed
  foundation state; no implementation, acceptance result, decision or authority
  changed.

TASK-006 gate acceptance and start synchronization 2026-08-28 (`1.1.22`):

- accepted reviewed TASK-006 proposal v0.2.2 and ADR-0008, including the exact
  12,733-byte `0001_library_assets.sql` candidate and SHA-256;
- published AC-082 through AC-090 and the fourteen stable TASK-006 TEST IDs;
- fixed migration ownership for normalized revision parents and the shared event
  allocator, and added the narrowly required `OPERATION_CANCELLED` taxonomy row;
- authorized TASK-006 only under the exact Plan start record after retained
  document/naming/format/TASK-005 developer gates passed;
- retained TASK-007 and every later capability as unauthorized.

TASK-006 completion synchronization 2026-08-29 (`1.1.23`):

- recorded implementation commit `60b6616c20d677632ca25b8b72340fc3a639db54`
  and review correction commit `10455605556984e48def16efc27fb52338109944`;
- recorded reviewed arm64 `macos-26` formal CI run `33257331689`, whose TASK-006
  aggregate and retained TASK-003 real second-UID jobs both passed;
- recorded PASS evidence for AC-082 through AC-090, all fourteen TASK-006 TEST IDs,
  and applicable SEC-017/SEC-020/SEC-021, with no required unexecuted tests;
- classified the first CI run's inherited-descriptor Blob-lock race as `REPO_STALE`
  and retained the explicit-unlock regression without changing public API,
  dependency, migration or architecture scope;
- advanced TASK-006 to `DONE`, revoked its implementation authority to `NONE`, and
  retained TASK-007 and every later capability as unauthorized.

Post-TASK-007 realizability correction 2026-09-01 (`1.1.27`):

- classified stale PID/counter-only test fixture allocation and incomplete
  Location/event raw-ID uniqueness coverage as `REPO_STALE`, authorizing only the
  exact test/validation correction recorded by REVIEW-CONFLICT-019/020;
- split the Asset operation registry so TASK-008 owns bounded inspect/list/
  materialize and TASK-009 owns revision/lifecycle product operations, without
  retroactively expanding completed TASK-007;
- moved the Core OPS-001..OPS-004 foundation to TASK-008 while retaining SEC-008 and
  Plugin/Broker/audit extensions in TASK-013;
- made an extensible forward CommandRecord outcome design a TASK-009 pre-start gate;
  migration 0001 remains byte-immutable and existing outcomes must replay exactly;
- recorded two consecutive TASK-003 local gates and TASK-007 developer/local-formal
  gates as PASS, including release 1/10/100 GiB scaling evidence, without treating
  local formal evidence as reviewed CI attestation;
- changed no fatal-store read/write denial, orphan deletion/accounting, root rebind,
  Admin authority or TASK-008+ production implementation.

CI orchestration correction 2026-09-01 (`1.1.28`, historical path list amended by ADR-0024):

- classified unrestricted push/pull-request duplication and recursively repeated
  retained gates as `REVIEW-CONFLICT-023 / REPO_STALE / CONFLICT`;
- accepted ADR-0010's exact fail-closed `docs`/`developer`/`formal` trigger matrix;
  only `AGENTS.md`, `docs/spec/**` and `docs/proposals/**` are docs-only, while
  machine-consumed `docs/provenance/**`, unknown subtrees and mixed changes are code;
- retained every completed task's standalone gate and stable TEST mapping while
  authorizing a repository driver to use explicit non-recursive component modes;
- required code formal evidence to retain fault/stress/scaling/supply checks and the
  separate real second-UID `macos-26` job;
- limited temporary maintenance authority to workflow/scripts/tests/documents and
  changed no production behavior, migration, dependency, task lifecycle or
  TASK-008+ authorization.
- locally verified the exact docs, developer and formal repository modes; the warm
  local formal run completed in 170.96 seconds and retained the 1/10/100 GiB,
  SIGKILL and 100-iteration stress evidence. This is not reviewed CI attestation.
- revoked the temporary CI maintenance authority to `NONE` after local verification.

Post-TASK-007 correction and CI evidence synchronization 2026-09-01 (`1.1.29`):

- recorded exact commit `7c361399211d4551f16b1397195d7ad6f7e05479` and reviewed
  `macos-26` CI run `33482363576` for the post-TASK-007 correction and ADR-0010
  orchestration candidate;
- the fail-closed classifier selected `code`, the non-recursive formal repository
  aggregate passed in 10m47s, and the separate real second-UID job passed in 1m26s;
- closed the external-attestation remainder of `REVIEW-CONFLICT-019`,
  `REVIEW-CONFLICT-020` and `REVIEW-CONFLICT-023` without changing migration bytes,
  public authority, root-rebind behavior or any TASK-008+ production capability;
- retained implementation authority `NONE`; the next safe action remains a separate
  TASK-008 pre-start analysis/proposal and explicit authorization.

TASK-008 gate acceptance and start synchronization 2026-09-04 (`1.1.30`):

- accepted independently reviewed TASK-008 proposal v0.2.5 and ADR-0011;
- published AC-017 through AC-019 and the exact twenty-one stable TASK-008 TEST IDs;
- synchronized the bounded existing-index query, normal/deep verification,
  destination authority, materialization recovery, observability and readiness
  contracts without changing migration 0000/0001 or completed TASK-007 semantics;
- authorized only proposal §3 files and TASK-008 behavior; TASK-009+, root rebind,
  Admin, Provider/Plugin, Credential and destructive behavior remained forbidden.

TASK-008 completion synchronization 2026-09-08 (`1.1.31`):

- recorded exact implementation/review head
  `7aeb032a75edbe85050cf470d910bc53a85d74cf` and reviewed arm64 `macos-26`
  GitHub Actions run `34188886713`;
- recorded the formal repository aggregate PASS in 7m58s, retained real second-UID
  PASS in 1m12s, all twenty-one TASK-008 TEST IDs and AC-017/018/019 PASS, with no
  required unexecuted test;
- recorded that prior run `34083459898` correctly caught a TASK-003 CLI help
  compatibility regression and that `853e69d` restored the stable line with a local
  assertion, then recorded that `7aeb032` closed the completion/slot-release ordering
  race before the full repository developer and final formal gates passed;
- confirmed no migration/schema/dependency/unsafe expansion, CAS authority leak,
  root rebind, destructive/Admin/later-task capability or new regression;
- advanced TASK-008 to `DONE`, revoked its implementation authority to `NONE`, and
  retained TASK-009 and every later task behind an independent gate.

TASK-009 gate acceptance and start synchronization 2026-09-09 (`1.1.32`):

- accepted independently reviewed TASK-009 proposal v0.1.3 and ADR-0012, closing
  `REVIEW-GAP-005` with one forward-only extensible command/event payload design;
- published AC-091 through AC-097 and the exact twenty-seven stable TASK-009 TEST
  IDs, while preserving the explicit unscored/contributor ownership splits;
- accepted only the exact 18,681-byte migration-0002 candidate and its SHA-256,
  retained immutable 0000/0001 bytes, and required durable pre-0002 snapshot/manifest
  recovery plus exact legacy replay before endpoint publication;
- synchronized the bounded creative model, canonical JSON, protocol 1.3, cursor,
  configuration, error, observability and health refinements from the accepted
  supplement;
- authorized only proposal §3 files and TASK-009 behavior; TASK-010+, Admin, root
  rebind, Provider/Plugin, Credential, Rights and destructive behavior remain
  forbidden.

TASK-009 protocol-fixture and exact-scope correction 2026-09-09 (`1.1.33`):

- accepted proposal v0.1.4 as a narrow correction to v0.1.3 after the full workspace
  baseline exposed a stale TASK-008 protocol hash assertion;
- bound protocol 1.2 byte identity to frozen fixtures under TASK-008, bound the
  current protocol 1.3 source/descriptor/provenance to exact TASK-009 hashes, and
  retained TASK-008 field/tag/reservation/security assertions against the current
  additive protocol;
- added only `task_008_foundation.rs`, the existing ingest test fake and the new
  creative query adapter to TASK-009's exact file whitelist; no completed TASK-008
  product behavior, migration bytes, protocol semantics or later-task authority
  changed.

TASK-009 retained formal-gate scope correction 2026-09-11 (`1.1.34`):

- accepted proposal v0.1.5 after the complete TASK-009 developer gate passed and
  the recursive formal gate exposed one stale TASK-003 CLI fixture;
- added only `scripts/run-task-003-cli-tests.sh` to the exact whitelist and changed
  its current-daemon startup depth from 3 to the protocol-1.3 production floor 5;
- retained the fixture's protocol-1.0 client depth-3 assertions, so this correction
  changes no product behavior, protocol contract, migration or completed-task
  authority.

TASK-009 completion synchronization 2026-09-11 (`1.1.35`):

- recorded exact implementation head `fa7a0047c95c8b8eba12e859284223a1a78f51e2`
  after both complete local developer/formal gates passed;
- recorded reviewed arm64 `macos-26` run `34552988098`, whose formal aggregate
  passed in 10m18s and separate real second-UID job passed in 1m16s;
- recorded PASS for AC-011, AC-091 through AC-097, all twenty-seven stable
  TASK-009 tests and applicable SEC-005/013/014/017/020/021 obligations, with
  required unexecuted tests `NONE`;
- marked TASK-009 `DONE`, revoked implementation authority to `NONE`, and preserved
  every TASK-010+, Admin, root-rebind, Provider/Plugin, Credential, Rights and
  destructive-behavior gate.

Post-TASK-009 audit synchronization 2026-09-11 (`1.1.36`):

- preserves `fa7a004`/`34552988098` as original implementation evidence and records
  `decfc82fadfd2a26221007fc67a5bc189845985d`/`34554608874` as the reviewed
  completion-gate correction baseline;
- records exact local correction implementation `c3fa74a`, which closes
  `REVIEW-CONFLICT-032` through `REVIEW-CONFLICT-035` with a shared closed command
  registry, Project-scope existence checks, bounded persisted-JSON revalidation and
  full current-schema creative semantic validation; focused suites and synchronized
  complete repository developer/formal gates pass; reviewed run `34559210695` for
  exact descendant head `05bce461b18fad6da77efe085913c1142c98c9e6`
  subsequently supplies formal and real second-UID CI coverage;
- restores the historical Plan start record to
  `IN_PROGRESS`/`TASK_009_ONLY`, while retaining a distinct synchronized
  `DONE`/`NONE` completion record;
- changes no immutable migration bytes, protocol descriptor, dependency, product
  authority, destructive behavior or TASK-010+ gate.

Post-TASK-009 repository/toolchain maintenance completion 2026-09-11 (`1.1.38`):

- classifies post-merge-only formal validation and absent protected-main/public
  security settings as `REVIEW-CONFLICT-037 / REPO_STALE / CONFLICT` and accepts
  ADR-0013's pre-merge aggregate plus exact post-merge attestation;
- classifies exact developer Xcode names/fixed safe-directory tuples and repeated
  attestation values as `REVIEW-CONFLICT-038/039`, retaining exact formal identity
  while replacing developer equality with monotonic safety properties;
- records `REVIEW-CONFLICT-040`: protoc 35.1 with the recorded artifact digest and
  canonical `proto/core/v1` input root reproduces current `handshake.pb` exactly;
- records `REVIEW-GAP-041/042`: macOS 13 remains a link target without runtime
  support evidence, and weekly advisory/hosted-image drift evidence is required;
- records `REVIEW-CONFLICT-043`: deprecated Node.js 20 action runtime is replaced by
  the verified official Node.js 24 checkout action commit without relaxing SHA pins;
- records `REVIEW-GAP-044`: CodeQL remains enabled and reviewed, but its status is
  not globally required while default setup excludes fork pull requests;
- records `REVIEW-CONFLICT-045`: completion-time document consistency requires the
  final `NONE` authority marker rather than freezing the temporary MAINT-001 grant;
- records completed MAINT-001 evidence: PR `#1`, final pre-merge run `34565503807`,
  merge commit `2dd5bcb76a8eb6b804ef55b10d78dd715bdaebe4`, merged-main formal run
  `34566194911`, CodeQL runs `34565501863`/`34566195268`, and protected-main plus
  public security-setting read-back;
- revokes MAINT-001 authority to `NONE`. The completed maintenance changed no Cargo
  dependency, tool version, migration, protocol artifact, product behavior,
  completed-task status or TASK-010+ authority.

Post-MAINT documentation and TASK-010 pre-start audit 2026-09-11 (`1.1.39`):

- records `REVIEW-CONFLICT-046`: the previous “local only” attribution for
  `c3fa74a` was stale because reviewed run `34559210695` covers its exact descendant
  head, while later MAINT-001 PR/merged-main runs retain the same completed-task
  gates;
- records `REVIEW-CONFLICT-047/048`: unaccepted TASK-010 proposal v0.1.1 uses the
  next unused candidate ADR number 0014, separates its untracked draft from committed
  baseline evidence, makes PermissionDiff/error/test ownership deterministic and
  limits CI scope to the stale workflow display name plus the required aggregate
  driver/test mapping, without classifier or workflow-behavior changes;
- keeps TASK-010 `BLOCKED`, `OQ-010` open, every implementation authority `NONE`
  and all migration/plugin/Admin/execution behavior unauthorized.

TASK-010 architecture correction 2026-09-11 (`1.1.40`):

- records `REVIEW-CONFLICT-049` and candidate ADR-0014: TASK-010 is narrowed
  to canonical manifest bytes, typed RuntimeDependency declarations and pure
  PermissionDiff evidence;
- removes durable host paths, filesystem inspection, Tokio/admission/metrics,
  persistence, grants, revocations and lifecycle transitions from TASK-010;
- assigns AC-098..AC-100 and the nine stable TASK-010 foundation test IDs;
- moves AC-027, migrations 0003/0004, authenticated installation, grants,
  revocations and audit to TASK-013;
- requires TASK-012 to prove managed executable custody and exact
  managed-object-to-launched-image binding on real arm64 macOS before Native
  activation;
- replaces the stale global `SEC-009` absolute-identity wording and package
  lifecycle order: manifest inspection precedes managed dependency import,
  `VERIFIED` requires rehashed managed objects, and every update starts a distinct
  candidate-digest record without mutating the active digest;
- keeps candidate proposal v0.2.0 under independent review, authority `NONE`,
  `OQ-010` open for privileged effects and all implementation changes forbidden
  until a separate start record.

TASK-010 deterministic/supply correction 2026-09-11 (`1.1.41`):

- records `REVIEW-CONFLICT-050` and proposal v0.2.1: identity mismatch is exact
  `INCOMPARABLE_DENY`; diff evidence is closed, typed and sorted with a 193-entry
  V1 maximum; parser byte/depth/node/decoded-string/error rules are mechanical;
- requires exact Draft 2020-12 `$id`, runtime `offline()` schema construction and
  an external-reference no-I/O negative, independent of dependency feature state;
- records an isolated current-lock preflight that selected 40 packages and passed
  Rust 1.98 online/offline workspace builds plus cargo-deny after only the exact
  proposed MIT-0/transitive-feature/retained-version-pair policy entries;
- adds `deny.toml` only to the future STEP-1 candidate scope and prohibits lint,
  advisory, source, wildcard or unreviewed-version relaxation; repository Cargo,
  lock and deny files remain unchanged while authority is `NONE`;
- moves detailed TASK-012/TASK-013 plan proof back to their own start gates while
  retaining their current ownership/fail-closed boundaries; ADR-0014 remains
  proposed and TASK-010 remains blocked pending independent review/start record.

TASK-010 final-manifest/error correction 2026-09-11 (`1.1.42`):

- records `REVIEW-CONFLICT-051` and proposal v0.2.2: the exact root, package,
  security and testkit Cargo edges are part of the preflight, deterministic generated
  tests add no new dependency, and the candidate lock represents 117 retained plus
  exactly 40 named/versioned/checksummed registry packages;
- keeps MIT-0 out of the global license allow-list and uses only cargo-deny's exact
  `borrow-or-share@0.2.4` exception; isolated Rust 1.98 all-target offline compilation
  and all cargo-deny categories pass with that narrower policy;
- gives all schema and typed-semantic instance rejection one `MANIFEST_INVALID`
  result, so schema keyword/error order cannot change observable behavior, and makes
  parser allocation/count boundaries executable rather than absolute prose;
- records TASK-010 as contributor or sub-scope owner for FUNC-006, API-001,
  SEC-003, SEC-010, SEC-016, SEC-017 and SEC-020 without completing later/global
  enforcement, and adds SEC-003/SEC-010/SEC-016 to TASK-013's exact terminal
  requirement set;
- changes no repository Cargo/lock/deny file or product implementation while
  TASK-010 remains blocked with authority `NONE` pending independent review/start.

TASK-010 canonical-authority/ownership correction 2026-09-11 (`1.1.43`):

- records `REVIEW-CONFLICT-052` and proposal v0.2.3; §19.11 and §20.0.9 are the
  sole normative TASK-010 acceptance and stable-test prose, while proposal §9
  carries exact IDs only;
- assigns the remaining API-001 sub-scopes to TASK-011 Plugin proto3, TASK-014
  Capability JSON Schema, TASK-015 Recipe JSON Schema and TASK-020 namespaced
  extension JSON Schema, with TASK-023 aggregating whole-requirement release proof;
- makes TASK-012 terminal owner only for AC-021/AC-022, TASK-013 terminal owner for
  AC-020 and contributor to AC-023, and TASK-016 terminal owner for AC-023;
- classifies lexically invalid JSON numbers as MALFORMED_JSON and every lexically
  valid but non-V1 unsigned-shortest-`u64` number as MANIFEST_INVALID, with exact
  registry vectors and parser-independent behavior;
- adds mechanical document guards for exact dependency inventory content,
  canonical acceptance/test authority, phase gates and cross-task ownership;
- changes no repository Cargo/lock/deny file, migration or product implementation;
  TASK-010 remains blocked with authority `NONE` pending independent review/start.

TASK-010 independent acceptance 2026-09-11 (`1.1.44`):

- records `REVIEW-CONFLICT-053` and the independent replay of proposal v0.2.3's
  exact 117-retained/40-added dependency graph, candidate lock hash, offline build,
  resolver-feature absence and complete cargo-deny result;
- accepts ADR-0014 and activates only the exact Plan
  `TASK_010_FOUNDATION_ONLY` start record;
- retains OQ-010 and every filesystem, store, migration, product API, Admin,
  install, activation, execution and TASK-011+ boundary unchanged.

TASK-010 foundation completion 2026-09-12 (`1.1.45`):

- records `REVIEW-CONFLICT-054` and `REVIEW-CONFLICT-055`: every stable TASK-010 ID now directly executes
  its complete canonical responsibility before component-mode exit, while scoped
  document negatives reject stale current authority and version prose;
- records exact implementation head `e2311ed1dea992ce85db2547a1af799d0d8cf045`,
  PR `#4` reviewed arm64 `macos-26` run `34667611801` and CodeQL run
  `34667610304`; formal, developer, real second-UID, dependency-review, CodeQL and
  merge gates pass;
- marks AC-098, AC-099 and AC-100 plus all nine TEST-*-010 obligations PASS with no
  required unexecuted test, and confirms the exact 28-path proposal §10 scope;
- changes TASK-010 to `DONE`, revokes implementation authority to `NONE`, and does
  not authorize TASK-011 or any filesystem, persistence, Admin, install, activation
  or execution behavior.

TASK-011 private-protocol completion 2026-09-13 (`1.1.53`):

- records exact PR source head `fc817200d2a60c88c4d16cc5e4c60a6be2dd1cbf`,
  PR `#12` run `34761111053`, merged-main head
  `8416e01335e4fb8ff58e3381cf888fbcf69b9005` and main run `34761648787`;
- records successful CodeQL runs `34761109339`/`34761648812`, empty PR/main open
  alert queries and exact 167/167 stable-ID attribution in both Merge gates;
- marks AC-101, AC-102, AC-103, all twelve TASK-011 stable tests and applicable
  SEC-005/017/020/021 obligations PASS, with required unexecuted tests `NONE`;
- marks TASK-011 `DONE`, revokes authority to `NONE`, and preserves every
  TASK-012+, production spawn/kill, sandbox, Broker, Admin, install, activation,
  persistence and migration gate.

Any future edit that makes one of these statements false MUST update this section and the affected Requirement/Decision/Open Question in the same change.
