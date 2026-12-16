# 审核准入与 Broker 基础阶段记录

这里集中保留原入口中的历史结论。文中的“当前”、下一步和授权均属于记录当时的范围。
查阅[实施计划](../spec/IMPLEMENTATION_PLAN.md#current-action)确认本次行动，使用[生命周期记录](../spec/task-lifecycle-records.toml)核对完成状态与权限。
原始验收依据见[审核准入计划](REVIEWED-NATIVE-PLUGIN-DEVELOPMENT-PLAN.md) §9 和 [Broker 提案](BROKER-FOUNDATION-GATE-PROPOSAL.md) §17。

## Broker 纯合同验收

Current scoped completion (2026-09-21): BROKER_FOUNDATION v0.1.1 is DONE.
PR #18 head 37b11896a339158807e050f007aea54fc7600349 passed run 35548864113;
merged main 88d1ac06fa4a9bcc4c2877cf1c67dbe68f01fc6c passed run 35550089829.
Implementation and product authority are NONE. Evidence and limits:
docs/proposals/BROKER-FOUNDATION-GATE-PROPOSAL.md §17 and the scoped lifecycle ledger.
Next is drafting the reviewed execution-profile qualification gate only, not
launching plugins or implementing a runtime. Parent TASK-013 is NOT_CLAIMED;
strict TASK-012 remains BLOCKED. Earlier draft/start/local-only/no-merge statements
below are historical and superseded only for this completed pure scope.
No production capability, migration, Ubuntu work or renewed R0/VM research follows.

## 审核准入基础验收

Foundation completion (2026-09-20): the pure reviewed-native foundation is DONE
with PR #16 and exact merged-main evidence in reviewed plan §9 and the scoped
lifecycle ledger. Its implementation authority is revoked to NONE; product authority
remains NONE. Old strict TASK-012 stays BLOCKED and its parent is not completed.
Next is drafting the non-executing BROKER_FOUNDATION gate, not implementing Broker,
launching plugins or repeating R0/VM experiments. Earlier start/validation/routing
statements below are historical and cannot grant current implementation authority.

## 早期路线与实施记录

当前草案：`docs/proposals/BROKER-FOUNDATION-GATE-PROPOSAL.md` v0.1.1。
2026-09-21 已起草纯 Run-input read 判定与审计候选合同，仍为 DRAFT，待审查和
显式接受；没有 BROKER_FOUNDATION 实施授权，原生执行/持久化权限不变。
复审修复：沿用 Resource ID + member ordinal，并显式区分插件信任、ProjectTrust、
审核与 runtime 判定；只修正文档合同，不修改已实现功能或授予启动权限。

- 当前仓库：TASK-001/TASK-002/TASK-004/TASK-003/TASK-005/TASK-006/TASK-007/TASK-008/TASK-009、TASK-010 foundation、TASK-011 已完成；原 TASK-009 implementation head `fa7a0047c95c8b8eba12e859284223a1a78f51e2` 与 reviewed run `34552988098` 保留为交付证据，completion-gate correction `decfc82fadfd2a26221007fc67a5bc189845985d` 由 reviewed run `34554608874` 覆盖，post-completion ledger-validation correction `c3fa74a` 由 exact descendant head `05bce461b18fad6da77efe085913c1142c98c9e6` 的 reviewed run `34559210695` 覆盖；MAINT-001 已由 PR `#1` 合并为 `2dd5bcb76a8eb6b804ef55b10d78dd715bdaebe4`，最终 PR run `34565503807` 与 merged-main run `34566194911` 为正式证据；TASK-010 foundation implementation head `e2311ed1dea992ce85db2547a1af799d0d8cf045` 由 PR `#4` reviewed run `34667611801` 覆盖；TASK-011 PR head `fc817200d2a60c88c4d16cc5e4c60a6be2dd1cbf` 由 run `34761111053` 覆盖，合并提交 `8416e01335e4fb8ff58e3381cf888fbcf69b9005` 由 main run `34761648787` 覆盖；TASK-011 session correction head `96bc2224030fd054f3f272a4ee6ee5a179766ec6` 由 PR `#14` run `34808311370` 覆盖，合并提交 `b7ce104750a5aff54ee7576d2adb0ceb0c1fa3d2` 由 main run `34808937770` 覆盖，PR/main CodeQL runs `34808310341` / `34808937066` 均通过
- MAINT-002 CI 维护已完成：PR `#5` run `34676854969` 与合并提交 `19e2e613728c2a2c11f6c3dfc185b04e3a625316` 的 main run `34677363307` 均已核验；执行规则见 ADR-0015，详细证据见 MAINT-002 规划 §12。
- MAINT-003 工具链维护已完成：PR `#8` run `34731852394` 与合并提交 `7b6fa4f17373ab94aa86057d8ddc9b4d23c23b8c` 的 main run `34732388943` 均已核验；详细证据及覆盖边界见 MAINT-003 规划 §14。
- Build-host ACL 安全修复已完成：PR `#10` run `34739311995` 与合并提交 `632a2aac725001332fb8541806abe9cdcfcc65ee` 的 main run `34739722410` 均已核验；精确证据见 IMPLEMENTATION_PLAN.md 的 ACL correction completion。

### 当时的原生研究路线

Latest completion: reviewed plan §5 pure foundation is DONE with exact PR/main
evidence in its §9. Implementation and product authority are NONE. Next is the
non-executing BROKER_FOUNDATION gate draft; older routing below is historical.
No R0/VM experiment or strict-backend acceptance is authorized.

Current routing amendment / 当前路线更新：ADR-0021 已接受审核准入原生插件方向。
纯准入基础已经完成；下一步起草 BROKER_FOUNDATION 的有界非执行合同 gate；
不再要求选择 VM 或重复原生硬内存探针。reviewed profile 明确接受剩余内存 DoS
风险，但不放宽文件/网络/IPC、身份、Broker/凭据与生命周期边界。产品权限仍为 NONE。
本文件下文的研究结论、候选与当时下一步属于保留的历史/严格 profile 范围，
不能覆盖新的方向，也不能作为 reviewed runtime 已合格的证据。
