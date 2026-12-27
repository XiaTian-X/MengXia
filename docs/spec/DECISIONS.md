---
title: "梦夏（MengXia）决策日志"
project: "梦夏 / MengXia"
document_role: "Decision Log and ADR Index"
status: "ACTIVE"
version: "0.3.82"
date: "2026-12-27"
language: "zh-CN"
---

# 梦夏（MengXia）决策日志

[当前行动](IMPLEMENTATION_PLAN.md#current-action)由实施计划统一维护。[执行历史](../proposals/REVIEWED-EXECUTION-HISTORY.md)中的阶段性结论只适用于原范围。

本文件记录已接受决策、开放问题、规范冲突和 ADR 索引。详细规范仍以
`IMPLEMENTATION_SPEC.md` 为主要 Source of Truth。

## 已接受的基线决策

### TASK-015 纯规划范围验收（2026-12-27）

用户授权合并 PR #28 并核验合并后的 main。按规范 §0.7、ADR-0020 和
[合同 §7](../proposals/TASK-015-PLAN-FOUNDATION.md#plan-foundation-acceptance)确认
不可运行的候选及独立记账通过，撤销 PLAN_FOUNDATION_ONLY。保留原始启动样本。
TASK-015 父任务仍为 PENDING，不改变运行时解析、执行资格或产品权限。

### TASK-015 纯规划范围 · 2026-12-27

按规范 §0.7 与 ADR-0020 接受[纯规划合同 v0.1.1](../proposals/TASK-015-PLAN-FOUNDATION.md)。
本范围仅依赖 TASK-009。输入目录由调用者明确提供，输出为不可变、不可运行的
`PlanCandidate`。输入数量、字节、错误优先级、依赖顺序和范围记账由合同固定。
完整任务仍为 PENDING。运行计划解析、授权及恢复留给后续集成。既有准入和 Broker 记录不变。

### Broker foundation merge and scoped completion — 2026-09-21

用户明确要求“审查更改，确保没问题后合并”。复审 exact PR #18 head
37b11896a339158807e050f007aea54fc7600349 的纯合同、绑定/信任/撤销/范围与审计实现、
负向测试、双态 accounting 和精确 CI 后，未发现本 scope 的阻断问题。
本次是当前 agent 的重新审查，不冒充外部安全审计。正常受保护 squash merge 已完成；
未使用管理员绕过或强推。该授权替代此前阶段的 no-merge 限制，产品权限不扩大。

PR run 35548864113 与 CodeQL run 35548862624 已通过；实际合并 main
88d1ac06fa4a9bcc4c2877cf1c67dbe68f01fc6c 的 run 35550089829 和 CodeQL
35550089502 亦已通过。新 Broker 整 target、精确 accounting 函数及私有构造
compile-fail 均从 Formal 日志确认实际执行，详细证据/边界见 Broker proposal §17。

分类：EXPECTED_GAP / HOSTED_EVIDENCE 已闭合；SPEC_STALE / COMPLETION_ROUTING
按既有 scope 结项规则同步为 DONE / NONE。结项只修改 proposal §9 内的十九份
文档/ledger，走普通文档 PR 与精确 main 验证；不改生产代码、测试、协议、迁移、
依赖、CI 或历史完成证据。既有双态验证器无需修改即可验证完成状态。
父 TASK-013 不完成，strict TASK-012 继续 BLOCKED。下一步仅起草独立 reviewed
execution-profile qualification gate，不授权执行资格实现或生产插件运行。

### Broker foundation PR validation authorization — 2026-09-21

用户在本地实现与验证报告后要求“开始吧”，继续已说明的提交、普通 PR 审查和
精确提交 CI 验证阶段。该授权仅替代上一轮的 no-commit/no-push/no-PR 限制；
提交 proposal §9 内已完成的纯基础、测试与文档，不增加产品行为或文件范围。
不授权自动合并、强制推送、绕过保护或改变 CI/依赖/工具链。

分类：EXPECTED_GAP（本 scope 的 hosted PR/main 证据尚未取得），不是重新打开
已完成依赖或研究的理由。保持 IN_PROGRESS / BROKER_FOUNDATION_ONLY，product
authority NONE、父任务 NOT_CLAIMED；旧完成证据不变。核查实际 PR head 与测试
checkout 关系、新整 target/精确 accounting 测试的实际执行，以及所有适用门禁。
PR-only PASS 不等于 DONE；合并和 merged-main 验证留待后续明确授权。

### Broker foundation acceptance and bounded start — 2026-09-21

用户要求“再次独立审查，没问题后可以继续”。重新对照 v0.1.1 与实际成员模型、
review evaluator、权限交集、迁移/测试依赖后，未发现本纯 scope 的未解决实施阻断；
这是当前 agent 的重新审查，不冒充独立外部运行期审计。接受
BROKER-FOUNDATION-GATE-PROPOSAL.md v0.1.1 的合同、边界、文件范围和 accounting，
发布 AC-109、AC-110、AC-111 及 TEST-BROKER-FOUNDATION-001、TEST-BROKER-ACCOUNTING-001。

授权 BROKER_FOUNDATION_ONLY 本地实施，精确文件为 proposal §9 的 26 个路径（含草案自身）。
先实现 lifecycle validator/负向样本，再实现纯 facts/read evaluator/audit candidate，
运行适用本地门禁。允许既有完成/路线测试的多 scope 兼容，不删除历史义务。
成员 ordinal 与独立 plugin_trust 修复已闭合；真实来源/IO/持久化仍为 EXPECTED_GAP。
既有版本/下一步路由属于 SPEC_STALE，按本记录同步；旧文档无授权叙述仅为历史。
SPEC_STALE / COUNT：历史结构统计的 25 漏算清单中“本草案”自身；更正为 26，
不增加授权路径。本地实际改动 25 个路径，ci_evidence.rs 经验证无需修改。

scope 为 IN_PROGRESS，implementation authority 为 BROKER_FOUNDATION_ONLY，
product authority 为 NONE；父 TASK-013 不完成。无安装、激活、spawn、sandbox、
Broker IO、租约签发/消费、迁移、Admin、Credential、Ubuntu 或系统研究权限。
没有 PR/main 实证前不得 DONE；本次不包含提交/推送/合并授权，不更改 CI/依赖/协议。

### Broker foundation draft correction — 2026-09-21

用户在复审确认两项问题后要求“开始修复”。本轮修正草案为 v0.1.1，并同步
导航、审查、版本记录；不接受草案或启动 Broker 实施，不修改生产/测试代码，
不提交、推送或创建 PR。修复不改变规范、安全方向、迁移和已完成任务证据。

- CONFLICT / MEMBER_IDENTITY：v0.1.0 的独立 Member UUID 与既有
  resource_members(resource_id, ordinal)、ports 和 wire 的 member_ordinal 冲突。
  采用原有 Resource ID + ordinal（0 至 4095，含两端）；不新增身份映射、迁移或协议字段。
- CONFLICT / SEC-004：v0.1.0 缺少独立 PluginTrustDecision 输入。新增 policy 中
  显式的 typed plugin_trust fact，独立于五项既有 policy dispositions、审核和
  runtime qualification。只接受 AllowReviewed；缺失/未验证/无效/拒绝/未知或
  不支持的 profile 均拒绝。由完整 policy 的绑定、有效期、版本与撤销关系覆盖，
  不凭 ProjectTrust、审核结果或已有 grant 补齐；真实可信来源仍由持久化 gate 实现。

同步构造边界、错误优先级、候选/审计和测试矩阵；本轮运行现有文档/兼容性检查，
新 Broker 行为测试仍在首次实施中落地，不能以文档修复冒充实现验收。

### Broker foundation drafting — 2026-09-21

用户在准入基础结项后要求“继续进行下一步”，本轮只起草
`docs/proposals/BROKER-FOUNDATION-GATE-PROPOSAL.md` v0.1.0，按现有 §0.7 的
BROKER_FOUNDATION 范围推进，不接受生产实现或新的系统/安全机制。
分类：EXPECTED_GAP（没有 Broker/Run/持久 Lease/audit）；SPEC_STALE / ROUTING
（已有下一步方向缺具体草案链接）；UNKNOWN（后续可信事实来源、运行/持久预算）。

现有 Manifest 只声明 broker.asset.read@1 / run-inputs，因此建议首个纯合同仅作
精确 Run 输入成员的读取判定，返回非执行的 read/audit candidates；不扩大 schema
或引入通用代理。复用已有 reviewed evaluator，但 review/Checked 不能替代本地授权、
真实 caller/Run、runtime qualification 或 grant/revocation 来源认证。
草案冻结候选数据关系、拒绝顺序、数值边界、文件范围和 scoped accounting；新稳定
ID 仅在草案内保留候选，须接受前发布 canonical 定义。现有 ledger 和父任务状态不变。

本轮允许草案及相关入口/版本记录的文档同步和既有文档验证，不写实现/测试代码，
不提交/推送/创建 PR。未来实施需显式接受版本与精确范围；本记录不是启动授权。
无需修改既有生产实现或新增 ADR 来推翻架构，原路线/迁移顺序不变。

### Reviewed foundation merge and completion authorization — 2026-09-20

The user confirms “确定没问题后继续” after the request to merge PR #16, verify
merged main and close the scoped phase. Authorize the ordinary protected merge
of reviewed head 3e08fe2eb6688fb8930d627104d720ecd6f7e5a4 and a bounded completion
record PR after exact-main verification. No administrator bypass, product start,
new probe, dependency/toolchain change or parent-task completion is authorized.

Classification: EXPECTED_GAP for main evidence; SPEC_STALE/TEST_COVERAGE for the
route test's fixed in-progress action. Its accepted two-state mapping is now
IN_PROGRESS → COMPLETE_REVIEWED_NATIVE_FOUNDATION, DONE → DRAFT_BROKER_FOUNDATION_GATE.
Read the existing validated lifecycle record, preserve exact cross-document
agreement/negative checks, and test both transitions. The DONE action is planning
only; it cannot authorize Broker implementation or bypass its separate start gate.
The completion PR may change this one document test, lifecycle evidence and the
existing route/current-state documents; runtime code and research sources stay fixed.
Run ordinary code-bearing PR/main checks for the test correction before delivery;
do not weaken CI classification. No DONE record until the actual product-code
merge has passed main verification. Earlier no-merge limits are superseded only
for this bounded completion workflow.

Completion verified: PR #16 source 3e08fe2eb6688fb8930d627104d720ecd6f7e5a4 passed
run 35515708386; actual merged main a504def62c9c2283d75391bd94dc159b5b962af8 passed
run 35516865035, including Formal, real second UID, supply and Merge gate. PR/main
CodeQL also passed with no open alerts at the checked heads. Full evidence and
the historical dismissed false-positive exclusion are in reviewed plan §9.
The scoped foundation is DONE; implementation and product authority are NONE.
Parent TASK-012 is NOT_CLAIMED and the old strict profile remains BLOCKED. Only
drafting the separate BROKER_FOUNDATION gate is next, not production execution.
Earlier in-progress/start statements below are dated historical decisions, not
current authority or pending evidence for this completed scope.

### Reviewed foundation review and PR validation — 2026-09-20

After the local implementation report, the user's next “开始下一步” continues the
announced review/commit/PR CI stage. This supersedes only the earlier turn's
no-commit/no-push/no-PR restriction for this delivery. Record and submit the pure
foundation plus its already-authorized uncommitted route/ADR and R0 research
sources as prerequisite history; do not rerun probes or expand research. No
production execution, system/configuration change, dependency change, force push,
branch-protection bypass or automatic merge is authorized by this stage.

Classification: EXPECTED_GAP for hosted verification, not an implementation blocker.
Local re-review found no new blocking defect in the pure evaluator: it does not
authenticate inputs or mint execution authority. Candidate identity/freshness and
failure order match the accepted contract. Existing protocol/package tests remain
mandatory. This is a same-agent local review, not an independent external audit.
Create a normal PR, inspect its exact-head gates and CodeQL results, and leave it
open for merge authorization. Keep lifecycle IN_PROGRESS and main evidence PENDING;
no PR-only result completes the scope. BROKER_FOUNDATION remains a prerequisite to
actual execution-profile implementation after this foundation is accepted.

Completion-transition re-review found REPO_STALE/TEST_COVERAGE in the test fixture
normalizer: substring replacement of authority NONE also changed product_authority
when consuming a real DONE ledger. Reproduced with a synthetic DONE-to-progress
round trip; fix by matching the whole scalar line in only the scoped section.
Retain a regression for that round trip and other sections unchanged. Production
evaluator and ledger policy are unchanged; validate the new exact PR head, not the
superseded run. This avoids another source edit merely to record future completion.
The companion direction test now exercises its negative mutations in both valid
lifecycle states too; its authority mutation formerly assumed IN_PROGRESS and
would become a no-op at DONE. Neither fix changes the accepted authority policy.

### Reviewed admission foundation start — 2026-09-20

The user's “开始下一步” accepts implementation of the reviewed plan §5 after its
local start review. Classification: EXPECTED_GAP for the pure evaluator/accounting;
SPEC_STALE for draft-only authority and underspecified snapshot binding. Accept
§5.4's closed typed contract before writing code. This scope has no hard-memory or
production-backend prerequisite; old strict TASK-012 BLOCKED is not its blocker.
Gate ACCEPTED; scoped lifecycle IN_PROGRESS; implementation authority
REVIEWED_NATIVE_FOUNDATION_ONLY; product authority NONE. No parent TASK-012 DONE.

Exact files remain §5.2 plus routing-only synchronization of the eight retained
proposal/research route documents and ADR-0020. Existing TEST-BOOT-002 workspace
all-target tests execute the new integration target; document regression checks
its stable mapping and presence. No historical CI ID set, workflow or dependency
changes are required. Code may be refactored only within this pure boundary;
no signature/cryptographic verification, installation, IO, spawn, Broker or grants.
Local validation does not create reviewed PR/main evidence. Keep IN_PROGRESS until
the required actual formal/second-UID/supply PR/main evidence is reviewed; this
turn does not authorize a commit, push, PR or external settings change.

Local implementation follow-up: evaluator and scoped accounting are implemented;
developer gate passed on the uncommitted worktree. Exact evidence and exclusions
are in reviewed-native plan §7. Retained TASK-010 assertions that froze global
authority NONE were SPEC_STALE/TEST_COVERAGE: restrict them to completed-task
authority, keeping the new scoped ledger checks and product NONE independent.
Scope remains IN_PROGRESS with LOCAL_PASS, not DONE; no hosted evidence is inferred.

### Reviewed native admission direction accepted — 2026-09-20

CONFLICT:
Source A: SEC-002 / AC-020 and the original TASK-012 candidate require fully
enforced resources before third-party Native execution; ADR-0020 deferred it.
Source B: after explicit explanation of weaker DoS protection, the user accepts
native execution with mandatory per-artifact review, retained runtime safeguards
and defined residual memory risk: “可以，开始吧”.
Recommended canonical decision: accept ADR-0021 and Specification §0.8. Define a
separate REVIEWED_NATIVE profile; do not silently label reviewed packages
TRUSTED_NATIVE or change old SANDBOX_ONLY evidence. All third-party admission
requires review. The memory exception does not waive filesystem/network/IPC,
custody, Broker/credential, lifecycle, disk or other applicable boundaries.
Reason: explicit product risk tradeoff, not new evidence that hard memory works.
Impact: decision/docs/test synchronization and a bounded pure admission-foundation
start draft in REVIEWED-NATIVE-PLUGIN-DEVELOPMENT-PLAN.md. Production authority
remains NONE; old strict candidate stays BLOCKED, existing DONE untouched. This
supersedes the earlier immediate R0-B/VM-comparison route and indefinite third-party
deferral, not the built-in dependency/migration order or Ubuntu deferral.
Classification: CONFLICT resolved by explicit policy change; runtime components
are EXPECTED_GAP, candidate mechanisms/budgets remain UNKNOWN until their gates.
Status: RESOLVED for direction; implementation gate DRAFT, no runtime qualification.

The user's follow-up permits necessary refactoring of implemented code. Future
scoped gates may include exact required interface/test corrections with preserved
functional, data and wire compatibility. It does not require a rewrite or authorize
unrelated data/protocol changes, running unknown code or immediate product activation.
This turn changes no production crate; all earlier dirty-worktree work is preserved.

### Native execution-boundary comparison — 2026-09-20

Historical research decision; its next-experiment direction is superseded by ADR-0021.

The user's “开始下一步” authorizes the read-only candidate comparison following
R0B002 section 5 and its documentation/traceability updates, not a new executable
experiment. Scope: MACOS-NATIVE-EXECUTION-BOUNDARY-COMPARISON.md, the native roadmap
and research index, AGENTS, current decision/review/plan/intake records and version
ledger, plus document_traceability. Preserve all earlier research sources/evidence,
production code, package/protocol bytes, migrations and existing task completion.
No VM/container/extension installation, download of runnable images, signing,
registration, root, new dependency or external support request is authorized.

Classification: EXPECTED_GAP for absent execution adapters; UNKNOWN for total host
resource accounting and managed-extension quota contract; prospective CONFLICT
between a Linux guest recommendation and the current Darwin-only package contract.
The comparison must distinguish macOS native host, Darwin plugin ABI and guest OS.
Neither VM guest memory nor Wasm linear memory is complete host-resource evidence.
No backend or security exception is accepted. A compatibility choice is required
before selecting one bounded state-changing experiment; do not build both backends
or silently redirect work to TASK-015/Ubuntu product development.

### R0-B second bounded memory experiment — 2026-09-20

The user's “继续进行下一步” continues native feasibility research. Classification:
UNKNOWN for alternative memory-enforcement entry points, not a changed security
contract. Authorize only `scripts/native-research/r0b-002.c`, `r0b-002.sh` and
`docs/proposals/MACOS-NATIVE-R0B-002.md`, with corresponding route/evidence/version
and document-traceability updates. Reuse earlier research helpers read-only.
This batch checks a self-only memorystatus limit request and RLIMIT_DATA using
at most one owned 8 MiB mapping plus one untouched 4 MiB attempt per child;
two fixed cases, three serial repetitions, 5-second child / 10-second supervisor
deadlines and a 120-second batch deadline. No privileged execution, entitlement
addition, signing, registration, foreign process access, system settings, network
probe, external program/plugin or product implementation is authorized. Kernel
source findings are version-pinned inference, not proof of this running kernel.
An unexpected API success is evidence requiring review, never backend acceptance.

Completion: six observations in MACOS-NATIVE-R0B-002.md show EPERM for the
self-only memorystatus request, and an existing-mapping counterexample for
RLIMIT_DATA. Read-only public API/source review found no host-configurable hard
memory quota contract in the inspected managed-helper surface. Stop expanding the
current Seatbelt + AS/DATA combination as a complete memory solution. Next compare
execution-boundary candidates or obtain new supported mechanism evidence; no
architecture/security change, external consultation or system registration is
implicitly authorized. This batch's finite research authority is now NONE.

### Native feasibility priority and R0-B first experiment — 2026-09-20

User direction: resolve native feasibility next; do not redirect the current work
to TASK-015. Classification: SPEC_STALE for the previous immediate drafting route.
This amends the immediate scheduling portion of ADR-0020, not its first-release
scope, security constraints or scoped dependency graph. macOS remains first;
Ubuntu and third-party product activation remain deferred. Pure foundations have
not acquired a new technical dependency, but are not this turn's priority.

The user's “开始吧” authorizes the bounded R0-B first candidate experiment in
`docs/proposals/MACOS-NATIVE-R0B-001.md`: self-authored finite native processes,
self-applied Seatbelt, private disposable files and small memory observations.
Exact research scope: three new files `scripts/native-research/r0b-001.c`,
`scripts/native-research/r0b-001.sh`, `docs/proposals/MACOS-NATIVE-R0B-001.md`;
reuse the corrected controller source read-only. Route documents, ADR-0020,
document_traceability and document-version records are included for consistency.
No existing R0-A source/evidence is overwritten. No production crate, dependency,
signing/registration, system configuration, mount, root, downloaded executable,
real media, network connection or arbitrary user code is authorized. Deprecated
Seatbelt is a research candidate only, not an accepted product API. Product
authority remains NONE; TASK-012 stays BLOCKED until its actual gate is accepted.

Start status: bounded research only; record observed limits and counterexamples
in the experiment document before any R1 decision. No full hostile qualification
is required merely to run these small trusted probes; no result can grant it.

First-batch completion: MACOS-NATIVE-R0B-001.md records nine final bounded
observations. Two-slot logical lengths and tested path/fork denials worked; a
pre-existing 8 MiB mapping increased footprint by more than the 1 MiB AS headroom
while VAS stayed constant and a new 4 MiB mapping was denied. This refutes that
specific physical-growth argument, not all native backends. Total memory and
full resource/custody/lifecycle qualification remain UNKNOWN. First-batch research
authority ends; the current priority remains native feasibility, not TASK-015.
No product/backend acceptance or broader experiment is inferred.

### macOS Native support completion planning — 2026-09-20

R0 correction start — 2026-09-20: the user authorizes repair of the reviewed
research harness only. Classification: REPO_STALE for cleanup, FD inheritance,
evidence semantics/provenance, batch deadline and self-test defects; SPEC_STALE
for the earlier unqualified R0-A completion claim. Scope: the seven files under
scripts/native-research and their existing research/canonical records. Bounded
self-tests and renewed R0-A observations are included; no production code,
TASK-012 start, R0-B state-changing experiment, new dependency or security-contract
relaxation is authorized. Old observations remain historical, not corrected-harness
evidence. Completion requires the added fault regressions and fresh bounded results.

The user requests self-owned completion of missing native support, beginning with
comprehensive analysis and a staged development plan. This accepts the engineering
direction (reuse OS enforcement, implement MengXia-specific control), not a selected
backend, new resource guarantee, implementation start or third-party activation.
ADR-0020's built-in-first delivery and deferred Ubuntu remain unchanged. The current
product drafting action remains TASK-015 PLAN_FOUNDATION; native research is a
separate bounded workstream, not a restored prerequisite to pure foundations.

```text
CONFLICT:
Source A: deferred TASK-012 proposal section 10.1 infers ineffective allocation enforcement from the RLIMIT_AS/RLIMIT_RSS alias and an older manual; the candidate also assumes a process model not established for ExtensionFoundation.
Source B: ordinary self-process probes on the current macOS 27 tuple reject tested 32 MiB malloc/mmap allocations under a virtual-address limit, retain that limit across one self-exec and reject raising the hard limit; Apple documents possible extension-process reuse and disconnection without automatic termination.
Recommended canonical decision: correct the primitive-level research premise, retain the unresolved total-resource and lifecycle gates, and compare complete launch models before selecting a backend.
Reason: neither a negative Mach API result nor a successful allocation-denial sample establishes the behavior of every candidate backend.
Impact: no product enforcement claim, task DONE, security relaxation, runtime dependency, migration or completed-task reopening; the old TASK-012 candidate must be reconciled before any future acceptance.
Classification: SPEC_STALE for the RLIMIT_AS rejection rationale; EXPECTED_GAP for absent native execution/control; UNKNOWN for complete resource, extension custody and lifecycle guarantees; CONFLICT if the existing candidate is transplanted unchanged.
Status: OPEN for backend qualification and future candidate reconciliation; planning direction recorded, not an implementation start.
```

The working plan is `docs/proposals/MACOS-NATIVE-SUPPORT-DEVELOPMENT-PLAN.md`.
It defines research/qualification/product boundaries, a resource-coverage matrix,
task ownership, compatibility work and explicit stop conditions. Research needs
bounded harmless probes, not already-completed production qualification; later
hostile execution still requires the accepted containment/resource prerequisite.
No production or repository implementation authority is granted in this record.

The user subsequently authorized only the bounded R0 research work and explicitly
paused TASK-012. The initial R0-A observation on macOS 27/Xcode 27/SDK 27 recorded:
the closed 12-case harness ran three serial attempts per case, its 11 negative
evidence tests passed, and all 36 real observations were structurally valid with
confirmed cleanup. It demonstrated specific relative-address-space, per-file,
descriptor and deadline behavior; it did not establish total physical/shared/GPU
memory or aggregate writable-space enforcement.

R0-B performed read-only preflight only. ExtensionFoundation APIs are present, but
the host has no valid code-signing identity and no extension was signed, registered,
started or invalidated. The current `/usr/bin/sandbox-exec` digest/CDHash differs
from historical macOS 26 evidence, so that attestation cannot be carried forward.
No Seatbelt profile or external/media executable was run. The accepted research
convergence is therefore `INCONCLUSIVE`, not GO or NO-GO. TASK-012 remains
`DRAFT / BLOCKED / authority NONE`; R0 does not satisfy R1, BUILTIN_EXECUTION,
AC-021/AC-022 or any product start. The exact evidence and next evidence-changing
condition are recorded in `MACOS-NATIVE-R0-RESEARCH-DESIGN.md` v0.2.1. Its correction
record supersedes the initial harness acceptance; old observations and the three
defective negative tests are not proof of the corrected semantic/cleanup behavior.

R0 correction completion — the bounded correction passed 17 reason-checked
negative evidence tests, 2 evidence-outcome tests, 8 controller scenarios, 3 errno
assertions, and 36 renewed real observations. Section 9.4 records the exact
schema-2 artifacts and limits. Temporary correction authority is now NONE; no
production start or backend qualification is inferred. Product task states and
the current PLAN_FOUNDATION drafting action are unchanged.

### MAINT-002 execution decision

Classification: REPO_STALE / CONFLICT. Repeated identical CI checks and current
document-version constants create maintenance debt. ADR-0015 accepts bounded
deduplication, independent shared supply, fast feedback and declarative lifecycle
records under the user's implementation request. The existing TOML dependency
assumption is corrected to a closed dependency-free parser; native-component
results cannot claim full supply or task acceptance. Draft suppression stays
NOT_ENABLED. Product authority is NONE and MAINT-002 does not block TASK-011.

Maintenance authority: NONE / DONE after reviewed PR run 34676854969 and exact
merged-main run 34677363307 passed. Completion evidence and measured tradeoffs are
in the MAINT-002 plan §12. ADR-0015 remains the CI execution decision. Completed
tasks retain their historical evidence and revoked authority; S6 is NOT_ENABLED.

下列基线始于 canonical specification v1.0.1，并包含至 v1.1.45 的独立审查、foundation gate、TASK-001/TASK-002/TASK-004/TASK-003/TASK-005/TASK-006/TASK-007/TASK-008/TASK-009/TASK-010/MAINT-001 completion、TASK-004-before-TASK-003 authority sequencing、post-TASK-007/post-TASK-009 corrections，以及 accepted TASK-005/TASK-006/TASK-007/TASK-008/TASK-009/ADR-0010/ADR-0011/ADR-0012/ADR-0013/ADR-0014 contracts；完整约束与理由见当前规范、accepted supplements 和 Review 记录。TASK-010 foundation is complete and its authority is revoked to NONE.

| ID | 决策 | 状态 | 来源 |
|---|---|---|---|
| `BASE-001` | V1 使用 Rust、Tokio、SQLite、proto3、JSON Schema 2020-12 与 Cargo Workspace | `ACCEPTED` | Implementation Spec §0.4 |
| `BASE-002` | 产品采用 local-first、vendor-neutral 架构 | `ACCEPTED` | Executive Summary |
| `BASE-003` | V1 不实现 UI，所有动作通过 CLI + Core API 完成 | `ACCEPTED` | §3 |
| `BASE-004` | Canonical persistence 使用 State + append-only events + rebuildable projections + Blob Storage | `ACCEPTED` | `DATA-001` |
| `BASE-005` | 第三方或未知 Native Plugin 必须受 OS 强制 sandbox，否则拒绝激活 | `ACCEPTED` | `SEC-002` |
| `BASE-006` | 真实 Provider Credential 和网络接入晚于安全隔离、Lease 与 Broker | `ACCEPTED` | Executive Summary |
| `BASE-007` | V1 为 single-Library、single-local-owner trust domain；Project 不是 tenant | `ACCEPTED V1` | `DEC-016`, review `REVIEW-002` |
| `BASE-008` | actor 只能由已认证 IPC channel 派生；request 不得声明 actor/Admin role | `ACCEPTED` | `DEC-017`, review `REVIEW-001` |
| `BASE-009` | 初始 IngestAsset vertical slice 仅支持非破坏性的 copy mode | `ACCEPTED V1` | `DEC-018`, review `REVIEW-009` |
| `BASE-010` | 有限 safety cap 在使用它的 task 前阻塞；性能 SLO 仍须测量 | `ACCEPTED` | `DEC-019`, review `REVIEW-008` |
| `BASE-011` | Foundation pin Rust/MSRV 1.98.0 and bundled SQLite 3.53.4 with verified official source/checksum | `ACCEPTED` | `ADR-0003`, `OQ-003` |
| `BASE-012` | arm64 macOS is the initial foundation platform; ordinary Client is UID/channel-derived; Admin and third-party Native Plugin remain disabled | `ACCEPTED V1 FOUNDATION` | `ADR-0004` |
| `BASE-013` | TASK-002..TASK-005 use finite configurable foundation caps; later Plugin/Provider/release caps remain open | `ACCEPTED PARTIAL` | `ADR-0005`, `OQ-006` |
| `BASE-014` | Stable TEST obligations are declared before task start, implemented during the owning task and executable with PASS evidence before DONE | `ACCEPTED` | Specification §0.5, `REVIEW-016` |
| `BASE-015` | First-create bootstrap accepts an absent or correctly owned empty target and rejects canonical/non-empty/unsafe targets | `ACCEPTED` | `ADR-0004`, `REVIEW-018` |
| `BASE-016` | Whole-V1 readiness and scoped task authorization are separate; completed TASK-001/TASK-002 evidence does not authorize a later task whose own gate is absent | `ACCEPTED` | `REVIEW-019`, Plan v0.3.7 |
| `BASE-017` | TASK-004 creates durable Library owner/lock context before TASK-003 activates local Client IPC; IPC consumes the context without depending on SQLite | `ACCEPTED` | user-selected Option A; Specification v1.1.8; TASK-003 gate analysis |
| `BASE-018` | TASK-005 local custody uses opaque source/root capabilities, atomic logical/physical reservation, exact-case no-clobber CAS, stable backend-instance identity and fail-closed cleanup; completion grants no later-task authority | `ACCEPTED / VERIFIED` | ADR-0007; Specification v1.1.18 through v1.1.21; TASK-005 supplement and formal run `33073580258` |
| `BASE-019` | Repository CI uses fail-closed docs/developer/formal scopes and a non-recursive component graph; code formal evidence retains every owned stable mapping and the separate real second-UID job | `ACCEPTED / VERIFIED` | ADR-0010; `REVIEW-CONFLICT-023`; reviewed run `33482363576` |
| `BASE-020` | Public-repository governance moves formal evidence before code merge, preserves exact post-merge attestation and separates safe developer compatibility from exact toolchain attestation | `ACCEPTED / VERIFIED / MAINT-001 DONE` | ADR-0013; PR `#1`; runs `34565503807`/`34566194911`; `REVIEW-CONFLICT-037`..`REVIEW-GAP-042`; `REVIEW-CONFLICT-043`; `REVIEW-GAP-044`; `REVIEW-CONFLICT-045` |
| `BASE-021` | TASK-011 uses a separate closed `mengxia.plugin.v1` protocol over caller-supplied streams with finite frame/depth/queue/session/stderr/deadline caps; production launch and sandbox remain TASK-012 | `ACCEPTED / VERIFIED` | ADR-0017; proposal v0.1.2; PR `#12`; runs `34761111053`/`34761648787`; AC-101..AC-103 |

## 开放决策

不得在实现中静默替这些项目作决定。开始依赖相关选择的任务前，应补充候选方案、证据、影响和结论。

Canonical Open Question ID 以规范 §24 的 `OQ-*` 为准；本表不得建立第二套编号。

| ID | 问题 | 阻塞范围 | 状态 |
|---|---|---|---|
| `OQ-001` / `OQ-002` | ADR-0019 保留双版本独立验收；ADR-0020 接受 macOS 内置功能优先，第三方 Native 与 Ubuntu 延后 | 适用的执行 profile / release；不阻塞无执行副作用的内置业务基础 | `PARTIAL / BUILTINS FIRST / NATIVE AND UBUNTU DEFERRED` |
| `OQ-003` | Rust/MSRV 与包含 WAL-reset 修复的 bundled SQLite 版本/编译选项/checksum | TASK-001、TASK-004 | `ACCEPTED / ADR-0003` |
| `OQ-004` | canonical Credential store | TASK-016、真实 Provider | `OPEN / BLOCKING` |
| `OQ-005` | 真实 Provider validation targets | TASK-018..TASK-020; 由 TASK-017 的 accepted Provider-selection ADR 关闭 | `OPEN / TASK-017 DECISION OUTPUT / BLOCKING IMPLEMENTATION` |
| `OQ-006` | TASK-002..TASK-005 foundation caps 与 TASK-011 private protocol/log/session caps 已接受；production Plugin process-tree/sandbox、Provider、reference hardware 与 release SLO 仍开放 | TASK-012/TASK-016；release | `PARTIAL / ADR-0005 + ADR-0017 / LATER BLOCKING` |
| `OQ-007` | 审核过的第三方采用独立 REVIEWED_NATIVE profile，不自动成为 TRUSTED_NATIVE | policy/release claim; activation still gated | `DIRECTION ACCEPTED / ADR-0021; IMPLEMENTATION DISABLED` |
| `OQ-008` | retention、hold、orphan 与 raw observation policy | TASK-022、production | `OPEN / BLOCKING` |
| `OQ-009` | rights/data-classification schema | TASK-021、真实 egress | `OPEN / BLOCKING` |
| `OQ-010` | Foundation 明确禁用 Admin；macOS / Ubuntu 各自的 Admin authority/user-presence mechanism 必须单独接受 | TASK-013/TASK-016/TASK-022 and any future storage-root rebind; not TASK-010 foundation/TASK-011 | `DEFERRED / ADMIN DISABLED / LATER BLOCKING` |

TASK011_CANONICAL_GATE: ACCEPTED
TASK011_LIFECYCLE: DONE
TASK011_IMPLEMENTATION_AUTHORITY: NONE
TASK011_PROPOSAL: docs/proposals/TASK-011-GATE-PROPOSAL.md
TASK011_PROPOSAL_VERSION: 0.1.2
TASK011_DECISION: ADR-0017 ACCEPTED

## 冲突记录

发现规范、仓库、官方协议或已接受决策之间的冲突时，追加以下模板：

```text
CONFLICT:
Source A:
Source B:
Recommended canonical decision:
Reason:
Impact:
Classification: EXPECTED_GAP | SPEC_STALE | REPO_STALE | CONFLICT | UNKNOWN
Status: OPEN | RESOLVED
```

### TASK-003/TASK-004 durable owner authority sequencing

```text
CONFLICT:
Source A: TASK-003 required peer UID to equal the recorded Library owner UID and was listed before TASK-004.
Source B: ADR-0004 and TASK-004 assign first durable Library owner creation, Library lock and bootstrap lifecycle to TASK-004.
Recommended canonical decision: execute TASK-004 before TASK-003; TASK-003 receives an already-open Library context and never persists, infers or reads owner authority from request/configuration.
Reason: avoids both a store-boundary violation and a temporary authentication root that would weaken ADR-0004.
Impact: only the dependency order changes. Stable Task IDs/scopes remain; TASK-006/TASK-007/TASK-011 and later dependency semantics remain intact and the graph stays acyclic.
Classification: CONFLICT
Resolution evidence: user accepted Option A on 2026-08-21; repository document dependency tests enforce the accepted edges and reject cycles.
Status: RESOLVED / BASE-017
```

### TASK-005 default Blob root versus TASK-004 exact namespace

```text
CONFLICT:
Source A: canonical configuration fixes `MENGXIA_BLOB_ROOT` default to `<library_root>/storage`.
Source B: completed TASK-004 opens and synchronizes only the exact `.mengxia.lock + library.sqlite3` completed state.
Recommended canonical decision: accept ADR-0007 and the TASK-005 supplement; permit one exact descriptor-verified `storage` directory only beside the completed canonical state, retain every bootstrap/recovery denial, and bound enumeration before collecting an unexpected fourth candidate.
Reason: changing the default causes downstream configuration drift, while a permissive namespace would weaken completed filesystem authority.
Impact: TASK-005 depended on TASK-004 and implemented the narrow platform/store compatibility change with retained regression tests. Commits `88e7b3413db5607651f2c842f6d0c1f03d513968` and `f516faafe50707b88f51f25c03be07f917f8943f` passed reviewed formal run `33073580258`; TASK-004 remains DONE and TASK-005 completion grants no later authority.
Classification: CONFLICT plus canonical TASK-005 dependency/scope `SPEC_STALE`; the implementation gap is now closed and verified.
Status: RESOLVED / BASE-018 / ADR-0007 / IMPLEMENTED / VERIFIED / SPECIFICATION v1.1.20
```

### `BASELINE-007` TASK-005 completion-state synchronization residue

```text
CONFLICT:
Source A: Specification v1.1.19 §0.4 and the historical CONFLICT-004 disposition still described TASK-005 as awaiting reviewed CI or as an implementation EXPECTED_GAP.
Source B: commits 88e7b3413db5607651f2c842f6d0c1f03d513968 and f516faafe50707b88f51f25c03be07f917f8943f passed reviewed macos-26 formal CI run 33073580258; commit 13a9cc9 recorded TASK-005 DONE and authority NONE.
Recommended canonical decision: update only current-state and resolved-disposition prose to the verified completed state while preserving explicitly historical pre-start and pre-CI records.
Reason: current-state residue can make a later Codex reopen completed work or misread implementation authority, while rewriting historical records would destroy evidence chronology.
Impact: Specification v1.1.20, Review v1.1.30, Plan v0.3.30 and Intake v1.3.25 synchronize current facts; TASK-005 evidence, contract and behavior do not change.
Classification: SPEC_STALE
Status: RESOLVED
```

### `REVIEW-CONFLICT-008` TASK-013 accepted dependency and AC ownership synchronization

```text
CONFLICT:
Source A: Specification v1.1.19 TASK-013 omitted TASK-007 and the accepted AC-024/AC-026/AC-028 ownership details.
Source B: the accepted TASK-003 supplement and Plan require TASK-013 to depend on TASK-007, TASK-009 and TASK-012, own terminal AC-028, and implement only the named privileged-dispatch denial contribution without claiming AC-029.
Recommended canonical decision: synchronize the Specification TASK-013 body exactly to the already accepted supplement and Plan mapping.
Reason: TASK-007 supplies CommandRecord/principal binding required for honest AC-028 completion; this is an accepted dependency correction, not new implementation authority.
Impact: future TASK-013 start-gate analysis receives the correct prerequisite and acceptance set; no task starts and no architecture changes.
Classification: SPEC_STALE
Status: RESOLVED
```

### `REVIEW-CONFLICT-009` TASK-010 Admin gate synchronization

```text
CONFLICT:
Source A: Specification v1.1.19 TASK-010 listed only TASK-001 and TASK-002 as dependencies.
Source B: Specification OQ-010, the minimum Plugin Admin operation registry and Plan require accepted Admin evidence before install, approve, activate or revoke privileged flows.
Recommended canonical decision: add the scoped OQ-010 dependency to the TASK-010 body without claiming that non-executing package inspection itself proves Admin authority.
Reason: the task as planned contains privileged mutations, but a broader statement would incorrectly block evidence-only inspection semantics.
Impact: TASK-010 remains BLOCKED; no Admin endpoint or implementation is authorized.
Classification: SPEC_STALE
Status: RESOLVED
```

### `REVIEW-CONFLICT-010` OQ-005 Provider-selection gate ownership

```text
CONFLICT:
Source A: Plan v0.3.29 and Decisions v0.3.19 listed OQ-005 as a prerequisite blocking TASK-017.
Source B: Specification TASK-017 exists to choose the concrete validation Providers and accept their ADRs, while OQ-005 explicitly blocks TASK-018 implementation rather than the selection task itself.
Recommended canonical decision: TASK-017 depends on TASK-016 and closes OQ-005 through accepted Provider-selection ADRs; OQ-005 blocks TASK-018 through TASK-020 implementation until then.
Reason: making a decision an input to the task that owns that decision creates a circular gate.
Impact: TASK-017 remains currently BLOCKED by TASK-016, but its future entry gate is no longer circular; no Provider is selected by this correction.
Classification: CONFLICT
Status: RESOLVED
```

### `REVIEW-CONFLICT-011` TASK-005 completion AC evidence mapping

```text
CONFLICT:
Source A: Plan v0.3.30 marked AC-075 through AC-079 PASS but attached the source, capacity, publish, backend-identity and cancellation explanations to the wrong AC numbers.
Source B: Specification §19.8 and the accepted TASK-005 supplement §12 define AC-075 as descriptor authority, AC-076 as stable non-destructive source, AC-077 as bounded verified streaming/control, AC-078 as finite admission/capacity and AC-079 as durable no-clobber publish including Location identity.
Recommended canonical decision: retain every PASS result and executable TEST record, but realign each completion explanation and named evidence to its canonical AC definition.
Reason: the tests passed, but an incorrect evidence-to-acceptance explanation can mislead later audits and downstream contract work.
Impact: Plan v0.3.31 corrects documentation only; no test outcome, implementation behavior or completed-task lifecycle changes.
Classification: SPEC_STALE
Status: RESOLVED
```

### `BASELINE-008` completed-foundation current-state residue

```text
CONFLICT:
Source A: Intake v1.3.25 still classified TASK-004 as active slices with formal supply-chain PASS pending, and Review v1.1.30's current finding-disposition row omitted completed TASK-005; Plan also abbreviated TASK-010's OQ-010 scope to install/approve.
Source B: reviewed run 32695815747 proves TASK-004 DONE, reviewed run 33073580258 proves TASK-005 DONE, and the canonical TASK-010 gate covers install, approve, activate and revoke privileged flows.
Recommended canonical decision: synchronize only current-state/disposition and gate-scope prose while preserving historical pre-completion records.
Reason: these are stale summaries that can cause a later reviewer to reopen completed work or understate an Admin gate.
Impact: Review v1.1.31, Plan v0.3.31 and Intake v1.3.26 become consistent with Specification v1.1.21; no later task is authorized.
Classification: SPEC_STALE
Status: RESOLVED
```

### `REVIEW-CONFLICT-012` TASK-003 endpoint pre-publication crash recovery

```text
CONFLICT:
Source A: Specification AC-064 and TEST-ENDPOINT-003 require deterministic endpoint collision/recovery lifecycle, including crash recovery; the accepted TASK-003 endpoint contract requires cleanup to revalidate the exact socket edge before removal.
Source B: runtime endpoint publication bound the final pathname before applying mode 0600, while stale recovery and the ModeSocket failure cleanup accepted only an already-0600 socket. A crash or injected failure in that window could therefore leave an owned socket that the next daemon start refused to recover.
Recommended canonical decision: retain final publication mode 0600 and the 0700 owner-only runtime directory, but allow recovery inspection of an unpublished socket edge to accept any mode only when the exact runtime authority, owner UID, socket type, empty ACL, identity stability and refused-connect proof all validate. Capture and compare the just-bound inode identity for in-process rollback; keep ordinary client validation strict at mode 0600.
Reason: process-global temporary umask mutation is racy in a multithreaded daemon. The bounded unpublished-edge rule closes recovery without weakening the published endpoint contract or claiming cross-UID reachability through the 0700 parent.
Impact: runtime endpoint recovery and TEST-ENDPOINT-003 evidence are corrected; AC-062 peer-UID authentication is unchanged.
Classification: REPO_STALE
Status: RESOLVED / implementation and regression evidence required in this correction set
```

### `REVIEW-CONFLICT-013` TASK-007 protocol intent drift

```text
CONFLICT:
Source A: accepted TASK-007 proposal v0.1.3 assigns HANDSHAKE_ONLY=0 and SINGLE_COMMAND=1, requires the legacy handshake client to send HANDSHAKE_ONLY, and requires the legacy handshake server to reject command intent.
Source B: the current proto assigned an extra UNSPECIFIED=0 value and shifted the accepted values to 1/2; request_handshake sent UNSPECIFIED and serve_handshake did not validate intent.
Recommended canonical decision: return the schema and both legacy protocol helpers to the accepted proposal values and validation behavior; regenerate the checked-in descriptor and provenance evidence.
Reason: the proposal is accepted authority and there is no accepted ADR or specification change authorizing the drift.
Impact: TASK-007 protocol implementation and tests change; existing TASK-003 wire fields remain backward-compatible because omitted proto3 intent decodes as HANDSHAKE_ONLY=0.
Classification: CONFLICT / implementation side REPO_STALE
Status: RESOLVED / implementation and regression evidence required in this correction set
```

### `REVIEW-CONFLICT-014` retained TASK-003 evidence and CLI gate regression

```text
CONFLICT:
Source A: TASK-003 is DONE and its retained TEST-PROTO-001, TEST-HANDSHAKE-001 and CLI evidence must continue proving the accepted 1.0 contract independently of later extensions.
Source B: TASK-007 replaced the TASK-003 full-file proto/descriptor hashes with current extended hashes, and the retained daemon help assertion required the two legacy options to remain adjacent, so insertion of --blob-root caused the formal TASK-003 gate to fail even though both legacy options remained present.
Recommended canonical decision: make TASK-003 evidence assert the stable legacy schema/wire surface and legacy CLI tokens rather than the mutable full extended artifact or option adjacency; move exact current-artifact provenance ownership to TASK-007.
Reason: a completed task's evidence must remain meaningful without forbidding compatible extension, and the formal dependency chain must detect behavioral regressions rather than harmless help ordering.
Impact: retained tests and scripts change; no TASK-003 runtime capability is reopened or expanded.
Classification: REPO_STALE plus evidence-ownership CONFLICT
Status: RESOLVED / regression evidence required in this correction set
```

### `REVIEW-CONFLICT-015` cross-kind core ID byte reuse

```text
CONFLICT:
Source A: Specification §1.1 states that core IDs MUST NOT reuse the same raw bytes across object kinds, and AC-084 requires Asset/Revision/Representation/Resource identity invariants.
Source B: AssetGraph registration validated relationships and same-kind duplication but did not reject an AssetId, RevisionId, RepresentationId and ResourceId constructed from the same raw bytes.
Recommended canonical decision: validate raw-byte pairwise uniqueness for every object ID introduced by one managed registration before mutating the graph, and retain a regression test using equal bytes under different ID types.
Reason: strong Rust wrapper types prevent accidental type interchange but do not themselves enforce the normative cross-object byte-uniqueness invariant.
Impact: invalid registrations fail with validation error; valid persisted representations and schemas do not change.
Classification: REPO_STALE
Status: RESOLVED / implementation and regression evidence required in this correction set
```

### `REVIEW-GAP-004` orphan requirement ownership

```text
CONFLICT:
Source A: OPS-001 through OPS-003, API-011, PERF-002 and SEC-008 are normative V1 requirements.
Source B: the task plan did not name an implementation owner for those requirements, allowing them to remain outside task start/completion gates.
Recommended canonical decision: assign OPS-001 through OPS-003 and SEC-008 to TASK-013 audit/observability foundation, API-011 to TASK-008 query/list foundations and PERF-002 to TASK-023 release verification; every owning task must add stable acceptance/test evidence before start.
Reason: explicit ownership prevents normative requirements from becoming release-time surprises while leaving their concrete metrics and still-OPEN policy choices to the owning gate.
Impact: future task scope and prerequisite documentation are synchronized; this record does not start those tasks or invent OPEN thresholds.
Classification: EXPECTED_GAP
Status: RESOLVED / planning ownership only
```

### `REVIEW-CONFLICT-016` TASK-007 handshake compatibility and error fidelity

```text
CONFLICT:
Source A: accepted TASK-007 proposal v0.1.4 preserves the existing HANDSHAKE_ONLY
          negotiation predicate, requires only SINGLE_COMMAND to use an exact 1.1
          range, and retains the protocol-1.0 ID_GENERATION_UNAVAILABLE envelope.
Source B: the daemon dispatcher accepted HANDSHAKE_ONLY only when min=max=0, while
          the retained predicate accepts min=0 with max>=0; correlation-ID failure
          closed the 1.1 handshake without its retained error envelope, and the 1.1
          client coerced every handshake error envelope to version unsupported.
Recommended canonical decision: share the retained handshake rejection envelope,
          restore the legacy min<=max/min=0 predicate in the daemon dispatcher,
          keep exact 1.1 for SINGLE_COMMAND, and validate/preserve the received
          protocol-1.0 handshake error code on the 1.1 client path.
Reason: additive protocol 1.1 may not narrow a valid completed 1.0 negotiation or
        lose the accepted stable error classification before an operation starts.
Impact: core-proto session implementation and compatibility/error regressions only;
        descriptor bytes, operation semantics and protocol versions do not change.
Classification: REPO_STALE
Status: RESOLVED / implementation and regression evidence required in this review set
```

### `REVIEW-CONFLICT-017` Library-config post-read authority revalidation

```text
CONFLICT:
Source A: accepted TASK-007 proposal v0.1.4 requires the retained config file and
          selected parent edge to be rechecked after bounded positional reading;
          any ownership, type, link-count, mode, ACL, identity or metadata mismatch
          must fail before bytes enter the resolver.
Source B: the reader rechecked directory components and final-edge inode identity,
          but its opened-file post-read comparison covered only device/inode/size/
          mtime and did not revalidate owner, type, link count, mode, ACL or ctime.
Recommended canonical decision: apply the complete owner-only regular-file policy
          to the opened descriptor before and after reading and to the freshly
          reopened final edge, comparing identity, size, mtime and ctime snapshots.
Reason: the authority proof must cover the state at return, not only the state seen
        before reading, and chmod/link/metadata races must fail closed.
Impact: platform config reader and deterministic post-read mutation evidence only;
        configuration syntax, precedence and accepted stable files do not change.
Classification: REPO_STALE
Status: RESOLVED / implementation and regression evidence required in this review set
```

### `REVIEW-CONFLICT-018` product-session permit lifetime

```text
CONFLICT:
Source A: accepted TASK-007 proposal v0.1.4 bounds resident product sessions from
          the atomic handshake-to-session transfer through the sole terminal
          response write/flush/close step.
Source B: the daemon explicitly dropped its client-session semaphore permit after
          joined application completion but before constructing and writing the
          terminal CoreResponse.
Recommended canonical decision: retain the owned session permit until the response
          write/close attempt completes, including the bounded transport-loss path.
Reason: releasing it early makes response-owning product sessions fall outside the
        configured residency cap and weakens the lifecycle invariant used by
        admission and shutdown reasoning.
Impact: daemon permit lifetime and lifecycle regression evidence only; no capacity,
        retry, persistence or wire contract changes.
Classification: REPO_STALE
Status: RESOLVED / implementation and regression evidence required in this review set
```

### `REVIEW-CONFLICT-019` retained test-fixture namespace reproducibility

```text
CONFLICT:
Source A: Plan §7 requires completed-task evidence to remain reproducible on the supported platform, including a long-lived developer host.
Source B: TASK-003 HOME endpoint fixtures and TASK-004 path fixtures used only process ID plus a process-local counter; panic or SIGKILL could preserve a directory, and a later reused PID/counter failed at creation with AlreadyExists before exercising the implementation.
Recommended canonical decision: retain the exact real owner-only path/ACL and crash semantics, but allocate each test-run namespace with a run nonce plus bounded exclusive-create collision retries; use RAII cleanup for normal/panic paths. A crash harness may remove only directories whose ownership it can prove; any retained SIGKILL residue must remain harmless to later runs.
Reason: stale test evidence must not create a false product regression, while cleanup must never guess ownership or weaken the filesystem authority test.
Impact: test-only fixture allocation/cleanup and regressions; no production endpoint, Library path, ACL, recovery or public behavior changes.
Classification: REPO_STALE
Status: VERIFIED / REVIEWED CI RUN 33482363576 PASS
```

### `REVIEW-CONFLICT-020` seven-object managed-completion ID uniqueness

```text
CONFLICT:
Source A: Specification §1.1 and the accepted TASK-006/TASK-007 contracts reject cross-kind raw-ID reuse for every object introduced by one managed registration.
Source B: the prior REVIEW-CONFLICT-015 correction checked Asset, AssetRevision, Representation and Resource only, while TASK-007 also generates Location, DomainEvent and ProvenanceEvent IDs for the same completion.
Recommended canonical decision: validate pairwise uniqueness across all seven generated IDs before constructing or accepting ExternalIngestCompletion, retaining the existing four-graph-ID domain check as defense in depth.
Reason: UUIDv7 collision probability does not waive a normative invariant or deterministic injected-source test.
Impact: duplicate generated IDs become ID_GENERATION_UNAVAILABLE before registration; forged/bypassing completion values fail validation before transaction mutation. Valid results, schemas and migrations do not change.
Classification: REPO_STALE
Status: VERIFIED / REVIEWED CI RUN 33482363576 PASS
```

### `REVIEW-CONFLICT-021` complete Asset operation ownership

```text
CONFLICT:
Source A: FUNC-003, REQ-013 and the minimum operation registry require ingested Assets to be inspectable, listable and materializable, with CreateAssetRevision/RetireAsset/RestoreAsset also reachable through semantic product operations.
Source B: completed TASK-006 supplied persistence only, TASK-007 supplied ingest only, and the prior TASK-008/TASK-009 bodies did not own the remaining product operations.
Recommended canonical decision: TASK-008 owns InspectAsset/ListAssets/MaterializeAsset with API-010/API-011, destination-authority and cleanup gates; TASK-009 owns CreateAssetRevision/RetireAsset/RestoreAsset while consuming the TASK-006 persistence foundation.
Reason: the CLI-only V1 must be able to observe and retrieve what it ingests without retroactively expanding TASK-007.
Impact: future task scope and pre-start contracts are corrected; no TASK-008/009 code is authorized by this planning correction.
Classification: CONFLICT / SPEC_STALE; current code absence is EXPECTED_GAP
Status: RESOLVED / PLANNING OWNERSHIP ONLY
```

### `REVIEW-CONFLICT-022` Core observability foundation ownership

```text
CONFLICT:
Source A: OPS-001/OPS-002 are P0 all-runtime requirements, OPS-003 applies to the metric schema, and TASK-008 owns distinct health semantics through OPS-004.
Source B: REVIEW-GAP-004 assigned OPS-001 through OPS-003 only to TASK-013, whose Plugin/Admin dependencies would leave TASK-008 and TASK-009 runtime paths without the common structured/redacted foundation.
Recommended canonical decision: TASK-008 owns the Core structured-log, redaction, bounded-label and health baseline; TASK-013 contributes Plugin/Broker/audit-specific fields and retains SEC-008 policy ownership.
Reason: observability and content-derived authority are different concerns; moving SEC-008 earlier would be an incorrect conflation, while delaying all Core telemetry creates avoidable retrofit work.
Impact: future task ownership only; no log payload, metric backend, threshold or Admin surface is invented here.
Classification: SPEC_STALE
Status: RESOLVED / SUPERSEDES REVIEW-GAP-004 FOR OPS-001..OPS-003 ONLY
```

### `REVIEW-CONFLICT-023` layered non-recursive CI evidence

```text
CONFLICT:
Source A: completed task evidence must remain reproducible and code-bearing formal
          candidates must retain every owned stable mapping, platform check and
          formal-only fault/stress/scaling obligation.
Source B: unrestricted push plus pull-request triggers can duplicate one commit,
          while TASK-007's recursive predecessor graph repeats workspace, document,
          naming and supply work and applies the same formal cost to docs-only edits.
Recommended canonical decision: accept ADR-0010's fail-closed docs/developer/formal
          trigger matrix and one repository baseline plus one component run per task;
          restrict docs-only classification to AGENTS.md, docs/spec and
          docs/proposals; treat machine-consumed docs/provenance and unknown future
          subtrees as code; preserve standalone task defaults and the separate
          second-UID formal job.
Reason: runtime evidence should be proportional to changed risk, and a future task
        must not increase CI time by recursively replaying every prior aggregate.
Impact: workflow, verification scripts, orchestration tests and synchronized docs
        only; no stable mapping, product behavior, migration or later-task authority.
Classification: REPO_STALE / CONFLICT
Status: VERIFIED / REVIEWED CI RUN 33482363576 PASS / ADR-0010
```

### `REVIEW-CONFLICT-024` materialize-specific command recovery

`CONFLICT / RESOLVED / ADR-0011`: migration 0001 can represent materialization with
an `ASSET_REVISION` result, but TASK-006/007 replay and external-ingest recovery have
different event/terminal semantics. TASK-008 therefore adds dedicated observe,
physical-classify, compare-and-swap reacquire, complete, disposition and
operation-first replay ports. Existing ingest/revision types and behavior remain
unchanged.

### `REVIEW-CONFLICT-025` bounded read ordering without migration

`CONFLICT / RESOLVED / ADR-0011`: TASK-008 uses a 256-event allocator-checked
ListAssets window and hierarchical per-Member Location keysets over existing 0001
indexes. It does not claim `page_size + 1` total scanned rows, use mutable fields as
snapshot authority, add an index or consume migration 0002.

### `REVIEW-CONFLICT-026` two-stage endpoint readiness

`CONFLICT / RESOLVED / ADR-0011`: binding the authenticated endpoint is distinct
from readiness. The endpoint is status-only and `NOT_READY` until the writer and
bounded durable prior-runtime local-claim classification complete. Provider
observation may continue after local readiness; fatal local invariants never become
Provider-style degradation.

### `REVIEW-CONFLICT-027` closed Core observability baseline

`SPEC_STALE / RESOLVED / ADR-0011`: TASK-008 implements the canonical §14.1 and
§15.1–§15.2 Core fields, stable error counters, bounded label registries, durations,
queue/WAL/storage/integrity observations and log-level filtering. TASK-013 only
extends this baseline for Plugin/Broker/audit fields and retains SEC-008.

### `REVIEW-CONFLICT-028` exact TASK-008 operation contracts

`SPEC_STALE / RESOLVED / ADR-0011`: the canonical registry retains exactly
`library.status.v1`, `library.verify.v1`, `library.integrity-issues.list.v1`,
`asset.inspect.v1`, `asset.list.v1` and `asset.materialize.v1` with the protocol,
selector, authority, result, retry and pagination contracts in accepted proposal
v0.2.5. Materialize selects one exact ResourceMember rather than an ambiguous
Representation-only target.

### `REVIEW-CONFLICT-029` AC-015 ownership split

`CONFLICT / RESOLVED`: TASK-008 supplies the local-first readiness/degraded
prerequisite seam only. It cannot mark AC-015 PASS because Provider Run persistence
does not yet exist; complete AC-015 remains owned by TASK-015.

### `REVIEW-CONFLICT-030` retained protocol 1.1 evidence

`REPO_STALE / RESOLVED / ADR-0011`: before the current protocol artifact advances
to 1.2, TASK-008 freezes the reviewed TASK-007 1.1 source, descriptor and provenance
as immutable fixtures. TEST-PROTO-007 verifies those fixtures and compatibility;
TEST-PROTO-008 alone owns current 1.2 hashes.

### `REVIEW-CONFLICT-031` ListAssets snapshot integrity

`DATA_INTEGRITY / RESOLVED / ADR-0011`: format-1 ListAssets requires allocator/max
equality on capture, endpoint existence on continuation, contiguous event traversal
and progress by the actual last stepped sequence. Mismatch or an interior/tail gap
fails closed rather than fabricating or repeating a cursor.

### `REVIEW-GAP-005` extensible durable command outcomes

```text
CONFLICT:
Source A: immutable migration 0001 intentionally permits only ASSET, ASSET_REVISION and LOCATION result kinds for its completed Asset persistence scope.
Source B: TASK-009 and later commands require additional durable replayable result shapes, and SQLite cannot widen the existing CHECK constraint in place.
Recommended canonical decision: accept TASK-009 proposal v0.1.5 and ADR-0012's one forward-only bounded versioned result/event payload mechanism; preserve 0001 bytes and prove existing outcome/event/FK replay through migration 0002 and restore.
Reason: this is expected schema evolution with a reviewed durable snapshot/manifest boundary, not permission to rewrite an applied migration or add per-result-kind rebuilds.
Impact: TASK-009 proposal §3 exact implementation/migration/test scope only; completed TASK-006/007/008 rows and behavior remain valid.
Classification: EXPECTED_GAP
Status: RESOLVED / ADR-0012 / TASK-009 GATE ACCEPTED
```

### `REVIEW-CONFLICT-032` TASK-009 commands in Library verification

```text
CONFLICT:
Source A: ADR-0011 and the accepted TASK-009 proposal require Library verification
          to use a closed operation registry extended by TASK-009 and to accept every
          valid completed TASK-009 command while rejecting unknown operation/result
          pairs as corruption.
Source B: the current verification scanner recognizes only ingest, Asset revision,
          Location record and materialize. Every valid Project, Subject, Work, Take
          or Asset-lifecycle command is therefore reported as fatal graph corruption.
Recommended canonical decision: make the verification scan consume the same checked
          command-row contract as replay, extend its closed operation allowlist to all
          implemented mutation operations, and retain a valid-TASK-009/unknown-token
          regression matrix.
Reason: an integrity verifier must not make a healthy Library unhealthy merely
        because it contains data produced by a completed task.
Impact: TASK-008 verification adapter and TASK-009 regression evidence only; no new
        operation, authority, protocol field or migration byte is introduced.
Classification: REPO_STALE
Status: RESOLVED / shared closed registry and positive/unknown-token regression pass
```

### `REVIEW-CONFLICT-033` ListWork Project-scope existence

```text
CONFLICT:
Source A: accepted TASK-009 proposal §7.3 requires exact Project ancestry for
          Work list and lists NOT_FOUND as an operation-specific failure.
Source B: ListWork derives max(creation_commit_sequence) only from work_items, so an
          unknown Project ID is indistinguishable from an existing empty Project and
          returns an empty page.
Recommended canonical decision: prove the Project row inside the same read
          transaction before cursor capture, returning NOT_FOUND only when that
          authorized scope does not exist.
Reason: empty collection and nonexistent scope are distinct API states, and the
        ancestry check is part of the accepted authorization contract.
Impact: creative query adapter and focused authorization/query tests only.
Classification: REPO_STALE
Status: RESOLVED / same-transaction scope check and missing-versus-empty regression pass
```

### `REVIEW-CONFLICT-034` persisted canonical JSON revalidation

```text
CONFLICT:
Source A: accepted TASK-009 proposal §2.6 requires stored Project policy and Work
          specification bytes plus SHA-256 to be revalidated on read, including the
          duplicate-key, syntax, shape, numeric and resource limits of the pinned
          canonical parser.
Source B: creative query mapping recomputes a digest but then calls the domain's
          trusted app-parser seam directly; that seam checks only length and outer
          braces. A malformed or noncanonical object with a correspondingly changed
          digest can therefore be returned as CanonicalJson.
Recommended canonical decision: parse persisted bytes through the same bounded
          duplicate-rejecting app parser and require byte-for-byte canonical equality
          before constructing query results; add malformed/noncanonical/hash tests.
Reason: a checksum proves byte consistency, not JSON validity or canonical form.
Impact: query rehydration and corruption evidence only; accepted JSON format and
        stored bytes do not change.
Classification: REPO_STALE
Status: RESOLVED / bounded parser revalidation and digest-consistent tamper regression pass
```

### `REVIEW-CONFLICT-035` TASK-009 completion evidence coverage

```text
CONFLICT:
Source A: the accepted TASK-009 proposal claims TEST-AUTH-009 covers complete
          cross-Project context negatives, TEST-CORRUPTION-009 covers typed creative
          rows/relationships/results/events/hashes, and the full reopen validator
          checks every current table contract before worker admission.
Source B: TEST-AUTH-009 currently runs only protocol tests;
          TEST-CORRUPTION-009 runs generic migration/command-codec tests; normal
          current-schema reopen performs quick_check, migration/schema/singleton
          checks only. The claimed creative authorization and row-corruption evidence
          is therefore not independently exercised.
Recommended canonical decision: add focused Project-scope, persisted-JSON,
          relationship/current-pointer and verification-registry negatives; bind the
          named gate functions to those tests; add current-schema FK and creative
          semantic validation without changing immutable migration 0002.
Reason: a stable TEST label is evidence only when its command actually exercises the
        stated obligation.
Impact: post-TASK-009 correction code/tests/gate mapping and canonical evidence;
        no TASK-010+ behavior or privileged capability is authorized.
Classification: REPO_STALE / TEST_EVIDENCE
Status: RESOLVED / current-schema semantic validator and named gate evidence pass
```

### `REVIEW-CONFLICT-036` current TASK-009 repository evidence

```text
CONFLICT:
Source A: current-state prose identifies fa7a0047c95c8b8eba12e859284223a1a78f51e2
          and reviewed run 34552988098 as if they were the current repository head.
Source B: fa7a004 is the reviewed product implementation commit, but completion-doc
          commit 356ffcd was followed by exact gate-alignment correction decfc82;
          current main is decfc82fadfd2a26221007fc67a5bc189845985d and reviewed
          macos-26 run 34554608874 passed both formal and real second-UID jobs.
Recommended canonical decision: preserve fa7a004/34552988098 as implementation
          evidence and record decfc82/34554608874 as the current reviewed completion
          correction baseline. Preserve the historical TASK-009 start record as
          IN_PROGRESS/TASK_009_ONLY rather than rewriting it to DONE/NONE.
Reason: implementation provenance and current exact-head evidence are different
        facts; lifecycle chronology must remain auditable.
Impact: canonical current-state/completion prose and document traceability only.
Classification: SPEC_STALE
Status: RESOLVED / original implementation and current correction evidence separated
```

Resolution evidence: reviewed `macos-26` run `34554608874` passed exact
completion-gate correction head `decfc82fadfd2a26221007fc67a5bc189845985d`.
Post-completion ledger-validation correction `c3fa74a` records and fixes
`REVIEW-CONFLICT-032` through `REVIEW-CONFLICT-035`; canonical current-state
documents retain `fa7a004`/`34552988098` only as original implementation evidence.

### `BASELINE-001` Git repository 初始化

```text
CONFLICT:
Source A: Implementation Specification v1.0.1 记录当前工作区没有 Git 元数据。
Source B: 2026-08-20 已按用户要求初始化本地 Git repository，默认分支为 main。
Recommended canonical decision: 更新仓库现状描述；不改变任何目标架构或 CONFIRMED 决策。
Reason: 这是完成 repository bootstrap 后产生的正常状态变化。
Impact: 规范中的仓库现状改为“Git 已初始化，源代码结构尚未初始化”。
Classification: SPEC_STALE
Status: RESOLVED
```

### `BASELINE-002` 文档基线 commit history

```text
CONFLICT:
Source A: PROJECT_INTAKE_REPORT v1.2.1 still stated that the initialized repository had no commits.
Source B: Git history contains the reviewed documentation baseline commit created on 2026-08-21.
Recommended canonical decision: refresh only the Current State evidence; keep TASK-001 as the first implementation/CI bootstrap task.
Reason: a documentation commit does not mean source, tests or CI exist, but “no commits” is no longer factual.
Impact: PROJECT_INTAKE_REPORT v1.2.2 records commit history without changing target architecture or implementation readiness.
Classification: SPEC_STALE
Status: RESOLVED
```

### `BASELINE-003` TASK-001 后仓库现状

```text
CONFLICT:
Source A: AGENTS.md、Implementation Specification/Review、Implementation Plan Current State 与 PROJECT_INTAKE_REPORT 仍把仓库描述为仅有文档、没有 Cargo workspace、测试或 CI，且把 TASK-001 记为下一步。
Source B: 当前工作区已存在 TASK-001 的 Cargo workspace、17 个 canonical package/binary skeleton、repository verification tests/scripts、CI、Cargo.lock 与 policy 配置；Implementation Plan 已将 TASK-001 标记为 DONE。
Recommended canonical decision: 将所有 Current State 证据同步为“TASK-001 bootstrap 已实现并验证；尚无 TASK-002 domain behavior、schema、migration 或产品能力”，保留后续 task gate，不把空骨架误报为功能实现。
Reason: TASK-001 完成是正常仓库状态变化；陈旧入口会使后续 Codex 重复 bootstrap 或错误判断 task authorization。
Impact: 同步更新 AGENTS.md、Specification v1.1.5、Review v1.1.5、Plan v0.3.5 与 Intake Report v1.3.0；TASK-002 仍为 PENDING，开始前必须建立其稳定 AC/TEST registry 与 start record。
Classification: SPEC_STALE
Status: RESOLVED
```

### `BASELINE-004` TASK-004 本地门禁后 canonical current-state 与 future-task mapping

```text
CONFLICT:
Source A: Specification v1.1.11 的 Current State/Repository Map 仍写 17 个 package、无 schema/migration/Library owner-lock，并在 §18 将 TASK-007 收窄到 `AC-001..AC-006`；将跨后续 Broker/Secret task 的 `AC-024..AC-026` 放入 TASK-012 测试范围。
Source B: commit abe48db 后仓库已有第 18 个 mengxia-platform-fs package、完整 TASK-004 本地实现与 14-ID 本地 PASS；Plan 的 TASK-007 为 `AC-001..AC-009`，TASK-010 为 `AC-027`，TASK-012 为 `AC-020..AC-023`；formal reviewed CI attestation 仍未产生。
Recommended canonical decision: 只同步可观察的 Current State、repository map 与既有 AC 语义映射；TASK-004 保持 IN_PROGRESS，AC-065/TEST-SUPPLY-004/final DONE 继续等待正式 reviewed CI evidence；不改变任何生产实现、迁移字节、依赖顺序、权限边界或后续 task authorization。
Reason: 陈旧 canonical facts 会误导后续实现，而本地证据不能替代 accepted formal CI boundary。
Impact: Specification v1.1.12、Review v1.1.22、Plan v0.3.22、Intake v1.3.17、accepted supplement/ADR references 与 document traceability 同步；实现行为不变。
Classification: SPEC_STALE
Status: RESOLVED
```

### `BASELINE-005` TASK-004 formal CI Xcode distribution provenance

```text
CONFLICT:
Source A: accepted manifest/preflight pinned clang and libtool bytes observed from the local Mac App Store Xcode 26.6 installation and treated them as the formal CI tuple.
Source B: reviewed `macos-26-arm64` image `20260728.0273.1` installs the same Xcode 26.6 build 17F113 from runner-images `Xcode_26.6_Universal` XIP, but its clang/libtool bytes have different stable SHA-256 values; the original CI stopped fail-closed before Cargo.
Recommended canonical decision: retain separate evidence classes; keep default local builds non-attested, and pin only the formal attested profile to the reviewed runner XIP tool bytes. Emit observed non-secret tuple/digests before comparison without accepting fallback values.
Reason: distribution-equivalent version banners do not prove byte identity. Formal evidence must be established on its actual CI distribution, while local development must remain usable without pretending to provide release attestation.
Impact: Specification v1.1.13, ADR-0006 clarification, accepted supplement, provenance manifest, preflight/build constants and supply/document tests synchronize. Runtime behavior, migration bytes, public API and downstream authorization are unchanged.
Classification: CONFLICT
Status: RESOLVED
```

### `BASELINE-006` TASK-004 formal completion evidence

```text
CONFLICT:
Source A: canonical current-state records kept TASK-004 IN_PROGRESS while awaiting corrected reviewed CI attestation.
Source B: commit bfcb151 and reviewed GitHub Actions run 32695815747 passed the exact runner-XIP preflight, retained TASK-001 baseline and all fourteen TASK-004 gates.
Recommended canonical decision: mark TASK-004 DONE with per-TEST, per-AC and applicable security PASS evidence; keep TASK-003 PENDING until its separate stable registry/start gate is reviewed.
Reason: the final external evidence requirement is satisfied, but task completion never grants implicit authority to a dependent task.
Impact: Specification v1.1.14、Review v1.1.24、Plan v0.3.24、Intake v1.3.19、AGENTS current state and document traceability synchronize. No runtime behavior, migration, public API or later implementation changes.
Classification: SPEC_STALE
Status: RESOLVED
```

### `REVIEW-GAP-003` TASK-002 public contract and stable start registry

```text
CONFLICT:
Source A: Specification v1.1.5 and Plan v0.3.5 identified TASK-002's broad value/error goal but did not define stable AC/TEST IDs, exact public signatures, fallible ID generation, canonical parser boundaries or the minimal dependency feature set required before implementation.
Source B: The user-reviewed TASK-002 start-gate proposal fixes those contracts, adds the five error taxonomy rows already required by canonical operation prose or the accepted value boundaries, and supplies a complete start record and verification matrix.
Recommended canonical decision: incorporate the accepted proposal into Specification v1.1.6 and Plan v0.3.6, authorize TASK-002 only, and retain every TASK-003+ gate.
Reason: this closes the mandatory pre-start traceability/public-contract gap without changing an accepted authority, persistence, Provider or destructive-operation architecture decision.
Impact: AC-055 through AC-059 and seven TASK-002 TEST obligations become canonical; exact uuid/getrandom/time/proptest pins and features are accepted for this task; synchronized Current State documents mark TASK-002 IN_PROGRESS only after TEST-DOC-001 and the TASK-001 baseline pass.
Classification: EXPECTED_GAP
Resolution evidence: user accepted the modified `docs/proposals/TASK-002-GATE-PROPOSAL.md` on 2026-08-21; official locked crate source/metadata confirmed the specified Builder/fallible entropy APIs, licenses and MSRVs.
Status: RESOLVED
```

### `REVIEW-CONFLICT-001` Caller-supplied actor 与 channel-bound identity

```text
CONFLICT:
Source A: Implementation Specification v1.0.1 CommandEnvelope 允许 caller 填写 actor_principal。
Source B: 同一规范 SEC-005/§12.3 要求 authority domain 与 channel/process-bound identity，且不信任 self-report。
Recommended canonical decision: reserve wire field 3；Core 仅从 authenticated channel 派生 PrincipalContext。
Reason: caller field 无法作为认证或审计证据。
Impact: TASK-003 增加 actor spoof/peer/Admin negative tests；Admin 未解决 OQ-010 时禁用。
Classification: CONFLICT
Status: RESOLVED / BASE-008
```

### `REVIEW-CONFLICT-002` 初始 ingest mode 与 Managed custody

```text
CONFLICT:
Source A: TASK-007 列出 copy/adopt/reference，但未定义 destructive 与 custody 语义。
Source B: DATA-002/DATA-003 要求 Managed Asset 有 verified durable user-controlled Location 且 physical durability 先于注册。
Recommended canonical decision: initial vertical slice 仅 copy；reference 明确为 UNMANAGED，adopt 需独立 destructive contract。
Reason: 防止源文件移动/删除或非 durable reference 被误报为 Managed。
Impact: TASK-007 与 AC-009 修订；未来新增 mode 需 ADR/contract。
Classification: CONFLICT
Status: RESOLVED / BASE-009
```

### `REVIEW-CONFLICT-003` Migration ownership

```text
CONFLICT:
Source A: TASK-004 创建 0001_library_assets.sql；TASK-006 后续仍需修改它。
Source B: DATA-007 与 §22.1 禁止修改已合并 migration bytes。
Recommended canonical decision: TASK-004 只拥有 0000_store_bootstrap；TASK-006 一次性拥有完整 0001_library_assets。
Reason: 保证 checksum 与 upgrade fixture 可重现。
Impact: migration 序号与 task ownership 已修订。
Classification: CONFLICT
Status: RESOLVED
```

### `REVIEW-GAP-001` Phase 0 blocking decisions

```text
CONFLICT:
Source A: IMPLEMENTATION_PLAN v0.1.0 可被理解为 Phase 0 后直接初始化 Cargo workspace。
Source B: OQ-003/OQ-006 阻塞 TASK-001/TASK-003/TASK-004，OQ-010 阻塞 Admin authority；SQLite 官方记录当前 WAL-reset fixed-version requirement。
Recommended canonical decision: Phase 0 blocks implementation until the current task's dependent OQ/Review gates close. ADR-0003..ADR-0005 now allow TASK-001 to begin while later Admin, third-party Native Plugin, Credential, Provider and destructive capabilities remain fail-closed at their own gates.
Reason: Codex may not guess security versions, identity mechanisms or resource limits; accepted foundation evidence is sufficient only for TASK-001..TASK-005.
Impact: Phase 0 foundation scope is complete without prematurely closing OQ-002/OQ-004/OQ-005/OQ-008/OQ-009/OQ-010 or later OQ-006 portions.
Classification: EXPECTED_GAP
Resolution evidence: user accepted the recommended foundation boundary on 2026-08-21; ADR-0003..ADR-0005 record exact evidence and behavior.
Status: RESOLVED
```

### `REVIEW-CONFLICT-004` First-create Library bootstrap vs disabled Admin

```text
CONFLICT:
Source A: ADR-0004 disables every Admin-sensitive operation until OQ-010 closes.
Source B: TASK-004 and InitializeLibrary require a path to create LibraryMeta/owner state and apply deterministic startup migrations before an authenticated Client channel exists.
Recommended canonical decision: first-create bootstrap is a one-shot internal daemon lifecycle path authorized by the daemon effective UID plus strict local parent/target checks; deterministic checksummed forward migrations are internal startup lifecycle. Neither is an ordinary Client/Admin RPC. Manual/destructive migration administration remains disabled.
Reason: avoids a bootstrap-authentication cycle without weakening the Admin boundary or exposing DB access to CLI.
Impact: Specification v1.1.2, ADR-0004 and TASK-004 define target denial tests and fail-closed behavior.
Classification: CONFLICT
Status: RESOLVED
```

### `REVIEW-GAP-002` TASK-001 stable acceptance/test IDs

```text
CONFLICT:
Source A: Specification/Plan required a task to reference stable acceptance/test IDs before implementation.
Source B: TASK-001 used only natural-language “workspace builds”, “architecture test” and “smoke build” labels.
Recommended canonical decision: define immutable AC/TEST identifier rules; bind TASK-001 to AC-050 through AC-054 and its six TEST IDs; require declaration before start and executable PASS evidence before DONE.
Reason: deterministic completion cannot depend on mutable prose, but requiring commands before TASK-001 creates them would be circular.
Impact: TASK-001 remains next; its obligations are stable at start and its repository checks must exist and pass before completion.
Classification: EXPECTED_GAP
Resolution evidence: `REVIEW-016`; Specification v1.1.4 / Review v1.1.4 / Plan v0.3.4.
Status: RESOLVED
```

### `REVIEW-CONFLICT-005` Accepted foundation caps missing from configuration model

```text
CONFLICT:
Source A: ADR-0005 accepts finite configurable decode, DB, ingest, staging and free-space boundaries; Specification §17 forbids handler/adapter magic constants.
Source B: Specification v1.1.3 §16 omitted several accepted keys and did not state which values could only tighten.
Recommended canonical decision: expose every configurable ADR-0005 boundary as a typed key and make maximum/reserve widening impossible without a new decision.
Reason: otherwise implementers must hard-code or invent configuration/range behavior.
Impact: §16 and ADR-0005 now define matching defaults, ranges and tightening-only semantics; invalid combinations disable the dependent operation.
Classification: CONFLICT
Resolution evidence: `REVIEW-017`; Specification v1.1.4 and clarified ADR-0005.
Status: RESOLVED
```

### `REVIEW-CONFLICT-006` Empty bootstrap target acceptance

```text
CONFLICT:
Source A: ADR-0004 and Specification §12.3 allow an absent or correctly owned empty first-create target.
Source B: TASK-004 and ADR-0004 verification said bootstrap rejects an “existing” target, which also includes the allowed empty target.
Recommended canonical decision: reject existing canonical metadata, non-empty content and unsafe ownership/mode/symlink/filesystem states, while accepting an absent or correctly owned empty target.
Reason: target existence alone is not the authority/integrity risk; ambiguous wording would produce incompatible bootstrap implementations.
Impact: TASK-004 and ADR-0004 verification now use the same denial matrix.
Classification: CONFLICT
Resolution evidence: `REVIEW-018`; Specification v1.1.4 and clarified ADR-0004.
Status: RESOLVED
```

### `REVIEW-CONFLICT-007` Whole-V1 verdict vs scoped TASK-001 authorization

```text
CONFLICT:
Source A: the mandated final review contract restricts functional/security/Codex verdicts to exact whole-product enum values and requires NOT READY FOR CODEX while blockers remain.
Source B: Review v1.1.3 placed custom foundation/task-scoped READY values in those rows although later V1 features remained BLOCKED.
Recommended canonical decision: report whole-V1 as FUNCTIONAL/SECURITY CONDITIONALLY READY and CODEX NOT READY FOR CODEX; report READY FOR TASK-001 separately as the current authorized slice.
Reason: readiness scope must neither bypass later gates nor prevent safe foundation progress.
Impact: Review v1.1.4 and Plan v0.3.4 distinguish the overall verdict from task authorization; all later gates remain unchanged.
Classification: CONFLICT
Resolution evidence: `REVIEW-019`.
Status: RESOLVED
```

## TASK-003 gate acceptance — 2026-08-25

The user accepted `docs/proposals/TASK-003-GATE-PROPOSAL.md` as the normative
TASK-003 supplement. Its exact wire/framing/decode-depth contract, 5-second deadline,
32-handshake admission cap, opaque opened-Library seam, owner-only marked runtime
namespace, two-command CLI, descriptor-first offline generation policy, formal
second-UID completion evidence and five-AC/eleven-TEST registry are binding. TASK-003
alone is `IN_PROGRESS`; no later task is authorized.

The accepted error conflict preserves existing storage and Provider/Plugin meanings
and adds three local IPC codes with the exact Specification §14.1 rows:

TASK003_ERROR_TAXONOMY_CONFLICT: ACCEPTED
TASK003_ERROR_CODES_ADDED: IPC_TRANSPORT_ERROR; PROTOCOL_VERSION_UNSUPPORTED; DEADLINE_EXCEEDED
TASK003_STORAGE_IO_SOURCE_PRESERVED: filesystem/backend
TASK003_UNSUPPORTED_CAPABILITY_SOURCE_PRESERVED: declared Provider/Plugin capability contract

The accepted cross-task AC correction records contributor evidence without permitting
premature completion or implementation:

TASK003_AC_OWNERSHIP_CONFLICT: ACCEPTED
TASK003_AC_028_CONTRIBUTORS: TASK-003; TASK-007
TASK003_AC_028_TERMINAL_OWNER: TASK-013
TASK003_AC_029_CONTRIBUTORS: TASK-003; TASK-013; TASK-016; TASK-022
TASK003_AC_029_TASK013_BRANCHES: PLUGIN_GRANT; AUDIT_EXPORT; MANUAL_MIGRATION_ADMIN
TASK003_AC_029_TASK016_BRANCHES: CREDENTIAL
TASK003_AC_029_TASK022_BRANCHES: PURGE
TASK003_AC_029_TERMINAL_OWNER: TASK-023

TASK003_CANONICAL_GATE: ACCEPTED
TASK003_SPECIFICATION_VERSION: 1.1.17
TASK003_LIFECYCLE: DONE
TASK003_PROPOSAL: docs/proposals/TASK-003-GATE-PROPOSAL.md

### TASK-003 formal executable preflight path — 2026-08-26

```text
CONFLICT:
Source A: the accepted TASK-003 supplement required absolute /usr/bin/test for the formal second-UID executable preflight.
Source B: reviewed macOS 26 CI run 32912547078 and the accepted developer host both report /usr/bin/test absent and /bin/test present.
Recommended canonical decision: use absolute /bin/test -x for that private formal preflight only.
Reason: preserve the exact no-PATH, cleared-environment executable check with the platform's real utility path.
Impact: no production behavior, authority boundary, public interface, dependency, AC/TEST ownership or later-task authorization changes.
Classification: SPEC_STALE
Status: RESOLVED / SPECIFICATION v1.1.16
```

### TASK-003 completion evidence — 2026-08-26

- Accepted result: TASK-003 is `DONE` under Specification v1.1.17 without changing
  the previously accepted wire, identity, filesystem authority, configuration,
  dependency or later-task boundaries.
- Evidence: implementation commit
  `4f7bf27855b05c5080790aae3221ee10ae662431`; reviewed GitHub Actions run
  `32914222948`; formal job `task-003-second-uid`; runner `macos-26`; result `PASS`.
- Authority consequence: this closes TASK-003 only. TASK-005 and every later task
  remain unauthorized until their own canonical start gates are accepted.

## TASK-005 gate acceptance — 2026-08-26

Independent review accepts `docs/proposals/TASK-005-GATE-PROPOSAL.md` and ADR-0007
as the normative pre-start TASK-005 contract. The decision fixes opaque local source
and root authority, config-authority binding, bounded control/streaming, atomic
logical plus physical remaining-byte admission, exact-case APFS namespace,
no-clobber/full-sync promotion, stable Location backend identity, cleanup-failed
runtime closure, exact error/retry mapping and fixed crash/fault registries.

The same review corrects four planning defects before implementation: TASK-005 now
depends on completed TASK-004; the default `storage` namespace compatibility is
completed-state-only and bounded; the 85-byte internal locator gives Blob roots a
937-byte absolute limit; and formal gate aggregation invokes the retained
TASK-001/002/004 baseline once through `verify-task-003.sh` rather than recursively.

Lifecycle consequence: the contract, AC-074 through AC-081 and all seventeen TEST
IDs are canonical. The later explicit activation recorded below changes TASK-005 to
`IN_PROGRESS` without changing this accepted contract. TASK-006 and later tasks
remain unauthorized.

TASK005_CANONICAL_GATE: ACCEPTED
TASK005_SPECIFICATION_VERSION: 1.1.18
TASK005_LIFECYCLE: DONE
TASK005_IMPLEMENTATION_AUTHORITY: NONE
TASK005_PROPOSAL: docs/proposals/TASK-005-GATE-PROPOSAL.md

Activation evidence: on 2026-08-27 the user explicitly authorized implementation
after review of the synchronized contract. Proposal §16.1 was copied into the Plan;
TASK-005 alone became `IN_PROGRESS`. This changed no accepted contract and granted no
TASK-006 or later authority.

Implementation evidence update — 2026-08-27: the exact TASK-005 implementation and
all seventeen executable TEST mappings now pass both the local developer gate and a
complete local `formal` candidate run on APFS, including 30 KILL points, 78 fault
seams and generated 1/10/100 GiB O(buffer) evidence. This is not the reviewed
`macos-26` CI attestation required for `DONE`; lifecycle and authority therefore
remain unchanged.

Completion evidence — 2026-08-27: implementation commit
`88e7b3413db5607651f2c842f6d0c1f03d513968` plus gate correction commit
`f516faafe50707b88f51f25c03be07f917f8943f` passed reviewed `macos-26`
GitHub Actions run `33073580258`. The earlier run `33072816350` correctly exposed a
`REPO_STALE` TASK-005 Clippy invocation that retained the attested FFI class while
Cargo set its legitimate workspace wrapper; the correction reused the established
TASK-001/004 Clippy-only boundary and did not weaken the fail-closed build script.
All seventeen TEST IDs, retained gates and both CI jobs pass. TASK-005 is `DONE`,
implementation authority was `NONE` until TASK-006 received its independent gate.

## TASK-006 gate acceptance — 2026-08-28

The corrected v0.2.1 candidate passed independent feasibility, security and
downstream-compatibility review. The user then accepted it and authorized execution.
ADR-0008 and proposal v0.2.2 fix the exact immutable 0001 bytes, normalized revision
parents, shared event allocator, typed domain/DTO/row separation, store-derived
owner principal, external-versus-pure transaction split, prior-runtime fail-closed
claim recovery, fixed result references and bounded single-writer lifecycle.

TASK006_CANONICAL_GATE: ACCEPTED
TASK006_SPECIFICATION_VERSION: 1.1.22
TASK006_LIFECYCLE: DONE
TASK006_IMPLEMENTATION_AUTHORITY: NONE
TASK006_ERROR_CODES_ADDED: OPERATION_CANCELLED
TASK006_PROPOSAL: docs/proposals/TASK-006-GATE-PROPOSAL.md

The exact start record in Plan v0.3.32 is the only authority. It grants no product
IPC, source/CAS orchestration, destructive operation, dependency change, unsafe/FFI
expansion, TASK-007 or later behavior.

Completion evidence — 2026-08-29: implementation commit
`60b6616c20d677632ca25b8b72340fc3a639db54` plus review correction commit
`10455605556984e48def16efc27fb52338109944` passed reviewed arm64 `macos-26`
GitHub Actions run `33257331689`. The earlier run `33256714550` exposed a
`REPO_STALE` retained TASK-005 lock-lifetime race: a fork-to-exec window could leave
a duplicate Blob-lock descriptor alive after logical authority dropped. The private
guard now explicitly unlocks on drop and retains a regression with a surviving
duplicate descriptor; no public interface, dependency, migration, architecture
boundary or TASK-006 contract changed. All fourteen TASK-006 TEST IDs, AC-082 through
AC-090, SEC-017/SEC-020/SEC-021, retained gates and both CI jobs pass with no required
unexecuted test. TASK-006 is `DONE`, implementation authority is `NONE`, and TASK-007
and every later task remain unauthorized.

## TASK-007 root-rebind ownership correction and gate acceptance — 2026-08-30

```text
CONFLICT:
Source A: ADR-0007 and the prior Specification edge-case row assigned verified
          copied/recreated/cross-volume Blob-root rebinding to TASK-007.
Source B: TASK-007 is the single `asset.ingest.v1` copy slice, while immutable 0001
          can replay only ASSET/ASSET_REVISION/LOCATION results and no accepted
          ordinary-Client operation can represent an authenticated multi-Location
          backend rebind.
Recommended canonical decision: TASK-007 proves same-inode rename and fails closed
          on a changed backend without rewrite. TASK-008 may verify/report only. A
          future rebind requires a separate command/result/transaction/restart gate
          after OQ-010 establishes Admin authority.
Reason: implicit startup rewriting violates DATA-009; partial or unverified rewriting
        violates DATA-002/DATA-003; inventing an Admin-equivalent ordinary operation
        violates API-009.
Impact: Specification, Plan, ADR-0007 and ADR-0009 align on fail-closed ownership;
        no migration changes and no current/future Task ID is silently assigned the
        mutation. TASK-008 remains able to add degraded verification/reporting.
Classification: CONFLICT
Status: RESOLVED / ADR-0009
```

Independent review of TASK-007 proposal v0.1.2 additionally found and v0.1.3 fixed
the real SQLite writer fatal-gate mapping, the exact protocol safe-message allowlist
and complete start-record Decision references. The user authorized correction and
TASK-007-only implementation on 2026-08-30.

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

Independent review on 2026-09-04 accepted TASK-008 proposal v0.2.5 and ADR-0011.
The exact implementation/review head
`7aeb032a75edbe85050cf470d910bc53a85d74cf` passed the complete local repository
developer aggregate and reviewed arm64 `macos-26` run `34188886713`. The formal
aggregate passed in 7m58s and the retained real second-UID job passed in 1m12s. All
twenty-one TASK-008 TEST IDs and `AC-017`, `AC-018`, `AC-019` pass; AC-015 receives
only its prerequisite health seam and remains finally owned by TASK-015. Required
unexecuted tests are `NONE`. Earlier run `34083459898` caught and commit `853e69d`
fixed a TASK-003 CLI help compatibility regression; the final completion rerun
caught a read-receipt/slot-release ordering race and `7aeb032` made completion
linearize after slot release. Neither correction changed product semantics.
TASK-008 is `DONE`; its authority is `NONE`.

Independent review on 2026-09-09 accepted TASK-009 proposal v0.1.5 and ADR-0012.
The exact 18,681-byte candidate migration and SHA-256 were recomputed, a populated
0001 database upgraded successfully using bundled SQLite 3.53.4 with intact legacy
result/event/FK evidence, and the retained developer baseline passed before start.
Only `TASK_009_ONLY` and proposal §3 files are authorized. Existing 0000/0001 bytes,
root rebind, Admin, Provider/Plugin, Credential, Rights, destructive behavior and
TASK-010+ remain outside authority.

The v0.1.4 correction supersedes v0.1.3 only for protocol fixture ownership and the
exact implementation file whitelist. It classifies the old current-file v1.2 hash
assertion as `REPO_STALE` and the three omitted mechanically required files as
`SPEC_STALE / CONFLICT`; it changes no TASK-008 product behavior or TASK-009 wire,
migration, domain or security decision.

The v0.1.5 correction supersedes v0.1.4 only for the retained recursive formal
fixture scope. It classifies the TASK-003 integration script's use of depth 3 to
start the current protocol-1.3 daemon as `REPO_STALE` and its omission from §3 as
`SPEC_STALE / CONFLICT`; the historical client still negotiates protocol 1.0 with
depth 3, and no production or completed-task contract changes.

Completion evidence on 2026-09-11: exact head
`fa7a0047c95c8b8eba12e859284223a1a78f51e2` passed both complete local TASK-009
developer/formal gates and reviewed arm64 `macos-26` run `34552988098`. The formal
aggregate passed in 10m18s and the separate real second-UID job passed in 1m16s.
All eight scored ACs, twenty-seven stable tests and applicable security obligations
pass; required unexecuted tests are `NONE`. TASK-009 is `DONE`, its authority is
`NONE`, and no TASK-010+ authority is granted.

Completion evidence — 2026-08-31: the exact implementation/review head
`084f8269d0e9421bf909ae7d9a44e83cae3e9a9a` passed the complete local developer
aggregate and reviewed arm64 `macos-26` GitHub Actions run `33401785647`. The formal
TASK-007 aggregate and retained real second-UID job both passed. The preceding run
`33399903641` exposed only `REPO_STALE` verification defects: TASK-007 had not reused
the accepted Clippy-only escape from the attested FFI class, and same-process listener
drop tests modeled crash recovery with a nondeterministic kernel close window. The
correction reused the established TASK-004/005/006 build boundary and real
child-process `SIGKILL` fixtures without changing production behavior or stale-socket
acceptance. All nineteen TEST IDs and `AC-001` through `AC-009` pass, required
unexecuted tests are `NONE`, TASK-007 is `DONE`, and implementation authority is
`NONE`. No root rebind, Admin or TASK-008+ authority is granted.

### `REVIEW-CONFLICT-037` public repository pre-merge formal evidence

Source A: ADR-0010 runs code pull requests through developer feedback and runs
attested formal/real-second-UID evidence only after a push to `main`.

Source B: the now-public repository has no protected-main rule or ruleset, so a code
change may enter `main` before the exact formal evidence for that change exists.

Recommended canonical decision: accept ADR-0013. Code PRs run developer, formal,
second-UID and dependency review before one unconditional `merge-gate` succeeds;
the merged commit retains post-merge attestation.

Classification: `REPO_STALE / CONFLICT`

Status: `RESOLVED AND VERIFIED BY ADR-0013 / MAINT-001 DONE`

### `REVIEW-CONFLICT-038` developer Xcode and fixed-directory policy

Source A: ADR-0006 and both build/preflight implementations allow only Xcode 26.6
bundle names and require exact `/` and `/Applications` owner/group/mode tuples.

Source B: a safe OS permission tightening or future root-owned non-writable Xcode
bundle can preserve containment, Apple compiler identity and ABI safety while
failing those exact equality checks.

Recommended canonical decision: retain exact attested identity but use ADR-0013's
monotonic safety predicate and validated `Xcode.app` or dotted-decimal
`Xcode_<version>.app` developer discovery.

Classification: `SPEC_STALE / CONFLICT`

Status: `RESOLVED AND VERIFIED BY ADR-0013 / MAINT-001 DONE`

### `REVIEW-CONFLICT-039` duplicated attestation authority

Source A: the versioned provenance manifest contains the exact Xcode/SDK/tool tuple.

Source B: the same values are independently repeated in Rust, shell and static tests,
so a legitimate attested upgrade requires synchronized edits and can fail because of
text drift rather than a security difference.

Recommended canonical decision: make the reviewed versioned manifest the sole value
source; consumers retain independent strict parsing and fail-closed comparison.

Classification: `REPO_STALE`

Status: `RESOLVED AND VERIFIED BY ADR-0013 / MAINT-001 DONE`

### `REVIEW-CONFLICT-040` missing formal proto regeneration

Source A: TEST-PROTO-001/TEST-SUPPLY-003 require formal compiler comparison using the
recorded protoc artifact.

Source B: the repository verifies committed hashes and descriptor semantics but has
no executable regeneration/byte-comparison command.

Recommended canonical decision: add an isolated formal command using the recorded
protoc 35.1 archive. The verified canonical invocation uses `proto/core/v1` as the
sole proto path and `handshake.proto` as input and reproduces the current descriptor
byte-for-byte.

Classification: `REPO_STALE`

Status: `RESOLVED AND VERIFIED BY ADR-0013 / MAINT-001 DONE`

### `REVIEW-GAP-041` deployment target versus supported runtime

The current `arm64-apple-macos13.0` compiler target is not accompanied by real macOS
13 runtime evidence. It is a link target only until TASK-023 executes the minimum-OS
matrix; no release-support claim may be inferred.

Classification: `UNKNOWN / EVIDENCE GAP`

Status: `SAFE DEFERRED TO TASK-023 BY ADR-0013`

### `REVIEW-GAP-042` quiet-repository dependency and hosted-image drift

The current advisory and attestation gates run only when a qualifying repository
event occurs. New advisories or hosted-image removal can remain undiscovered while
the repository is idle. ADR-0013 requires a weekly fail-closed scheduled run and
review-only Dependabot updates.

Classification: `REPO_STALE`

Status: `RESOLVED AND VERIFIED BY ADR-0013 / MAINT-001 DONE`

### `REVIEW-CONFLICT-043` deprecated GitHub Action runtime

The first MAINT-001 pull-request run reported that the pinned checkout action uses
deprecated Node.js 20 and is being compatibility-forced onto Node.js 24. This is not
a current gate failure, but retaining it would recreate the tool-upgrade fragility
that MAINT-001 is intended to remove. The workflow moves to the verified official
`actions/checkout` v7.0.1 commit, whose action metadata declares Node.js 24, and
retains full-SHA pinning plus dependency review.

Classification: `REPO_STALE / EXTERNAL TOOLING DEPRECATION`

Status: `RESOLVED AND VERIFIED BY ADR-0013 / MAINT-001 DONE`

### `REVIEW-GAP-044` CodeQL default setup and fork pull requests

GitHub's current default-setup documentation states that pull requests from forks
are excluded from CodeQL scans. Requiring the `CodeQL` status globally would
therefore prevent a public external contribution from ever satisfying protected
`main`. ADR-0013 keeps CodeQL enabled and reviewed for the default branch and same-
repository pull requests, but requires only the repository-owned `Merge gate` until
the platform can supply equivalent fork-PR scan evidence safely. Introducing
`pull_request_target` to manufacture a check is forbidden.

Classification: `EXTERNAL CAPABILITY GAP / DEVELOPMENT COMPATIBILITY`

Status: `SAFE EXCEPTION ACCEPTED AND VERIFIED BY ADR-0013 / MAINT-001 DONE`

### `REVIEW-CONFLICT-045` maintenance completion versus current-state test

The MAINT-001 document-consistency regression initially required the temporary
`MAINT-001` authority sentence as an exact current-state string. Step 7 must instead
revoke that authority to `NONE`; leaving the assertion unchanged makes a correct
completion document fail its own docs gate and pressures later work to retain stale
authority. The regression is changed to require the synchronized current `NONE`
marker. This is a verifier lifecycle correction only and grants no new authority.

Classification: `REPO_STALE / COMPLETION-GATE CONFLICT`

Status: `RESOLVED AND VERIFIED / MAINT-001 DONE`

### `REVIEW-CONFLICT-046` post-TASK-009 correction CI attribution

```text
CONFLICT:
Source A: Canonical documents described correction c3fa74a as having only local
          evidence.
Source B: GitHub Actions run 34559210695 passed the complete formal repository and
          real second-UID jobs for exact descendant head
          05bce461b18fad6da77efe085913c1142c98c9e6; MAINT-001 PR run 34565503807
          and merged-main run 34566194911 later passed the retained evidence set.
Recommended canonical decision: record reviewed descendant-head coverage while
          preserving fa7a004/34552988098 as the original TASK-009 delivery evidence.
Reason: local implementation evidence and later exact-descendant CI coverage are
        compatible facts and must not be conflated or omitted.
Impact: evidence attribution only; no implementation, task status or authority change.
Classification: SPEC_STALE
Status: RESOLVED / CANONICAL EVIDENCE ATTRIBUTION SYNCHRONIZED
```

### `REVIEW-CONFLICT-047` TASK-010 draft baseline and ADR identifier collision

```text
CONFLICT:
Source A: The initial unaccepted TASK-010 proposal reviewed stale pre-MAINT document
          versions, described its own untracked worktree as clean and reserved
          ADR-0013.
Source B: Current committed head is 1505e62941bb967771856421316054c4c067d3b5,
          the proposal is an untracked candidate, and ADR-0013 canonically identifies
          MAINT-001 toolchain/public-repository governance.
Recommended canonical decision: proposal v0.1.1 records the current committed
          baseline separately and uses the next unused candidate ADR number 0014.
Reason: evidence state and stable decision identifiers must remain unique and auditable.
Impact: draft documentation only; no ADR is accepted and no TASK-010 authority is granted.
Classification: REPO_STALE / CONFLICT
Status: RESOLVED IN DRAFT / TASK-010 REMAINS BLOCKED
```

### `REVIEW-CONFLICT-048` TASK-010 draft contract and ownership ambiguity

```text
CONFLICT:
Source A: The initial TASK-010 draft gave overlapping outcomes for a diff containing
          both expansion and incomparable data, mapped unknown Plugin inputs to either
          of two public errors, and assigned later privileged enforcement/writer tests
          plus generic CI edits to Gate A/B without exact ownership evidence.
Source B: Existing task boundaries assign durable grant/revocation enforcement and
          writer concurrency to TASK-013; the current classifier/workflow already
          route code generically, while only the workflow display name is stale.
Recommended canonical decision: proposal v0.1.1 defines total fail-closed diff
          precedence and error partition, limits TASK-010 tests to pure classification
          and package-foundation behavior, retains TASK-013 privileged ownership and
          limits CI scope to aggregate mapping plus display-name synchronization.
Reason: one input must have one result and one owning task; file authority must follow
        demonstrated mechanical need.
Impact: draft contract/file-scope correction only. SemVer parsing and the JSON Schema
        dependency remain explicit pre-start decisions.
Classification: CONFLICT / UNKNOWN
Status: RESOLVED IN DRAFT / UNRESOLVED DEPENDENCY DECISIONS RETAINED
```

### `REVIEW-CONFLICT-049` TASK-010 host-path, completion and runtime-boundary conflict

```text
CONFLICT:
Source A: proposal v0.1.1 put an absolute host path in durable package identity,
          required later launch of the exact descriptor-inspected object, kept
          migration/grant/revocation work inside TASK-010 completion, and assigned
          Tokio admission/deadline/metrics behavior to a supposedly pure Gate A;
          the global SEC-009/lifecycle text also retained absolute-identity wording
          and marked dependencies VERIFIED before non-executing inspection.
Source B: the reviewed macOS 26.5 SDK exposes pathname-based execve/posix_spawn and
          no fexecve/execveat; current platform-fs source authority is CAS-specific;
          TASK-011 needs package types rather than Admin persistence; TASK-013 owns
          authenticated install/grant/revocation/audit behavior.
Recommended canonical decision: proposal v0.2.0 and candidate ADR-0014 make TASK-010
          a bounded in-memory package foundation, replace durable paths with logical
          dependency ID/target/length/digest declarations, assign managed executable
          custody and launch proof to TASK-012, and assign migrations 0003/0004,
          install/grants/revocations plus AC-027 to TASK-013.
Reason: path inspection is not durable launch authority on the target platform, and
        unrelated protocol work must not wait for unresolved Admin evidence.
Impact: AC-098..AC-100 and nine TASK-010 foundation tests are introduced; OQ-010
        remains open for privileged effects; SEC-009 and the unimplemented Plugin
        package lifecycle now require managed custody before VERIFIED; completed
        code/migrations do not change.
Classification: CONFLICT / PLATFORM_FEASIBILITY / ARCHITECTURE
Status: CORRECTED IN DRAFT / ADR-0014 PROPOSED / INDEPENDENT REVIEW REQUIRED
```

### `REVIEW-CONFLICT-050` TASK-010 dependency-policy and deterministic-contract gap

```text
CONFLICT:
Source A: proposal v0.2.0 selected jsonschema 0.56.0 but did not authorize the
          deny.toml changes required by its real transitive graph; it also left a
          different package identity without an exact diff result, left diff entry
          typing/order and parser cap counting ambiguous, relied on Cargo features
          rather than runtime-offline schema compilation, and made downstream
          TASK-012/013 detailed plans prerequisites of ADR-0014 acceptance.
Source B: an isolated current-workspace lock preflight builds online/offline on
          Rust 1.98 but the unmodified policy rejects MIT-0, exact transitive
          defaults and retained version pairs; jsonschema exposes explicit
          Draft202012 plus offline() construction; TASK-010's pure API has no error
          channel and its purpose is to unblock rather than absorb downstream gates.
Recommended canonical decision: proposal v0.2.1 authorizes only the exact audited
          deny.toml delta in STEP-1, records the passing isolated graph, returns
          INCOMPARABLE_DENY for identity mismatch, freezes typed/sorted evidence and
          a 193-entry V1 bound, defines byte/depth/node/string/error semantics,
          mandates runtime-offline schema construction, and leaves detailed
          TASK-012/013 plans at their own start gates.
Reason: supply policy must match the dependency actually selected, and every public
        result/cap/gate must have one mechanically testable interpretation.
Impact: draft/evidence/test/file-scope correction only; no repository dependency,
        deny policy, implementation, migration, completed-task behavior or current
        authority changes before a separate accepted start record.
Classification: CONFLICT / SUPPLY / SPECIFICATION PRECISION / GATE OWNERSHIP
Status: CORRECTED IN DRAFT v0.2.1 / INDEPENDENT REVIEW REQUIRED
```

### `REVIEW-CONFLICT-051` TASK-010 final manifest graph, license scope and error ownership

```text
CONFLICT:
Source A: proposal v0.2.1's passing preflight omitted the testkit-to-package/security
          development edges required by its own integration-test scope, so adding
          those edges made the recorded lock stale under --locked. The tested policy
          also placed MIT-0 in the global license allow-list despite claiming it was
          solely for borrow-or-share. Schema validation preceded typed validation
          while both owned overlapping detailed errors, and API-001/SEC-017 plus
          contributor/terminal-owner attribution were absent. The canonical
          TASK-013 body also omitted SEC-003/SEC-010/SEC-016 despite being the
          declared terminal enforcement owner.
Source B: the final intended manifests resolve 117 retained plus the same exact 40
          added registry packages, but produce the complete lock hash
          302df8141acee77aa58ecb796a53ecbb4faf9f6cd55dc384667bb08e725c0b2e.
          cargo-deny 0.20.2 supports a package-specific license exception; the exact
          borrow-or-share@0.2.4 exception passes all checks without globally allowing
          MIT-0. A single MANIFEST_INVALID instance result removes schema-library
          ordering from the contract.
Recommended canonical decision: proposal v0.2.2 freezes every root/package/security/
          testkit Cargo edge, all 40 added package identities/checksums and the final
          lock hash; uses only the per-crate MIT-0 exception; assigns one schema/
          semantic instance error; records exact requirement contributions; and
          adds SEC-003/SEC-010/SEC-016 to TASK-013's terminal requirement set.
Reason: a start gate must preflight the graph it will actually build and must not
        grant a broader license policy or two valid error results for one input.
Impact: draft/evidence/test correction only. Repository Cargo/lock/deny files,
        implementation, migrations, completed-task behavior and current authority
        remain unchanged until a separately accepted start record.
Classification: CONFLICT / SUPPLY / SECURITY / SPECIFICATION PRECISION / TRACEABILITY
Status: CORRECTED IN DRAFT v0.2.2 / INDEPENDENT REVIEW REQUIRED
```

### `REVIEW-CONFLICT-052` TASK-010 canonical authority and downstream ownership

```text
CONFLICT:
Source A: proposal v0.2.2 §9 duplicated weaker versions of canonical AC-098..AC-100
          and TEST-*-010 obligations. API-001 assigned Manifest only and deferred
          Capability/Recipe/extension schemas to unnamed owners. The Plan's single
          Phase-3 entry gate incorrectly required Admin/platform decisions before
          pure TASK-010, while TASK-012 claimed terminal AC-020..AC-023 even though
          AC-020 requires persisted audit/activation composition and AC-023 requires
          EgressAuthorization plus Network/Asset Broker composition. The docs test
          accepted any 40 well-formed dependency rows rather than their exact frozen
          identities/checksums. Valid JSON numbers outside V1's unsigned shortest
          u64 subset also had no deterministic MALFORMED_JSON/MANIFEST_INVALID split.
Source B: IMPLEMENTATION_SPEC.md is the declared primary Source of Truth. Task
          boundaries already separate pure package/protocol, OS sandbox, durable
          Plugin authority and enforced egress/Brokers. The frozen dependency rows
          normalize to SHA-256
          0d66568ef018ff7d68083bb8570a861bf24d40861a85d8965bda1a00c3283c7b.
Recommended canonical decision: Specification §19.11 and §20.0.9 solely own
          TASK-010 AC/TEST prose; proposal §9 records IDs only. TASK-011 owns Plugin
          proto3, TASK-014 Capability schema, TASK-015 Recipe schema, TASK-020
          namespaced extension schema, and TASK-023 whole-API-001 release evidence.
          Split Phase 3 into dependency-accurate 3A/3B/3C gates. TASK-012 terminally
          owns AC-021/022 and contributes to AC-020/023; TASK-013 terminally owns
          AC-020 and contributes Asset/Lease evidence to AC-023; TASK-016 terminally
          owns AC-023. Valid but non-V1 numbers are MANIFEST_INVALID; invalid JSON
          number grammar is MALFORMED_JSON. Pin all mappings and inventory digest in
          TEST-DOC-010.
Reason: one normative owner prevents silent drift; terminal acceptance must be
        placed where every observable effect exists; a frozen supply graph must be
        checked by exact content rather than row shape; parser behavior must not
        depend on a third-party conversion failure path.
Impact: proposal/spec/plan/review/intake/ADR and document-test correction only.
        No Cargo/lock/deny, product code, migration, completed-task behavior or
        current authority changes. TASK-010 remains blocked pending independent
        review and a separate accepted start record.
Classification: CONFLICT / SECURITY / SPECIFICATION PRECISION / TRACEABILITY
Status: CORRECTED IN DRAFT v0.2.3 / INDEPENDENT REVIEW REQUIRED
```

### `REVIEW-CONFLICT-053` TASK-010 independent acceptance

```text
CONFLICT:
Source A: TASK-010 remained BLOCKED after v0.2.3 because its exact final-manifest
          graph, runtime-offline behavior and canonical ownership corrections had
          not yet received an independent replay or formal start record.
Source B: The 2026-09-11 independent review reproduced the 117-retained/40-added
          graph, exact candidate lock digest, offline Rust 1.98 build, resolver-
          feature absence and all cargo-deny categories; the completed baseline
          developer gate remained green and no contract blocker was found.
Decision: Accept ADR-0014 and proposal v0.2.3, activate only the Plan's exact
          TASK_010_FOUNDATION_ONLY start record, and retain every filesystem,
          persistence, Admin, install, activation, execution and TASK-011+ gate.
Reason: the pure bounded foundation is independently reproducible and has no
        dependency on the still-open privileged-effect decisions.
Impact: TASK-010 becomes IN_PROGRESS. No migration, product API, daemon, CLI,
        store, platform or Plugin execution behavior is authorized.
Classification: REVIEW / SUPPLY / SECURITY / AUTHORITY
Status: ACCEPTED / TASK-010 FOUNDATION IN_PROGRESS
```

### `REVIEW-CONFLICT-054` TASK-010 stable-test responsibility mapping

```text
CONFLICT:
Source A: The initial TASK-010 implementation gate printed stable PASS IDs after
          narrower crate/unit subsets and component mode skipped the full workspace,
          so TEST-MANIFEST-010 and TEST-DIFF-010 did not directly execute all of
          their canonical §20.0.9 responsibilities.
Source B: The complete foundation tests already covered schema/golden identity,
          unknown/noncanonical security fields and the exact 193-entry diff bound.
Decision: Map each stable ID directly to every owned responsibility test before the
          component branch and make the repository test assert the exact command map.
Reason: a stable PASS must prove its own obligation rather than rely on an earlier
        aggregate's incidental coverage.
Impact: verification/test code only; production package/security behavior is unchanged.
Classification: REPO_STALE / TEST_EVIDENCE
Status: RESOLVED / REVIEWED RUN 34667611801 PASS
```

### `REVIEW-CONFLICT-055` TASK-010 current-authority completion residue

```text
CONFLICT:
Source A: Canonical current-state sections retained pre-start NONE/unauthorized
          wording after TASK-010 activation, while their positive-only document
          assertions did not reject the stale text.
Source B: The accepted Plan start record granted TASK_010_FOUNDATION_ONLY, and the
          reviewed implementation now satisfies every completion gate so authority
          must transition to NONE without rewriting historical records.
Decision: Synchronize only current-state/completion sections, preserve historical
          start/pre-start evidence, and add scoped negative assertions for stale
          current authority and version text.
Reason: lifecycle tests must permit the mandatory active-to-DONE transition while
        preventing contradictory present-tense authority claims.
Impact: canonical documentation and document tests only; no product authority expands.
Classification: SPEC_STALE / TEST_EVIDENCE / COMPLETION_GATE
Status: RESOLVED / TASK-010 DONE / AUTHORITY NONE
```

### MAINT-003 工具链维护规划差异 — 2026-09-12

```text
CONFLICT:
Source A: 用户要求正常系统/开发工具更新尽量不打断开发，并必须处置适用的安全更新；ADR-0013 已区分 Developer compatibility 与 exact Attested evidence。
Source B: 基线 b2fa8d52580a58f014da97e9473e647681911389 中，candidate helper 依赖可能命中缓存的 cargo check，按版本字符串判断重新认证，并把所有编译失败归为 UNSUPPORTED；全局 cargo-deny 更新也会触发固定版本拒绝。
Recommended canonical decision: 复审 docs/proposals/MAINT-003-TOOLCHAIN-MAINTENANCE-PLAN.md；规划独立环境诊断、项目工具隔离、变化后真实验证和必要安全维护闭环。接受新 ADR 与明确启动记录之前不实施。
Reason: 固定可复现基线不等于永久拒绝兼容的新宿主；安全修复不能被历史版本合同无限阻挡，兼容验证也不能被旧缓存或笼统错误分类替代。
Impact: 本次仅记录规划。保留 ADR-0015 的 CI 去重、全部验收义务和历史完成证据；MAINT-002 保持 DONE / NONE，MAINT-003 implementation/product authority 均为 NONE；不增加 TASK-011+ 前置条件，也不决定存储或跨平台方案。
Classification: REPO_STALE（候选诊断与全局工具耦合）；UNKNOWN（ACL/SQLite 外部工具变化后的热缓存失效风险尚未实测复现）；EXPECTED_GAP（完整工具公告覆盖和持续代理处置）；CONFLICT（拟调整固定基线/维护规则，待新 ADR）。
Status: OPEN / PLANNING ONLY / DRAFT_REVIEW_REQUIRED
```

### MAINT-003 完成核验 — 2026-09-13

Classification: REPO_STALE / CONFLICT resolved within ADR-0016; the earlier
planning-only and implementation-start records are historical. The executable
cache fixture substantiates the invalidation gap without claiming a real OS
upgrade caused product corruption. Reviewed PR #8 run 34731852394 and exact
merged-main 7b6fa4f17373ab94aa86057d8ddc9b4d23c23b8c run 34732388943 passed;
each aggregate contains exactly the retained 150 IDs plus five MAINT-003 IDs.
Both CodeQL workflows passed. Status: DONE; implementation/product authority NONE.
Two real same-version Xcode installations have distinct verified tool bytes;
this does not expand OS/platform support. Ordinary Cargo PR #3 was closed by
Dependabot after configuration merged; security updates remain enabled.
EXPECTED_GAP remains explicit for full tool-advisory parsing and continuous repair
(PARTIAL/UNKNOWN and NOT_ENABLED), not falsely marked resolved. No product gate,
frozen version or historical delivery evidence changes. Full evidence: proposal §14.

## ADR 索引

### Build-host ACL correction completion — 2026-09-13

Classification: REPO_STALE resolved. PR #10 run 34739311995 and exact merged-main
632a2aac725001332fb8541806abe9cdcfcc65ee run 34739722410 passed all 155 expected
aggregate IDs, including real second UID, with no omissions, extras or duplicates.
CodeQL PR/main runs 34739311120 / 34739721926 passed all three analyses.
Status: DONE; BUILD_ACL_CORRECTION_ONLY revoked; implementation/product authority
NONE. The following start/local-only checkpoint is historical. No CLT selection,
tool version, attestation baseline or product contract changed. See plan evidence.

### Build-host ACL correction historical start — 2026-09-13

Classification: REPO_STALE. A mode-0500 verified cargo-deny copy with an extended
ACL granting everyone write was accepted by tool_safe_path; an O_WRONLY open
succeeded without changing bytes. Xcode shell/Rust predicates share the omission.
The user authorized this correction after review. This is a separate bounded
ACL correction, not a reopening of MAINT-003 or any product task.
Scope: shared build-ACL shell/AWK policy, toolchain-tools/environment helpers,
macOS preflight, platform build.rs, toolchain maintenance tests and documentation.
Keep versions, Cargo/lock, native source/ABI, runtime, attestation and CI topology
unchanged. Preserve no-ACL, deny-only and non-mutating allow ACLs. Conservatively
reject all mutating allow ACEs, including trusted-principal grants, rather than
guessing group membership or silently clearing user ACLs. Unknown/oversized ACL
output fails closed. Rust invokes absolute ls/awk directly, never a shell or a
new pre-validation compiler. Required evidence: real file/directory ACL negatives,
safe positives, common parser negatives, cold candidate and full developer/Fast.
Status: IN_PROGRESS / BUILD_ACL_CORRECTION_ONLY; product authority NONE.
Local implementation and verification complete: 12 toolchain tests, clean native
candidate, 154 exact developer FAST_PASS IDs, documentation and hot Fast passed.
Evidence and coverage limits are recorded in IMPLEMENTATION_PLAN.md's correction
checkpoint. Reviewed PR/main evidence is pending; this is not a new DONE record.

2026-09-13 pre-push selection review: keep the observed full Xcode 26.6 / SDK 26.5
selection. Separately installed CLT 27 is not the active native build input, and
CLT-only paths are outside the existing accepted bundle boundary. No CLT switch,
new compatibility claim or attestation update is required for this correction.
This is not a claim of complete security-advisory coverage; applicable security
fixes remain mandatory under ADR-0016. User authorized commit/push after this review.

MAINT-003 2026-09-13 historical start review (authority now revoked):
Classification: CONFLICT / REPO_STALE. Whole-driver target-directory relocation
would conflict with existing target/debug consumers; ADR-0016 accepts fresh
fingerprint-based native rebuilds instead, with a clean isolated candidate.
Official cargo-deny archive/executable pins replace a generic installer. User
authorized implementation after review; status IN_PROGRESS, maintenance authority
MAINT_003_TOOLCHAIN_ONLY, product authority NONE. Security coverage and continuous
repair are separate; the latter remains NOT_ENABLED. No product gate is reopened.

TASK-004 gate acceptance on 2026-08-22 resolves the remaining build-host mismatch:
formal CI retains exact source/tool/path/digest evidence, while ordinary developer
builds are explicitly non-attested. Xcode components may be owned only by root or
the recorded admin build eUID and may never be group/world writable. This is the
accepted finite build-host boundary in `ADR-0006`; runtime Library path/ACL/lock
requirements are unchanged. The accepted TASK-004 supplement and synchronized Plan
start record authorize TASK-004 alone.

TASK-004 implementation evidence additionally found that SQLite 3.53.4 accepts the
mandatory `SQLITE_TRUSTED_SCHEMA=0` compiler define but does not publish that define
through `sqlite3_compileoption_get`/`PRAGMA compile_options`. Requiring a nonexistent
registry row was `SPEC_STALE`, not an implementation failure. The accepted correction
keeps the define and proves both `SQLITE_DBCONFIG_TRUSTED_SCHEMA=false` and
`PRAGMA trusted_schema=0` on every connection; the other five repository defines
remain compile-option assertions. This changes no security boundary.

重大、长期或难以逆转的决策应建立单独 ADR，并在此登记。

| ADR | 标题 | 状态 | 日期 |
|---|---|---|---|
| `ADR-0001` | V1 local authority and identity boundary | `ACCEPTED` | 2026-08-20 |
| `ADR-0002` | Copy-only initial Managed Asset ingest | `ACCEPTED` | 2026-08-20 |
| `ADR-0003` | Foundation Rust toolchain and bundled SQLite | `ACCEPTED` | 2026-08-21 |
| `ADR-0004` | arm64 macOS foundation Client authority and deferred Admin | `ACCEPTED` | 2026-08-21 |
| `ADR-0005` | Foundation finite safety caps | `ACCEPTED` | 2026-08-21 |
| `ADR-0006` | macOS filesystem FFI and build-evidence boundary | `ACCEPTED` | 2026-08-22 |
| `ADR-0007` | Local CAS custody and capability boundary | `ACCEPTED` | 2026-08-26 |
| `ADR-0008` | Asset persistence and durable command ledger | `ACCEPTED` | 2026-08-28 |
| `ADR-0009` | Copy-ingest session and orchestration boundary | `ACCEPTED` | 2026-08-30 |
| `ADR-0010` | Layered non-recursive CI orchestration | `ACCEPTED` | 2026-09-01 |
| `ADR-0011` | TASK-008 read, verification and materialization boundary | `ACCEPTED` | 2026-09-04 |
| `ADR-0012` | TASK-009 creative ledger migration and semantic boundary | `ACCEPTED` | 2026-09-09 |
| `ADR-0013` | Toolchain evolution and public-repository governance | `ACCEPTED` | 2026-09-11 |
| `ADR-0014` | TASK-010 package foundation and managed executable boundary | `ACCEPTED` | 2026-09-11 |
| `ADR-0015` | CI evidence deduplication | `ACCEPTED` | 2026-09-12 |
| `ADR-0016` | Toolchain compatibility and necessary security maintenance | `ACCEPTED` | 2026-09-13 |
| `ADR-0019` | Shared core with independently qualified macOS and Ubuntu editions | `ACCEPTED / PLANNING ONLY` | 2026-09-20 |
| `ADR-0020` | Built-in-first macOS delivery; scoped dependencies retained, reviewed-native exception in ADR-0021 | `ACCEPTED / AMENDED BY ADR-0021` | 2026-09-20 |
| `ADR-0021` | Reviewed native admission, retained runtime boundaries and explicit residual memory risk | `ACCEPTED / POLICY; NO PRODUCT AUTHORITY` | 2026-09-20 |
| [ADR-0024](adr/ADR-0024-development-workflow.md) | 按任务取用规范、集中维护当前行动与限定文档检查 | `ACCEPTED` | 2026-12-16 |

### 2026-12-16 开发流程整改

REPO_STALE / ROUTING：六个入口重复维护进度，17 份文档分别声明当前行动，入口工作规则可能被截断。
CONFLICT：原五文档全读、跨文档复制及 ADR-0010、ADR-0015 的路径限制与本次确认的分级流程存在冲突。
按 ADR-0024 将规夏扩至八项，由实施计划维护当前行动，保留历史和验证边界。

建议命名：`docs/spec/adr/ADR-0001-short-title.md`。

## TASK-011 private protocol acceptance

2026-09-13, proposal v0.1.2. Independent re-review confirmed the corrected draft
is implementable without TASK-012 authority. The user authorized proceeding after
that confirmation; ADR-0017 and the canonical start record accept only the exact
private-protocol scope.

CONFLICT:
Source A: TASK-011 v0.1.0 adds host/proto/testkit dependencies but expects a
byte-identical lock, permits only CI display changes and omits the version record.
Source B: current TASK-010 shell/Rust tests pin the whole current lock; ADR-0015's
native components cannot emit complete PASS, hosted attribution has only 155 IDs,
and canonical version checks consume task-lifecycle-records.toml.
Recommended canonical decision: adopt proposal §6.1 historical-fixture/current
component-closure checks and §9.1 additive twelve-ID attribution, with the exact
compatibility file exceptions in §10. Preserve the retained 150-ID baseline,
MAINT-003 evidence, supply/second-UID/checkout policies and package product tests.
Reason: legitimate workspace-edge growth must neither weaken supply evidence nor
require an unauthorized edit of an earlier task's whole-lock hash. Isolated
retained-lock resolution changed only the three intended local package blocks;
broad offline regeneration upgraded cached transitive packages and was rejected.
Impact: REPO_STALE / CONFLICT / SPEC_STALE recommendations only. No current Cargo,
CI execution, product code, historical acceptance evidence or deny policy changes.

CONFLICT:
Source A: TASK-011 v0.1.0 starts request timeouts after writing, promises cleanup
only before normal future return, and leaves legal PluginFailure outcomes open.
Source B: REL-006 requires propagated external/queue deadlines and bounded
cancellation; the candidate requires safe typed outcomes and exact cap boundaries.
Recommended canonical decision: adopt §4/§5's end-to-end absolute deadlines,
single-owner structured I/O/drop contract, complete peer-failure state transitions,
depth minimum 2 and inclusive stderr allowance. Separate protocol shutdown ack
from process reap and retain TASK-012's independent process capacity/custody.
Reason: these fix implementation ambiguity without adding launch, sandbox, Broker
or Admin authority to the protocol-only task.
Impact: CONFLICT corrections are captured in the accepted supplement. Canonical
AC/TEST/config, ADR and start record are synchronized before Rust/Proto changes;
TASK-011 becomes IN_PROGRESS under TASK_011_PRIVATE_PROTOCOL_ONLY authority.

Version 0.1.2 keeps `MENGXIA_PLUGIN_LOG_BYTES` as the cumulative per-session
log-byte quota, versions the discard-only 8192-byte drain scratch cap in the ADR,
and limits the hostile harness to one sequential live child until observed reap.
This closes the draft's remaining configuration-name and test-process fan-out
ambiguity without selecting TASK-012 production process limits.

Decision: accept ADR-0017, proposal v0.1.2, AC-101..AC-103 and the twelve stable
TASK-011 tests. Close OQ-006 only for the exact private frame/depth/queue/session/
stderr/deadline caps and one-live-test-child rule. Keep production process launch,
kill/reap, process-tree/CPU/memory/handle controls, sandbox, Broker, Admin,
installation, activation and TASK-012+ unauthorized.

TASK-011 completion evidence — 2026-09-13: exact PR head
`fc817200d2a60c88c4d16cc5e4c60a6be2dd1cbf` passed reviewed repository run
`34761111053` and CodeQL run `34761109339`; PR `#12` merged as
`8416e01335e4fb8ff58e3381cf888fbcf69b9005`, which passed main runs
`34761648787` and `34761648812`. Both Merge gates attributed 167/167 hosted IDs,
all twelve TASK-011 IDs passed, and PR/main open CodeQL alerts were empty.
AC-101..AC-103 and applicable SEC-005/017/020/021 pass with required unexecuted
tests `NONE`. TASK-011 is `DONE`, implementation authority is `NONE`; production
spawn/sandbox/Broker/Admin/install/activation and TASK-012+ remain unauthorized.

### `REVIEW-CONFLICT-056` TASK-011 cancellation and completion-boundary correction

Classification: `REPO_STALE / TEST_EVIDENCE`.

The 2026-09-14 post-completion review found that the TASK-011 session driver can
lose a `Notify::notify_waiters` wake between an atomic-state check and waiter
creation, that dropping an admitted request/shutdown future does not immediately
cancel the session (and can leave `closing=true` without a shutdown command), and
that a successful I/O branch is returned without the required final
cancellation/deadline check. The existing `TEST-DEADLINE-011` and
`TEST-LIFECYCLE-011` mappings do not independently exercise those paths.

The user authorized a correction limited to `mengxia-plugin-host` session
lifecycle/deadline code, TASK-011 tests and the corresponding decision/plan
evidence. The accepted protocol bytes, limits, dependencies, error taxonomy and
TASK-011 authority boundary remain unchanged. Production process custody,
spawn/kill/reap, sandbox, Broker, Core/Admin, persistence, installation,
activation and all TASK-012+ behavior remain unauthorized.

Correction status: `DONE / VERIFIED`. The implementation now registers `Notify`
waiters before checking shared state, cancels the session when an admitted
request/shutdown future is abandoned, and rechecks cancellation/deadline before
committing successful I/O and validated responses. Deterministic regressions cover
ping/shutdown abandonment, host-future panic, application write/partial-write/
flush deadlines and the final commit boundary. The complete TASK-011 developer
gate passed locally. Implementation head
`96bc2224030fd054f3f272a4ee6ee5a179766ec6` passed PR `#14` repository run
`34808311370` and CodeQL run `34808310341`, then merged as
`b7ce104750a5aff54ee7576d2adb0ceb0c1fa3d2`; exact merged-main repository run
`34808937770` and CodeQL run `34808937066` passed. The implementation and
merged-main tree are both `d34850ebdb806bf6fb225339e9606b11988e2eab`.
Temporary authority is revoked to `NONE`; TASK-012 remains unauthorized.

## TASK-012 draft correction and upgraded-host observation — 2026-09-20

Classification: `CONFLICT` for the draft's process-group, guest-selector and
one-shot-exec assumptions; `SPEC_STALE` only if the historical local host snapshot
is read as current; `UNKNOWN` for the new tuple's complete sandbox qualification.
This records a proposed correction before changing the draft, not an accepted
architecture decision or implementation start.

Source A: TASK-012 proposal v0.2.1 relies on a new process group, PID/architecture/
hash guest selectors, and denial of every repeated exec. Source B: the 2026-09-15
isolated macOS 27 probes allowed a group leader to join its parent's group, returned
success for a guest query containing an incorrect architecture and zero hash, and
allowed same-image exec under an exact-path Seatbelt rule. A new session rejected
the tested group escape with EPERM. Post-query explicit comparisons remain
necessary; the query counterexample is not proof that those comparisons can be
bypassed.

Proposed disposition in v0.2.2: use a separately owned session/group/child lifecycle;
select the owned live child using supported PID/audit semantics and explicitly
compare returned image evidence; replace the unproven one-shot-exec promise with
one immutable executable image in one process, including same-image re-exec only
if real tests prove unchanged containment, cumulative resource limits, absolute
deadlines and host-owned protocol/admission state. No second handshake, fresh
attempt, helper execution or extra process is granted. This narrower candidate
needs acceptance in the future sandbox ADR; it is not enabled by this correction.
An enforcement failure or unavailable evidence still denies launch.

The macOS 27.0 / 26A428, Xcode 27.0 / 27A266a, SDK 27.0 tuple was re-observed
on 2026-09-20. The 2026-09-15 cold native, workspace, fast, docs and Cargo supply
checks are local compatibility evidence, not a new formal CI baseline or complete
tool-security review. Keep historical runs and host snapshots unchanged in meaning.
Hard-memory enforcement remains unresolved: the ordinary-process Mach API probe
returned KERN_NO_ACCESS on macOS 27 too. No RSS-polling substitution, safety-cap
relaxation, production code, completed-task reopening or tool/CI change is authorized.
TASK-012 remains BLOCKED, with implementation authority NONE.

## 双版本开发方向接受 — 2026-09-20

Historical planning decision: its parallel schedule and Ubuntu-intake next action
are superseded by the user's sequencing decision below; shared-core and independent
qualification requirements remain accepted.

Classification: `CONFLICT` between the macOS-first global TASK-012 reading and
the user's accepted parallel macOS/Ubuntu direction; `EXPECTED_GAP` for missing
Ubuntu platform adapters; `UNKNOWN` for the actual Ubuntu host and containment
qualification. Existing macOS-only code is not a historical implementation defect.

Source A: ADR-0004 accepts only arm64 macOS foundation; the TASK-012 draft defers
Linux until after its macOS gate. Source B: the user will develop Linux directly on
Ubuntu, accepts two editions and now authorizes proceeding with that planning.

Decision: accept ADR-0019 and Specification §0.6. One repository and shared
business/data/protocol contracts, two platform implementations and release evidence
sets. No VM prerequisite, permanent OS branch or cloned business implementation.
The draft TASK-012 proposal becomes the macOS lane only; Ubuntu gets its own
foundation and sandbox gates. Dependencies remain required within each edition;
macOS sandbox infeasibility does not block qualified Ubuntu work or vice versa.

This accepts the development/release organization, not an OS/kernel support tuple,
sandbox mechanism, lower security bar or new product implementation authority.
Current authority remains NONE. The next actionable step is read-only Ubuntu intake
followed by one bounded foundation gate; existing completed tasks keep their exact
historical evidence. Shared changes must preserve macOS behavior and add Ubuntu
proof before claiming support. Plan: `docs/proposals/DUAL-EDITION-DEVELOPMENT-PLAN.md`.

## 双版本顺序调整：macOS 先完成，Ubuntu 后启动 — 2026-09-20

Classification: `SPEC_STALE / SCHEDULE` for the just-recorded parallel schedule.
Source A: the preceding plan makes Ubuntu intake the next action. Source B: the
user explicitly defers Ubuntu until macOS development is complete.

Decision: amend ADR-0019 and Specification §0.6 to prioritize macOS exclusively.
Ubuntu intake, version/architecture selection, adapter/backend development and
product CI expansion are DEFERRED; no Ubuntu information is needed now. Preserve
the shared-core/platform boundary without speculative Linux refactoring or new
multi-platform evidence tooling as a prerequisite for macOS tasks.

For scheduling, macOS completion means the accepted macOS feature scope and its
applicable TASK-023 release/acceptance gate are satisfied, not merely TASK-012 or
an unqualified preview. After that, Ubuntu resumes with fresh native intake and
its own start gate; no automatic activation or implementation authority is granted.
Next work is macOS TASK-012 backend feasibility and gate resolution. This schedule
does not resolve hard-memory enforcement, permit weakened containment or authorize
production code from a blocked draft. Current implementation authority remains NONE.

## macOS 完成状态与 TASK-012 qualification 引导修复 — 2026-09-20

Classification: `CONFLICT / EXECUTION_GATE` for requiring complete sandbox evidence
before implementing its verification path; `SPEC_STALE / SCOPE` for treating a
macOS task's DONE as an unqualified dual-edition aggregate. The user authorizes
these corrections and feasibility analysis, not production execution or a new backend.

Decision: current TASK rows, starts and completions cover the accepted macOS scope.
A qualifying macOS task may become DONE and satisfy its macOS successors while
Ubuntu is deferred. It does not certify Ubuntu. Future Ubuntu adaptation adds
separate evidence; it does not retroactively undo macOS completion. ADR-0019 and
Specification §0.6 are clarified accordingly; no new lifecycle tool is needed now.

The TASK-012 candidate separates a pre-start feasibility decision (including a
proven acceptable hard-memory primitive), an authorized implementation/qualification
stage with a test-only non-admitting runner, and final exact-head validation of the
production allowlist. Only the last stage can return all-ENFORCED product evidence.
The runner reuses the real private enforcement implementation but records observed
outcomes, not fake SandboxEvidence; it cannot bypass real limits or escape into a
release binary, default feature or environment switch. Full production-path hostile
evidence is a completion requirement, not a prerequisite to writing that path.

Both corrections are normative clarification; TASK-012 remains BLOCKED/NONE until
its independent feasibility/start gate closes. New public API/VM/Wasm/trusted-only
architecture or release-scope changes are recommendations requiring another decision.
The bounded ordinary-process probe repeated on macOS 27 returned KERN_NO_ACCESS (8).
Analysis and explicit tradeoffs: `docs/proposals/TASK-012-MACOS-FEASIBILITY.md`.

## 内置功能优先的首版范围 — 2026-09-20

Classification: `SPEC_STALE / SCOPE`. Source A: the full-feature roadmap makes all
runtime work wait for third-party Native sandbox qualification. Source B: the user
accepts “可以，先完成内置功能吧”. Decision: accept ADR-0020 and Specification §0.7.
Third-party Native installation/activation/execution stay disabled and are deferred;
Ubuntu remains deferred. Built-ins are a closed release-reviewed capability set,
not a trust override for user-installed packages or arbitrary executables.

Pure Recipe/ExecutionPlan foundation is the next bounded gate. Shared Broker/lease/
audit foundations, qualified built-in execution, FFmpeg, durable Run integration and
protected Provider integration follow the explicit scoped dependency map. Historical
full-task dependencies/IDs are retained; consuming a scoped completion requires
machine-checked obligations and evidence, not prose-only parent DONE. No further
product-scope confirmation is needed for this accepted direction; implementation
still needs its precise start record, finite budgets and stable acceptance IDs.

The blocked Native candidate is off the current critical path, not fixed. This
decision does not accept unbounded resource risk, select a sandbox backend, authorize
privilege escalation or equate soft monitoring with hard enforcement. Native built-in
execution still needs its own verified profile; unrelated foundations do not wait
for that profile. Credentials, real egress, Rights, Admin, audit and destructive
operations retain their applicable gates. No production code is enabled by this
record. Existing completed tasks need not be reopened merely for the new scope.

## 内置路线启动与 Broker 持久化衔接修复 — 2026-09-20

Classification: `CONFLICT / EXECUTION_GATE` and `SPEC_STALE / DEPENDENCY`.
Source A: the plan required machine-checked scoped completion before the first
implementation start, while ADR-0020 permits building its validator during that
start. Source B: BROKER_FOUNDATION was placed before BUILTIN_EXECUTION without
excluding persistence, although migration 0003 requires executable-custody proof
and precedes the lease/audit schema in 0004. The user authorizes correcting these
two findings; no product runtime, new backend or risk acceptance is authorized.

Decision: amend ADR-0020, Specification §0.7/§8.7 and the plan together. Before
start, define the accounting contract, exact file scope and negative-test duties;
implement/test the validator within the first scoped start; require PASS before
recording or consuming scoped completion. Preserve existing lifecycle checks.

BROKER_FOUNDATION is pure and non-persistent. BUILTIN_EXECUTION qualifies custody
and the accepted execution profile through restricted tests, without admitting
product runs or requiring later production DB state. A new work-scope label,
BROKER_PERSISTENCE (still owned by TASK-013), follows both and owns reviewed
0003/0004 migrations and durable Broker policy/audit integration. Its migration
prerequisite consumes verified built-in custody, not full third-party TASK-012 DONE.
Real FFmpeg/Run/Provider and effectful Rights/retention consumers cannot replace
this persisted contract with the pure foundation. Run-bound end-to-end acceptance
also waits for RUN_INTEGRATION and its 0005 schema; no fabricated production Run,
disabled foreign key or no-op migration may break a dependency cycle.

Existing migrations 0000/0001/0002, full-feature task IDs, terminal acceptance
ownership and completed-task evidence remain unchanged. Detailed new DDL and the
additive Run-binding transition must be reviewed before the first persisted scope;
test-only qualification is not production enablement. These corrections remove
planning cycles, not the unresolved built-in execution/resource feasibility gate.

## 当前行动跨文档同步修复 — 2026-09-20

Classification: `SPEC_STALE / ROUTING` and `REPO_STALE / TEST_COVERAGE`.
The accepted built-in direction was still contradicted by the deferred Native
proposal's action marker/final section, the dual-edition backend paragraph, the
review's unqualified next-work instruction and feasibility report's pending-choice
wording. Correct those current instructions without rewriting historical evidence.
At that earlier checkpoint the action was TASK-015 PLAN_FOUNDATION drafting.
The later Native feasibility priority record above supersedes that immediate
schedule; product authority remains NONE.

Add a shared current-action declaration to the entry documents and a cross-document
positive/negative regression rejecting the stale routes and loss of the accepted
direction. This checks navigation consistency, not runtime safety or task completion.
Before implementation, the foundation gate must explicitly choose candidate-only
output or a fully resolved ExecutionPlan from an explicit typed catalog, preserving
provider/plugin/package-digest meaning and runtime reauthorization. This correction
does not choose that contract or manufacture its missing inputs.

## ADR 最小模板

```markdown
# ADR-NNNN: 标题

- Status: PROPOSED | ACCEPTED | SUPERSEDED | REJECTED
- Date: YYYY-MM-DD
- Supersedes: 可选

## Context

## Decision

## Consequences

## Verification
```
