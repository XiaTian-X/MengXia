# MengXia 项目指南

先确认目标仓、工作区、操作对象、授权和实际影响，包含生成物、暂存区及工具的间接写入。
只查用法、历史或状态时直接查对应来源。任务变化时先重判，只补读新增事项所需的原文。

## 当前状态

- 初次接管先核对仓库现状和[当前行动](docs/spec/IMPLEMENTATION_PLAN.md#current-action)。查进度同时核对[生命周期记录](docs/spec/task-lifecycle-records.toml)。历史记录、完成标记和其他仓的指令均不授予新权限。

## 工作规则

- 讨论、只读审查只交付结论。改动前核对范围、既有差异、必须保留的行为和验证方法。已明确授权且仍覆盖的步骤不重复请示。保留用户工作，禁止绕过审查、钩子和 CI。
- 存在适用于本任务的 `BLOCKER` 或 `BLOCKED` 时，仅做证据、决策和文档工作。冲突先按 `EXPECTED_GAP`、`SPEC_STALE`、`REPO_STALE`、`CONFLICT` 或 `UNKNOWN` 记录。不得猜测 `OPEN` 或 `TBD`。变更 `CONFIRMED` 项先有获接受的 ADR。
- macOS 先行，Ubuntu 延后。TASK-015 仅[纯规划范围](docs/proposals/TASK-015-PLAN-FOUNDATION.md#plan-foundation-acceptance)已验收，只生成不可运行的候选，实施权限已收回为 `NONE`。父任务仍为 `PENDING`。纯准入和 Broker 基础已完成，产品权限仍为 `NONE`。严格 TASK-012 仍阻塞，不得启动原生插件、重跑历史实验或接通产品运行时。
- 内置路线遵循规范 §0.7、§0.8。BROKER_FOUNDATION 仅为内存合同。执行资格验证后才进入 BROKER_PERSISTENCE（0003/0004），真实 Run、租约和审计由 RUN_INTEGRATION（0005）验收。保留分阶段验收、独立复审和证据留存。

## 本仓按需阅读

| 任务 | 阅读范围 |
| --- | --- |
| 只查命令、历史、状态或记录反馈 | 查命令定义、相应记录或计划对应段落即可，不启动构建或生成 |
| 维护文档、脚本或测试 | 查受影响的原文、调用方、维护来源和对应验证。涉及行为、接口、权限或准入时同时走下行 |
| 开发、修复或审查实现 | 按下列顺序读适用章节，至少核对规范、审查阻塞项和计划中的任务合同。对照受影响的决策、平台事实和专项 gate |
| 架构、安全、权限、数据迁移、正式验收或其他高风险变更 | 按序核对下列五份文档及专项方案。执行前核对独立复审、恢复验证、明确授权和停止条件 |

1. [实现规范](docs/spec/IMPLEMENTATION_SPEC.md) 定义需求、边界、验收与测试编号。实施前读 §0、§29 及相关章节。
2. [决策日志](docs/spec/DECISIONS.md) 记录决策和冲突。架构或强约束调整先登记，必要时建立 ADR。
3. [实施审查](docs/spec/IMPLEMENTATION_REVIEW.md) 核对当前适用的阻塞项与风险处置。
4. [实施计划](docs/spec/IMPLEMENTATION_PLAN.md) 维护当前行动、任务顺序及验收合同，按 §4 确认前置义务。
5. [接管报告](docs/spec/PROJECT_INTAKE_REPORT.md) 提供仓库、宿主和工具链基线。依赖当前环境时另验实况。

## 按任务取用 规夏 GuīXià 规范

本仓跟随 `1.x` 正式版，仅采用以下八项。先判断实际影响，逐项取用。未命中时跳过清单和正文。

- 首页：编写或审查根 `README.md`、直接或经配置、模板、许可工具等改变首页时读 `docs/project-readme.md`。先核实各区块的维护来源和最终写入方。子目录或作品的同名文件不触发。
- 项目命名：制定、修改或审查展示名、品牌图替代文本、GitHub About 或项目标识时读 `docs/project-naming.md`。涉及名称或跨仓关系时另取同一提交的 `registry/projects.toml`（独立于 `files`），用 `projects.mengxia` 和 `https://github.com/XiaTian-X/MengXia` 核实身份。登记不明记待确认。审查 About 记录实际原文和读取时间，改名或远端修改须另有授权。
- 个人署名：编写、修改或审查个人公开署名时读 `docs/personal-attribution.md`。核实身份与适用范围，保留固定原文、历史记录和第三方指定署名。
- 发布版本：制定、分配或审查发布版本号时读 `docs/project-versioning.md`。核实独立发布对象和版本历史。普通提交、内部测试和固定输入重建不分配新号。
- 开发流程：制定开发方案、实施或审查变更、修复缺陷及验收交付时读 `docs/development-workflow.md`。只核对现有页面或单项规范时按该主题处理。
- Agent 协作：分工、交接、整合或独立复审时读 `docs/agent-collaboration.md`。明确基线、写入边界、整合人和复审独立性。单人连续处理无需拆分。
- Git：准备、审查或执行提交、推送及核对远端交付时读 `docs/git-workflow.md`。仅查历史不触发。核对实际暂存树、全部新增历史和远端结果。提交、推送、合并、发布分别按授权执行。
- 项目规范：制定或调整正式规范、维护跨 Agent 文档约定、按通用规则汇总审查判定时读 `docs/project-standard.md`。区分文档符合性、工具兼容性和实际验收，建议项单列。

只查用法、状态或历史，运行既有命令、按固定输入离线重建或仅记录反馈，未命中时不取规夏。
完整审查含名称和署名的首页取前三项。开发中追加提交时只补 Git 项。跨仓各自确认身份、范围、版本方式和权限，分别记录结果。仅同源且接受同一版本时共用清单。影响不明先只读核实。

### 首次命中时核验

同一任务只读一次清单。追加或交接时沿用已核验的清单与提交，只补读新命中项。按职责实读原文。

1. 原样读取以下完整清单地址，保留 `main/`，不要自行拼接。

   `https://raw.githubusercontent.com/XiaTian-X/GuiXia/main/latest/manifest.json`

   清单须为非空 JSON 对象，各层键名不重复，顶层仅含 `version`、`released_at`、`source_commit`、`files`。`version` 为主版本 1 的三段十进制正式号，各段无前导零。`released_at` 为不晚于北京时间当天的有效日期 `YYYY-MM-DD`。
2. 将 40 位小写十六进制的 `source_commit` 和上述原路径代入 `https://raw.githubusercontent.com/XiaTian-X/GuiXia/{source_commit}/{path}`。每份规范按 `files` 对应原路径的 64 位小写十六进制 SHA-256 校验原始字节，通过后再使用。记录实际版本、完整提交、路径和校验结果。
3. 来源不可核实、清单无效、越界、缺项或摘要不符时，相关结论记「待确认」，暂停受影响的写入。跨主版本需评估迁移。仅有维护者已确认的固定回退时才可整次按该提交重核并说明原因，不改用开发稿或旧缓存。保留本仓既有准入、许可与历史，冲突按上文分类记录。

## 记录与检查

- 按实际影响分档。小改动可在回复中记录范围和验证，无需变更单。普通和高风险改动复用已有工单或计划，按需取同一清单的 `docs/templates/change-brief.md` 补缺项。高风险补充分步验收与回退。已约定的必验项照常执行。
- 文档验证用 `scripts/verify-repository.sh docs`，代码开发验收用 `scripts/verify-repository.sh developer` 并补专项检查。快速反馈不能替代正式证据。CI 分类与回退见 [ADR-0024](docs/spec/adr/ADR-0024-development-workflow.md)。保留 PR、合并门禁及合并后 main 复验。
- 变更受管文件时核对允夏许可范围和例外。阶段结束记录已验、未验和证据位置。当前行动只改计划，历史保存在[执行记录](docs/proposals/REVIEWED-EXECUTION-HISTORY.md)和对应专项提案中。

## 已验收范围索引

TASK-001/TASK-002/TASK-004/TASK-003、TASK-005 至 TASK-009、TASK-010 foundation、TASK-011 complete。
下列字段供现有追踪测试核对。历史授权已撤销，不代表父任务完成。

```text
MAINT002_DECISION: ADR-0015

MAINT003_DECISION: ADR-0016
MAINT003_LIFECYCLE: DONE
MAINT003_IMPLEMENTATION_AUTHORITY: NONE
MAINT003_PRODUCT_AUTHORITY: NONE


MAINT002_LIFECYCLE: DONE
MAINT002_IMPLEMENTATION_AUTHORITY: NONE
MAINT002_PRODUCT_AUTHORITY: NONE

MAINT001_DECISION: ADR-0013
MAINT001_LIFECYCLE: DONE
MAINT001_IMPLEMENTATION_AUTHORITY: NONE
MAINT001_PRODUCT_AUTHORITY: NONE
MAINT001_FORBIDDEN: CARGO_LOCK_TOOL_VERSION; THIRD_PARTY; PROTO_ARTIFACT; MIGRATION; PRODUCT_RUNTIME; TASK_010_PLUS

TASK010_CANONICAL_GATE: ACCEPTED
TASK010_LIFECYCLE: DONE
TASK010_IMPLEMENTATION_AUTHORITY: NONE
TASK010_PROPOSAL: docs/proposals/TASK-010-GATE-PROPOSAL.md
TASK010_PROPOSAL_VERSION: 0.2.3
TASK010_DECISION: ADR-0014 ACCEPTED
TASK010_FOUNDATION_ACCEPTANCE: AC-098; AC-099; AC-100
TASK010_FORBIDDEN: FILESYSTEM; STORE; MIGRATION; APP; PORTS; PROTO; CLI; DAEMON; ADMIN; INSTALL; GRANT; REVOCATION; ACTIVATION; EXECUTION; TASK_011_PLUS

TASK011_CANONICAL_GATE: ACCEPTED
TASK011_LIFECYCLE: DONE
TASK011_IMPLEMENTATION_AUTHORITY: NONE
TASK011_PROPOSAL: docs/proposals/TASK-011-GATE-PROPOSAL.md
TASK011_PROPOSAL_VERSION: 0.1.2
TASK011_DECISION: ADR-0017 ACCEPTED
TASK011_ACCEPTANCE: AC-101; AC-102; AC-103
TASK011_FORBIDDEN: INSTALL; GRANT; REVOCATION; ACTIVATION; EXECUTABLE_CUSTODY; PRODUCTION_SPAWN; KILL; SANDBOX; BROKER; CORE; ADMIN; DB; CAS; PERSISTENCE; MIGRATION; CLI; DAEMON; TASK_012_PLUS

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

TASK009_CANONICAL_GATE: ACCEPTED
TASK009_SPECIFICATION_VERSION: 1.1.34
TASK009_LIFECYCLE: DONE
TASK009_IMPLEMENTATION_AUTHORITY: NONE
TASK009_PROPOSAL: docs/proposals/TASK-009-GATE-PROPOSAL.md
```
